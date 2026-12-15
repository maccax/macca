//! Mesures du convoi local. Aucun relevé n'est compilé dans les programmes livrés.
use std::io::Write;
use std::sync::{LazyLock, mpsc};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};
use macca_sync::{Entry, Pose};

static BUFFER: LazyLock<Option<usize>> = LazyLock::new(|| {
    std::env::var("MACCA_CONVOY_BUFFER").ok()?.parse::<usize>().ok()
        .filter(|n| crate::SERVER_DATAGRAM_RANGE.contains(n))
});

pub(crate) static BODY_RATE_BUFFER: LazyLock<Option<usize>> = LazyLock::new(|| {
    BUFFER.filter(|_| std::env::var("MACCA_CONVOY_BODY_RATE").as_deref() == Ok("15"))
});

pub(crate) static STREAM_BUFFER: LazyLock<Option<usize>> = LazyLock::new(|| {
    BUFFER.filter(|_| std::env::var("MACCA_CONVOY_STREAM").as_deref() == Ok("400")
        && std::env::var("MACCA_CONVOY_FLOW").as_deref() == Ok("1"))
});

/// Une tête de suite n'a pas avancé depuis au moins un aller-retour et le
/// délai de l'accusé. Un changement de connexion recommence cette observation.
#[derive(Default)]
pub(crate) struct Progress(Option<(u64, Instant)>);

impl Progress {
    pub(crate) fn stalled(&mut self, head: Option<u64>, now: Instant, rtt: Duration) -> bool {
        if let Some((number, since)) = self.0 && head == Some(number) {
            return now.duration_since(since) >= rtt + crate::sequence::ACK_DELAY;
        }
        self.0 = head.map(|n| (n, now));
        false
    }
}

pub(crate) static RESERVE: LazyLock<Option<usize>> = LazyLock::new(|| {
    let size = (*BUFFER)?;
    let limit: usize = std::env::var("MACCA_CONVOY_PENDING").ok()?.parse().ok()?;
    (256..size).contains(&limit).then(|| size - limit)
});

/// Une seule variante du seuil existant, à demander explicitement sur un trajet instrumenté.
pub(crate) static SPACING: LazyLock<bool> = LazyLock::new(|| {
    BUFFER.is_some() && std::env::var("MACCA_CONVOY_PENDING").as_deref() == Ok("768")
        && std::env::var("MACCA_CONVOY_SPACING_MS").as_deref() == Ok("80")
        && std::env::var("MACCA_CONVOY_FLOW").as_deref() == Ok("1")
});

/// Propre à une connexion QUIC. Une reprise repart sans l'attente de la liaison remplacée.
#[derive(Default)]
pub(crate) struct Spacing {
    first_send: Option<(u64, Instant)>,
    decision: Option<(u64, bool)>,
    busy: bool,
}

impl Spacing {
    /// Même espace libre que pour le seuil dur, marge de Quinn comprise. Dès qu'un battement
    /// est admis, tous ses lots restent admissibles, même si le premier remplit la file.
    pub(crate) fn check(&mut self, round: u64, now: Instant, free: usize, reserve: usize) -> (bool, Option<&'static str>) {
        let busy = free < reserve;
        if let Some((seen, allowed)) = self.decision && seen == round && (allowed || busy) {
            return (allowed, None);
        }
        let allowed = !busy || self.first_send.is_none_or(|(_, at)| now.duration_since(at) >= Duration::from_millis(80));
        let trace = match (busy, allowed) {
            (true, false) => Some("hold"),
            (true, true) => Some("allow"),
            (false, _) if self.busy => Some("clear"),
            _ => None,
        };
        self.decision = Some((round, allowed));
        self.busy = busy;
        (allowed, trace)
    }

    /// Le délai court du premier envoi réussi. Consulter le crédit, échouer ou compléter
    /// un battement avec un autre lot ne repousse jamais la prochaine fenêtre.
    pub(crate) fn sent(&mut self, round: u64, now: Instant) -> bool {
        if self.first_send.is_some_and(|(seen, _)| seen == round) {
            return false;
        }
        self.first_send = Some((round, now));
        self.decision = Some((round, true));
        self.busy
    }
}

/// Ne retient que les nouvelles trames de la suite fiable du joueur.
/// Les fichiers et la fenêtre QUIC commune gardent leurs limites.
pub(crate) fn reliable_limit(limit: usize) -> usize {
    if BUFFER.is_some() && std::env::var("MACCA_CONVOY_RELIABLE").as_deref() == Ok("3072") {
        limit.min(3072)
    } else {
        limit
    }
}

/// Les variantes du banc exigent un tampon choisi explicitement.
pub(crate) fn configure(t: &mut quinn::TransportConfig) {
    let Some(size) = *BUFFER else { return };
    t.datagram_send_buffer_size(size);
    if std::env::var("MACCA_CONVOY_REORDER").as_deref() == Ok("1") {
        t.packet_threshold(6).time_threshold(1.5);
    }
    if std::env::var("MACCA_CONVOY_ACK_MS").as_deref() == Ok("8") {
        let mut ack = quinn::AckFrequencyConfig::default();
        ack.reordering_threshold(quinn::VarInt::from_u32(1))
            .max_ack_delay(Some(std::time::Duration::from_millis(8)));
        t.ack_frequency_config(Some(ack));
    }
}

pub(crate) fn reliable(player: u32, sequence: &crate::sequence::Sequence, output: &crate::queues::OutgoingQueue, saving: usize) {
    if BUFFER.is_some() {
        println!("macca-convoy-reliable {player} {} {} {saving}", sequence.pending_bytes(), output.bytes());
    }
}

pub(crate) fn queue(player: u32, connection: &quinn::Connection, bytes: &[u8]) {
    if BUFFER.is_some() {
        println!("macca-convoy-space {player} {} {}", connection.datagram_send_buffer_space(), bytes.len() + 1);
    }
    batch("queue", player, connection, bytes);
}

struct Trace {
    origin: (Instant, u64),
    tx: mpsc::SyncSender<String>,
}

static TRACE: LazyLock<Option<Trace>> = LazyLock::new(|| trace_file("flow",
    "stage\tplayer\tat_us\tseq\tvehicle\tgeneration\tepoch\tfree\tcwnd\tmtu\trtt_us\tlost\tcongestion\tudp\tdatagrams\tstreams\tacks\tack_frequency"));
static STREAM: LazyLock<Option<Trace>> = LazyLock::new(|| trace_file("stream",
    "stage\tplayer\tat_us\tseq\tbytes\tfree\trtt_us\tlost\tstreams\tdatagrams"));

fn trace_file(prefix: &str, header: &str) -> Option<Trace> {
    if std::env::var("MACCA_CONVOY_FLOW").as_deref() != Ok("1") {
        return None;
    }
    let dir = std::path::PathBuf::from(std::env::var_os("MACCA_CONVOY_TRACES")?);
    let name = format!("{prefix}-{}.tsv", std::process::id());
    let mut file = std::fs::File::create_new(dir.join(name)).ok()?;
    writeln!(file, "{header}").ok()?;
    let (tx, rx) = mpsc::sync_channel::<String>(1024);
    // Ni accès au disque ni attente de place dans la boucle réseau.
    std::thread::Builder::new().name("convoy-trace".into()).spawn(move || {
        for line in rx {
            if file.write_all(line.as_bytes()).is_err() { break; }
        }
    }).ok()?;
    let origin = (Instant::now(), SystemTime::now().duration_since(UNIX_EPOCH).ok()?.as_micros() as u64);
    Some(Trace { origin, tx })
}

/// Ne consigne ni données, ni noms, ni identifiants de connexion. La suite du
/// joueur relie les deux extrémités même si d'autres trames sont intercalées.
pub(crate) fn stream(stage: &str, player: u32, connection: &quinn::Connection, seq: u64, bytes: usize) {
    let Some(trace) = STREAM.as_ref() else { return };
    let us = trace.now();
    let s = connection.stats();
    let row = format!("{stage}\t{player}\t{us}\t{seq}\t{bytes}\t{}\t{}\t{}\t{}\t{}\n",
        connection.datagram_send_buffer_space(), s.path.rtt.as_micros(), s.path.lost_packets,
        s.frame_tx.stream, s.frame_tx.datagram);
    if trace.tx.try_send(row).is_err() {
        eprintln!("convoy-trace: relevé de flux incomplet");
    }
}

impl Trace {
    fn now(&self) -> u64 {
        self.origin.1 + self.origin.0.elapsed().as_micros() as u64
    }

    fn log(&self, stage: &str, player: u32, us: u64, h: &macca_sync::Header, counters: &str) {
        let row = format!("{stage}\t{player}\t{us}\t{}\t{}\t{}\t{}\t{counters}\n",
            h.sequence, h.netid.index, h.netid.generation, h.epoch);
        if self.tx.try_send(row).is_err() {
            eprintln!("convoy-trace: relevé incomplet");
        }
    }
}

/// À l'entrée de la file de QUIC, ou à sa sortie chez le destinataire.
pub(crate) fn batch(stage: &str, player: u32, connection: &quinn::Connection, bytes: &[u8]) {
    let Some(trace) = TRACE.as_ref() else { return };
    let us = trace.now();
    let Ok((_, entries)) = macca_sync::read_any_batch(bytes) else { return };
    for entry in entries {
        let Entry::Full(Pose::Vehicle(v)) = entry else { continue };
        let s = connection.stats();
        let counters = format!("{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}",
            connection.datagram_send_buffer_space(), s.path.cwnd, s.path.current_mtu, s.path.rtt.as_micros(),
            s.path.lost_packets, s.path.congestion_events, s.udp_tx.datagrams, s.frame_tx.datagram,
            s.frame_tx.stream, s.frame_rx.acks, s.frame_tx.ack_frequency);
        trace.log(stage, player, us, &v.header, &counters);
    }
}

/// Une écriture réussie dans une case distante du jeu.
pub fn published(player: u32, pose: &Pose) {
    if let Pose::Vehicle(v) = pose && let Some(trace) = TRACE.as_ref() {
        trace.log("publish", player, trace.now(), &v.header, "0\t0\t0\t0\t0\t0\t0\t0\t0\t0\t0");
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_a_continuously_pending_frame_can_limit_the_datagrams() {
        let start = Instant::now();
        let trip = Duration::from_millis(350);
        let wait = trip + crate::sequence::ACK_DELAY;
        let mut link = Progress::default();
        assert!(!link.stalled(None, start, trip));
        assert!(!link.stalled(Some(7), start + wait, trip));
        assert!(!link.stalled(Some(7), start + wait + trip, trip));
        assert!(link.stalled(Some(7), start + wait * 2, trip));
        assert!(!link.stalled(Some(8), start + wait * 2, trip));
        assert!(!link.stalled(None, start + wait * 3, trip));
        assert!(!link.stalled(Some(8), start + wait * 4, trip));
        assert!(!Progress::default().stalled(Some(8), start + wait * 5, trip));
    }

    #[test]
    fn spacing_keeps_a_whole_round_and_times_only_accepted_batches() {
        let start = Instant::now();
        let at = |ms| start + Duration::from_millis(ms);
        let mut gate = Spacing::default();
        let reserve = 8192 - 768;
        assert_eq!(gate.check(1, start, reserve, reserve), (true, None));
        assert!(!gate.sent(1, start));
        // Le véhicule a rempli la file. Les autres lots puis les corps conservent leur place.
        assert_eq!(gate.check(1, at(1), 0, reserve), (true, None));
        assert!(!gate.sent(1, at(2)));
        assert_eq!(gate.check(2, at(79), reserve - 1, reserve), (false, Some("hold")));
        assert_eq!(gate.check(2, at(79), 0, reserve), (false, None));
        // Exactement 80 ms depuis le premier lot. Pas d'envoi réussi pendant cette fenêtre.
        assert_eq!(gate.check(3, at(80), 0, reserve), (true, Some("allow")));
        assert_eq!(gate.check(4, at(96), 0, reserve), (true, Some("allow")));
        assert!(gate.sent(4, at(96)));
        assert_eq!(gate.check(4, at(97), 0, reserve), (true, None));
        assert!(!gate.sent(4, at(98)));
        assert_eq!(gate.check(5, at(175), 0, reserve), (false, Some("hold")));
        assert_eq!(gate.check(6, at(176), 0, reserve), (true, Some("allow")));
        assert!(gate.sent(6, at(176)));
    }

    #[test]
    fn spacing_reopens_on_drain_and_does_not_cross_connections() {
        let mut gate = Spacing::default();
        let mut peer = Spacing::default();
        let now = Instant::now();
        let reserve = 8192 - 768;
        assert_eq!(gate.check(1, now, 0, reserve), (true, Some("allow")));
        assert!(gate.sent(1, now));
        assert_eq!(gate.check(2, now, 0, reserve), (false, Some("hold")));
        assert_eq!(peer.check(2, now, 0, reserve), (true, Some("allow")));
        assert!(peer.sent(2, now));
        assert_eq!(gate.check(2, now, reserve, reserve), (true, Some("clear")));
        assert!(!gate.sent(2, now));
        assert_eq!(gate.check(3, now, reserve + 1, reserve), (true, None));
        assert_eq!(peer.check(3, now, 0, reserve), (false, Some("hold")));
        // Une nouvelle Link de la même session commence avec son propre filtre.
        peer = Spacing::default();
        assert_eq!(peer.check(3, now, 0, reserve), (true, Some("allow")));
    }
}
