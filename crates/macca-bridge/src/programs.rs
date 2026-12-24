//! Les scripts du jeu qui tournent chez les joueurs : ce que veut le serveur (`game_scripts`, `game_disabledScripts`, `game_enabledScripts`),
//! et ce que demande une ressource pendant qu'elle tourne (`SetGameScriptEnabled`), qui l'emporte.

use std::collections::{BTreeMap, BTreeSet};
use std::sync::Mutex;
use std::time::{Duration, Instant};

use crate::game::programs;
use crate::scripts;

/// Le serveur, parmi ceux qui cachent un élément du HUD : aucune ressource ne porte ce nom.
const SERVER: &str = "(server)";
const MODE: &str = "game_scripts";
const DISABLED: &str = "game_disabledScripts";
const ENABLED: &str = "game_enabledScripts";
const MESSAGES: &str = "game_messages";
/// Les messages que le jeu affiche de lui-même (la faim, un texto, « Carte mise à jour »), par leur emplacement : aide, mission,
/// bandeaux, notifications, « shard », tâche, centre de notifications. Les scripts indispensables en envoient encore. Pas les
/// sous-titres (27), les transactions (30), le lieu (25, 33) ni le chrono d'une course (32).
const FEEDS: [u32; 14] = [23, 24, 26, 28, 29, 45, 47, 51, 52, 65, 66, 76, 82, 89];
/// Les textos des personnages de l'histoire (« Kyle : Regarde ma fraise McKittrick ! ») : ils n'ont rien à dire sur un serveur, `game_messages 1` les rend.
const STORY_TEXTS: [u32; 2] = [65, 66];
const EVERY: Duration = Duration::from_secs(1);

/// Ce que l'on sait des scripts (`macca-scripts.dll`) ; sans elle, aucun n'est vérifié et aucun ne se coupe.
struct Known {
    needed: fn(u32) -> bool,
    checked: fn(u32) -> bool,
    names: fn() -> String,
    libraries: fn() -> Vec<u32>,
}

/// Sans elle, même un serveur de développement ne coupe rien : les indispensables ne se reconnaissent plus.
const MISSING: &str = "the list of the scripts of the game is missing (macca-scripts.dll): none can be turned off";

const KNOWN: Known = Known { needed: scripts::needed, checked: scripts::checked, names: scripts::checked_names, libraries: scripts::libraries };

/// Ce que chacun demande : par ressource, vrai pour un script qu'elle allume, faux pour un qu'elle coupe ; et les réglages du serveur.
struct Wishes {
    resources: BTreeMap<String, BTreeMap<u32, bool>>,
    minimal: bool,
    off: BTreeSet<u32>,
    on: BTreeSet<u32>,
}

/// Ce qui va au jeu : `kept`, les seuls gardés avec les indispensables en mode minimal (`None` : tous tournent) ; `cut`, les coupés.
#[derive(Debug, PartialEq)]
struct Decision {
    kept: Option<BTreeSet<u32>>,
    cut: BTreeSet<u32>,
}

static WISHES: Mutex<Wishes> = Mutex::new(Wishes { resources: BTreeMap::new(), minimal: false, off: BTreeSet::new(), on: BTreeSet::new() });

impl Wishes {
    fn asked(&self, enabled: bool) -> BTreeSet<u32> {
        self.resources.values().flatten().filter(|p| *p.1 == enabled).map(|p| *p.0).collect()
    }

    /// Une ressource l'emporte sur le serveur ; entre ressources, celle qui coupe. Le premier script rallumé rallume les bibliothèques.
    fn decide(&self, known: &Known) -> Decision {
        let (off, on) = (self.asked(false), self.asked(true));
        // En mode minimal, le serveur dit ce qu'il garde : ce qu'il couperait ne compte pas.
        let server_off = self.off.difference(&on).filter(|_| !self.minimal);
        let cut: BTreeSet<u32> = off.iter().chain(server_off).copied().collect();
        let kept = self.minimal.then(|| {
            let mut kept: BTreeSet<u32> = self.on.union(&on).filter(|&&p| !cut.contains(&p) && !(known.needed)(p)).copied().collect();
            if !kept.is_empty() {
                kept.extend((known.libraries)().iter().filter(|p| !cut.contains(p)));
            }
            kept
        });
        Decision { kept, cut }
    }

    fn apply(&self) -> bool {
        let Decision { kept, cut } = self.decide(&KNOWN);
        let list = |s: BTreeSet<u32>| s.into_iter().collect::<Vec<_>>();
        programs::rule(kept.is_some(), &list(kept.unwrap_or_default()), &list(cut))
    }
}

/// `exploration` : un serveur de développement sur ce PC peut essayer les autres, sauf les indispensables.
pub fn set(resource: &str, program: u32, enabled: bool, exploration: bool) -> Result<(), String> {
    if !enabled {
        allowed(&KNOWN, program, exploration)?;
    }
    let mut wishes = WISHES.lock().unwrap_or_else(|e| e.into_inner());
    wishes.resources.entry(resource.to_owned()).or_default().insert(program, enabled);
    if wishes.apply() { Ok(()) } else { Err("not available in the running version of the game".into()) }
}

fn allowed(known: &Known, program: u32, exploration: bool) -> Result<(), String> {
    let names = (known.names)();
    if names.is_empty() {
        return Err(MISSING.into());
    }
    if (known.needed)(program) {
        return Err(format!("the game needs {program:#010x}: it cannot be turned off"));
    }
    if program == 0 || !(exploration || (known.checked)(program)) {
        return Err(format!("{program:#010x} has not been checked: turning it off could stop the game. Checked so far: {names}"));
    }
    Ok(())
}

/// La ressource s'arrête : ses demandes tombent, celles des autres et du serveur restent.
pub fn release(resource: &str) {
    let mut wishes = WISHES.lock().unwrap_or_else(|e| e.into_inner());
    if wishes.resources.remove(resource).is_some() {
        wishes.apply();
    }
}

/// À chaque image : les réglages du serveur, relus toutes les secondes ; un `setr` les change en cours de partie. Un script refusé est dit
/// une fois, les autres réglages s'appliquent.
pub fn turn(exploration: bool) {
    static LAST: Mutex<(Option<Instant>, Option<[String; 4]>)> = Mutex::new((None, None));
    let mut last = LAST.lock().unwrap_or_else(|e| e.into_inner());
    if last.0.is_some_and(|at| at.elapsed() < EVERY) {
        return;
    }
    last.0 = Some(Instant::now());
    // Pas encore lisible (le verrou est pris) ou absente : la valeur d'avant.
    let now = [MODE, DISABLED, ENABLED, MESSAGES].map(macca_resources::convar_client);
    let now: [String; 4] = std::array::from_fn(|k| now[k].clone().or_else(|| Some(last.1.as_ref()?[k].clone())).unwrap_or_default());
    if last.1.as_ref() == Some(&now) {
        return;
    }
    let minimal = minimal(&KNOWN, &now[0]).unwrap_or_else(|e| {
        tracing::warn!(target: "macca_bridge", "{MODE} : {e}");
        false
    });
    for slot in FEEDS {
        crate::hud::request(SERVER, slot, silent(slot, &now[3], minimal), false);
    }
    // Un serveur sans aucun de ces réglages : le jeu garde tous ses scripts, rien à lui dire.
    if last.1.is_none() && now.iter().all(String::is_empty) {
        last.1 = Some(now);
        return;
    }
    let (off, unknown) = listed(&now[1], scripts::family);
    let (off, refused): (BTreeSet<u32>, BTreeSet<u32>) = off.into_iter().partition(|p| allowed(&KNOWN, *p, exploration).is_ok());
    if let Some(Err(why)) = refused.first().map(|p| allowed(&KNOWN, *p, exploration)) {
        tracing::warn!(target: "macca_bridge", "{DISABLED} : {} script(s) refusé(s), le premier : {why}", refused.len());
    }
    let (on, unknown_on) = listed(&now[2], scripts::family);
    for name in unknown.iter().chain(&unknown_on) {
        tracing::warn!(target: "macca_bridge", "scripts du jeu : « {name} » n'est ni un nom, ni une empreinte, ni une famille");
    }
    let mut wishes = WISHES.lock().unwrap_or_else(|e| e.into_inner());
    (wishes.minimal, wishes.off, wishes.on) = (minimal, off, on);
    wishes.apply();
    let Decision { kept, cut } = wishes.decide(&KNOWN);
    let others = kept.map_or_else(|| "les autres tournent".to_owned(), |k| format!("mode minimal, {} gardé(s) avec les indispensables", k.len()));
    tracing::info!(target: "macca_bridge", "scripts du jeu : {} coupé(s) par leur nom ; {others}", cut.len());
    last.1 = Some(now);
}

/// Les messages du jeu sont tus : 0 toujours, 1 jamais ; sans réglage (ou -1), dans le monde sans scripts.
fn silent(slot: u32, messages: &str, minimal: bool) -> bool {
    match messages.trim() {
        "0" => true,
        "1" => false,
        _ => minimal || STORY_TEXTS.contains(&slot),
    }
}

/// Le mode minimal : deux tours de neuf lieux sans plantage, seul puis avec les courses.
fn minimal(known: &Known, mode: &str) -> Result<bool, &'static str> {
    match mode.trim() {
        "" | "all" => Ok(false),
        "minimal" if (known.names)().is_empty() => Err(MISSING),
        "minimal" => Ok(true),
        _ => Err("all or minimal is expected: all the scripts of the game run"),
    }
}

/// Des noms, des empreintes (0x…) ou des familles (`@races`), séparés par des espaces ou des virgules ; et ceux qui n'en sont pas.
/// `family` : les scripts d'une famille ; aucun, elle n'existe pas.
fn listed(list: &str, family: impl Fn(&str) -> Vec<u32>) -> (BTreeSet<u32>, Vec<&str>) {
    let (mut programs, mut unknown) = (BTreeSet::new(), Vec::new());
    for word in list.split([' ', ',', '\t']).filter(|w| !w.is_empty()) {
        let hash = word.strip_prefix("0x").or_else(|| word.strip_prefix("0X"));
        if let Some(name) = word.strip_prefix('@') {
            let members = family(name);
            if members.is_empty() {
                unknown.push(word);
            }
            programs.extend(members);
        } else if let Some(hash) = hash {
            match u32::from_str_radix(hash, 16) {
                Ok(p) if p != 0 => _ = programs.insert(p),
                _ => unknown.push(word),
            }
        } else {
            programs.insert(macca_game_api::joaat(word));
        }
    }
    (programs, unknown)
}

#[cfg(test)]
mod tests {
    use super::*;

    const CHECKED: u32 = 0x26ae_a22e;
    const OTHER: u32 = 0x9eda_ab12;
    const RACING: u32 = 3;
    const NEEDED: u32 = 4;
    const LIBRARY: u32 = 5;
    const FAKE: Known = Known { needed: |p| p == NEEDED, checked: |p| p == CHECKED || p == OTHER, names: || "acthub".into(), libraries: || vec![LIBRARY] };

    #[test]
    fn only_the_checked_scripts_can_be_turned_off() {
        assert!(allowed(&FAKE, CHECKED, false).is_ok());
        assert!(allowed(&FAKE, RACING, false).unwrap_err().contains("acthub"));
        assert!(allowed(&FAKE, RACING, true).is_ok(), "en développement seulement");
        assert!(allowed(&FAKE, 0, true).is_err());
        assert!(allowed(&FAKE, NEEDED, true).is_err());
        let absent = Known { needed: |_| false, checked: |_| false, names: String::new, libraries: Vec::new };
        for exploration in [false, true] {
            assert_eq!(allowed(&absent, CHECKED, exploration), Err(MISSING.into()), "sans la DLL, rien ne se coupe, même en développement");
        }
        assert_eq!([minimal(&absent, "minimal"), minimal(&absent, "all")], [Err(MISSING), Ok(false)], "et le jeu tourne comme d'habitude");
        assert_eq!([minimal(&FAKE, " minimal "), minimal(&FAKE, ""), minimal(&FAKE, "all")], [Ok(true), Ok(false), Ok(false)]);
        assert!(minimal(&FAKE, "none").is_err(), "un autre mot : tout tourne, et c'est dit");
    }

    #[test]
    fn the_messages_of_the_game_follow_the_mode_unless_the_server_decides() {
        assert_eq!([silent(23, "", true), silent(23, "", false), silent(23, "-1", true)], [true, false, true]);
        assert_eq!([silent(23, "0", false), silent(23, "1", true)], [true, false]);
        // Un texto de l'histoire ne se montre que demandé.
        assert_eq!([silent(65, "", false), silent(66, "-1", false), silent(65, "1", false)], [true, true, false]);
        assert!(STORY_TEXTS.iter().all(|s| FEEDS.contains(s)));
    }

    #[test]
    fn the_server_list_takes_names_hashes_and_families() {
        let listed = |list| super::listed(list, |name| if name == "races" { vec![RACING, OTHER] } else { Vec::new() });
        assert_eq!(listed("acthub, 0x9EDAAB12\tAcThub"), ([CHECKED, OTHER].into(), vec![]));
        assert_eq!(listed(" , "), (BTreeSet::new(), vec![]));
        assert_eq!(listed("0xzz 0x0 @nothing").1, ["0xzz", "0x0", "@nothing"]);
        assert_eq!(listed("@races acthub"), ([CHECKED, RACING, OTHER].into(), vec![]));
    }

    #[test]
    fn a_resource_wins_over_the_server_and_the_first_kept_script_brings_the_libraries() {
        let set = |l: &[u32]| l.iter().copied().collect::<BTreeSet<_>>();
        let mut w = Wishes { resources: BTreeMap::new(), minimal: false, off: set(&[CHECKED]), on: BTreeSet::new() };
        assert_eq!(w.decide(&FAKE), Decision { kept: None, cut: set(&[CHECKED]) });
        w.resources.insert("mode".into(), [(CHECKED, true)].into());
        assert!(w.decide(&FAKE).cut.is_empty(), "le mode de jeu le rallume");
        w.resources.insert("autre".into(), [(CHECKED, false)].into());
        assert_eq!(w.decide(&FAKE).cut, set(&[CHECKED]), "entre ressources, celle qui coupe");

        let mut w = Wishes { resources: BTreeMap::new(), minimal: true, off: BTreeSet::new(), on: BTreeSet::new() };
        assert_eq!(w.decide(&FAKE).kept, Some(BTreeSet::new()), "rien que les indispensables");
        (w.on, w.off) = (set(&[RACING, NEEDED]), set(&[RACING]));
        assert_eq!(w.decide(&FAKE).kept, Some(set(&[RACING, LIBRARY])));
    }
}
