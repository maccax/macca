//! Ce que la couche Lua demande au jeu, par le trait [`Host`] du chargeur : la couche ne touche jamais au jeu. Une
//! native s'appelle comme la VM des scripts du jeu : un adaptateur à une adresse relative à l'image, avec un contexte
//! de 24 octets (arguments, retour, et leurs nombres de cases de 8 octets) que l'hôte monte sur [`NativeBlock`].

use std::collections::HashMap;
use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering::Relaxed};

/// Les cases d'arguments d'un bloc ; la plus grande native connue en lit 14 (`CreateVehicle`).
pub const ARGUMENTS_SLOTS: usize = 32;
/// Les cases de retour d'un bloc. Une référence d'entité ou un vecteur en prend 2.
pub const RETURN_SLOTS: usize = 4;

/// Ce qu'une native reçoit et rend, comme la VM des scripts le lui donnerait.
#[repr(C)]
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NativeBlock {
    /// Les cases d'arguments, de 8 octets ; celles qui ne servent pas sont à zéro.
    pub arguments: [u64; ARGUMENTS_SLOTS],
    /// Les cases de retour, à zéro à l'appel.
    pub returns: [u64; RETURN_SLOTS],
    /// Le nombre de cases d'arguments à annoncer dans le contexte (jamais négatif : un nombre négatif fait écrire à
    /// l'adaptateur son empreinte dans la première case).
    pub argument_slots: u32,
    /// Le nombre de cases de retour à annoncer.
    pub return_slots: u32,
}

impl Default for NativeBlock {
    fn default() -> NativeBlock {
        NativeBlock { arguments: [0; ARGUMENTS_SLOTS], returns: [0; RETURN_SLOTS], argument_slots: 0, return_slots: 0 }
    }
}

/// La page web (NUI) d'une ressource, ce que l'hôte ouvre dans l'image du jeu.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ResourcePage {
    pub resource: String,
    /// Le dossier de la ressource. Pour une ressource reçue en mémoire (le multijoueur), il n'existe pas sur le disque :
    /// ses fichiers se lisent par [`ResourcePage::read`].
    pub folder: std::path::PathBuf,
    /// L'entrée (`ui_page`), relative au dossier, séparée par `/`.
    pub input: String,
    /// Les fichiers que la page peut charger (`files { }`, l'entrée comprise), relatifs au dossier, séparés par `/`.
    pub files: Vec<String>,
    /// Les sites dont elle lit les données (`ui_hosts`), et ceux de ses images et de ses sons (`ui_media_hosts` ; `None` : tous).
    pub hosts: Vec<String>,
    pub media_hosts: Option<Vec<String>>,
    /// D'où se lisent ses fichiers.
    pub source: crate::source::Source,
}

impl ResourcePage {
    /// La page que le manifeste déclare sous `key` (`ui_page`, `loadscreen`) : son entrée et les fichiers déclarés.
    /// `Err` : une page distante, ou un chemin hors du dossier de la ressource.
    pub fn declared(manifest: &crate::manifest::Manifest, key: &str, source: &crate::source::Source) -> Result<Option<ResourcePage>, String> {
        let Some(raw) = manifest.metadata(key, 0).map(str::trim) else { return Ok(None) };
        if raw.contains("://") {
            return Err(format!("{}: remote {key} '{raw}' is not supported yet (network access for pages is not available)", manifest.name));
        }
        let Some(input) = crate::manifest::path_on(raw).map(|c| c.to_lowercase()) else {
            return Err(format!("{}: {key} '{raw}' rejected: path is outside the resource directory", manifest.name));
        };
        let mut page = ResourcePage::lent(manifest, source);
        if !page.files.contains(&input) {
            page.files.push(input.clone());
        }
        page.hosts = manifest.sites("ui_host").map(|s| s.0).unwrap_or_default();
        page.media_hosts = manifest.sites("ui_media_host").map(|s| s.0);
        Ok(Some(ResourcePage { input, ..page }))
    }

    /// Une ressource sans page : ce que les pages des autres peuvent montrer d'elle. Ses fichiers déclarés, jamais ses scripts.
    pub fn lent(manifest: &crate::manifest::Manifest, source: &crate::source::Source) -> ResourcePage {
        let own = format!("{}/", manifest.name);
        let files = manifest.files.iter().filter_map(|f| f.name.strip_prefix(&own)).map(str::to_lowercase).collect();
        ResourcePage { resource: manifest.name.clone(), folder: manifest.folder.clone(), input: String::new(), files, hosts: Vec::new(), media_hosts: None, source: source.clone() }
    }

    /// Un fichier de la page, en clair, en mémoire : seulement l'un de ceux qu'elle peut charger, sans la casse. Ce qui
    /// sert d'hôte aux pages d'une ressource reçue en mémoire les prend ici (jamais sur le disque).
    pub fn read(&self, path: &str) -> Option<crate::source::Plain> {
        let own = crate::manifest::path_on(path)?;
        if !self.files.contains(&own.to_lowercase()) {
            return None;
        }
        self.source.read(&self.resource, &self.folder, &own, 64 << 20).ok().flatten()
    }
}

/// Ce que la couche demande à l'interface web, noté par le [`FakeHost`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum PageCall {
    Open(ResourcePage),
    /// Une ressource sans page, avec des fichiers à montrer.
    Lend(ResourcePage),
    Close(String),
    /// La ressource, le message (du JSON).
    Message(String, String),
    /// Le rappel, son statut, son corps.
    Response(u64, u16, String),
    /// Un rappel remis à ses gestionnaires, encore sans réponse.
    Heard(u64),
    /// La ressource, le clavier, la souris (`SetNuiFocus`).
    Focus(String, bool, bool),
    /// La ressource, le jeu garde ses entrées ou non (`SetNuiFocusKeepInput`).
    Keep(String, bool),
    /// L'écran de chargement : fermé de force (`ShutdownLoadingScreenNui`) ou avec celui du jeu (`ShutdownLoadingScreen`).
    LoadscreenClose(bool),
    /// `SendLoadingScreenMessage` : le message (du JSON).
    LoadscreenMessage(String),
}

/// Le joueur de ce PC.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LocalPlayer {
    /// Son nom, donné au serveur à l'arrivée.
    pub name: String,
    /// Son numéro local, celui que rend `PlayerId()` (0 en solo).
    pub index: u32,
}

/// L'état d'un modèle demandé au jeu (`RequestModel`, `HasModelLoaded`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ModelState {
    /// Jamais demandé.
    Nothing,
    InProgress,
    Loaded,
    /// Inutilisable ou pas chargé à temps : la raison.
    Failure(String),
}

/// Un texte demandé au joueur : son numéro, son titre (vide : celui de l'hôte), ce qui est déjà écrit, sa longueur au plus en caractères, et si le
/// joueur tient la manette.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TextAsked {
    pub id: u32,
    pub title: String,
    pub text: String,
    pub max: u32,
    pub on_pad: bool,
}

/// Le numéro du menu pause dans [`Host::hud_hide`], juste après les 125 emplacements de l'affichage.
pub const PAUSE_MENU_SLOT: u32 = 125;

/// Un repère dans le monde : sa forme (l'empreinte de `MARKERTYPE_ARROW`, `_CYLINDER` ou `_RING`), sa place, vers où il pointe, sa rotation,
/// sa taille, sa couleur (rouge, vert, bleu, opacité).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Marker {
    pub shape: u32,
    pub at: [f32; 3],
    pub direction: [f32; 3],
    pub rotation: [f32; 3],
    pub scale: [f32; 3],
    pub color: [u8; 4],
}

/// Un sommet d'une forme du monde : sa place, sa couleur (rouge, vert, bleu, opacité). Tel quel dans le contrat `bridge-host`.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ShapeVertex {
    pub at: [f32; 3],
    pub color: [u8; 4],
}

/// Où en est une entité qu'un script veut montrer à tous ([`Host::sharing`]).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Sharing {
    /// Le serveur n'a pas encore répondu.
    Pending,
    Shared,
    /// Elle reste à ce joueur : pas de serveur, ou un serveur qui ne sait pas partager.
    Local,
    /// Refusée, pour cette raison (à la console).
    Refused(String),
}

/// Les touches du vocal. Elles sont à Macca : un script ne peut ni les presser, ni savoir qu'elles le sont.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum VoiceKey {
    /// Parler à ceux qui sont près de lui.
    Talk,
    /// Parler à la radio, et à ceux qui sont près de lui.
    Radio,
    /// Chuchoter, parler, crier : la portée suivante.
    Reach,
}

pub trait Host: Send + Sync {
    /// Appelle la native de ce numéro avec ce bloc, qui reçoit le retour.
    /// Seulement depuis le tick du client ; une adresse hors du code du jeu est refusée, jamais appelée.
    fn call_native(&self, id: u32, block: &mut NativeBlock) -> Result<(), String>;

    /// Un hôte en jeu peut exiger une signature connue pour les appels bas niveau.
    fn requires_signature(&self) -> bool { false }

    /// L'heure du jeu en millisecondes (`GetGameTimer` côté client).
    fn game_time_ms(&self) -> u64;

    fn local_player(&self) -> LocalPlayer;

    /// Le texte terminé par un zéro à cette adresse de la mémoire du jeu (une native qui rend un texte rend son
    /// adresse). `None` : adresse illisible, ou lecture non offerte.
    fn read_text(&self, _address: u64) -> Option<Vec<u8>> {
        None
    }

    /// L'interface web (NUI) : une ressource qui a une `ui_page` démarre, sa page s'ouvre dans l'image du jeu. Par
    /// défaut, rien : pas d'interface web.
    fn page_open(&self, _page: &ResourcePage) {}

    /// Une ressource sans page démarre : les pages des autres peuvent montrer ses fichiers déclarés, jusqu'à `page_close`.
    fn page_lend(&self, _files: &ResourcePage) {}

    /// La ressource s'arrête : sa page se ferme.
    fn page_close(&self, _resource: &str) {}

    /// `SendNUIMessage` : un message (du JSON) pour la page de la ressource.
    fn page_message(&self, _resource: &str, _json: &str) {}

    /// Le texte que les scripts dessinent (`DrawText`), toute la liste en JSON, quand elle change : `[texte, x, y, taille, police, r, v, b, a,
    /// alignement, bord gauche, bord droit, options]`.
    fn screen_texts(&self, _list: &str) {}

    /// Montre au joueur une ligne à remplir, ou ferme celle qui est ouverte ; faux si rien ne peut la montrer. Sa réponse revient par
    /// [`crate::typed`].
    fn ask_text(&self, _asked: Option<&TextAsked>) -> bool {
        false
    }

    /// Les formes que les scripts dessinent dans le monde pendant ce tick, trois sommets par triangle ; vide : plus rien.
    fn world_shapes(&self, _vertices: &[ShapeVertex]) {}

    /// Donne à un repère du jeu le nom de ce texte ; faux s'il n'existe plus.
    fn name_blip(&self, _blip: i32, _text: &str) -> bool {
        false
    }

    /// La durée d'un clip d'un dictionnaire chargé, en secondes.
    fn anim_duration(&self, _dict: u32, _clip: u32) -> Option<f32> {
        None
    }

    /// Le numéro de la caméra de script qui rend l'image.
    fn rendering_cam(&self) -> Option<i32> {
        None
    }

    /// La saleté d'un véhicule, de 0 à 1 ; `None` s'il n'est pas complet.
    fn vehicle_dirt(&self, _vehicle: [u64; 2]) -> Option<f32> {
        None
    }

    /// Le texte de la plaque d'un véhicule ; `None` s'il n'en a pas, ou pas encore.
    fn plate(&self, _vehicle: [u64; 2]) -> Option<String> {
        None
    }

    /// L'écrit ; faux si le véhicule n'est pas complet, ou si le texte n'est pas huit lettres, chiffres ou espaces au plus.
    fn set_plate(&self, _vehicle: [u64; 2], _text: &str) -> bool {
        false
    }

    /// Où est le personnage de ce joueur ; `None` : pas encore dans le monde.
    fn player_coords(&self) -> Option<[f32; 3]> {
        None
    }

    /// Combien de portes le jeu peut encore inscrire dans sa réserve ; `None` : il ne le dit pas.
    fn door_room(&self) -> Option<u32> {
        None
    }

    /// Le numéro d'une porte de la carte, par son empreinte. Le jeu lui garde une de ses places jusqu'à [`Host::leave_door`].
    fn ask_door(&self, _door: u32) -> Option<u64> {
        None
    }

    /// Verrouillée, fermée ; `None` : son objet n'est pas encore là.
    fn door_state(&self, _id: u64) -> Option<(bool, bool)> {
        None
    }

    fn lock_door(&self, _id: u64, _locked: bool) {}

    /// Ouverte de tant, de −1 à 1 ; `at_once` : sans la montrer bouger.
    fn open_door(&self, _id: u64, _ratio: f32, _at_once: bool) {}

    fn leave_door(&self, _id: u64) {}

    /// Le texte du jeu pour cette étiquette, cette rue ou ce lieu, dans la langue du joueur.
    fn label(&self, _key: u32) -> Option<String> {
        None
    }

    /// La clé du nom de la région de ce niveau (3 secteur, 4 ville, 5 quartier) autour d'une position.
    fn region(&self, _at: [f32; 3], _level: i32) -> Option<u32> {
        None
    }

    /// Une liste que le jeu vient de rendre à cette adresse : les octets d'un élément, et tous les éléments bout à bout.
    fn game_list(&self, _address: u64) -> Option<(u32, Vec<u8>)> {
        None
    }

    /// Le texte d'une invite du jeu ; faux si elle n'existe plus.
    fn prompt_text(&self, _prompt: i32, _text: &str) -> bool {
        false
    }

    /// `macca-compat.dll`, si elle est là et de la bonne version.
    fn compat(&self) -> Option<&'static crate::compat::Compat> {
        None
    }

    /// Demande au studio du jeu le portrait de ce personnage, sous ce numéro (`portraits.rs`) ; faux : pas maintenant.
    fn ask_portrait(&self, _key: u32, _ped: [u64; 2], _mood: u8) -> bool {
        false
    }

    /// Le dictionnaire de l'image de ce numéro ; 0 : aucune.
    fn portrait(&self, _key: u32) -> u64 {
        0
    }

    /// Dessine ce repère du jeu pour cette image ; faux si le jeu n'a pas cette forme.
    fn draw_marker(&self, _marker: &Marker) -> bool {
        false
    }

    /// La consigne de mission, sans la montrer (`UilogPrintCachedObjective`) ; faux si le jeu ne le peut pas.
    fn objective_text(&self, _text: &str) -> bool {
        false
    }

    /// Allume le signe d'attente avec ce texte ; faux si le jeu ne le peut pas.
    fn busy_text(&self, _text: &str) -> bool {
        false
    }

    /// Met un message dans le fil du jeu : son canal, sa durée en secondes (−1 : gardé), son style, ses textes ; son numéro, ou `None` s'il est refusé.
    fn feed_post(&self, _channel: u32, _seconds: f32, _style: u32, _texts: [&str; 3]) -> Option<u32> {
        None
    }

    fn feed_remove(&self, _channel: u32, _id: u32) {}

    /// La réponse à un rappel de la page (le `cb` d'un `RegisterNUICallback`) : son statut et son corps.
    fn page_response(&self, _id: u64, _status: u16, _body: &str) {}

    /// Un rappel est arrivé à ses gestionnaires, et aucun n'a encore répondu : son délai part de là, pas du clic. Un jeu qui charge met parfois des secondes à le remettre.
    fn page_heard(&self, _id: u64) {}

    /// `SetNuiFocus` : la page de la ressource prend (ou rend) le clavier et la souris.
    fn page_focus(&self, _resource: &str, _keyboard: bool, _mouse: bool) {}

    /// `SetNuiFocusKeepInput` : pendant le focus de cette page, le jeu reçoit aussi ses entrées.
    fn page_keep_inputs(&self, _resource: &str, _keep: bool) {}

    /// L'écran de chargement du serveur se ferme : `forced` (`ShutdownLoadingScreenNui`), toujours ; sinon
    /// (`ShutdownLoadingScreen`), sauf si sa ressource le ferme elle-même.
    fn loadscreen_close(&self, _forced: bool) {}

    /// `SendLoadingScreenMessage` : un message (du JSON) pour l'écran de chargement ; faux s'il n'est plus là.
    fn loadscreen_message(&self, _json: &str) -> bool {
        false
    }

    /// `HideHudComponentThisFrame`, `DisplayRadar` : l'emplacement de visibilité `slot` (0 à 124) caché ou rendu, pour le tick
    /// (`frame`) ou jusqu'à la levée. Par défaut, rien.
    fn hud_hide(&self, _resource: &str, _slot: u32, _hidden: bool, _frame: bool) {}

    /// Les touches des ressources ont changé : toute la liste, pour le menu Paramètres.
    fn keys(&self, _lines: Vec<crate::keys::KeyLine>) {}

    /// Une touche telle que le joueur la lit : le nom que lui donne son clavier, ou sa langue pour la souris et la manette.
    fn key_label(&self, code: u16) -> String {
        crate::keyboard::name(code).unwrap_or_else(|| format!("0x{code:02X}"))
    }

    /// Une touche du vocal, pressée ou relâchée par le joueur. Aucun script n'y passe : son micro n'appartient qu'à lui.
    fn voice_key(&self, _key: VoiceKey, _pressed: bool) {}

    /// `GetVoiceState` ; `None` : ce serveur n'a pas le vocal, ou le joueur l'a coupé.
    fn voice_state(&self) -> Option<crate::voice::VoiceState> {
        None
    }

    /// `GetTalkingPlayers` : ceux qu'on entend en ce moment, moi compris.
    fn voice_talking(&self) -> Vec<crate::voice::Talking> {
        Vec::new()
    }

    /// `SetPlayerVoiceVolume` : le volume d'un joueur chez moi, 0 pour ne plus l'entendre, 1 tel qu'il est.
    fn voice_volume(&self, _player: u32, _volume: f32) -> bool {
        false
    }

    /// `SetVoiceReach` : `whisper`, `talk` ou `shout`.
    fn voice_reach(&self, _reach: &str) -> bool {
        false
    }

    /// La ressource s'arrête : ses emplacements cachés sont rendus au jeu.
    fn hud_release(&self, _resource: &str) {}

    /// Le trajet du GPS sur la carte, par une liste de points, de cette couleur de l'affichage ; `by_roads` : d'un point à l'autre par les routes,
    /// sinon la ligne telle quelle. Aucun point : il est retiré. Un seul par joueur, le dernier demandé.
    fn gps_route(&self, _resource: &str, _points: &[[f32; 3]], _color: u32, _by_roads: bool) -> Result<(), String> {
        Err("no game host available".to_owned())
    }

    /// Le même, vers un repère de la carte.
    fn gps_blip(&self, _resource: &str, _blip: i32, _color: u32) -> Result<(), String> {
        Err("no game host available".to_owned())
    }

    /// La ressource s'arrête : son trajet se retire.
    fn gps_release(&self, _resource: &str) {}

    /// Toute la musique du jeu à `db` décibels sous la sienne (0 : la sienne ; -99 et moins : coupée), atteint en `fade` secondes. Le dernier
    /// réglage demandé vaut.
    fn music_volume(&self, _resource: &str, _db: f32, _fade: f32) -> Result<(), String> {
        Err("no game host available".to_owned())
    }

    /// La ressource s'arrête : si le volume de la musique est le sien, celui du jeu revient.
    fn music_release(&self, _resource: &str) {}

    /// `IsPauseMenuActive` : le menu pause du jeu est ouvert.
    fn pause_menu(&self) -> bool {
        false
    }

    /// `SetGameScriptEnabled` : ce programme du jeu ne s'exécute plus, ou de nouveau, pour cette ressource.
    fn game_script(&self, _resource: &str, _program: u32, _enabled: bool) -> Result<(), String> {
        Err("no game host available".to_owned())
    }

    /// La ressource s'arrête : les programmes du jeu qu'elle coupait reprennent.
    fn game_script_release(&self, _resource: &str) {}

    /// `SetGameText` : ce texte à la place de celui du jeu, ou le sien de nouveau. Vrai si le jeu connaît cette étiquette en ce moment.
    fn game_text(&self, _resource: &str, _label: u32, _text: Option<&str>) -> Result<bool, String> {
        Err("no game host available".to_owned())
    }

    /// La ressource s'arrête : ses textes redeviennent ceux du jeu.
    fn game_text_release(&self, _resource: &str) {}

    /// `IsModelValid` : le registre des modèles du jeu a-t-il ce modèle (son empreinte joaat) ? Par défaut : non.
    /// Pendant l'appel qui suit, les commandes se lisent même coupées (`IsDisabledControlPressed`).
    fn read_disabled_controls(&self, _on: bool) {}

    /// Les autres joueurs présents ici : leur numéro sur le serveur, et leur personnage dans mon monde.
    fn other_players(&self) -> Vec<(u32, [u64; 2])> {
        Vec::new()
    }

    /// Le serveur fait patienter le joueur à l'entrée, avec ce texte ; `None` : il est admis.
    fn server_waits(&self, _text: Option<&str>) {}

    /// Le numéro d'une entité partagée, le même au serveur et chez tous les joueurs ; `None` : elle n'existe que dans mon jeu.
    fn network_id(&self, _entity: [u64; 2]) -> Option<i64> {
        None
    }

    /// Mon jeu simule cette entité : à moi, de la population que je fais vivre, ou qui n'est qu'ici.
    fn simulates(&self, _entity: [u64; 2]) -> bool {
        true
    }

    /// L'entité de mon jeu qui porte ce numéro.
    fn network_entity(&self, _id: i64) -> Option<[u64; 2]> {
        None
    }

    /// Un script veut montrer cette entité, qu'il vient de créer, à tous les joueurs (`resource` : l'empreinte du nom de sa ressource).
    fn share(&self, _entity: [u64; 2], _resource: u32) {}

    fn sharing(&self, _entity: [u64; 2]) -> Sharing {
        Sharing::Local
    }

    /// Un script demande à simuler une entité partagée ; accordé, [`Host::simulates`] le dit.
    fn request_control(&self, _entity: [u64; 2]) {}

    /// Le numéro au serveur du joueur qui simule cette copie (0 : personne) ; `None` : ce n'est pas l'entité d'un autre.
    fn entity_owner(&self, _entity: [u64; 2]) -> Option<u32> {
        None
    }

    /// L'empreinte du nom de la ressource dont un script a créé cette entité pour tous.
    fn entity_script(&self, _entity: [u64; 2]) -> Option<u32> {
        None
    }

    /// Un script du serveur supprime cette entité, que mon jeu simule.
    fn delete_entity(&self, _id: i64) {}

    /// Ce qui se vérifie avant d'appeler une native fragile, une ligne par garde : numéro, nom, garde, raison. `entities` : chaque entité
    /// donnée doit exister ; `<argument><N` ou `<argument><=N` : de 0 à N ; `room` : le jeu a la place d'une recherche de plus.
    fn native_guards(&self) -> String {
        String::new()
    }

    /// L'entité de cette référence est-elle encore là ? (La garde `entities`.)
    fn entity_exists(&self, _entity: [u64; 2]) -> bool {
        true
    }

    /// Ce personnage, ou ce véhicule, a-t-il ces parties (un bit par case) ? Loin du joueur, le jeu en retire à un personnage ; une voiture garée ne les a pas encore.
    /// (Les gardes `parts` et `vehicle_parts` ; vrai pour une entité d'un autre genre.)
    fn has_parts(&self, _entity: [u64; 2], _vehicle: bool, _needed: u128) -> bool {
        true
    }

    /// Donne au jeu les fichiers du dossier `stream/` d'une ressource, avant ses scripts ; rend ce qui n'est pas entré, et pourquoi. Redemandés à un nouveau départ
    /// de la ressource : ceux que le jeu a déjà ne changent pas.
    fn stream(&self, _resource: &str, _files: &[crate::stream::StreamFile]) -> Vec<String> {
        Vec::new()
    }

    /// Une ressource s'arrête : ce qu'elle déplaçait ou cachait dans les cartes du jeu ne vaut plus.
    fn stream_close(&self, _resource: &str) {}

    /// L'identité d'un objet du décor ; `None` : autre chose. Le jeu oublie à chaque image la référence d'un objet qu'aucun de ses scripts ne tient : la
    /// couche garde l'identité, et redemande une référence quand le script se sert de l'objet.
    fn object_id(&self, _entity: [u64; 2]) -> Option<u32> {
        None
    }

    fn object_reference(&self, _id: u32) -> Option<[u64; 2]> {
        None
    }

    fn object_alive(&self, _id: u32) -> bool {
        false
    }

    /// Combien d'entités le jeu peut encore donner aux scripts. (La garde `room`.)
    fn entity_room(&self) -> u32 {
        u32::MAX
    }

    /// Combien de places il reste dans cette réserve du jeu ; `None` : il ne le dit pas. (La garde `reserve`.)
    fn free_places(&self, _reserve: &str) -> Option<u32> {
        None
    }

    /// L'identité de 64 bits du modèle de cette empreinte, celle que le jeu demande à ses natives ; et l'empreinte d'une identité.
    fn model_id(&self, _joaat: u32) -> Option<u64> {
        None
    }

    fn model_hash(&self, _id: u64) -> Option<u32> {
        None
    }

    /// La même, lue sur l'entité qui porte ce modèle : juste dès qu'elle est là.
    fn entity_model_hash(&self, _entity: [u64; 2], _id: u64) -> Option<u32> {
        None
    }

    fn valid_model(&self, _joaat: u32) -> bool {
        false
    }

    /// Une ressource ajoute ce véhicule, et le jeu ne l'a pas encore pris.
    fn model_coming(&self, _joaat: u32) -> bool {
        false
    }

    /// Une ressource ajoute cette arme, et le jeu ne l'a pas encore prise.
    fn weapon_coming(&self, _weapon: u32) -> bool {
        false
    }

    /// `RequestModel` : note la demande de chargement et rend la main aussitôt (elle avance à chaque image). Gardé jusqu'à [`Host::model_release`].
    fn model_request(&self, _joaat: u32) {}

    /// Comme `model_request`, le temps d'une création : il se rend seul.
    fn model_lend(&self, joaat: u32) {
        self.model_request(joaat);
    }

    /// Plus aucune ressource ne le tient (`SetModelAsNoLongerNeeded`, ou leur arrêt) ; le jeu décide quand le libérer.
    fn model_release(&self, _joaat: u32) {}

    /// `HasModelLoaded` : où en est la demande.
    fn model_state(&self, _joaat: u32) -> ModelState {
        ModelState::Nothing
    }

    /// `CreateVehicle` : la demande de création d'un véhicule (le modèle par son empreinte,
    /// la position, le cap en degrés, et la préparation du jeu s'il y en a une) ; son numéro, à suivre par [`Host::task_state`].
    fn vehicle_task(&self, _joaat: u32, _position: [f32; 3], _heading_degrees: f32, _preparation: Option<u32>) -> Result<u64, String> {
        Err("vehicle creation is unavailable here".to_owned())
    }

    /// `CreatePed` : la demande de création d'un personnage (le modèle par son empreinte, la position, le cap en
    /// degrés) ; son numéro, à suivre par [`Host::task_state`].
    fn ped_task(&self, _joaat: u32, _position: [f32; 3], _heading_degrees: f32) -> Result<u64, String> {
        Err("ped creation is unavailable here".to_owned())
    }

    /// `CreateObject` : la demande d'un objet (son modèle, déjà chargé, par son empreinte, et la place de son pivot) ; à suivre de même.
    fn object_task(&self, _joaat: u32, _position: [f32; 3]) -> Result<u64, String> {
        Err("object creation is unavailable here".to_owned())
    }

    /// `ChangePlayerPed` : le joueur prend le contrôle de ce personnage (sa référence de 16 octets), tout de suite.
    fn change_ped(&self, _target: [u64; 2]) -> Result<(), String> {
        Err("switching player peds is unavailable here".to_owned())
    }

    /// `GiveWeaponToPed` : la demande du don d'une arme (l'empreinte de sa définition) à ce personnage, montée avec ces pièces et aucune autre ; sans liste, celles
    /// d'origine. Son numéro, à suivre par [`Host::task_state`].
    fn weapon_task(&self, _ped: [u64; 2], _weapon: u32, _components: &[u32]) -> Result<u64, String> {
        Err("giving weapons to peds is unavailable here".to_owned())
    }

    /// `CreateWeaponObject` : la demande d'une arme posée dans le monde, montée avec ces pièces ; à suivre de même.
    fn weapon_object_task(&self, _weapon: u32, _position: [f32; 3], _components: &[u32]) -> Result<u64, String> {
        Err("weapon creation is unavailable here".to_owned())
    }

    /// Les pièces qu'une arme demandée a prises, et celles demandées ; à lire une fois, après la fin de la demande.
    fn weapon_pieces(&self, _request: u64) -> Option<[u32; 2]> {
        None
    }

    /// `SetPedOutfit` : la demande de mettre une tenue (son code ; 0, celle que le personnage porte déjà) à ce personnage ;
    /// son numéro, à suivre par [`Host::task_state`].
    fn outfit_task(&self, _ped: [u64; 2], _outfit: u32) -> Result<u64, String> {
        Err("dressing peds is unavailable here".to_owned())
    }

    /// `SetPedClothes` : ces pièces de vêtement (kit, état) pour ce personnage, à la suite de celles déjà demandées ; le numéro de la demande, à suivre par [`Host::dressed`].
    fn dress(&self, _ped: [u64; 2], _pieces: &[(u32, u32)]) -> Result<u64, String> {
        Err("dressing peds is unavailable here".to_owned())
    }

    /// Cette demande est finie ; et ce qui n'a pas pu se mettre depuis la dernière lecture.
    fn dressed(&self, _request: u64) -> (bool, Vec<String>) {
        (true, Vec::new())
    }

    /// `RemoveOutfitKitFromPed` : cette pièce s'enlève ; encore en route, elle ne se mettra plus.
    fn undress(&self, _ped: [u64; 2], _kit: u32) {}

    /// `SetPedOutfit` : une tenue entière arrive, dans ce temps au plus (ms). Les pièces qui attendaient ne viennent plus, celles demandées ensuite se mettent après elle. Zéro : elle est là, ou ne viendra pas.
    fn outfit_coming(&self, _ped: [u64; 2], _within_ms: u32) {}

    /// `GetPedClothes` : les pièces de vêtement (kit, état, place) que porte ce personnage, dans l'ordre du jeu ; `body` : `GetPedBodyParts`, ses cheveux, sa
    /// barbe, son visage et sa peau à la place.
    fn ped_clothes(&self, _ped: [u64; 2], _body: bool) -> Option<Vec<(u32, u32, u32)>> {
        None
    }

    /// `GetGamePool` : les entités présentes autour du joueur, par leur référence ; `vehicles` : les véhicules, sinon les personnages.
    fn entity_pool(&self, _vehicles: bool) -> Vec<[u64; 2]> {
        Vec::new()
    }

    /// Où en est une demande : `None` en cours ; faite, la référence de l'entité (16 octets) ; sinon la raison.
    fn task_state(&self, _request: u64) -> Option<Result<[u64; 2], String>> {
        Some(Err("unknown request".to_owned()))
    }

    /// Les événements du jeu à remettre désormais : ceux de ces noms, ou tous (`every`) ; aucun : rien ne se lit.
    fn listen_game_events(&self, _names: &[String], _every: bool) {}

    /// Ceux arrivés depuis la dernière lecture.
    fn game_events(&self) -> Vec<GameEvent> {
        Vec::new()
    }

    /// La charge d'un message d'entité du serveur (`macca_sync::EntityMessage`), pour le jeu.
    fn entity(&self, _payload: &[u8]) {}
}

/// Un événement du jeu : son nom, et ses champs compris.
#[derive(Clone, Debug, PartialEq)]
pub struct GameEvent {
    pub name: String,
    pub fields: Vec<(String, GameField)>,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum GameField {
    Entity([u64; 2]),
    Integer(i64),
    Float(f64),
    Boolean(bool),
    Vector([f64; 3]),
}

/// Un appel reçu par le [`FakeHost`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NoteCall {
    pub id: u32,
    /// Les cases annoncées (les `argument_slots` premières).
    pub arguments: Vec<u64>,
    pub return_slots: u32,
}

/// Un hôte sans jeu, pour les essais : il note les appels et rend ce qu'on lui a dit de rendre.
#[derive(Default)]
pub struct FakeHost {
    calls: Mutex<Vec<NoteCall>>,
    returns: Mutex<HashMap<u32, [u64; RETURN_SLOTS]>>,
    /// Ce qu'une native écrit à l'adresse donnée dans cette case ; et ce qu'elle y avait lu.
    writes: Mutex<HashMap<u32, Vec<(usize, Vec<u8>)>>>,
    reads: Mutex<Vec<Vec<u8>>>,
    refusal: Mutex<HashMap<u32, String>>,
    /// Les entités qui ne sont plus là ; les autres joueurs présents.
    gone: Mutex<Vec<[u64; 2]>>,
    /// Le modèle porté par une entité : son identité, son empreinte.
    pub carried: Mutex<HashMap<[u64; 2], (u64, u32)>>,
    /// Combien d'entités le jeu peut encore donner ; 0 : sans limite.
    room: std::sync::atomic::AtomicU32,
    /// Les commandes se lisent même coupées ; les appels faits ainsi.
    disabled_reads: (AtomicBool, Mutex<Vec<u32>>),
    others: Mutex<Vec<(u32, [u64; 2])>>,
    /// Les personnages simplifiés par la distance, et les parties qu'ils n'ont plus.
    pub sketches: Mutex<HashMap<[u64; 2], u128>>,
    shared: Mutex<Vec<(i64, [u64; 2])>>,
    /// Les entités que les scripts ont voulu partager, et la réponse du serveur pour les suivantes ; les demandes de contrôle ; les copies et leur maître.
    pub asked_shares: Mutex<Vec<([u64; 2], u32)>>,
    pub answer: Mutex<Option<Sharing>>,
    pub asked_controls: Mutex<Vec<[u64; 2]>>,
    pub owners: Mutex<Vec<([u64; 2], u32)>>,
    /// Ce que l'écran de chargement a montré de l'attente.
    pub waits: Mutex<Vec<Option<String>>>,
    /// Les entités qu'un script du serveur fait supprimer ici.
    pub deleted: Mutex<Vec<i64>>,
    /// Les armes demandées, avec leurs pièces.
    pub components: Mutex<Vec<(u32, Vec<u32>)>>,
    /// Par demande : les pièces prises (deux au plus, sur une arme simulée) et celles demandées.
    fitted: Mutex<HashMap<u64, [u32; 2]>>,
    /// Les tenues demandées (`outfit_task`), et les attentes dites (`outfit_coming`).
    pub outfits: Mutex<Vec<u32>>,
    pub awaited: Mutex<Vec<u32>>,
    /// Les pièces demandées (`dress`).
    pub pieces: Mutex<Vec<(u32, u32)>>,
    /// Les listes de texte reçues.
    pub screen: Mutex<Vec<String>>,
    /// Le menu du jeu est ouvert.
    pub menu: std::sync::atomic::AtomicBool,
    /// Où est le joueur, et les portes dont l'objet est là : verrouillée, fermée. Ce que la couche leur fait s'écrit dans `screen`.
    pub here: Mutex<Option<[f32; 3]>>,
    pub doors: Mutex<HashMap<u64, (bool, bool)>>,
    /// Les places que la réserve des portes peut encore donner.
    pub door_room: Mutex<Option<u32>>,
    /// L'image de chaque portrait, par son numéro ; et le studio répond-il sans attendre ?
    pub portraits: Mutex<HashMap<u32, u64>>,
    pub studio_at_once: std::sync::atomic::AtomicBool,
    /// Celles des autres réserves, par leur nom.
    pub free: Mutex<HashMap<String, u32>>,
    /// Les formes reçues, tick par tick.
    pub shapes: Mutex<Vec<Vec<ShapeVertex>>>,
    /// `macca-compat.dll`, quand l'essai la pose.
    pub compat: std::sync::OnceLock<&'static crate::compat::Compat>,
    /// Les listes du jeu, par adresse.
    pub lists: Mutex<HashMap<u64, (u32, Vec<u8>)>>,
    texts: Mutex<HashMap<u64, Vec<u8>>>,
    time: AtomicU64,
    /// Fait à chaque appel, avec l'adresse (avancer l'horloge d'un essai, par exemple).
    at_each_call: Mutex<Option<Box<dyn Fn(u32) + Send>>>,
    /// Ne note plus les appels (les mesures : seul le coût de la couche compte).
    mute: AtomicBool,
    /// `InvokeNative` passe par la signature, comme en jeu.
    pub signatures: AtomicBool,
    /// Ce que la couche a demandé à l'interface web.
    pages: Mutex<Vec<PageCall>>,
    /// Les modèles demandés : combien de fois leur état a été lu depuis (le premier coup « en cours », puis chargé).
    models: Mutex<HashMap<u32, u32>>,
    /// Les tâches demandées : combien de fois leur état a été lu (la première « en cours », puis faite).
    tasks: Mutex<HashMap<u64, u32>>,
    /// Les demandes d'affichage : (ressource, emplacement, caché, pour le tick) ; une levée : emplacement `u32::MAX`.
    hud: Mutex<Vec<(String, u32, bool, bool)>>,
    pub keys: Mutex<Vec<crate::keys::KeyLine>>,
    /// Les événements du jeu demandés, et ceux à rendre.
    listened: Mutex<(Vec<String>, bool)>,
    game_events: Mutex<Vec<GameEvent>>,
    /// Les programmes du jeu coupés : (ressource, programme).
    programs: Mutex<Vec<(String, u32)>>,
    /// Les textes du jeu changés : par qui, lequel, en quoi.
    game_texts: Mutex<Vec<(String, u32, String)>>,
    /// La ressource dont le trajet est sur la carte.
    route: Mutex<Option<String>>,
    /// La ressource dont le volume de la musique vaut.
    music: Mutex<Option<String>>,
    /// Le vocal : son état, et ceux qu'on entend.
    pub voice: Mutex<(Option<crate::voice::VoiceState>, Vec<crate::voice::Talking>)>,
}

impl FakeHost {
    fn shown(&self, what: String) {
        self.screen.lock().unwrap_or_else(|e| e.into_inner()).push(what);
    }

    pub fn new() -> FakeHost {
        FakeHost::default()
    }

    /// Une création simulée : un modèle du catalogue de ce genre se crée (en cours au premier relevé, fait ensuite) ;
    /// un autre est refusé.
    fn catalog_task(&self, kind: crate::models::Kind, joaat: u32) -> Result<u64, String> {
        if crate::models::find(kind, joaat).is_none() {
            return Err("model not found".to_owned());
        }
        let mut tasks = self.tasks.lock().unwrap_or_else(|e| e.into_inner());
        let id = tasks.len() as u64 + 1;
        tasks.insert(id, 0);
        Ok(id)
    }

    /// La place qui reste au jeu pour les entités trouvées.
    pub fn room(&self, left: u32) {
        self.room.store(left, std::sync::atomic::Ordering::Relaxed);
    }

    /// Ce que la native `id` rendra désormais.
    pub fn returns(&self, id: u32, returns: [u64; RETURN_SLOTS]) {
        self.returns.lock().unwrap_or_else(|e| e.into_inner()).insert(id, returns);
    }

    /// La native `id` écrira ces octets à l'adresse reçue dans la case `slot` (un argument `out`).
    pub fn writes(&self, id: u32, slot: usize, bytes: &[u8]) {
        self.writes.lock().unwrap_or_else(|e| e.into_inner()).entry(id).or_default().push((slot, bytes.to_vec()));
    }

    /// Ce que les natives ont trouvé, à chaque écriture, dans la variable qu'elles allaient remplir.
    pub fn read_before_writing(&self) -> Vec<Vec<u8>> {
        self.reads.lock().unwrap_or_else(|e| e.into_inner()).clone()
    }

    /// Les natives appelées en lisant même les commandes coupées.
    pub fn read_disabled(&self) -> Vec<u32> {
        self.disabled_reads.1.lock().unwrap_or_else(|e| e.into_inner()).clone()
    }

    /// Les autres joueurs présents.
    pub fn show_players(&self, players: &[(u32, [u64; 2])]) {
        *self.others.lock().unwrap_or_else(|e| e.into_inner()) = players.to_vec();
    }

    /// Les entités partagées : leur numéro réseau, leur référence ici.
    pub fn share_entities(&self, entities: &[(i64, [u64; 2])]) {
        *self.shared.lock().unwrap_or_else(|e| e.into_inner()) = entities.to_vec();
    }

    /// Cette entité n'est plus dans le monde.
    pub fn entity_gone(&self, entity: [u64; 2]) {
        self.gone.lock().unwrap_or_else(|e| e.into_inner()).push(entity);
    }

    /// La native `id` sera refusée avec ce message.
    pub fn refuses(&self, id: u32, message: &str) {
        self.refusal.lock().unwrap_or_else(|e| e.into_inner()).insert(id, message.to_owned());
    }

    /// Le jeu fait arriver cet événement.
    pub fn game_event(&self, name: &str, fields: &[(&str, GameField)]) {
        let fields = fields.iter().map(|(n, v)| ((*n).to_owned(), *v)).collect();
        self.game_events.lock().unwrap_or_else(|e| e.into_inner()).push(GameEvent { name: name.to_owned(), fields });
    }

    /// Les programmes du jeu coupés, et par qui.
    pub fn programs(&self) -> Vec<(String, u32)> {
        self.programs.lock().unwrap_or_else(|e| e.into_inner()).clone()
    }

    pub fn game_texts(&self) -> Vec<(String, u32, String)> {
        self.game_texts.lock().unwrap_or_else(|e| e.into_inner()).clone()
    }

    /// Les événements du jeu que la couche demande : leurs noms, et s'il les faut tous.
    pub fn listened(&self) -> (Vec<String>, bool) {
        self.listened.lock().unwrap_or_else(|e| e.into_inner()).clone()
    }

    /// Un texte « dans la mémoire du jeu » à cette adresse.
    pub fn text(&self, address: u64, text: &[u8]) {
        self.texts.lock().unwrap_or_else(|e| e.into_inner()).insert(address, text.to_vec());
    }

    pub fn set_time(&self, ms: u64) {
        self.time.store(ms, Relaxed);
    }

    /// Ne plus noter les appels reçus : l'hôte rend seulement ce qu'on lui a dit de rendre.
    pub fn silence(&self) {
        self.mute.store(true, Relaxed);
    }

    pub fn at_each_call(&self, f: impl Fn(u32) + Send + 'static) {
        *self.at_each_call.lock().unwrap_or_else(|e| e.into_inner()) = Some(Box::new(f));
    }

    /// Les appels reçus depuis la dernière lecture.
    pub fn calls(&self) -> Vec<NoteCall> {
        std::mem::take(&mut *self.calls.lock().unwrap_or_else(|e| e.into_inner()))
    }

    /// Ce que la couche a demandé à l'interface web depuis la dernière lecture.
    pub fn pages(&self) -> Vec<PageCall> {
        std::mem::take(&mut *self.pages.lock().unwrap_or_else(|e| e.into_inner()))
    }

    /// Les demandes d'affichage depuis la dernière lecture.
    pub fn hud(&self) -> Vec<(String, u32, bool, bool)> {
        std::mem::take(&mut *self.hud.lock().unwrap_or_else(|e| e.into_inner()))
    }

    fn record_page(&self, call: PageCall) {
        self.pages.lock().unwrap_or_else(|e| e.into_inner()).push(call);
    }
}

impl Host for FakeHost {
    fn has_parts(&self, entity: [u64; 2], _: bool, needed: u128) -> bool {
        self.sketches.lock().unwrap_or_else(|e| e.into_inner()).get(&entity).is_none_or(|lost| lost & needed == 0)
    }

    fn requires_signature(&self) -> bool {
        self.signatures.load(Relaxed)
    }

    fn voice_state(&self) -> Option<crate::voice::VoiceState> {
        self.voice.lock().unwrap_or_else(|e| e.into_inner()).0
    }

    fn voice_talking(&self) -> Vec<crate::voice::Talking> {
        self.voice.lock().unwrap_or_else(|e| e.into_inner()).1.clone()
    }

    fn voice_key(&self, key: VoiceKey, pressed: bool) {
        self.shown(format!("{key:?} {}", if pressed { "tenue" } else { "lâchée" }));
    }

    fn voice_volume(&self, player: u32, volume: f32) -> bool {
        self.shown(format!("voix {player} à {volume}"));
        true
    }

    fn voice_reach(&self, reach: &str) -> bool {
        self.shown(format!("portée {reach}"));
        true
    }

    fn call_native(&self, id: u32, block: &mut NativeBlock) -> Result<(), String> {
        if self.disabled_reads.0.load(Relaxed) {
            self.disabled_reads.1.lock().unwrap_or_else(|e| e.into_inner()).push(id);
        }
        if !self.mute.load(Relaxed) {
            if let Some(f) = &*self.at_each_call.lock().unwrap_or_else(|e| e.into_inner()) {
                f(id);
            }
            self.calls.lock().unwrap_or_else(|e| e.into_inner()).push(NoteCall {
                id,
                arguments: block.arguments[..block.argument_slots as usize].to_vec(),
                return_slots: block.return_slots,
            });
            if let Some(message) = self.refusal.lock().unwrap_or_else(|e| e.into_inner()).get(&id) {
                return Err(message.clone());
            }
        }
        if let Some(returns) = self.returns.lock().unwrap_or_else(|e| e.into_inner()).get(&id) {
            block.returns = *returns;
        }
        for (slot, bytes) in self.writes.lock().unwrap_or_else(|e| e.into_inner()).get(&id).into_iter().flatten() {
            let at = block.arguments[*slot] as *mut u8;
            // Une variable commence à un multiple de 16 ; un bloc donné par adresse, 8 octets après (`object_address`).
            let after = at as usize % 16;
            assert!(!at.is_null() && (after == 0 || after == 8 && bytes.len() > 64), "alignée sur 16");
            // SAFETY: la couche tient à cette adresse une variable d'au moins 64 octets, jusqu'au retour de la native.
            unsafe {
                let memory = std::slice::from_raw_parts_mut(at, bytes.len());
                self.reads.lock().unwrap_or_else(|e| e.into_inner()).push(memory.to_vec());
                memory.copy_from_slice(bytes);
            }
        }
        Ok(())
    }

    fn game_time_ms(&self) -> u64 {
        self.time.load(Relaxed)
    }

    fn local_player(&self) -> LocalPlayer {
        LocalPlayer { name: "Essai".to_owned(), index: 0 }
    }

    fn read_text(&self, address: u64) -> Option<Vec<u8>> {
        self.texts.lock().unwrap_or_else(|e| e.into_inner()).get(&address).cloned()
    }

    fn page_lend(&self, files: &ResourcePage) {
        self.record_page(PageCall::Lend(files.clone()));
    }

    fn page_open(&self, page: &ResourcePage) {
        self.record_page(PageCall::Open(page.clone()));
    }

    fn page_close(&self, resource: &str) {
        self.record_page(PageCall::Close(resource.to_owned()));
    }

    fn page_message(&self, resource: &str, json: &str) {
        self.record_page(PageCall::Message(resource.to_owned(), json.to_owned()));
    }

    fn page_response(&self, id: u64, status: u16, body: &str) {
        self.record_page(PageCall::Response(id, status, body.to_owned()));
    }

    fn page_heard(&self, id: u64) {
        self.record_page(PageCall::Heard(id));
    }

    fn keys(&self, lines: Vec<crate::keys::KeyLine>) {
        *self.keys.lock().unwrap_or_else(|e| e.into_inner()) = lines;
    }

    fn hud_hide(&self, resource: &str, slot: u32, hidden: bool, frame: bool) {
        self.hud.lock().unwrap_or_else(|e| e.into_inner()).push((resource.to_owned(), slot, hidden, frame));
    }

    fn pause_menu(&self) -> bool {
        self.menu.load(std::sync::atomic::Ordering::Relaxed)
    }

    fn hud_release(&self, resource: &str) {
        self.hud.lock().unwrap_or_else(|e| e.into_inner()).push((resource.to_owned(), u32::MAX, false, false));
    }

    fn page_focus(&self, resource: &str, keyboard: bool, mouse: bool) {
        self.record_page(PageCall::Focus(resource.to_owned(), keyboard, mouse));
    }

    fn page_keep_inputs(&self, resource: &str, keep: bool) {
        self.record_page(PageCall::Keep(resource.to_owned(), keep));
    }

    fn game_script(&self, resource: &str, program: u32, enabled: bool) -> Result<(), String> {
        if program == 1 {
            return Err("the game needs it".to_owned());
        }
        let mut programs = self.programs.lock().unwrap_or_else(|e| e.into_inner());
        programs.retain(|p| p != &(resource.to_owned(), program));
        if !enabled {
            programs.push((resource.to_owned(), program));
        }
        Ok(())
    }

    fn game_script_release(&self, resource: &str) {
        self.programs.lock().unwrap_or_else(|e| e.into_inner()).retain(|p| p.0 != resource);
    }

    fn game_text(&self, resource: &str, label: u32, text: Option<&str>) -> Result<bool, String> {
        let mut texts = self.game_texts.lock().unwrap_or_else(|e| e.into_inner());
        texts.retain(|t| (t.0.as_str(), t.1) != (resource, label));
        texts.extend(text.map(|t| (resource.to_owned(), label, t.to_owned())));
        Ok(label != 1)
    }

    fn game_text_release(&self, resource: &str) {
        self.game_texts.lock().unwrap_or_else(|e| e.into_inner()).retain(|t| t.0 != resource);
    }

    fn listen_game_events(&self, names: &[String], every: bool) {
        *self.listened.lock().unwrap_or_else(|e| e.into_inner()) = (names.to_vec(), every);
    }

    fn game_events(&self) -> Vec<GameEvent> {
        std::mem::take(&mut *self.game_events.lock().unwrap_or_else(|e| e.into_inner()))
    }

    fn loadscreen_close(&self, forced: bool) {
        self.record_page(PageCall::LoadscreenClose(forced));
    }

    fn loadscreen_message(&self, json: &str) -> bool {
        self.record_page(PageCall::LoadscreenMessage(json.to_owned()));
        true
    }

    fn read_disabled_controls(&self, on: bool) {
        self.disabled_reads.0.store(on, Relaxed);
    }

    fn compat(&self) -> Option<&'static crate::compat::Compat> {
        self.compat.get().copied()
    }

    fn prompt_text(&self, prompt: i32, text: &str) -> bool {
        self.shown(format!("invite {prompt} : {text}"));
        prompt != 0
    }

    fn ask_portrait(&self, key: u32, ped: [u64; 2], mood: u8) -> bool {
        self.shown(format!("portrait {key:x} de {} ({mood})", ped[0]));
        if self.studio_at_once.load(std::sync::atomic::Ordering::Relaxed) {
            *self.portraits.lock().unwrap_or_else(|e| e.into_inner()).entry(key).or_insert(0xabc0) += 1;
        }
        true
    }

    fn portrait(&self, key: u32) -> u64 {
        self.portraits.lock().unwrap_or_else(|e| e.into_inner()).get(&key).copied().unwrap_or(0)
    }

    fn draw_marker(&self, marker: &Marker) -> bool {
        self.shown(format!("{marker:?}"));
        true
    }

    fn gps_route(&self, resource: &str, points: &[[f32; 3]], color: u32, by_roads: bool) -> Result<(), String> {
        *self.route.lock().unwrap_or_else(|e| e.into_inner()) = (!points.is_empty()).then(|| resource.to_owned());
        let how = if by_roads { "par les routes" } else { "tel quel" };
        self.shown(format!("trajet de {resource} : {points:?}, {color:x}, {how}"));
        Ok(())
    }

    fn gps_blip(&self, resource: &str, blip: i32, color: u32) -> Result<(), String> {
        *self.route.lock().unwrap_or_else(|e| e.into_inner()) = Some(resource.to_owned());
        self.shown(format!("trajet de {resource} vers le repère {blip}, {color:x}"));
        Ok(())
    }

    fn gps_release(&self, resource: &str) {
        if self.route.lock().unwrap_or_else(|e| e.into_inner()).take_if(|r| r == resource).is_some() {
            self.shown(format!("trajet de {resource} rendu"));
        }
    }

    fn music_volume(&self, resource: &str, db: f32, fade: f32) -> Result<(), String> {
        *self.music.lock().unwrap_or_else(|e| e.into_inner()) = Some(resource.to_owned());
        self.shown(format!("musique de {resource} : {db} dB en {fade} s"));
        Ok(())
    }

    fn music_release(&self, resource: &str) {
        if self.music.lock().unwrap_or_else(|e| e.into_inner()).take_if(|r| r == resource).is_some() {
            self.shown(format!("musique de {resource} rendue"));
        }
    }

    fn objective_text(&self, text: &str) -> bool {
        self.shown(format!("consigne : {text}"));
        true
    }

    fn busy_text(&self, text: &str) -> bool {
        self.shown(format!("attente : {text}"));
        true
    }

    fn feed_post(&self, channel: u32, seconds: f32, style: u32, texts: [&str; 3]) -> Option<u32> {
        self.shown(format!("fil {channel}, {seconds} s, style {style:x} : {}", texts.join(" | ")));
        (!texts[0].is_empty()).then_some(70 + channel)
    }

    fn feed_remove(&self, channel: u32, id: u32) {
        self.shown(format!("fil {channel} : {id} retiré"));
    }

    fn name_blip(&self, blip: i32, text: &str) -> bool {
        self.shown(format!("repère {blip} : {text}"));
        blip != 0
    }

    fn label(&self, key: u32) -> Option<String> {
        (key == crate::hash::joaat(b"street_ocean")).then(|| "Ocean Drive".to_owned())
    }

    /// À l'ouest, un quartier sans nom dans une ville ; à l'est, la mer.
    fn region(&self, at: [f32; 3], level: i32) -> Option<u32> {
        (at[0] < 0.0 && level <= 5).then(|| if level == 4 { crate::hash::joaat(b"street_ocean") } else { 7 })
    }

    fn game_list(&self, address: u64) -> Option<(u32, Vec<u8>)> {
        self.lists.lock().unwrap_or_else(|e| e.into_inner()).get(&address).cloned()
    }

    fn set_plate(&self, vehicle: [u64; 2], text: &str) -> bool {
        self.shown(format!("plaque {:x} : {text}", vehicle[0]));
        true
    }

    fn player_coords(&self) -> Option<[f32; 3]> {
        *self.here.lock().unwrap_or_else(|e| e.into_inner())
    }

    fn door_room(&self) -> Option<u32> {
        *self.door_room.lock().unwrap_or_else(|e| e.into_inner())
    }

    fn ask_door(&self, door: u32) -> Option<u64> {
        self.shown(format!("porte {door:x} demandée"));
        Some(door.into())
    }

    fn door_state(&self, id: u64) -> Option<(bool, bool)> {
        self.doors.lock().unwrap_or_else(|e| e.into_inner()).get(&id).copied()
    }

    fn lock_door(&self, id: u64, locked: bool) {
        if let Some(door) = self.doors.lock().unwrap_or_else(|e| e.into_inner()).get_mut(&id) {
            *door = (locked, locked || door.1);
        }
        self.shown(format!("porte {id:x} {}", if locked { "verrouillée" } else { "libre" }));
    }

    fn open_door(&self, id: u64, ratio: f32, at_once: bool) {
        if let Some(door) = self.doors.lock().unwrap_or_else(|e| e.into_inner()).get_mut(&id) {
            door.1 = ratio == 0.0;
        }
        self.shown(format!("porte {id:x} à {ratio}{}", if at_once { " d'un coup" } else { "" }));
    }

    fn leave_door(&self, id: u64) {
        self.shown(format!("porte {id:x} rendue"));
    }

    fn world_shapes(&self, vertices: &[ShapeVertex]) {
        self.shapes.lock().unwrap_or_else(|e| e.into_inner()).push(vertices.to_vec());
    }

    fn ask_text(&self, asked: Option<&TextAsked>) -> bool {
        let said = asked.map_or("saisie fermée".to_owned(), |a| format!("saisie {} « {} » : « {} », {} au plus", a.id, a.title, a.text, a.max));
        self.shown(said);
        true
    }

    fn screen_texts(&self, list: &str) {
        self.shown(list.to_owned());
    }

    fn delete_entity(&self, id: i64) {
        self.deleted.lock().unwrap_or_else(|e| e.into_inner()).push(id);
    }

    fn server_waits(&self, text: Option<&str>) {
        self.waits.lock().unwrap_or_else(|e| e.into_inner()).push(text.map(str::to_owned));
    }

    fn network_id(&self, entity: [u64; 2]) -> Option<i64> {
        self.shared.lock().unwrap_or_else(|e| e.into_inner()).iter().find(|s| s.1 == entity).map(|s| s.0)
    }

    fn network_entity(&self, id: i64) -> Option<[u64; 2]> {
        self.shared.lock().unwrap_or_else(|e| e.into_inner()).iter().find(|s| s.0 == id).map(|s| s.1)
    }

    fn share(&self, entity: [u64; 2], resource: u32) {
        self.asked_shares.lock().unwrap_or_else(|e| e.into_inner()).push((entity, resource));
    }

    fn sharing(&self, _entity: [u64; 2]) -> Sharing {
        self.answer.lock().unwrap_or_else(|e| e.into_inner()).clone().unwrap_or(Sharing::Local)
    }

    fn request_control(&self, entity: [u64; 2]) {
        self.asked_controls.lock().unwrap_or_else(|e| e.into_inner()).push(entity);
    }

    fn simulates(&self, entity: [u64; 2]) -> bool {
        self.entity_owner(entity).is_none()
    }

    fn entity_owner(&self, entity: [u64; 2]) -> Option<u32> {
        self.owners.lock().unwrap_or_else(|e| e.into_inner()).iter().find(|o| o.0 == entity).map(|o| o.1)
    }

    fn entity_script(&self, entity: [u64; 2]) -> Option<u32> {
        self.asked_shares.lock().unwrap_or_else(|e| e.into_inner()).iter().find(|s| s.0 == entity).map(|s| s.1)
    }

    fn other_players(&self) -> Vec<(u32, [u64; 2])> {
        self.others.lock().unwrap_or_else(|e| e.into_inner()).clone()
    }

    fn free_places(&self, reserve: &str) -> Option<u32> {
        self.free.lock().unwrap_or_else(|e| e.into_inner()).get(reserve).copied()
    }

    fn entity_room(&self) -> u32 {
        match self.room.load(std::sync::atomic::Ordering::Relaxed) {
            0 => u32::MAX,
            left => left,
        }
    }

    fn entity_exists(&self, entity: [u64; 2]) -> bool {
        entity != [0, 0] && !self.gone.lock().unwrap_or_else(|e| e.into_inner()).contains(&entity)
    }

    /// L'identité d'un modèle du catalogue, dans les essais : son empreinte dans les deux moitiés.
    fn model_id(&self, joaat: u32) -> Option<u64> {
        self.valid_model(joaat).then_some(u64::from(joaat) << 32 | u64::from(joaat))
    }

    fn model_hash(&self, id: u64) -> Option<u32> {
        (self.model_id(id as u32) == Some(id)).then_some(id as u32)
    }

    fn entity_model_hash(&self, entity: [u64; 2], id: u64) -> Option<u32> {
        self.carried.lock().unwrap_or_else(|e| e.into_inner()).get(&entity).filter(|(there, _)| *there == id).map(|&(_, hash)| hash)
    }

    fn valid_model(&self, joaat: u32) -> bool {
        use crate::models::{Kind, find};
        [Kind::Vehicles, Kind::Peds].into_iter().any(|g| find(g, joaat).is_some())
    }

    fn model_request(&self, joaat: u32) {
        if self.valid_model(joaat) {
            self.models.lock().unwrap_or_else(|e| e.into_inner()).entry(joaat).or_insert(0);
        }
    }

    /// Le modèle relâché n'est plus suivi : `HasModelLoaded` le dit absent jusqu'à une nouvelle demande.
    fn model_release(&self, joaat: u32) {
        self.models.lock().unwrap_or_else(|e| e.into_inner()).remove(&joaat);
    }

    /// Un modèle demandé est « en cours » à la première lecture, chargé ensuite ; un modèle inconnu échoue.
    fn model_state(&self, joaat: u32) -> ModelState {
        if !self.valid_model(joaat) {
            return ModelState::Failure("is not in the game".to_owned());
        }
        match self.models.lock().unwrap_or_else(|e| e.into_inner()).get_mut(&joaat) {
            None => ModelState::Nothing,
            Some(read) => {
                *read += 1;
                if *read == 1 { ModelState::InProgress } else { ModelState::Loaded }
            }
        }
    }

    /// Un véhicule du catalogue se crée (en cours au premier relevé, fait ensuite) ; un modèle inconnu est refusé.
    fn vehicle_task(&self, joaat: u32, _position: [f32; 3], _heading_degrees: f32, _preparation: Option<u32>) -> Result<u64, String> {
        self.catalog_task(crate::models::Kind::Vehicles, joaat)
    }

    /// Un personnage du catalogue, de même.
    fn ped_task(&self, joaat: u32, _position: [f32; 3], _heading_degrees: f32) -> Result<u64, String> {
        self.catalog_task(crate::models::Kind::Peds, joaat)
    }

    fn object_task(&self, _joaat: u32, _position: [f32; 3]) -> Result<u64, String> {
        let mut tasks = self.tasks.lock().unwrap_or_else(|e| e.into_inner());
        let id = tasks.len() as u64 + 1;
        tasks.insert(id, 0);
        Ok(id)
    }

    /// Toute entité simulée se prend.
    fn change_ped(&self, target: [u64; 2]) -> Result<(), String> {
        if target[0] == 0 { Err("no ped".to_owned()) } else { Ok(()) }
    }

    /// Une arme du catalogue se donne ; ses pièces se retiennent.
    fn weapon_task(&self, _ped: [u64; 2], weapon: u32, components: &[u32]) -> Result<u64, String> {
        self.components.lock().unwrap_or_else(|e| e.into_inner()).push((weapon, components.to_vec()));
        let id = self.catalog_task(crate::models::Kind::Weapons, weapon)?;
        self.fitted.lock().unwrap_or_else(|e| e.into_inner()).insert(id, [components.len().min(2) as u32, components.len() as u32]);
        Ok(id)
    }

    fn weapon_pieces(&self, request: u64) -> Option<[u32; 2]> {
        self.fitted.lock().unwrap_or_else(|e| e.into_inner()).remove(&request)
    }

    /// Une arme du catalogue se pose ; ses pièces se retiennent.
    fn weapon_object_task(&self, weapon: u32, _position: [f32; 3], components: &[u32]) -> Result<u64, String> {
        self.weapon_task([0; 2], weapon, components)
    }

    /// Toute entité simulée s'habille.
    fn outfit_task(&self, ped: [u64; 2], outfit: u32) -> Result<u64, String> {
        if ped[0] == 0 {
            return Err("no ped".to_owned());
        }
        self.outfits.lock().unwrap_or_else(|e| e.into_inner()).push(outfit);
        let mut tasks = self.tasks.lock().unwrap_or_else(|e| e.into_inner());
        let id = tasks.len() as u64 + 1;
        tasks.insert(id, 0);
        Ok(id)
    }

    fn dress(&self, _ped: [u64; 2], pieces: &[(u32, u32)]) -> Result<u64, String> {
        self.pieces.lock().unwrap_or_else(|e| e.into_inner()).extend(pieces);
        Ok(pieces.iter().filter(|p| p.0 == 7).count() as u64)
    }

    /// La pièce 7 n'existe pas dans ce jeu : le numéro d'une demande dit combien elle en a.
    fn dressed(&self, request: u64) -> (bool, Vec<String>) {
        (true, (0..request).map(|_| "no such piece".to_owned()).collect())
    }

    fn outfit_coming(&self, _ped: [u64; 2], within_ms: u32) {
        self.awaited.lock().unwrap_or_else(|e| e.into_inner()).push(within_ms);
    }

    /// Une pièce retirée se note avec un état nul.
    fn undress(&self, _ped: [u64; 2], kit: u32) {
        self.pieces.lock().unwrap_or_else(|e| e.into_inner()).push((kit, 0));
    }

    /// Trois personnages, deux véhicules.
    fn entity_pool(&self, vehicles: bool) -> Vec<[u64; 2]> {
        if vehicles { vec![[0x7E50_0001, 1], [0x7E50_0002, 2]] } else { vec![[0x7E60_0001, 1], [0x7E60_0002, 2], [0x7E60_0003, 3]] }
    }

    /// Toute entité simulée porte deux pièces.
    fn ped_clothes(&self, ped: [u64; 2], body: bool) -> Option<Vec<(u32, u32, u32)>> {
        let hair = vec![(0x1234_5678, 0x44e2_1c90, crate::hash::joaat(b"hair"))];
        (ped[0] != 0).then(|| if body { hair } else { vec![(0x4940_0ca6, 0x44e2_1c90, 0xd7c6_badd), (0x6539_db49, 0x44e2_1c90, 0x1d4c_528a)] })
    }

    fn task_state(&self, request: u64) -> Option<Result<[u64; 2], String>> {
        match self.tasks.lock().unwrap_or_else(|e| e.into_inner()).get_mut(&request) {
            None => Some(Err("unknown request".to_owned())),
            Some(read) => {
                *read += 1;
                if *read == 1 { None } else { Some(Ok([0x7E40_0000 + request, request])) }
            }
        }
    }
}
