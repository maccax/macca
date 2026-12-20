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
        RegisterKeyMapping('menu', 'Ouvrir le menu', 'pad_digitalbutton', 'LUP_INDEX')
        RegisterKeyMapping('+viser', 'Viser', 'mouse_button', 'MOUSE_RIGHT')
        RegisterCommand('molette', function() print('cran') end, false)
        RegisterKeyMapping('molette', 'Un cran', 'mouse_wheel', 'IOM_WHEEL_UP')
        RegisterKeyMapping('menu', 'Pas un appareil', 'volant', 'A')
        print(pcall(RegisterKeyMapping, 'deux mots', 'x', 'keyboard', 'E'))
    "#;
    b.simple("sp-a", code, "");
    b.launch_client_alone();
    let lines = b.lines();
    assert!(lines.iter().any(|l| l.contains("false") && l.contains("a single word")), "{lines:?}");
    assert!(lines.iter().any(|l| l.contains("'volant'") && l.contains("is not supported")), "{lines:?}");

    let orders = b.orders.clone().unwrap();
    for (vk, pressed) in [(0x75, true), (0x75, false), (0xA4, true), (0xA4, false), (0x45, true)] {
        orders.send(Order::Key(vk, pressed)).unwrap();
    }
    b.round();
    assert_eq!(b.lines(), ["[sp-a] menu", "[sp-a] appui", "[sp-a] relâche"]);
    // La même commande à la manette et à la souris.
    for (code, pressed) in [(crate::keyboard::PAD + 6, true), (crate::keyboard::PAD + 6, false), (2, true), (2, false)] {
        orders.send(Order::Key(code, pressed)).unwrap();
    }
    b.round();
    assert_eq!(b.lines(), ["[sp-a] menu", "[sp-a] appui", "[sp-a] relâche"]);

    for pressed in [true, false] {
        orders.send(Order::Key(crate::keyboard::WHEEL_UP, pressed)).unwrap();
    }
    b.round();
    assert_eq!(b.lines(), ["[sp-a] cran"]);

    b.command("stop sp-a");
    b.round();
    b.lines();
    orders.send(Order::Key(0x75, true)).unwrap();
    b.round();
    assert!(b.lines().is_empty(), "les raccourcis partent avec la ressource");
}
