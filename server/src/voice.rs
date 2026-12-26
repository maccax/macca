//! Le vocal de proximité (`voice_enabled`). Le relais des voix tourne ici, sur son propre fil (`macca_network::voice_relay`), et lit lui-même la place des joueurs : un script lent ne coupe la parole à
//! personne. Ou bien sur une autre machine (`voice_server`), que [`host`] fait marcher : `macca-server --voice`.

use std::collections::BTreeSet;
use std::net::{IpAddr, Ipv4Addr, SocketAddr};
use std::process::ExitCode;
use std::rc::Rc;
use std::sync::Arc;

use macca_network::voice_host::VoiceHost;
use macca_network::voice_link::{LinkState, Target, VoiceLink, only_inside};
use macca_network::voice_relay::{Fact, Places, VoiceRelay};
use macca_network::{ServerVoices, Settings, VoiceKey};
use macca_voice::choose::Reaches;
use macca_resources::scriptings::is_true;
use macca_world::Whereabouts;

use crate::launch::{bind_address, convar, read_attempts};
use crate::secrets::Secrets;
use crate::{Arguments, SETTINGS_OUTPUT, journal, stop, texts};

pub const CONVAR_ENABLED: &str = "voice_enabled";
/// La machine des voix, « adresse:port » ; vide : les voix passent par ce serveur.
pub const CONVAR_SERVER: &str = "voice_server";
/// Dans `secrets.cfg`, le même sur les deux machines.
pub const SECRET_KEY: &str = "voice_key";
/// Le port de la machine des voix (UDP), et son fichier de réglages.
pub const CONVAR_PORT: &str = "voice_port";
pub const PORT: u16 = 30122;
const CONFIGURATION: &str = "voice.cfg";
const CONVAR_ADDRESS: &str = "network_bindAddress";
/// Jusqu'où portent un chuchotement, une voix et un cri, en mètres.
pub const CONVARS_REACH: [&str; 3] = ["voice_whisperMeters", "voice_talkMeters", "voice_shoutMeters"];
/// Au-delà, le serveur enverrait à des joueurs des voix qu'ils n'entendent pas.
const REACH_MOST_M: f32 = 200.0;

/// Les portées demandées ; une valeur illisible, négative ou démesurée se dit, et la portée d'origine reste.
fn reaches(convars: &[(String, String, bool)], mut refused: impl FnMut(&str, &str)) -> Reaches {
    let mut r = Reaches::default();
    for (name, place) in CONVARS_REACH.into_iter().zip([&mut r.whisper_m, &mut r.talk_m, &mut r.shout_m]) {
        let Some(value) = convar(convars, name) else { continue };
        match value.parse::<f32>().ok().filter(|m| (0.0..=REACH_MOST_M).contains(m)) {
            Some(m) => *place = m,
            None => refused(name, value),
        }
    }
    r
}

/// La place de chaque joueur ; celui dont le personnage n'a plus de pose ne s'entend plus de près.
fn places(from: Whereabouts) -> Places {
    let (mut tick, mut known) = (None, BTreeSet::new());
    Box::new(move |tell| {
        let mut here = BTreeSet::new();
        let now = from.read(tick, |player, instance, at| {
            here.insert(player);
            tell(player, Some((at, instance)));
        });
        if tick.replace(now) != Some(now) {
            known.difference(&here).for_each(|gone| tell(*gone, None));
            known = here;
        }
    })
}

/// Là où passent les voix.
pub enum Voices {
    Here(VoiceRelay),
    Elsewhere(VoiceLink),
}

impl Voices {
    fn tell(&self, fact: Fact) {
        match self {
            Voices::Here(relay) => relay.tell(fact),
            Voices::Elsewhere(link) => link.tell(fact),
        }
    }

    /// Le serveur s'arrête : plus une voix ne part.
    pub fn stop(&self) {
        match self {
            Voices::Here(relay) => relay.stop(),
            Voices::Elsewhere(link) => link.stop(),
        }
    }
}

/// Ce que les scripts décident, porté au relais.
struct Link(Rc<Voices>);

impl macca_resources::voice::Voice for Link {
    fn channel(&self, player: u32, channel: u32, may_talk: Option<bool>) {
        self.0.tell(may_talk.map_or(Fact::LeaveRadio { player, channel }, |may_talk| Fact::Radio { player, channel, may_talk }));
    }

    fn talks_on(&self, player: u32, channel: Option<u32>) {
        self.0.tell(Fact::TalksOn { player, channel });
    }

    fn call(&self, player: u32, call: Option<u32>) {
        self.0.tell(Fact::Call { player, call });
    }

    fn mute(&self, player: u32, muted: bool) {
        self.0.tell(Fact::Mute { player, muted });
    }

    fn left(&self, player: u32) {
        self.0.tell(Fact::Left { player });
    }

    fn invites(&self) -> Vec<(u32, Vec<u8>)> {
        match &*self.0 {
            Voices::Here(_) => Vec::new(),
            Voices::Elsewhere(link) => link.invites(),
        }
    }
}

pub fn link(voices: &Rc<Voices>) -> Rc<dyn macca_resources::voice::Voice> {
    Rc::new(Link(voices.clone()))
}

/// Le secret partagé, ou pourquoi il ne va pas.
fn key(secrets: &Secrets) -> Result<VoiceKey, String> {
    let text = secrets.value(SECRET_KEY).ok_or_else(|| texts::t("voice_key_missing"))?;
    VoiceKey::from_text(text).ok_or_else(|| texts::tf("voice_key_short", &[&VoiceKey::SHORTEST]))
}

/// Le vocal, si l'exploitant l'a voulu, ici ou sur sa machine des voix. `name` : ce serveur, pour la console de cette machine.
pub fn launch(convars: &[(String, String, bool)], secrets: &Secrets, name: String, voices: ServerVoices, from: Whereabouts) -> Option<Rc<Voices>> {
    if !convar(convars, CONVAR_ENABLED).is_some_and(is_true) {
        return None;
    }
    let r = reaches(convars, |name, value| tracing::warn!("{}", texts::tf("invalid_convar", &[&name, &value])));
    // Le jeu des joueurs les lit aussi : posés par « set », il ne les voit pas, et personne n'aurait de micro.
    for name in [CONVAR_ENABLED].into_iter().chain(CONVARS_REACH) {
        if convars.iter().any(|(n, _, replicated)| n == name && !replicated) {
            tracing::warn!("{}", texts::tf("voice_needs_setr", &[&name]));
        }
    }
    let elsewhere = convar(convars, CONVAR_SERVER).map(str::trim).filter(|a| !a.is_empty());
    let started = match elsewhere {
        None => VoiceRelay::beside_the_game(voices, places(from)).map(Voices::Here).map_err(|e| e.to_string()),
        Some(address) => key(secrets).and_then(|key| {
            let target = Target { address: address.to_owned(), key, name };
            let (shown, open) = (address.to_owned(), !bind_address(convars).is_loopback());
            let say = move |state: LinkState| match state {
                LinkState::Up => {
                    tracing::info!("{}", texts::tf("voice_link_up", &[&shown]));
                    // Les deux machines se voient, et pourtant personne ne s'entendrait : chaque joueur reçoit cette adresse telle quelle.
                    if open && only_inside(&shown) {
                        tracing::warn!("{}", texts::tf("voice_link_inside", &[&shown]));
                    }
                }
                LinkState::Down(why) => tracing::warn!("{}", texts::tf("voice_link_down", &[&shown, &why])),
            };
            VoiceLink::start(target, voices, places(from), Settings::default(), Box::new(say)).map(Voices::Elsewhere).map_err(|e| e.to_string())
        }),
    };
    match started {
        Ok(v) => {
            v.tell(Fact::Reaches(r));
            tracing::info!("{}", texts::tf("voice_running", &[&r.whisper_m, &r.talk_m, &r.shout_m]));
            Some(Rc::new(v))
        }
        Err(e) => {
            tracing::error!("{}", texts::tf("voice_failed", &[&e]));
            None
        }
    }
}

/// `macca-server --voice` : la machine des voix, seule, sans aucune ressource ni partie. Ses réglages sont dans `voice.cfg`, son secret dans `secrets.cfg`.
pub fn host(arguments: &Arguments) -> ExitCode {
    let failed = |e: String| {
        eprintln!("{e}");
        ExitCode::from(SETTINGS_OUTPUT)
    };
    let data = match arguments.data_folder() {
        Ok(d) => d,
        Err(e) => return failed(e),
    };
    let secrets = match Secrets::read(&data) {
        Ok((s, _)) => s,
        Err(e) => return failed(e),
    };
    crate::secrets::keep_out_of_git(&data);
    stop::installer(None);
    let _journal = match journal::installer(&data.join("logs"), secrets.to_hide()) {
        Ok(j) => j,
        Err(e) => return failed(e),
    };
    if let Some(note) = &secrets.note {
        tracing::warn!("{note}");
    }
    let path = data.join(CONFIGURATION);
    if !path.exists()
        && let Err(e) = std::fs::write(&path, texts::t("voice_cfg"))
    {
        tracing::warn!("{} : {e}", path.display());
    }
    let mut text: String = arguments.lines.iter().map(|l| format!("{l}\n")).collect();
    if arguments.input.is_none() {
        text.push_str(&format!("exec {CONFIGURATION}\n"));
    }
    let catalog = Arc::new(macca_resources::scriptings::Catalog::read(&data));
    let convars = macca_resources::scriptings::Configuration::interpreter(&text, &catalog).convars();
    let unread = |name: &str| {
        tracing::error!("{}", texts::tf("invalid_convar", &[&name, &convar(&convars, name).unwrap_or_default()]));
        ExitCode::from(SETTINGS_OUTPUT)
    };
    let port = match convar(&convars, CONVAR_PORT).map(str::parse::<u16>) {
        None => PORT,
        Some(Ok(p)) => p,
        Some(Err(_)) => return unread(CONVAR_PORT),
    };
    // Sans ce réglage, toutes les adresses : ses joueurs viennent d'ailleurs. À 127.0.0.1, un essai sur un PC ne fait pas parler le pare-feu de Windows.
    let link = match convar(&convars, CONVAR_ADDRESS).map(str::parse::<IpAddr>) {
        None => IpAddr::V4(Ipv4Addr::UNSPECIFIED),
        Some(Ok(a)) => a,
        Some(Err(_)) => return unread(CONVAR_ADDRESS),
    };
    let started = key(&secrets).and_then(|key| {
        let mut settings = Settings::default();
        read_attempts(&convars, &mut settings)?;
        let tell = Arc::new(|what: &str, values: &[&dyn std::fmt::Display]| tracing::info!("{}", texts::tf(what, values)));
        VoiceHost::listen(SocketAddr::new(link, port), key, &settings, tell)
    });
    match started {
        Ok(running) => {
            tracing::info!("{}", texts::tf("voice_host_running", &[&running.address()]));
            // « quit » dans sa fenêtre l'arrête, comme un serveur de jeu ; elle n'a pas d'autre commande.
            let _ = std::thread::Builder::new().name("voix-console".to_owned()).spawn(|| {
                if std::io::stdin().lines().map_while(Result::ok).any(|l| l.trim().eq_ignore_ascii_case("quit")) {
                    stop::signal();
                }
            });
            stop::wait();
            drop(running);
            tracing::info!("{}", texts::t("stopped"));
            stop::finished();
            ExitCode::SUCCESS
        }
        Err(e) => {
            tracing::error!("{e}");
            ExitCode::from(SETTINGS_OUTPUT)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_wrong_reach_is_said_and_left_as_it_was() {
        let convars = [("voice_whisperMeters", "2.5"), ("voice_talkMeters", "far"), ("voice_shoutMeters", "5000")].map(|(n, v)| (n.to_owned(), v.to_owned(), false));
        let mut refused = Vec::new();
        let r = reaches(&convars, |name, _| refused.push(name.to_owned()));
        assert_eq!(r, Reaches { whisper_m: 2.5, ..Reaches::default() });
        assert_eq!(refused, ["voice_talkMeters", "voice_shoutMeters"]);
    }
}
