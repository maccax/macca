//! Les raccourcis du clavier (`RegisterKeyMapping`). La touche par défaut lance la commande ;
//! « +nom » à l'appui et « -nom » au relâchement ; une ressource arrêtée emporte ses raccourcis.

use super::Bench;
use crate::client::Order;

#[test]
fn key_lance_its_command() {
    let mut b = Bench::new();
    let code = r#"
        RegisterCommand('menu', function() print('menu') end, false)
        RegisterKeyMapping('menu', 'Ouvrir le menu', 'keyboard', 'F6')
        RegisterCommand('+viser', function() print('appui') end, false)
        RegisterCommand('-viser', function() print('relâche') end, false)
        RegisterKeyMapping('+viser', 'Viser', 'keyboard', 'LMENU')
        RegisterKeyMapping('souris', 'Pas encore', 'mouse_button', 'MOUSE_LEFT')
        print(pcall(RegisterKeyMapping, 'deux mots', 'x', 'keyboard', 'E'))
    "#;
    b.simple("sp-a", code, "");
    b.launch_client_alone();
    let lines = b.lines();
    assert!(lines.iter().any(|l| l.contains("false") && l.contains("a single word")), "{lines:?}");
    assert!(lines.iter().any(|l| l.contains("mouse_button") && l.contains("not supported yet")), "{lines:?}");

    let orders = b.orders.clone().unwrap();
    for (vk, pressed) in [(0x75, true), (0x75, false), (0xA4, true), (0xA4, false), (0x45, true)] {
        orders.send(Order::Key(vk, pressed)).unwrap();
    }
    b.round();
    assert_eq!(b.lines(), ["[sp-a] menu", "[sp-a] appui", "[sp-a] relâche"]);

    b.command("stop sp-a");
    b.round();
    b.lines();
    orders.send(Order::Key(0x75, true)).unwrap();
    b.round();
    assert!(b.lines().is_empty(), "les raccourcis partent avec la ressource");
}
