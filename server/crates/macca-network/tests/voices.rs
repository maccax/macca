//! Le vocal d'un bout à l'autre, sans jeu ni micro : trois joueurs sur le vrai réseau, une voix fabriquée codée en Opus, le relais du serveur, et ce que chacun entend.

mod shared;

use std::time::{Duration, Instant};

use macca_network::voice_relay::VoiceRelay;
use macca_network::{ClientEndpoint, HEARS, PlayerVoices, ServerEndpoint, Settings};
use macca_resources::transport::{Message, Target, Transport};
use macca_voice::listen::{Listener, Place};
use macca_voice::mix::Ear;
use macca_voice::packet::{Reach, Routes};
use macca_voice::speak::Mouth;
use macca_voice::{FRAME, FRAME_MS, RATE};
use shared::test_identity;

fn syllables(period: u64) -> [f32; FRAME] {
    std::array::from_fn(|i| {
        let t = (period * FRAME as u64 + i as u64) as f32 / RATE as f32;
        let strength = (std::f32::consts::TAU * 4.0 * t).sin().max(0.0) * 0.5 + 0.2;
        (1..10).map(|h| (std::f32::consts::TAU * 140.0 * h as f32 * t).sin() / h as f32).sum::<f32>() * 0.2 * strength
    })
}

/// Un joueur : son bout du réseau, sa bouche, ses oreilles.
struct Player {
    voices: PlayerVoices,
    ears: Listener,
    heard: f32,
    _endpoint: ClientEndpoint,
}

impl Player {
    fn enter(s: &ServerEndpoint, says: &[&str]) -> (u32, Player) {
        let mut endpoint = ClientEndpoint::connect(s.address(), s.public_key().pinned(), Settings::default()).unwrap();
        let identifiers = says.iter().map(|i| (*i).to_owned()).collect();
        endpoint.send(Target::Server, Message::Arrival { name: "essai".into(), identifiers }).unwrap();
        (endpoint.player(), Player { voices: endpoint.voices(), ears: Listener::default(), heard: 0.0, _endpoint: endpoint })
    }

    fn listen(&mut self, now_ms: u64) {
        while let Some(batch) = self.voices.receive() {
            self.ears.receive(now_ms, &batch);
        }
        let mut out = [[0.0; 2]; FRAME];
        let ear = Ear { at: [0.0; 3], right: [1.0, 0.0, 0.0] };
        self.ears.turn(now_ms, &ear, |_| Some(Place { at: [2.0, 0.0, 0.0], wall: 0.0 }), |_| 1.0, &mut out);
        self.heard += out.iter().map(|p| p[0].abs() + p[1].abs()).sum::<f32>();
    }
}

#[test]
fn a_voice_crosses_the_real_network_to_those_near_only() {
    let s = ServerEndpoint::listen("127.0.0.1:0".parse().unwrap(), &test_identity(), Settings::default()).unwrap();
    let ((a, speaker), (b, mut near), (c, mut far)) = (Player::enter(&s, &[HEARS]), Player::enter(&s, &[HEARS]), Player::enter(&s, &[HEARS]));
    // Tout près aussi, avec un programme d'avant le vocal.
    let (d, mut old) = Player::enter(&s, &[]);
    let beside = Some(([2.0, 0.0, 0.0], 0));
    let places = [(a, Some(([0.0; 3], 0))), (b, beside), (c, Some(([500.0, 0.0, 0.0], 0))), (d, beside)];
    let relay = VoiceRelay::beside_the_game(s.voices(), Box::new(move |tell| places.iter().for_each(|(p, at)| tell(*p, *at)))).unwrap();

    let mut mouth = Mouth::new(0).unwrap();
    let start = Instant::now();
    let mut lost = 0;
    for period in 0..150u64 {
        let at = Duration::from_millis(period * FRAME_MS);
        std::thread::sleep(at.saturating_sub(start.elapsed()));
        if let Some(frame) = mouth.frame(&syllables(period), true, Routes::NEAR, Reach::Talk) {
            lost += u32::from(!speaker.voices.send(&frame));
        }
        let now = start.elapsed().as_millis() as u64;
        near.listen(now);
        far.listen(now);
        old.listen(now);
    }
    let (done, busy) = s.monitor().voices().expect("le relais compte ce qu'il fait");
    assert!(done.voices >= 110 && done.bytes > done.voices * 20 && !busy.is_zero(), "{done:?} {busy:?}");
    let count = near.ears.count(a).expect("le voisin l'entend");
    println!("voisin : {:.0}, {count:?} ; loin : {:.0} ; {lost} trames non parties ; relais : {:?}", near.heard, far.heard, relay.finish());
    assert!(near.heard > 1_000.0 && far.heard == 0.0, "{} {}", near.heard, far.heard);
    assert_eq!(old.heard, 0.0, "un programme qui ne le lit pas ne reçoit rien");
    assert_eq!(s.voices().players(), [a, b, c], "ni lui, ni un lanceur qui attend, ne sont du vocal : la machine des voix ne les invite pas");
    // Trois secondes de voix : presque tout arrive. Un PC plein joue par à-coups et saute des trames, mais elles sont là.
    assert!(count.played + count.repaired + count.skipped >= 110, "{count:?}");
}
