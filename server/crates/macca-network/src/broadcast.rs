//! Une compression indépendante par événement public. La suite de reprise
//! garde l'original et peut réutiliser le même encodage si le nouveau lien le lit.
use std::sync::Arc;
use crate::stream::{HEADER, NETWORK};

const PROTOCOL: &[u8] = b"macca/1+event-zstd";
const KIND: u8 = 3;
const MIN: usize = 512;
const MAX: usize = 16 * 1024;

pub(crate) fn protocols(_side: &str) -> Vec<Vec<u8>> {
    #[cfg(debug_assertions)]
    if std::env::var("MACCA_CONVOY_LEGACY").as_deref() == Ok(_side) {
        return vec![crate::ALPN.to_vec()];
    }
    vec![PROTOCOL.to_vec(), crate::ALPN.to_vec()]
}

pub(crate) fn negotiated(connection: &quinn::Connection) -> bool {
    connection.handshake_data()
        .and_then(|v| v.downcast::<quinn::crypto::rustls::HandshakeData>().ok())
        .is_some_and(|data| data.protocol.as_deref() == Some(PROTOCOL))
}

#[derive(Clone, Debug)]
pub(crate) enum Frame {
    Plain(Arc<[u8]>),
    Shared(Arc<Pair>),
}

#[derive(Debug)]
pub(crate) struct Pair {
    original: Arc<[u8]>,
    packed: Arc<[u8]>,
}

impl Frame {
    /// Une seule tentative pour tous les joueurs, hors des verrous de diffusion.
    pub(crate) fn event(original: Arc<[u8]>) -> Self {
        let Some(packed) = compress(&original[HEADER..]) else { return Self::Plain(original) };
        Self::Shared(Arc::new(Pair { original, packed }))
    }

    pub(crate) fn original(&self) -> &Arc<[u8]> {
        match self {
            Self::Plain(bytes) => bytes,
            Self::Shared(pair) => &pair.original,
        }
    }

    pub(crate) fn wire(&self, enabled: bool) -> &[u8] {
        if enabled && let Self::Shared(pair) = self {
            return &pair.packed;
        }
        self.original()
    }

    pub(crate) fn len(&self) -> usize {
        self.original().len()
    }
}

// Longueur du corps sur le fil, genre réseau, sous-type, longueur d'origine
// puis une seule trame Zstandard. Garder au moins 25 % de gain, en-tête inclus.
fn compress(body: &[u8]) -> Option<Arc<[u8]>> {
    if !(MIN..=MAX).contains(&body.len()) { return None; }
    let limit = (body.len() + HEADER) * 3 / 4;
    let mut data = vec![0; limit];
    let size = zstd::bulk::compress_to_buffer(body, &mut data[HEADER + 4..], 1).ok()?;
    data.truncate(HEADER + 4 + size);
    data[..HEADER].copy_from_slice(&((4 + size) as u32).to_le_bytes());
    data[HEADER..HEADER + 2].copy_from_slice(&[NETWORK, KIND]);
    data[HEADER + 2..HEADER + 4].copy_from_slice(&(body.len() as u16).to_le_bytes());
    Some(data.into())
}

/// La limite locale s'applique avant toute décompression. Une trame ne peut
/// contenir ni un autre emballage ni un accusé ou une marque du réseau.
pub(crate) fn expand(body: &mut Vec<u8>, enabled: bool, max: usize) -> Result<bool, &'static str> {
    if !body.starts_with(&[NETWORK, KIND]) { return Ok(false); }
    let invalid = "invalid compressed broadcast";
    let [_, _, lo, hi, data @ ..] = body.as_slice() else { return Err(invalid) };
    let size = u16::from_le_bytes([*lo, *hi]) as usize;
    if !enabled || !(MIN..=MAX.min(max)).contains(&size) || (body.len() + HEADER) * 4 > (size + HEADER) * 3
        || zstd::zstd_safe::find_frame_compressed_size(data) != Ok(data.len())
        || zstd::zstd_safe::get_frame_content_size(data).ok() != Some(Some(size as u64))
    {
        return Err(invalid);
    }
    let mut plain = vec![0; size];
    if zstd::bulk::decompress_to_buffer(data, &mut plain[..]).ok() != Some(size)
        || plain[0] != macca_resources::frame::VERSION
    {
        return Err(invalid);
    }
    *body = plain;
    Ok(true)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::queues::{OutgoingItem, OutgoingQueue, QueueRefusal};
    use crate::sequence::Sequence;
    use crate::stream::frame_message;
    use macca_resources::frame::{self, Direction, Limits};
    use macca_resources::transport::Message;

    fn event(payload: Vec<u8>) -> Arc<[u8]> {
        frame_message(&Message::Event { name: "classement".into(), payload: payload.into() }, &Limits::DEFAULT).unwrap()
    }

    #[test]
    fn only_profitable_events_within_the_size_range_are_packed() {
        for n in [MIN - 1, MIN, MAX, MAX + 1] {
            let mut body = vec![42; n];
            body[0] = frame::VERSION;
            let Some(frame) = compress(&body) else { assert!(!(MIN..=MAX).contains(&n)); continue };
            assert!((MIN..=MAX).contains(&n));
            let mut decoded = frame[HEADER..].to_vec();
            assert_eq!(expand(&mut decoded, true, n), Ok(true));
            assert_eq!(decoded, body);
        }
        let mut state = 1u32;
        let noise = (0..4096).map(|_| {
            state ^= state << 13;
            state ^= state >> 17;
            state ^= state << 5;
            state as u8
        }).collect();
        for data in [noise, vec![1; 64], vec![1; MAX]] {
            let raw = event(data);
            let packet = Frame::event(raw.clone());
            assert!(matches!(packet, Frame::Plain(_)));
            assert_eq!(packet.wire(true), raw.as_ref());
        }
    }

    #[test]
    fn one_shared_event_can_use_either_protocol_and_resume_uncompressed() {
        let raw = event(vec![5; 960]);
        let frame = Frame::event(raw.clone());
        let other = frame.clone();
        let packet = frame.wire(true);
        assert!(std::ptr::eq(packet, other.wire(true)));
        assert!(packet.len() * 4 <= 3 * raw.len());
        assert_eq!(u32::from_le_bytes(packet[..HEADER].try_into().unwrap()) as usize, packet.len() - HEADER);
        assert_eq!(frame.wire(false), raw.as_ref());
        let mut decoded = packet[HEADER..].to_vec();
        assert_eq!(expand(&mut decoded, true, MAX), Ok(true));
        assert_eq!(decoded, &raw[HEADER..]);
        assert!(matches!(frame::decode(&decoded, &Limits::DEFAULT, Direction::ToClient),
            Ok(Message::Event { name, payload }) if name.as_ref() == "classement" && payload.as_ref() == [5; 960]));
        let seq = Sequence::new(4, raw.len());
        assert_eq!(seq.note_frame(frame.clone()), 1);
        assert!(!seq.has_room());
        let resend = seq.to_resend(0).unwrap();
        assert_eq!(resend.len(), 1);
        assert_eq!(resend[0].wire(false), raw.as_ref());
        assert!(std::ptr::eq(resend[0].wire(true), packet));
        assert!(seq.to_resend(1).unwrap().is_empty());
        assert!(seq.has_room());
    }

    #[test]
    fn resume_reuses_one_encoding_in_order_across_protocol_changes() {
        let raw = event(vec![8; 960]);
        let frame = Frame::event(raw.clone());
        let Frame::Shared(pair) = &frame else { panic!("événement compressible") };
        let shared = Arc::downgrade(pair);
        let mark = crate::stream::mark(42);
        let weight = 2 * raw.len() + mark.len();
        let a = Sequence::new(3, weight);
        let b = Sequence::new(1, raw.len());
        assert_eq!(b.note_frame(frame.clone()), 1);
        assert_eq!(a.note(mark.clone()), 1);
        assert_eq!(a.note_frame(frame), 2);
        // Une trame privée identique doit rester en clair sur toutes les liaisons.
        assert_eq!(a.note(raw.clone()), 3);
        assert_eq!(a.in_memory(), (3, 3, weight));
        assert!(!a.has_room());
        assert!(Arc::ptr_eq(&a.unacked(2).unwrap(), &raw));
        for negotiated in [true, false, true] {
            let tail = a.to_resend(1).unwrap();
            assert_eq!(tail.len(), 2);
            let wire = tail[0].wire(negotiated);
            let pair = shared.upgrade().unwrap();
            let expected = if negotiated { pair.packed.as_ref() } else { raw.as_ref() };
            assert!(std::ptr::eq(wire, expected));
            assert!(std::ptr::eq(tail[1].wire(negotiated), raw.as_ref()));
            let mut body = wire[HEADER..].to_vec();
            assert_eq!(expand(&mut body, negotiated, MAX), Ok(negotiated));
            assert_eq!(body, &raw[HEADER..]);
            assert_eq!(a.in_memory(), (3, 2, 2 * raw.len()));
        }
        assert!(a.to_resend(0).is_err() && a.to_resend(4).is_err());
        assert_eq!(a.to_resend(2).unwrap()[0].wire(true), raw.as_ref());
        assert!(a.to_resend(3).unwrap().is_empty());
        assert!(shared.upgrade().is_some(), "l'autre joueur garde la même paire");
        assert!(b.to_resend(1).unwrap().is_empty());
        assert!(shared.upgrade().is_none(), "dernier accusé, encodage libéré");
    }

    #[test]
    fn resume_keeps_only_the_original_of_a_frame_crossing_the_limit() {
        let raw = event(vec![7; 960]);
        let frame = Frame::event(raw.clone());
        assert!(frame.wire(true).len() < raw.len());
        let seq = Sequence::new(4, raw.len() + 1);
        seq.note_frame(frame.clone());
        assert!(seq.has_room());
        seq.note_frame(frame.clone());
        assert!(!seq.has_room());
        let tail = seq.to_resend(0).unwrap();
        assert!(std::ptr::eq(tail[0].wire(true), frame.wire(true)));
        assert!(std::ptr::eq(tail[1].wire(true), raw.as_ref()));
        assert_eq!(seq.in_memory(), (2, 2, 2 * raw.len()));
        assert!(seq.to_resend(2).unwrap().is_empty());
        assert!(seq.has_room());
        let small = Sequence::new(1, raw.len() - 1);
        small.note_frame(frame);
        assert!(!small.has_room());
        assert_eq!(small.to_resend(0).unwrap()[0].wire(true), raw.as_ref());
    }

    #[test]
    fn packed_events_keep_their_original_weight_and_place_in_the_queue() {
        let raw = event(vec![5; 960]);
        let queue = OutgoingQueue::new(4, raw.len());
        queue.push_content(42).unwrap();
        queue.push_frame(Frame::event(raw.clone()), crate::queues::Moment::After).unwrap();
        assert_eq!(queue.bytes(), raw.len());
        assert_eq!(queue.push(event(vec![0])), Err(QueueRefusal::Full));
        tokio::runtime::Builder::new_current_thread().build().unwrap().block_on(async {
            assert!(matches!(queue.next().await, Ok(OutgoingItem::Content(42))));
            assert_eq!(queue.bytes(), raw.len());
            let Ok(OutgoingItem::Frame(frame)) = queue.next().await else { panic!() };
            assert_eq!(frame.wire(false), raw.as_ref());
            assert!(frame.wire(true).len() < raw.len());
            assert_eq!(queue.bytes(), 0);
        });
    }

    #[test]
    #[ignore = "chronométrage local du format de diffusion en mode optimisé"]
    fn broadcast_cpu() {
        use std::hint::black_box;
        use std::time::Instant;
        let mut rows = String::new();
        for i in 1..=16 {
            let line = format!("driver={i:02} lap=117 score={:06} time={:07} point={:03}",
                117 * 3157 + i * 7937, (117 * 73111 + i * 134267) % 10000000, (117 * i) % 1000);
            rows.push_str(&format!("{line:59}\n"));
        }
        assert_eq!(rows.len(), 960);
        let mut noise = vec![0; 960];
        let mut state = 3u32;
        for byte in &mut noise {
            state ^= state << 13;
            state ^= state >> 17;
            state ^= state << 5;
            *byte = state as u8;
        }
        const COUNT: u32 = 10000;
        for (name, payload) in [("petit", vec![5; 64]), ("répété", vec![5; 960]), ("course", rows.into_bytes()), ("bruit", noise)] {
            let raw = event(payload);
            let frame = Frame::event(raw.clone());
            let start = Instant::now();
            for _ in 0..COUNT {
                black_box(Frame::event(black_box(raw.clone())));
            }
            let send = start.elapsed().as_nanos() / COUNT as u128;
            let packet = frame.wire(true);
            let mut buffer = Vec::new();
            let start = Instant::now();
            for _ in 0..COUNT {
                buffer.clear();
                buffer.extend_from_slice(black_box(&packet[HEADER..]));
                black_box(expand(&mut buffer, true, MAX).unwrap());
            }
            let receive = start.elapsed().as_nanos() / COUNT as u128;
            assert_eq!(buffer, &raw[HEADER..]);
            println!("Diffusion {name} brut={} sur_fil={} envoi_ns={send} lecture_ns={receive}", raw.len(), packet.len());
        }
    }

    #[test]
    fn an_invalid_or_unnegotiated_envelope_is_never_interpreted_as_a_message() {
        let raw = event(vec![0; 960]);
        let packed = Frame::event(raw.clone()).wire(true)[HEADER..].to_vec();
        assert!(expand(&mut packed.clone(), false, MAX).is_err());
        assert!(expand(&mut packed.clone(), true, raw.len() - HEADER - 1).is_err());
        for len in 2..packed.len() {
            assert!(expand(&mut packed[..len].to_vec(), true, MAX).is_err());
        }
        for index in [2, 3, 4] {
            let mut bad = packed.clone();
            bad[index] ^= 1;
            assert!(expand(&mut bad, true, MAX).is_err());
        }
        let mut doubled = packed.clone();
        doubled.extend_from_slice(&packed[4..]);
        assert!(expand(&mut doubled, true, MAX).is_err());
        let mut nested = compress(&[NETWORK; 1024]).unwrap()[HEADER..].to_vec();
        assert!(expand(&mut nested, true, MAX).is_err());
        for bytes in [raw, crate::stream::ack(4), crate::stream::mark(42)] {
            let mut body = bytes[HEADER..].to_vec();
            assert_eq!(expand(&mut body, true, MAX), Ok(false));
            assert_eq!(body, &bytes[HEADER..]);
        }
    }
}
