//! Les rafales de connexions contre le côté serveur des ressources, sur le transport en mémoire : cent connexions et
//! déconnexions rapides ne mélangent jamais deux joueurs.

use macca_e2e::connections::{InMemory, burst};

#[test]
fn connections_fast_mix_never_two_players() {
    let mut bench = InMemory::new(&std::env::temp_dir());
    let b = burst(&mut bench, 0x636f_6e6e, 4000, 32);
    println!(
        "rafale : {} connexions, {} déconnexions, {} échos envoyés, {} reçus",
        b.connections, b.disconnections, b.sent_echos, b.received_echos
    );
    assert!(b.connections >= 100 && b.disconnections >= 100, "{b:?}");
    assert!(b.received_echos * 10 >= b.sent_echos * 9, "{b:?}");
    b.verify("rafale en mémoire");
}

#[test]
fn seeds_several() {
    for seed in 1..=8 {
        let mut bench = InMemory::new(&std::env::temp_dir());
        burst(&mut bench, seed, 600, 8).verify(&format!("graine {seed}"));
    }
}
