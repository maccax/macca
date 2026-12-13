//! Les trames : chaque [`Message`] du transport en octets (version, genre, champs ; entiers en LEB128 le plus court,
//! textes et octets précédés de leur longueur). Le décodeur ne panique jamais, borne chaque longueur avant d'allouer
//! et refuse toute trame mal formée ; une trame n'a qu'une écriture. Changer le format demande de monter [`VERSION`].

use std::sync::Arc;

use crate::time::{Grid, Mark, Probe};
use crate::transport::Message;

/// La version du format des trames : le premier octet de chaque trame. Une autre version est refusée.
pub const VERSION: u8 = 1;

// Les genres des trames (0 n'en est pas un).
const ARRIVAL: u8 = 1;
const DEPARTURE: u8 = 2;
const SESSION: u8 = 3;
const PROBE: u8 = 4;
const RESPONSE: u8 = 5;
const WELCOME: u8 = 6;
const KICK: u8 = 7;
const EVENT: u8 = 8;
const COMMAND: u8 = 9;
const CONVAR: u8 = 10;
const STATE: u8 = 11;
const RESOURCE: u8 = 12;
/// Un message d'entité (`macca-sync`) ; vers le serveur, seul `PedModel`.
const ENTITY: u8 = 13;

/// Le sens d'une trame : chaque côté ne reçoit que les genres que l'autre a le droit d'envoyer.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Direction {
    /// Du client au serveur : l'arrivée, le départ, les sondes de l'horloge, les événements, les commandes.
    ToServer,
    /// Du serveur au client : la session, les réponses aux sondes, l'accueil, l'expulsion, les événements, les
    /// convars répliquées, l'état global, le démarrage et l'arrêt des ressources.
    ToClient,
}

/// Les tailles permises, vérifiées au codage comme au décodage : ce qu'un côté code, l'autre l'accepte s'il a les
/// mêmes limites.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Limits {
    /// La plus grande trame, en octets.
    pub max_frame: usize,
    /// Le plus long texte (nom d'événement ou de ressource, raison, commande, convar), en octets.
    pub max_text: usize,
    /// La plus grande charge (les arguments d'un événement, une valeur de l'état global), en octets.
    pub max_payload: usize,
    /// Le plus grand nombre d'identifiants dans une arrivée.
    pub max_identifiers: usize,
}

impl Limits {
    /// Un événement permis par la couche (`Settings::max_event`, 128 Kio) tient dans une trame, avec de la marge.
    pub const DEFAULT: Limits =
        Limits { max_frame: 256 << 10, max_text: 16 << 10, max_payload: 256 << 10, max_identifiers: 32 };
}

impl Default for Limits {
    fn default() -> Limits {
        Limits::DEFAULT
    }
}

/// Pourquoi une trame est refusée.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Refusal {
    /// Moins de deux octets : ni version, ni genre.
    Empty,
    /// Une version du format inconnue.
    Version(u8),
    /// Un genre inconnu.
    Kind(u8),
    /// Un genre connu, qui ne va pas dans ce sens.
    Direction(u8),
    /// La trame s'arrête au milieu d'un champ.
    Truncated,
    /// Un entier trop long, pas sous sa forme la plus courte, ou trop grand pour son champ.
    Integer(&'static str),
    /// Un champ (ou la trame) plus grand que sa limite.
    TooLarge { field: &'static str, size: u64, max: usize },
    /// Un texte qui n'est pas de l'UTF-8.
    Utf8(&'static str),
    /// Un booléen qui n'est ni 0 ni 1.
    Boolean(u8),
    /// Une cadence d'horloge hors de 30 à 120 Hz.
    Cadence(u64),
    /// Des octets après le dernier champ.
    Rest(usize),
}

impl std::fmt::Display for Refusal {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Refusal::Empty => write!(f, "empty frame"),
            Refusal::Version(v) => write!(f, "unknown frame format version {v} (this side reads version {VERSION})"),
            Refusal::Kind(g) => write!(f, "unknown frame kind {g}"),
            Refusal::Direction(g) => write!(f, "frame kind {g} is not allowed in this direction"),
            Refusal::Truncated => write!(f, "truncated frame"),
            Refusal::Integer(field) => write!(f, "malformed integer ({field})"),
            Refusal::TooLarge { field, size, max } => write!(f, "{field} too large: {size} bytes, maximum {max}"),
            Refusal::Utf8(field) => write!(f, "text is not valid UTF-8 ({field})"),
            Refusal::Boolean(o) => write!(f, "malformed boolean ({o})"),
            Refusal::Cadence(hz) => write!(f, "clock rate {hz} Hz is outside 30 to 120"),
            Refusal::Rest(n) => write!(f, "{n} extra bytes after the last field"),
        }
    }
}

impl std::error::Error for Refusal {}

/// Si ce genre de message peut aller dans ce sens.
pub fn allowed(message: &Message, direction: Direction) -> bool {
    kind_allowed(kind(message), direction)
}

fn kind_allowed(kind: u8, direction: Direction) -> bool {
    match direction {
        Direction::ToServer => matches!(kind, ARRIVAL | DEPARTURE | PROBE | EVENT | COMMAND | ENTITY),
        Direction::ToClient => {
            matches!(kind, SESSION | RESPONSE | WELCOME | KICK | EVENT | CONVAR | STATE | RESOURCE | ENTITY)
        }
    }
}

fn kind(message: &Message) -> u8 {
    match message {
        Message::Arrival { .. } => ARRIVAL,
        Message::Departure { .. } => DEPARTURE,
        Message::Session { .. } => SESSION,
        Message::Probe(_) => PROBE,
        Message::Response { .. } => RESPONSE,
        Message::Welcome { .. } => WELCOME,
        Message::Kick { .. } => KICK,
        Message::Event { .. } => EVENT,
        Message::Command { .. } => COMMAND,
        Message::Convar { .. } => CONVAR,
        Message::State { .. } => STATE,
        Message::Resource { .. } => RESOURCE,
        Message::Entity { .. } => ENTITY,
    }
}

// -----------------------------------------------------------------------------------------------------------------
// Le codage.

/// Écrit la trame d'un message à la suite de `output`. Un champ plus grand que les limites est refusé, et `output`
/// reste alors comme avant l'appel.
pub fn encode(message: &Message, limits: &Limits, output: &mut Vec<u8>) -> Result<(), Refusal> {
    let start = output.len();
    let done = write(message, limits, output).and_then(|()| {
        let size = output.len() - start;
        if size > limits.max_frame {
            return Err(Refusal::TooLarge { field: "frame", size: size as u64, max: limits.max_frame });
        }
        Ok(())
    });
    if done.is_err() {
        output.truncate(start);
    }
    done
}

/// La trame d'un message, dans un tampon neuf.
pub fn to_bytes(message: &Message, limits: &Limits) -> Result<Vec<u8>, Refusal> {
    let mut output = Vec::with_capacity(16 + message.weight());
    encode(message, limits, &mut output)?;
    Ok(output)
}

fn write(message: &Message, limits: &Limits, s: &mut Vec<u8>) -> Result<(), Refusal> {
    s.push(VERSION);
    s.push(kind(message));
    let text = |s: &mut Vec<u8>, field: &'static str, t: &str| bytes(s, field, t.as_bytes(), limits.max_text);
    match message {
        Message::Arrival { name, identifiers } => {
            text(s, "name", name)?;
            if identifiers.len() > limits.max_identifiers {
                return Err(Refusal::TooLarge {
                    field: "identifiers",
                    size: identifiers.len() as u64,
                    max: limits.max_identifiers,
                });
            }
            integer(s, identifiers.len() as u64);
            for i in identifiers {
                text(s, "identifier", i)?;
            }
        }
        Message::Departure { reason } | Message::Kick { reason } => text(s, "reason", reason)?,
        Message::Session { number } => integer(s, *number),
        Message::Probe(probe) => write_probe(s, probe),
        Message::Response { probe, t1, mark } => {
            write_probe(s, probe);
            integer(s, *t1);
            let g = mark.grid;
            if Grid::new(g.hz, g.us_origin, g.sv_origin).is_none() {
                return Err(Refusal::Cadence(u64::from(g.hz)));
            }
            for n in [mark.session, g.us_origin, g.sv_origin, u64::from(g.hz), mark.sv, mark.us] {
                integer(s, n);
            }
        }
        Message::Welcome { id } => integer(s, u64::from(*id)),
        Message::Event { name, payload } => {
            text(s, "name", name)?;
            bytes(s, "payload", payload, limits.max_payload)?;
        }
        Message::Command { text: t } => text(s, "command", t)?,
        Message::Convar { name, value } => {
            text(s, "name", name)?;
            text(s, "value", value)?;
        }
        Message::State { key, payload } => {
            text(s, "key", key)?;
            bytes(s, "payload", payload, limits.max_payload)?;
        }
        Message::Resource { name, start } => {
            text(s, "name", name)?;
            s.push(u8::from(*start));
        }
        Message::Entity { payload } => bytes(s, "payload", payload, limits.max_payload)?,
    }
    Ok(())
}

fn write_probe(s: &mut Vec<u8>, probe: &Probe) {
    for n in [probe.session, probe.number, probe.t0] {
        integer(s, n);
    }
}

/// Un entier en LEB128, sous sa forme la plus courte.
fn integer(s: &mut Vec<u8>, mut n: u64) {
    while n >= 0x80 {
        s.push((n as u8 & 0x7f) | 0x80);
        n >>= 7;
    }
    s.push(n as u8);
}

fn bytes(s: &mut Vec<u8>, field: &'static str, o: &[u8], max: usize) -> Result<(), Refusal> {
    if o.len() > max {
        return Err(Refusal::TooLarge { field, size: o.len() as u64, max });
    }
    integer(s, o.len() as u64);
    s.extend_from_slice(o);
    Ok(())
}

// -----------------------------------------------------------------------------------------------------------------
// Le décodage.

/// Lit une trame venue de l'autre côté, dans ce sens. Ne panique jamais ; n'alloue qu'après avoir vérifié la taille.
pub fn decode(frame: &[u8], limits: &Limits, direction: Direction) -> Result<Message, Refusal> {
    if frame.len() > limits.max_frame {
        return Err(Refusal::TooLarge { field: "frame", size: frame.len() as u64, max: limits.max_frame });
    }
    let &[version, kind, ..] = frame else { return Err(Refusal::Empty) };
    if version != VERSION {
        return Err(Refusal::Version(version));
    }
    if !(ARRIVAL..=ENTITY).contains(&kind) {
        return Err(Refusal::Kind(kind));
    }
    if !kind_allowed(kind, direction) {
        return Err(Refusal::Direction(kind));
    }
    let mut l = Reader { bytes: frame, place: 2, limits };
    let message = match kind {
        ARRIVAL => {
            let name = l.text("name")?.to_owned();
            let n = l.integer("identifiers")?;
            if n > limits.max_identifiers as u64 {
                return Err(Refusal::TooLarge { field: "identifiers", size: n, max: limits.max_identifiers });
            }
            // (Chaque identifiant pèse au moins un octet : rien n'est réservé au-delà de ce qui reste.)
            let mut identifiers = Vec::with_capacity((n as usize).min(l.rest()));
            for _ in 0..n {
                identifiers.push(l.text("identifier")?.to_owned());
            }
            Message::Arrival { name, identifiers }
        }
        DEPARTURE => Message::Departure { reason: l.text("reason")?.to_owned() },
        SESSION => Message::Session { number: l.integer("session")? },
        PROBE => Message::Probe(l.probe()?),
        RESPONSE => {
            let probe = l.probe()?;
            let t1 = l.integer("t1")?;
            let session = l.integer("session")?;
            let (us_origin, sv_origin) = (l.integer("origin")?, l.integer("origin")?);
            let hz = l.integer("rate")?;
            let grid = u32::try_from(hz)
                .ok()
                .and_then(|hz| Grid::new(hz, us_origin, sv_origin))
                .ok_or(Refusal::Cadence(hz))?;
            let (sv, us) = (l.integer("tick")?, l.integer("time")?);
            Message::Response { probe, t1, mark: Mark { session, grid, sv, us } }
        }
        WELCOME => Message::Welcome { id: l.integer_u_32("player")? },
        KICK => Message::Kick { reason: l.text("reason")?.to_owned() },
        EVENT => {
            let name: Arc<str> = l.text("name")?.into();
            let payload: Arc<[u8]> = l.bytes("payload", limits.max_payload)?.into();
            Message::Event { name, payload }
        }
        COMMAND => Message::Command { text: l.text("command")?.to_owned() },
        CONVAR => Message::Convar { name: l.text("name")?.to_owned(), value: l.text("value")?.to_owned() },
        STATE => {
            let key: Arc<str> = l.text("key")?.into();
            let payload: Arc<[u8]> = l.bytes("payload", limits.max_payload)?.into();
            Message::State { key, payload }
        }
        RESOURCE => {
            let name = l.text("name")?.to_owned();
            let start = match l.byte()? {
                0 => false,
                1 => true,
                other => return Err(Refusal::Boolean(other)),
            };
            Message::Resource { name, start }
        }
        ENTITY => Message::Entity { payload: l.bytes("payload", limits.max_payload)?.into() },
        // (Écarté plus haut.)
        other => return Err(Refusal::Kind(other)),
    };
    match l.rest() {
        0 => Ok(message),
        n => Err(Refusal::Rest(n)),
    }
}

struct Reader<'a> {
    bytes: &'a [u8],
    place: usize,
    limits: &'a Limits,
}

impl<'a> Reader<'a> {
    fn rest(&self) -> usize {
        self.bytes.len() - self.place
    }

    fn byte(&mut self) -> Result<u8, Refusal> {
        let o = *self.bytes.get(self.place).ok_or(Refusal::Truncated)?;
        self.place += 1;
        Ok(o)
    }

    /// Un entier LEB128 : 10 octets au plus (le dixième ne porte que le 64e bit), sans zéro de tête.
    fn integer(&mut self, field: &'static str) -> Result<u64, Refusal> {
        let mut value = 0u64;
        for rank in 0..10 {
            let o = self.byte()?;
            if rank == 9 && o > 1 {
                return Err(Refusal::Integer(field));
            }
            value |= u64::from(o & 0x7f) << (7 * rank);
            if o & 0x80 == 0 {
                if o == 0 && rank > 0 {
                    return Err(Refusal::Integer(field));
                }
                return Ok(value);
            }
        }
        Err(Refusal::Integer(field))
    }

    fn integer_u_32(&mut self, field: &'static str) -> Result<u32, Refusal> {
        u32::try_from(self.integer(field)?).map_err(|_| Refusal::Integer(field))
    }

    /// Des octets annoncés par leur longueur : la longueur est comparée à la limite et à ce qui reste avant tout.
    fn bytes(&mut self, field: &'static str, max: usize) -> Result<&'a [u8], Refusal> {
        let n = self.integer(field)?;
        if n > max as u64 {
            return Err(Refusal::TooLarge { field, size: n, max });
        }
        let n = n as usize;
        if n > self.rest() {
            return Err(Refusal::Truncated);
        }
        let slice = &self.bytes[self.place..self.place + n];
        self.place += n;
        Ok(slice)
    }

    fn text(&mut self, field: &'static str) -> Result<&'a str, Refusal> {
        let max = self.limits.max_text;
        std::str::from_utf8(self.bytes(field, max)?).map_err(|_| Refusal::Utf8(field))
    }

    fn probe(&mut self) -> Result<Probe, Refusal> {
        Ok(Probe { session: self.integer("session")?, number: self.integer("probe")?, t0: self.integer("t0")? })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Un générateur pseudo-aléatoire à graine fixe (PCG) : les mêmes essais à chaque fois.
    struct Random(u64);

    impl Random {
        fn next(&mut self) -> u64 {
            self.0 = self.0.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
            let x = self.0;
            (x ^ (x >> 33)).wrapping_mul(0xff51afd7ed558ccd) ^ (x >> 29)
        }
        fn under(&mut self, n: u64) -> u64 {
            self.next() % n.max(1)
        }
        fn bytes(&mut self, n: usize) -> Vec<u8> {
            (0..n).map(|_| self.next() as u8).collect()
        }
        /// Des octets penchés vers les valeurs qui comptent pour le format (petites longueurs, bords des entiers).
        fn leaning_bytes(&mut self, n: usize) -> Vec<u8> {
            const EDGES: [u8; 8] = [0, 1, 2, 3, 0x7f, 0x80, 0xff, b'a'];
            (0..n).map(|_| if self.under(2) == 0 { EDGES[self.under(8) as usize] } else { self.next() as u8 }).collect()
        }
        /// Un entier aux tailles variées (petit, moyen, immense).
        fn integer(&mut self) -> u64 {
            match self.under(4) {
                0 => self.under(130),
                1 => self.under(1 << 21),
                2 => self.next() >> self.under(64),
                _ => u64::MAX - self.under(3),
            }
        }
        fn text(&mut self) -> String {
            const CHUNKS: [&str; 8] = ["sp-a", ":", "é", "🚗", "\0", " ", "server", "^1"];
            (0..self.under(6)).map(|_| CHUNKS[self.under(8) as usize]).collect()
        }
        fn grid(&mut self) -> Grid {
            Grid::new(30 + self.under(91) as u32, self.integer(), self.integer()).unwrap()
        }
        fn probe(&mut self) -> Probe {
            Probe { session: self.integer(), number: self.integer(), t0: self.integer() }
        }
        fn message(&mut self) -> Message {
            match self.under(13) {
                0 => Message::Arrival {
                    name: self.text(),
                    identifiers: (0..self.under(4)).map(|_| self.text()).collect(),
                },
                1 => Message::Departure { reason: self.text() },
                2 => Message::Session { number: self.integer() },
                3 => Message::Probe(self.probe()),
                4 => Message::Response {
                    probe: self.probe(),
                    t1: self.integer(),
                    mark: Mark { session: self.integer(), grid: self.grid(), sv: self.integer(), us: self.integer() },
                },
                5 => Message::Welcome { id: self.next() as u32 },
                6 => Message::Kick { reason: self.text() },
                7 => {
                    let n = self.under(40) as usize;
                    Message::Event { name: self.text().into(), payload: self.bytes(n).into() }
                }
                8 => Message::Command { text: self.text() },
                9 => Message::Convar { name: self.text(), value: self.text() },
                10 => {
                    let n = self.under(40) as usize;
                    Message::State { key: self.text().into(), payload: self.bytes(n).into() }
                }
                11 => {
                    let n = self.under(40) as usize;
                    Message::Entity { payload: self.bytes(n).into() }
                }
                _ => Message::Resource { name: self.text(), start: self.under(2) == 1 },
            }
        }
    }

    const L: Limits = Limits::DEFAULT;

    fn direction_of(m: &Message) -> Direction {
        if allowed(m, Direction::ToServer) { Direction::ToServer } else { Direction::ToClient }
    }

    fn round_trip(m: &Message) -> Vec<u8> {
        let t = to_bytes(m, &L).unwrap();
        assert_eq!(decode(&t, &L, direction_of(m)).as_ref(), Ok(m), "{t:?}");
        t
    }

    /// Le format de la version 1, figé : changer ces octets demande de monter VERSION.
    #[test]
    fn version_1_format() {
        let m = Message::Resource { name: "sp-a".to_owned(), start: true };
        assert_eq!(round_trip(&m), [1, 12, 4, b's', b'p', b'-', b'a', 1]);
        let m = Message::Event { name: "é".into(), payload: Arc::from([0x91, 0x2a]) };
        assert_eq!(round_trip(&m), [1, 8, 2, 0xc3, 0xa9, 2, 0x91, 0x2a]);
        let m = Message::Welcome { id: 300 };
        assert_eq!(round_trip(&m), [1, 6, 0xac, 0x02]);
        let m = Message::Session { number: u64::MAX };
        assert_eq!(round_trip(&m), [1, 3, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0x01]);
        let m = Message::Arrival { name: String::new(), identifiers: vec!["ip:1".to_owned()] };
        assert_eq!(round_trip(&m), [1, 1, 0, 1, 4, b'i', b'p', b':', b'1']);
    }

    #[test]
    fn each_kind_round_trips() {
        let mut h = Random(7);
        let mut seen = [false; 14];
        for _ in 0..5000 {
            let m = h.message();
            seen[kind(&m) as usize] = true;
            round_trip(&m);
        }
        assert!(seen[1..].iter().all(|v| *v), "{seen:?}");
        // Les bords : vides, et les plus grands entiers.
        round_trip(&Message::Departure { reason: String::new() });
        round_trip(&Message::Event { name: "".into(), payload: Arc::from([]) });
        round_trip(&Message::Welcome { id: u32::MAX });
        let grid = Grid::new(120, u64::MAX, u64::MAX).unwrap();
        let probe = Probe { session: u64::MAX, number: 0, t0: u64::MAX };
        round_trip(&Message::Response { probe, t1: 0, mark: Mark { session: 0, grid, sv: u64::MAX, us: 1 } });
    }

    #[test]
    fn each_direction_receives_its_kinds() {
        let at_server = to_bytes(&Message::Command { text: "x".to_owned() }, &L).unwrap();
        assert!(decode(&at_server, &L, Direction::ToServer).is_ok());
        assert_eq!(decode(&at_server, &L, Direction::ToClient), Err(Refusal::Direction(COMMAND)));
        let welcome = to_bytes(&Message::Welcome { id: 1 }, &L).unwrap();
        assert_eq!(decode(&welcome, &L, Direction::ToServer), Err(Refusal::Direction(WELCOME)));
        // Les événements vont dans les deux sens.
        let event = to_bytes(&Message::Event { name: "e".into(), payload: Arc::from([0x90]) }, &L).unwrap();
        assert!(decode(&event, &L, Direction::ToServer).is_ok() && decode(&event, &L, Direction::ToClient).is_ok());
        // Chaque genre va dans un sens au moins.
        for g in ARRIVAL..=ENTITY {
            assert!(kind_allowed(g, Direction::ToServer) || kind_allowed(g, Direction::ToClient), "{g}");
        }
    }

    #[test]
    fn frames_bad_formed_are_refused() {
        let s = Direction::ToClient;
        assert_eq!(decode(&[], &L, s), Err(Refusal::Empty));
        assert_eq!(decode(&[1], &L, s), Err(Refusal::Empty));
        assert_eq!(decode(&[2, 6, 1], &L, s), Err(Refusal::Version(2)));
        assert_eq!(decode(&[1, 0], &L, s), Err(Refusal::Kind(0)));
        assert_eq!(decode(&[1, 14], &L, s), Err(Refusal::Kind(14)));
        assert_eq!(decode(&[1, 6], &L, s), Err(Refusal::Truncated));
        // Un octet de trop.
        assert_eq!(decode(&[1, 6, 1, 0], &L, s), Err(Refusal::Rest(1)));
        // Un entier qui n'est pas sous sa forme la plus courte, un entier trop long, un joueur hors de u32.
        assert_eq!(decode(&[1, 6, 0x81, 0x00], &L, s), Err(Refusal::Integer("player")));
        assert_eq!(decode(&[1, 3, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0x02], &L, s), Err(Refusal::Integer("session")));
        assert_eq!(decode(&[1, 3, 0x80, 0x80, 0x80, 0x80, 0x80, 0x80, 0x80, 0x80, 0x80, 0x80, 0x01], &L, s), Err(Refusal::Integer("session")));
        assert_eq!(decode(&[1, 6, 0x80, 0x80, 0x80, 0x80, 0x10], &L, s), Err(Refusal::Integer("player")));
        // Un texte qui n'est pas de l'UTF-8, un booléen à 2.
        assert_eq!(decode(&[1, 12, 1, 0xff, 1], &L, s), Err(Refusal::Utf8("name")));
        assert_eq!(decode(&[1, 12, 1, b'a', 2], &L, s), Err(Refusal::Boolean(2)));
        // Une cadence hors de 30 à 120 Hz : elle diviserait par zéro chez le client.
        let grid = Grid::new(60, 0, 0).unwrap();
        let probe = Probe { session: 1, number: 1, t0: 1 };
        let mut t = to_bytes(&Message::Response { probe, t1: 1, mark: Mark { session: 1, grid, sv: 0, us: 0 } }, &L).unwrap();
        let place = t.iter().rposition(|o| *o == 60).unwrap();
        t[place] = 0;
        assert_eq!(decode(&t, &L, s), Err(Refusal::Cadence(0)));
        let outside = Mark { session: 1, grid: Grid { hz: 0, ..grid }, sv: 0, us: 0 };
        assert_eq!(to_bytes(&Message::Response { probe, t1: 1, mark: outside }, &L), Err(Refusal::Cadence(0)));
    }

    #[test]
    fn each_size_is_checked_before_allocate() {
        let s = Direction::ToClient;
        // Une charge annoncée immense, sur quelques octets : refusée sur sa limite, rien n'est réservé.
        let mut t = vec![1, EVENT, 1, b'e'];
        integer(&mut t, u64::MAX >> 1);
        assert!(matches!(decode(&t, &L, s), Err(Refusal::TooLarge { field: "payload", .. })));
        // Dans la limite, mais plus longue que ce qui reste.
        let mut t = vec![1, EVENT, 1, b'e'];
        integer(&mut t, 1000);
        t.extend([0; 10]);
        assert_eq!(decode(&t, &L, s), Err(Refusal::Truncated));
        // Les limites, au décodage comme au codage.
        let small = Limits { max_frame: 64, max_text: 8, max_payload: 16, max_identifiers: 2 };
        let long = Message::Command { text: "123456789".to_owned() };
        assert_eq!(to_bytes(&long, &small), Err(Refusal::TooLarge { field: "command", size: 9, max: 8 }));
        let t = to_bytes(&long, &L).unwrap();
        assert_eq!(decode(&t, &small, Direction::ToServer), Err(Refusal::TooLarge { field: "command", size: 9, max: 8 }));
        let three = Message::Arrival { name: "a".to_owned(), identifiers: vec![String::new(); 3] };
        assert!(matches!(to_bytes(&three, &small), Err(Refusal::TooLarge { field: "identifiers", .. })));
        let t = to_bytes(&three, &L).unwrap();
        assert!(matches!(decode(&t, &small, Direction::ToServer), Err(Refusal::TooLarge { field: "identifiers", .. })));
        let big = Message::State { key: "k".into(), payload: vec![0; 17].into() };
        assert!(matches!(to_bytes(&big, &small), Err(Refusal::TooLarge { field: "payload", .. })));
        let too_many = Limits { max_frame: 20, ..small };
        let full = Message::State { key: "12345678".into(), payload: vec![0; 16].into() };
        assert!(matches!(to_bytes(&full, &too_many), Err(Refusal::TooLarge { field: "frame", .. })));
        let t = to_bytes(&full, &small).unwrap();
        assert!(matches!(decode(&t, &too_many, s), Err(Refusal::TooLarge { field: "frame", .. })));
        // Un codage refusé ne laisse rien dans le tampon.
        let mut buffer = vec![9];
        assert!(encode(&full, &too_many, &mut buffer).is_err());
        assert_eq!(buffer, [9]);
    }

    /// Ce que le décodeur accepte, il le relit à l'identique : `frame(decode(x)) == x`.
    fn verify(input: &[u8], accepted: &mut usize) {
        for direction in [Direction::ToServer, Direction::ToClient] {
            if let Ok(m) = decode(input, &L, direction) {
                *accepted += 1;
                assert_eq!(to_bytes(&m, &L).as_deref(), Ok(input), "{m:?}");
            }
        }
    }

    /// Des entrées aléatoires (graine fixe) : aucune panique, et l'écriture unique de ce qui passe.
    #[test]
    fn from_random_inputs_make_never_panic() {
        let mut h = Random(0x6d61_6363_6121);
        let mut accepted = 0;
        // Des octets au hasard, le plus souvent avec la bonne version et un genre connu.
        for _ in 0..200_000 {
            let n = h.under(48) as usize;
            let mut input = if h.under(2) == 0 { h.bytes(n) } else { h.leaning_bytes(n) };
            if n >= 2 && h.under(10) != 0 {
                input[0] = VERSION;
                input[1] = h.under(14) as u8;
            }
            verify(&input, &mut accepted);
        }
        let random = accepted;
        // Des trames justes, abîmées : un bit, un octet, une insertion, un retrait, une coupe, une longueur changée.
        for _ in 0..100_000 {
            let mut input = to_bytes(&h.message(), &L).unwrap();
            for _ in 0..1 + h.under(3) {
                let n = input.len() as u64;
                match h.under(6) {
                    0 if n > 0 => {
                        let i = h.under(n) as usize;
                        input[i] ^= 1 << h.under(8);
                    }
                    1 if n > 0 => {
                        let i = h.under(n) as usize;
                        input[i] = h.next() as u8;
                    }
                    2 => {
                        let i = h.under(n + 1) as usize;
                        input.insert(i, h.next() as u8);
                    }
                    3 if n > 0 => {
                        input.remove(h.under(n) as usize);
                    }
                    4 => input.truncate(h.under(n + 1) as usize),
                    _ if n > 2 => {
                        let i = 2 + h.under(n - 2) as usize;
                        input[i] = input[i].wrapping_add(1 + h.under(3) as u8);
                    }
                    _ => {}
                }
            }
            verify(&input, &mut accepted);
        }
        // L'essai explore bien les deux côtés : des trames acceptées, et bien plus de refusées.
        println!("trames acceptées : {random} sur 200 000 au hasard, {} sur 100 000 abîmées", accepted - random);
        assert!(random > 100 && accepted > random + 1000, "{random} {accepted}");
    }
}
