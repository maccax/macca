//! Le vocal vu des scripts : les canaux, l'appel et le silence imposé au serveur ; ceux qu'on entend chez le joueur.

use std::cell::RefCell;
use std::rc::Rc;

use super::Bench;
use crate::clock::Clock;
use crate::client::Order;
use crate::hash::joaat;
use crate::host::PageCall;
use crate::keyboard::{NO_BUTTON, PAD};
use crate::value::ScriptValue;
use crate::voice::{Talking, Voice, VoiceState};

/// Un relais qui note ce qu'on lui dit.
#[derive(Default)]
struct Noted(RefCell<Vec<String>>);

impl Voice for Noted {
    fn channel(&self, player: u32, channel: u32, may_talk: Option<bool>) {
        let what = match may_talk {
            Some(true) => "parle sur",
            Some(false) => "écoute",
            None => "quitte",
        };
        self.0.borrow_mut().push(format!("{player} {what} {}", named(channel)));
    }
    fn talks_on(&self, player: u32, channel: Option<u32>) {
        self.0.borrow_mut().push(format!("{player} touche {}", channel.map_or("aucun".to_owned(), named)));
    }
    fn call(&self, player: u32, call: Option<u32>) {
        self.0.borrow_mut().push(format!("{player} appel {}", call.map_or("fini".to_owned(), named)));
    }
    fn mute(&self, player: u32, muted: bool) {
        self.0.borrow_mut().push(format!("{player} {}", if muted { "muet" } else { "rendu" }));
    }
    fn left(&self, player: u32) {
        self.0.borrow_mut().push(format!("{player} parti"));
    }
}

fn named(key: u32) -> String {
    ["911", "101.5", "police", "a-12"].into_iter().find(|n| joaat(n.as_bytes()) == key).map_or(format!("{key:#x}"), str::to_owned)
}

fn told(n: &Noted) -> Vec<String> {
    std::mem::take(&mut *n.0.borrow_mut())
}

#[test]
fn a_server_script_puts_players_on_channels() {
    let mut b = Bench::new();
    b.simple("sp-a", "", "");
    b.simple("sp-b", "", "");
    b.launch();
    b.rounds(3);
    let relay = Rc::new(Noted::default());
    let on = |code: &str| b.server_side::<bool>("sp-a", code);
    assert!(!on("return AddPlayerToVoiceChannel(1, 911)"), "sans vocal : faux, et la console dit pourquoi");
    assert!(b.text().contains("voice_enabled 1"), "{}", b.text());
    b.server.as_ref().unwrap().attach_voice(relay.clone());
    assert!(!on("return AddPlayerToVoiceChannel(77, 911)"), "un joueur qui n'est pas là");
    assert!(on("return AddPlayerToVoiceChannel(1, 911, false)"));
    assert_eq!(told(&relay), ["1 écoute 911"]);
    assert!(!on("return SetPlayerVoiceChannel(1, 911)"), "il n'y a pas la parole");
    assert!(on("return AddPlayerToVoiceChannel(1, 'Police')") && on("return AddPlayerToVoiceChannel(1, 101.5)"));
    assert_eq!(told(&relay), ["1 parle sur police", "1 touche police", "1 parle sur 101.5"], "sa touche prend le premier où il peut parler");
    // Le même canal, écrit en texte ou en nombre.
    assert!(on("return AddPlayerToVoiceChannel(1, '911', true)") && on("return SetPlayerVoiceChannel(1, 911)"));
    assert_eq!(told(&relay), ["1 parle sur 911", "1 touche 911"]);
    let list: String = b.server_side("sp-a", "local t = {} for _, c in ipairs(GetPlayerVoiceChannels(1)) do t[#t + 1] = ('%s %s %s'):format(c.channel, c.canTalk, c.active) end return table.concat(t, ', ')");
    assert_eq!(list, "911 true true, Police true false, 101.5 true false");
    assert!(on("return #GetVoiceChannelPlayers('police') == 1 and #GetVoiceChannelPlayers(5) == 0"));
    assert!(on("return RemovePlayerFromVoiceChannel(1, 911)"));
    assert_eq!(told(&relay), ["1 quitte 911", "1 touche police"], "sa touche retombe sur un autre");
    // Une autre ressource le fait taire et le met dans un appel : son arrêt défait ça, et rien d'autre.
    b.server_side::<bool>("sp-b", "return SetPlayerVoiceMuted(1, true) and SetPlayerVoiceCall(1, 'a-12') and IsPlayerVoiceMuted(1)");
    assert_eq!(told(&relay), ["1 muet", "1 appel a-12"]);
    b.server_command("stop sp-b");
    b.rounds(2);
    assert_eq!(told(&relay), ["1 appel fini", "1 rendu"]);
    // Deux ressources le font taire : la première qui s'arrête ne lui rend pas la parole, la dernière si.
    b.server_command("start sp-b");
    b.rounds(2);
    assert!(on("return SetPlayerVoiceMuted(1, true)"));
    b.server_side::<bool>("sp-b", "return SetPlayerVoiceMuted(1, true)");
    assert_eq!(told(&relay), ["1 muet", "1 muet"]);
    b.server_command("stop sp-b");
    b.rounds(2);
    assert!(told(&relay).is_empty() && on("return IsPlayerVoiceMuted(1)"));
    b.server_command("stop sp-a");
    b.rounds(2);
    assert_eq!(told(&relay), ["1 quitte police", "1 quitte 101.5", "1 touche aucun", "1 rendu"]);
}

#[test]
fn a_player_is_on_eight_channels_at_most() {
    let mut b = Bench::new();
    b.simple("sp-a", "", "");
    b.launch();
    b.rounds(3);
    b.server.as_ref().unwrap().attach_voice(Rc::new(Noted::default()));
    let why: String = b.server_side("sp-a", "for i = 1, 8 do AddPlayerToVoiceChannel(1, i) end local _, why = pcall(AddPlayerToVoiceChannel, 1, 9) return tostring(why)");
    assert!(why.contains("on 8 channels at most"), "{why}");
    let why: String = b.server_side("sp-a", "local _, why = pcall(AddPlayerToVoiceChannel, 1, {}) return tostring(why)");
    assert!(why.contains("argument 2 (channel): a number or a name is expected"), "{why}");
}

/// L'exemple livré : rien en silence ; il parle, sa radio, sa portée quand elle change, un micro que Windows refuse.
#[test]
fn the_example_shows_a_sign() {
    let folder = tempfile::tempdir().unwrap();
    let data = folder.path().join("data");
    let example = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../server/resources/[examples]/macca-example-voice");
    super::admin_menu::copy_tree(&example, &data.join("resources/[examples]/macca-example-voice"));
    std::fs::write(data.join("server.cfg"), "ensure macca-example-voice\n").unwrap();
    let mut b = Bench::on(&data, Clock::manual());
    b.launch();
    let l = b.lines();
    assert!(!l.iter().any(|x| x.contains("error")), "{l:#?}");
    let say = |open: bool, radio: bool, reach: &'static str, metres: f32, microphone: &'static str| {
        let me = Talking { player: 0, level: 0.5, near: true, radio, call: false };
        *b.host.voice.lock().unwrap() = (Some(VoiceState { open, radio, reach, metres, microphone }), if open { vec![me] } else { Vec::new() });
    };
    // Ce que la page a reçu pendant tant de millisecondes, sans les niveaux ; et s'il y en a eu.
    let page = |ms: u64| -> (Vec<String>, bool) {
        b.play(ms);
        let messages: Vec<ScriptValue> = b.host.pages().iter().filter_map(|p| if let PageCall::Message(_, json) = p { crate::json::decode(json.as_bytes()).ok() } else { None }).collect();
        let word = |v: &ScriptValue, k: &str| v.field(k).and_then(ScriptValue::as_text).unwrap_or_default().to_owned();
        let metres = |v: &ScriptValue| if let Some(ScriptValue::Integer(m)) = v.field("metres") { m.to_string() } else { String::new() };
        let signs = messages.iter().filter(|v| word(v, "action") != "level").map(|v| format!("{} {} {}", word(v, "action"), word(v, "kind"), metres(v)).trim_end().to_owned()).collect();
        (signs, messages.iter().any(|v| word(v, "action") == "level"))
    };
    let only = |signs: &[&str], level: bool| (signs.iter().map(|s| (*s).to_owned()).collect::<Vec<_>>(), level);
    assert_eq!(page(3_000), only(&[], false), "ce serveur n'a pas le vocal");
    say(false, false, "talk", 12.0, "resting");
    assert_eq!(page(3_000), only(&[], false), "en silence, rien");
    say(true, false, "talk", 12.0, "opening");
    assert_eq!(page(500), only(&["show speaking 12"], true));
    say(true, true, "talk", 12.0, "running");
    assert_eq!(page(500), only(&["show radio 12"], true));
    say(false, false, "talk", 12.0, "running");
    assert_eq!(page(500), only(&["hide"], false));
    say(false, false, "shout", 30.0, "resting");
    assert_eq!((page(500), page(2_500)), (only(&["show shout 30"], false), only(&["hide"], false)), "un moment, puis il s'en va");
    say(true, false, "shout", 30.0, "forbidden");
    assert_eq!(page(200), only(&["show forbidden 30"], false));
    say(false, false, "shout", 30.0, "forbidden");
    assert_eq!((page(1_000), page(4_000)), (only(&[], false), only(&["hide"], false)), "un refus se lit, même après une touche à peine frôlée");
}

/// Le vocal ouvert, ses touches viennent en tête de la liste, au nom de Macca ; à la manette, aucune tant que le joueur n'a pas choisi, et elles ne vont jamais à un script.
#[test]
fn the_player_talks_with_a_key_or_a_button() {
    let mut b = Bench::new();
    b.write("resources.cfg", "setr voice_enabled 1\nensure sp-a\n");
    b.simple("sp-a", "RegisterCommand('phone', function() print('phone') end, false) RegisterKeyMapping('phone', 'Phone', 'keyboard', '')", "");
    b.launch();
    b.rounds(5);
    let lines = |b: &Bench| b.host.keys.lock().unwrap().iter().map(|k| (k.resource.clone(), k.device, k.code)).collect::<Vec<_>>();
    let macca = |device, code| ("Macca".to_owned(), device, code);
    assert_eq!(lines(&b), [macca(1, 0x4E), macca(1, 0xA4), macca(1, 0x7A), macca(2, NO_BUTTON), macca(2, NO_BUTTON), macca(2, NO_BUTTON), ("sp-a".to_owned(), 1, 0)]);
    let orders = b.orders.clone().unwrap();
    let press = |code, pressed| orders.send(Order::Key(code, pressed)).unwrap();
    for code in [0, NO_BUTTON, PAD + 10] {
        press(code, true);
        press(code, false);
    }
    orders.send(Order::Rebind("macca voice talk".into(), 2, Some(PAD + 10))).unwrap();
    orders.send(Order::Rebind("phone".into(), 1, Some(0x50))).unwrap();
    press(PAD + 10, true);
    press(PAD + 10, false);
    press(0x4E, true);
    press(0x50, true);
    b.lines();
    b.round();
    assert_eq!(*b.host.screen.lock().unwrap(), ["Talk tenue", "Talk lâchée", "Talk tenue"], "un bouton choisi, puis le clavier qui marche encore");
    assert_eq!(b.lines(), ["[sp-a] phone"], "une touche vide attendait celle du joueur");
}

#[test]
fn a_client_script_knows_who_talks() {
    let mut b = Bench::new();
    b.simple("sp-a", "", "");
    b.launch();
    b.rounds(3);
    let ok = |code: &str| b.client_side::<bool>("sp-a", code);
    assert!(ok("return GetVoiceState() == nil and not IsPlayerTalking(PlayerId()) and #GetTalkingPlayers() == 0"));
    *b.host.voice.lock().unwrap() = (
        Some(VoiceState { open: true, radio: false, reach: "talk", metres: 12.0, microphone: "running" }),
        vec![Talking { player: 0, level: 0.5, near: true, radio: false, call: false }, Talking { player: 9, level: 1.0, near: false, radio: true, call: false }],
    );
    assert!(ok("return IsPlayerTalking(PlayerId()) and IsPlayerTalking(9) and not IsPlayerTalking(8)"));
    assert!(ok("local s = GetVoiceState() return s.open and s.reach == 'talk' and s.metres == 12.0 and s.microphone == 'running'"));
    assert!(ok("local all = GetTalkingPlayers() return all[1].serverId == GetPlayerServerId(PlayerId()) and all[2].serverId == 9 and all[2].radio and not all[2].near"));
    assert!(ok("return SetPlayerVoiceVolume(9, 0.0) and SetVoiceReach('whisper') and not pcall(SetPlayerVoiceVolume, 9, 5) and not pcall(SetVoiceReach, 'loud')"));
    assert_eq!(*b.host.screen.lock().unwrap(), ["voix 9 à 0", "portée whisper"]);
}
