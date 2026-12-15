//! Deux identités de test conservées en mémoire entre les démarrages du serveur local.
//! Les clients emploient directement le transport QUIC et le protocole des scripts.
use super::*;
use macca_network::{ClientEndpoint, PublicKey, Settings, player_identity::PlayerKey};
use macca_resources::{msgpack, time::Probe, transport::{Message, Target, Transport}};

fn mission(data: &Path) {
    write(data, "server.cfg", b"set network_bindAddress 127.0.0.1\nset network_port 0\nset web_enabled 0\nensure macca-test-cooperation\n");
    let resource = data.join("resources/macca-test-cooperation");
    macro_rules! copy {
        ($name:literal) => {
            write(&resource, $name, include_bytes!(concat!("../../../../dev-resources/[tests]/macca-test-cooperation/", $name)))
        };
    }
    copy!("manifest.lua");
    copy!("server.lua");
    copy!("client.lua");
}

struct Peer {
    link: ClientEndpoint,
    session: u64,
    ped: NetId,
    epoch: u32,
    sequence: u32,
    completions: usize,
}

impl Peer {
    fn join(s: &Program, key: Option<&PlayerKey>) -> Self {
        let server: PublicKey = s.key.parse().unwrap();
        let mut link = ClientEndpoint::connect(s.address, server.pinned(), Settings::default()).unwrap();
        let identifiers = key.map(|k| link.identity_proof(k).unwrap()).into_iter().collect();
        // Nom identique pour tous. Seule la preuve vérifiée doit déterminer les parts.
        link.send(Target::Server, Message::Arrival { name: "Pilote".to_owned(), identifiers }).unwrap();
        let mut p = Self { link, session: 0, ped: NetId::NONE, epoch: 0, sequence: 0, completions: 0 };
        p.wait(|p, m| {
            match m {
                Message::Session { number } => p.session = number,
                Message::Entity { payload } => {
                    if let Ok(EntityMessage::Welcome { netid, epoch }) = EntityMessage::from_bytes(&payload) {
                        p.ped = netid;
                        p.epoch = epoch;
                    }
                }
                Message::Resource { name, start: true } if &*name == "macca-test-cooperation" => return Some(()),
                _ => {}
            }
            None
        });
        assert!(!p.ped.is_none() && p.epoch != 0);
        p
    }

    fn wait<T>(&mut self, mut take: impl FnMut(&mut Self, Message) -> Option<T>) -> T {
        let start = Instant::now();
        loop {
            assert!(start.elapsed() < DELAY, "réponse du serveur absente pour {:?}", self.ped);
            if let Some((_, m)) = self.link.receive() {
                match m {
                    Message::Kick { reason } => panic!("fermeture du test : {reason}"),
                    Message::Event { name, .. } if name.as_ref() == "coop:terminee" => self.completions += 1,
                    other => if let Some(value) = take(self, other) { return value },
                }
            } else {
                std::thread::sleep(Duration::from_millis(3));
            }
        }
    }

    fn sample(&mut self, x: f32, gait: Gait) {
        self.sequence += 1;
        let request = Probe { session: self.session, number: u64::from(self.sequence), t0: 0 };
        self.link.send(Target::Server, Message::Probe(request)).unwrap();
        let tick = self.wait(|_, m| match m {
            Message::Response { probe, mark, .. } if probe == request => Some(mark.sv as u32),
            _ => None,
        });
        let pose = Pose::Ped(PedPose {
            header: Header { netid: self.ped, epoch: self.epoch, sequence: self.sequence, tick, offset_us: 0 },
            flags: 0, gait, heading: 0, position: [x, 100.0, 30.0], velocity: [0; 3],
        });
        self.link.fast_lane().send(&macca_sync::write_batch(tick, &[pose]).unwrap()).unwrap();
        std::thread::sleep(Duration::from_millis(100));
    }

    fn request(&mut self, event: &str, expected: &str) {
        let payload = msgpack::encoder_arguments(&[]).unwrap().into();
        self.link.send(Target::Server, Message::Event { name: event.into(), payload }).unwrap();
        self.expect(expected);
    }

    fn expect(&mut self, expected: &str) {
        let reply = self.wait(|_, m| match m {
            Message::Event { name, payload } if name.as_ref() == "coop:etat" => {
                let args = msgpack::decode_arguments(&payload).unwrap();
                Some(args[0].as_text().unwrap().to_owned())
            }
            _ => None,
        });
        assert_eq!(reply, expected, "joueur {:?}", self.ped);
    }
}

#[test]
#[ignore = "trois démarrages du serveur local, deux identités de mission et un échec de sauvegarde"]
fn a_shared_checkpoint_and_both_points_survive_two_server_restarts() {
    let temp = tempfile::tempdir().unwrap();
    let data = temp.path().join("data");
    mission(&data);
    let saved = data.join("kvp/server/macca-test-cooperation.json");
    let (key_a, key_b) = (PlayerKey::generate().unwrap(), PlayerKey::generate().unwrap());
    const FIRST: &str = "etape-1-point-0";
    const BOTH: &str = "etape-2-point-1";
    let old_number = {
        let s = Program::launch(&data, &[]);
        let mut a = Peer::join(&s, Some(&key_a));
        let mut guest = Peer::join(&s, None);
        guest.request("coop:valider", "identite-requise");
        a.request("coop:valider", "presence-requise");
        a.sample(14.0, Gait::Still);
        a.request("coop:valider", "hors-zone");
        a.sample(20.0, Gait::Dead);
        a.request("coop:valider", "presence-requise");
        a.sample(20.0, Gait::Still);
        std::thread::sleep(Duration::from_millis(1100));
        a.request("coop:valider", "position-perimee");
        a.sample(20.0, Gait::Still);
        a.request("coop:valider", FIRST);
        assert!(saved.is_file(), "la confirmation doit suivre l'écriture");
        a.request("coop:valider", FIRST);
        assert_eq!(a.completions, 0);
        a.link.player()
    };
    let first = std::fs::read(&saved).unwrap();
    {
        let s = Program::launch(&data, &[]);
        let mut b = Peer::join(&s, Some(&key_b));
        assert_eq!(old_number, b.link.player());
        let mut a = Peer::join(&s, Some(&key_a));
        b.request("coop:bilan", "sans-participation");
        a.request("coop:valider", FIRST);
        // Réserver le nom du fichier provisoire, uniquement dans le dossier jetable du serveur de test.
        let blocked = saved.with_extension("json.neuf");
        std::fs::create_dir(&blocked).unwrap();
        b.sample(20.0, Gait::Still);
        b.request("coop:valider", "ecriture-en-attente");
        a.expect("ecriture-en-attente");
        assert_eq!(std::fs::read(&saved).unwrap(), first);
        assert_eq!((a.completions, b.completions), (0, 0));
        std::fs::remove_dir(blocked).unwrap();
        b.request("coop:valider", BOTH);
        a.expect(BOTH);
        assert_ne!(std::fs::read(&saved).unwrap(), first);
        for p in [&mut a, &mut b] {
            p.request("coop:valider", BOTH);
            p.request("coop:bilan", BOTH);
            assert_eq!(p.completions, 1);
        }
    }
    let complete = std::fs::read(&saved).unwrap();
    {
        let s = Program::launch(&data, &[]);
        let mut outsider = Peer::join(&s, Some(&PlayerKey::generate().unwrap()));
        outsider.request("coop:valider", "equipe-complete");
        for key in [&key_a, &key_b] {
            let mut p = Peer::join(&s, Some(key));
            p.request("coop:bilan", BOTH);
            p.request("coop:valider", BOTH);
            assert_eq!(p.completions, 0, "aucune seconde notification après redémarrage");
        }
    }
    assert_eq!(std::fs::read(&saved).unwrap(), complete);
    println!("Mission persistante, trois démarrages, deux points uniques, un refus d'écriture récupéré.");
}

#[test]
#[ignore = "serveurs locaux, redémarrage avec plusieurs sauvegardes de mission illisibles"]
fn a_damaged_checkpoint_stays_blocked_after_restart() {
    let key = PlayerKey::generate().unwrap();
    for broken in ["{", r#"{"etape-1":["i",3]}"#, r#"{"etape-1":["s","v1|inconnu|"]}"#] {
        let temp = tempfile::tempdir().unwrap();
        let data = temp.path().join("data");
        mission(&data);
        let saved = "kvp/server/macca-test-cooperation.json";
        write(&data, saved, broken.as_bytes());
        for _ in 0..2 {
            {
                let s = Program::launch(&data, &[]);
                let mut a = Peer::join(&s, Some(&key));
                a.sample(20.0, Gait::Still);
                a.request("coop:valider", "sauvegarde-indisponible");
                a.request("coop:bilan", "sauvegarde-indisponible");
                assert_eq!(a.completions, 0);
            }
            assert_eq!(std::fs::read(data.join(saved)).unwrap(), broken.as_bytes());
        }
    }
}
