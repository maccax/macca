//! Le vocal, entre les scripts et le reste : ce qu'ils décident pour le relais des voix, et ce que l'écran d'un joueur peut montrer. Rien ici n'ouvre un micro : seules les touches du joueur le font.

/// Du serveur à un joueur : où est la machine des voix, et de quoi s'y connecter. `macca-net` s'en sert et ne passe jamais cet événement au jeu.
pub const HOST_EVENT: &str = "macca:voiceHost";

/// Le relais des voix, branché par [`crate::server::Server::attach_voice`]. Il tourne sur son fil, ou sur une autre machine : le fil des scripts ne l'attend jamais.
pub trait Voice {
    /// Il est sur ce canal, avec le droit d'y parler ou seulement d'écouter ; `None` : il le quitte.
    fn channel(&self, player: u32, channel: u32, may_talk: Option<bool>);
    /// Le canal de sa touche de radio.
    fn talks_on(&self, player: u32, channel: Option<u32>);
    fn call(&self, player: u32, call: Option<u32>);
    fn mute(&self, player: u32, muted: bool);
    /// Il est parti.
    fn left(&self, player: u32);
    /// Ce qu'il faut porter à des joueurs ([`HOST_EVENT`]) depuis le dernier appel, quand les voix passent par une autre machine.
    fn invites(&self) -> Vec<(u32, Vec<u8>)> {
        Vec::new()
    }
}

/// Quelqu'un qu'on entend en ce moment.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Talking {
    /// Son numéro au serveur ; 0 : moi.
    pub player: u32,
    /// La force de sa voix, de 0 à 1.
    pub level: f32,
    /// Par où : de près, par la radio, par un appel.
    pub near: bool,
    pub radio: bool,
    pub call: bool,
}

/// Où en est le vocal d'un joueur, pour son écran.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct VoiceState {
    /// Il tient une de ses touches ; `radio` : celle de la radio.
    pub open: bool,
    pub radio: bool,
    /// `whisper`, `talk` ou `shout`, et jusqu'où elle porte, en mètres.
    pub reach: &'static str,
    pub metres: f32,
    /// `opening`, `running`, `resting`, `forbidden` (Windows l'interdit aux programmes) ou `missing`.
    pub microphone: &'static str,
}
