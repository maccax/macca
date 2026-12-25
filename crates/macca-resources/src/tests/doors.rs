//! Les portes qu'un script verrouille ou tient ouvertes : au serveur, pour tous les joueurs ; chez un joueur, pour lui.

use super::Bench;

/// La chambre forte de la Fleeca Bank d'Ocean Beach : un seul battant.
const VAULT: (u32, [f32; 3]) = (0x0001_776e, [1703.74, 61.67, 2.36]);
/// L'entrée d'une salle de sport : deux battants.
const GYM: (u32, u32, [f32; 3]) = (0x0002_ef5e, 0x0956_0208, [1443.87, 1752.43, 4.71]);

fn done(b: &Bench) -> Vec<String> {
    std::mem::take(&mut *b.host.screen.lock().unwrap())
}

fn stand(b: &Bench, at: Option<[f32; 3]>) {
    *b.host.here.lock().unwrap() = at;
}

fn there(b: &Bench, door: u32, locked: bool, closed: bool) {
    b.host.doors.lock().unwrap().insert(door.into(), (locked, closed));
}

/// Verrouillée par le serveur avant même que le joueur arrive : elle l'est quand il approche, le reste si le jeu y touche, et rend sa place quand il s'éloigne.
#[test]
fn a_door_locked_by_the_server_is_locked_around_each_player() {
    let mut b = Bench::new();
    b.simple("sp-a", "", "SetDoorLocked(0x0001776E, true)");
    b.launch();
    let far = [VAULT.1[0] + 300.0, VAULT.1[1], VAULT.1[2]];
    stand(&b, Some(far));
    b.rounds(3);
    b.advance(300);
    assert_eq!(done(&b), [""; 0], "trop loin : aucune place prise");
    // Il approche : l'objet de la porte n'est pas encore là, puis il y est, ouvert.
    stand(&b, Some(VAULT.1));
    b.advance(300);
    b.advance(300);
    assert_eq!(done(&b), ["porte 1776e demandée"]);
    there(&b, VAULT.0, false, false);
    b.advance(300);
    assert_eq!(done(&b), ["porte 1776e verrouillée"], "jamais vue : d'un coup");
    b.advance(1100);
    b.advance(1100);
    assert_eq!(done(&b), [""; 0], "rien à refaire");
    // Le jeu la libère lui-même : elle se verrouille de nouveau, dans la seconde.
    there(&b, VAULT.0, false, true);
    b.advance(1100);
    assert_eq!(done(&b), ["porte 1776e verrouillée"]);
    // Au bord, rien ne se répète ; plus loin, elle revient au jeu.
    stand(&b, Some([VAULT.1[0] + 140.0, VAULT.1[1], VAULT.1[2]]));
    b.advance(300);
    assert_eq!(done(&b), [""; 0]);
    stand(&b, Some(far));
    b.advance(300);
    assert_eq!(done(&b), ["porte 1776e libre", "porte 1776e rendue"]);
    // Libérée puis verrouillée devant lui, ouverte : elle se referme d'abord.
    b.server_side::<()>("sp-a", "SetDoorLocked(0x0001776E, false)");
    stand(&b, Some(VAULT.1));
    b.rounds(2);
    b.advance(300);
    there(&b, VAULT.0, false, false);
    b.server_side::<()>("sp-a", "SetDoorLocked(0x0001776E, true)");
    b.rounds(2);
    done(&b);
    b.advance(300);
    b.advance(300);
    assert_eq!(b.host.doors.lock().unwrap()[&VAULT.0.into()], (true, true));
    stand(&b, Some(far));
    b.advance(300);
    done(&b);
    // De retour, puis rendue par le serveur.
    stand(&b, Some(VAULT.1));
    b.advance(300);
    assert_eq!(done(&b), ["porte 1776e demandée", "porte 1776e verrouillée"]);
    assert!(b.server_side::<bool>("sp-a", "SetDoorLocked(0x0001776E, nil) return not IsDoorLocked(0x0001776E)"));
    b.rounds(2);
    b.advance(300);
    assert_eq!(done(&b), ["porte 1776e libre", "porte 1776e rendue"]);
}

/// La ressource s'arrête : ses portes reviennent au jeu, comme il les avait.
#[test]
fn the_doors_of_a_resource_leave_with_it() {
    let mut b = Bench::new();
    b.simple("sp-a", "", "SetDoorLocked(0x0001776E, false)");
    b.simple("sp-b", "", "SetDoorOpen(0x0002EF5E, 0.5, true)");
    b.launch();
    // Le jeu verrouille lui-même la chambre forte.
    there(&b, VAULT.0, true, true);
    there(&b, GYM.0, false, true);
    stand(&b, Some(VAULT.1));
    b.rounds(3);
    b.advance(300);
    assert_eq!(done(&b), ["porte 1776e demandée", "porte 1776e libre"]);
    stand(&b, Some(GYM.2));
    b.advance(300);
    let mut said = done(&b);
    said.sort();
    assert_eq!(said, ["porte 1776e rendue", "porte 1776e verrouillée", "porte 2ef5e demandée", "porte 2ef5e libre", "porte 2ef5e à 0.5 d'un coup"]);
    b.command("stop sp-b");
    b.rounds(2);
    b.advance(300);
    assert_eq!(done(&b), ["porte 2ef5e à 0", "porte 2ef5e libre", "porte 2ef5e rendue"]);
    // La partie du joueur se termine : plus rien ne reste au jeu.
    stand(&b, Some(VAULT.1));
    b.advance(300);
    done(&b);
    b.client.take().unwrap().stop();
    assert_eq!(done(&b), ["porte 1776e verrouillée", "porte 1776e rendue"]);
}

/// L'autre battant de la même entrée suit, sauf demande ; un joueur règle aussi une porte pour lui seul, devant le serveur.
#[test]
fn both_leaves_of_an_entrance_follow() {
    let mut b = Bench::new();
    b.simple("sp-a", "SetDoorLocked(0x0002EF5E, false, true)", "SetDoorLocked(0x0002EF5E, true)");
    b.launch();
    b.rounds(3);
    let both = "return IsDoorLocked(0x0002EF5E), IsDoorLocked(0x09560208)";
    assert_eq!(b.server_side::<(bool, bool)>("sp-a", both), (true, true));
    assert_eq!(b.client_side::<(bool, bool)>("sp-a", both), (false, true), "le sien d'abord");
    assert!(b.server_side::<bool>("sp-a", "SetDoorLocked(0x0002EF5E, nil, true) return not IsDoorLocked(0x0002EF5E) and IsDoorLocked(0x09560208)"));
}

/// Une porte que le jeu verrouille se dit verrouillée avant qu'un script y touche, et la question ne garde pas de place.
#[test]
fn a_door_the_game_locks_says_so() {
    let mut b = Bench::new();
    b.simple("sp-a", "local _ = 1", "");
    b.launch();
    there(&b, VAULT.0, true, true);
    assert!(!b.client_side::<bool>("sp-a", "return IsDoorLocked(0x0001776E)"), "trop loin pour le savoir");
    stand(&b, Some(VAULT.1));
    assert!(b.client_side::<bool>("sp-a", "return IsDoorLocked(0x0001776E)"));
    assert_eq!(done(&b), ["porte 1776e demandée", "porte 1776e rendue"]);
}

#[test]
fn the_doors_around_a_place_come_closest_first() {
    let mut b = Bench::new();
    let code = r#"
        local doors = GetDoors(vector3(1443.9, 1752.4, 4.7), 30)
        print(doors[1].hash == 0x0002EF5E, doors[1].kind, doors[1].pair == 0x09560208, #(doors[1].coords - vector3(1443.87, 1752.43, 4.71)) < 0.1, #doors >= 2)
        print(#GetDoors(vector3(0.0, 0.0, 9000.0)))
        -- L'une vient avec une couche de la carte, l'autre est toujours là.
        print(GetDoors(vector3(-943.2, -1251.1, 4.0), 3.0)[1].layer, doors[1].layer)
        for _, wrong in ipairs({ { 12, true }, { 'porte', true }, { 0x0001776E, 'oui' } }) do print(select(2, pcall(SetDoorLocked, wrong[1], wrong[2]))) end
        print(select(2, pcall(SetDoorOpen, 0x0001776E, 1.5)))
        print(select(2, pcall(GetDoors, 12)))
    "#;
    b.simple("sp-a", code, "");
    b.launch_client_alone();
    let lines = b.lines();
    assert_eq!(lines[0], "[sp-a] true\tinside\ttrue\ttrue\ttrue", "{lines:?}");
    assert_eq!(lines[1], "[sp-a] 0", "{lines:?}");
    assert_eq!(lines[2], "[sp-a] ds_13_bank_atrium_intact\tnil", "{lines:?}");
    assert!(lines[3].contains("0x0000000c is not a door of the game: GetDoors gives the doors around a place"), "{lines:?}");
    assert!(lines[4].contains("is not a door of the game") && lines[5].contains("true, false or nil is expected, got string"), "{lines:?}");
    assert!(lines[6].contains("from -1.0 to 1.0") && lines[7].contains("a vector3 is expected"), "{lines:?}");
}
