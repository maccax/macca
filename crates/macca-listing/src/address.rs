//! L'adresse d'un serveur : ce que le joueur tape, ce que l'exploitant déclare, ce que la liste donne.
use std::fmt;
use std::net::{IpAddr, Ipv4Addr, Ipv6Addr};

/// Le port d'un serveur qui n'en dit pas. Tout autre convient : c'est à l'exploitant, ou à son hébergeur, de choisir.
pub const DEFAULT_PORT: u16 = 30121;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ParseError {
    EmptyAddress,
    BadAddress,
    NoServerAddress(String),
    BadPort,
    BadLink,
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum Host {
    Name(String),
    V4(Ipv4Addr),
    V6(Ipv6Addr),
}

impl Host {
    /// Une IPv4 écrite en IPv6 (`::ffff:1.2.3.4`) reste une IPv4.
    pub fn ip(ip: IpAddr) -> Host {
        match ip.to_canonical() {
            IpAddr::V4(ip) => Host::V4(ip),
            IpAddr::V6(ip) => Host::V6(ip),
        }
    }
}

/// Adresse vérifiée : `hôte:port`, le port toujours écrit.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Address {
    host: Host,
    port: u16,
}

impl fmt::Display for Address {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match &self.host {
            Host::Name(n) => write!(f, "{n}:{}", self.port),
            Host::V4(ip) => write!(f, "{ip}:{}", self.port),
            Host::V6(ip) => write!(f, "[{ip}]:{}", self.port),
        }
    }
}

impl Address {
    /// `hôte`, `hôte:port`, `[ipv6]`, `[ipv6]:port` ou une IPv6 seule ; sans port, 30121.
    pub fn parse(text: &str) -> Result<Address, ParseError> {
        let text = text.trim();
        if text.is_empty() {
            return Err(ParseError::EmptyAddress);
        }
        if text.len() > 300 || text.chars().any(|c| c.is_whitespace() || c.is_control() || c == '/' || c == '\\') {
            return Err(ParseError::BadAddress);
        }
        if let Some(rest) = text.strip_prefix('[') {
            let (inside, after) = rest.split_once(']').ok_or(ParseError::BadAddress)?;
            let ip: Ipv6Addr = inside.parse().map_err(|_| ParseError::BadAddress)?;
            let port = match after {
                "" => DEFAULT_PORT,
                p => parse_port(p.strip_prefix(':').ok_or(ParseError::BadAddress)?)?,
            };
            return Address::new(Host::V6(ip), port);
        }
        if let Ok(ip) = text.parse::<Ipv6Addr>() {
            return Address::new(Host::V6(ip), DEFAULT_PORT);
        }
        let (host, port) = match text.rsplit_once(':') {
            Some((h, _)) if h.contains(':') => return Err(ParseError::BadAddress),
            Some((h, p)) => (h, parse_port(p)?),
            None => (text, DEFAULT_PORT),
        };
        if let Ok(ip) = host.parse::<Ipv4Addr>() {
            return Address::new(Host::V4(ip), port);
        }
        Address::new(Host::Name(parse_name(host)?), port)
    }

    pub fn new(host: Host, port: u16) -> Result<Address, ParseError> {
        let unusable = match &host {
            Host::V4(ip) => ip.is_unspecified() || ip.is_broadcast() || ip.is_multicast(),
            Host::V6(ip) => ip.is_unspecified() || ip.is_multicast(),
            Host::Name(_) => false,
        };
        let address = Address { host, port };
        if unusable {
            return Err(ParseError::NoServerAddress(address.to_string()));
        }
        if port == 0 {
            return Err(ParseError::BadPort);
        }
        Ok(address)
    }

    pub fn host(&self) -> &Host {
        &self.host
    }

    pub fn port(&self) -> u16 {
        self.port
    }

    /// Où ce serveur se joint : là où renvoie son nom de domaine, sinon ici même. `service` demande l'enregistrement de [`service_name`] ; un
    /// port donné l'emporte sur lui.
    pub fn way(&self, service: impl FnOnce(&str) -> Option<(String, u16)>) -> Result<Address, ParseError> {
        match &self.host {
            Host::Name(name) if self.port == DEFAULT_PORT && !self.is_local() => match service(name) {
                Some((host, port)) => Address::new(Host::Name(parse_name(&host)?), port),
                None => Ok(self.clone()),
            },
            _ => Ok(self.clone()),
        }
    }

    /// Ce PC : `127.x.x.x`, `::1` ou `localhost`. En développement, `MACCA_DEV_FAR` le fait passer pour un autre : un premier contact s'essaie
    /// sans ouvrir de port.
    pub fn is_local(&self) -> bool {
        if cfg!(debug_assertions) && std::env::var_os("MACCA_DEV_FAR").is_some() {
            return false;
        }
        match &self.host {
            Host::V4(ip) => ip.is_loopback(),
            Host::V6(ip) => ip.is_loopback() || ip.to_ipv4_mapped().is_some_and(|v4| v4.is_loopback()),
            Host::Name(n) => n == "localhost",
        }
    }
}

fn parse_port(text: &str) -> Result<u16, ParseError> {
    if text.is_empty() || text.len() > 5 || !text.bytes().all(|b| b.is_ascii_digit()) {
        return Err(ParseError::BadPort);
    }
    text.parse::<u16>().ok().filter(|&p| p != 0).ok_or(ParseError::BadPort)
}

/// Un nom de machine ou de domaine, en minuscules.
pub fn parse_name(name: &str) -> Result<String, ParseError> {
    let name = name.strip_suffix('.').unwrap_or(name).to_ascii_lowercase();
    if name.is_empty() || name.len() > 253 {
        return Err(ParseError::BadAddress);
    }
    let label_ok = |e: &str| {
        !e.is_empty()
            && e.len() <= 63
            && !e.starts_with('-')
            && !e.ends_with('-')
            && e.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-')
    };
    if !name.split('.').all(label_ok) || name.rsplit('.').next().is_some_and(|e| e.bytes().all(|b| b.is_ascii_digit())) {
        return Err(ParseError::BadAddress);
    }
    Ok(name)
}

/// L'enregistrement SRV qui dit où est le serveur d'un nom de domaine.
pub fn service_name(name: &str) -> String {
    format!("_macca._udp.{name}")
}

/// Parmi des enregistrements SRV (priorité, poids, machine, port) : la priorité la plus basse, puis le poids le plus lourd. Un « . » pour machine
/// dit que le service n'existe pas.
pub fn best_service(found: Vec<(u16, u16, String, u16)>) -> Option<(String, u16)> {
    let real = found.into_iter().filter(|r| !r.2.trim_end_matches('.').is_empty());
    real.min_by_key(|r| (r.0, std::cmp::Reverse(r.1))).map(|r| (r.2, r.3))
}

/// Une adresse d'Internet ; `false` : celle d'un réseau privé, de ce PC, ou réservée. L'annuaire ne se connecte jamais à une telle adresse.
pub fn is_public(ip: IpAddr) -> bool {
    match ip.to_canonical() {
        IpAddr::V4(ip) => {
            let [a, b, c, _] = ip.octets();
            let reserved = a == 0 || a >= 240 || (a == 100 && (64..128).contains(&b)) || (a == 192 && b == 0 && c == 0) || (a == 198 && (b == 18 || b == 19));
            !(reserved || ip.is_private() || ip.is_loopback() || ip.is_link_local() || ip.is_documentation() || ip.is_multicast())
        }
        IpAddr::V6(ip) => {
            let [a, b, ..] = ip.segments();
            // Le seul espace attribué, sans la documentation, Teredo (2001::/32) ni 6to4 (2002::/16), qui cachent une IPv4.
            a & 0xe000 == 0x2000 && a != 0x2002 && !(a == 0x2001 && (b == 0x0db8 || b == 0))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn addresses() {
        let a = |t: &str| Address::parse(t).map(|a| a.to_string());
        assert_eq!(a("exemple.fr"), Ok("exemple.fr:30121".into()));
        assert_eq!(a("Exemple.FR.:30131"), Ok("exemple.fr:30131".into()));
        assert_eq!(a("[2001:db8::1]:30121"), Ok("[2001:db8::1]:30121".into()));
        assert_eq!((a("exemple.fr:80"), a("51.77.10.4:65535")), (Ok("exemple.fr:80".into()), Ok("51.77.10.4:65535".into())), "le port de son choix");
        assert_eq!((a("exemple.fr:0"), a("exemple.fr:65536"), a("exemple.fr:")), (Err(ParseError::BadPort), Err(ParseError::BadPort), Err(ParseError::BadPort)));
        assert_eq!(a("127.0.0.1:8080"), Ok("127.0.0.1:8080".into()));
        assert!(matches!(a("0.0.0.0:30121"), Err(ParseError::NoServerAddress(_))));
        assert_eq!(Address::new(Host::ip("::ffff:51.77.10.4".parse().unwrap()), 30121).unwrap().to_string(), "51.77.10.4:30121");
    }

    /// Un nom sans port suit son enregistrement SRV ; une adresse, un port donné ou ce PC n'en demandent pas.
    #[test]
    fn a_name_leads_to_its_machine() {
        let srv = |_: &str| Some(("Machine2.Exemple.fr.".to_owned(), 30133));
        let way = |t: &str| Address::parse(t).unwrap().way(srv).map(|a| a.to_string());
        assert_eq!(way("exemple.fr"), Ok("machine2.exemple.fr:30133".into()));
        for text in ["exemple.fr:30131", "51.77.10.4:30121", "localhost:30121"] {
            assert_eq!(way(text), Ok(text.into()));
        }
        assert_eq!(Address::parse("exemple.fr").unwrap().way(|_| Some(("exemple.fr".into(), 0))), Err(ParseError::BadPort));
    }

    #[test]
    fn the_first_service_wins() {
        let record = |priority, weight, host: &str, port| (priority, weight, host.to_owned(), port);
        let list = vec![record(20, 9, "secours.exemple.fr", 30131), record(10, 1, "b.exemple.fr", 30132), record(10, 5, "a.exemple.fr", 30133)];
        assert_eq!(best_service(list), Some(("a.exemple.fr".to_owned(), 30133)));
        assert_eq!(best_service(vec![record(0, 0, ".", 0)]), None);
        assert_eq!(best_service(Vec::new()), None);
    }

    #[test]
    fn only_the_internet_is_public() {
        for ip in ["51.77.10.4", "8.8.8.8", "100.128.0.1", "192.0.3.1", "2a01:e0a::1", "2001:4860:4860::8888", "::ffff:51.77.10.4"] {
            assert!(is_public(ip.parse().unwrap()), "{ip}");
        }
        for ip in [
            "0.0.0.0", "10.1.2.3", "100.64.0.1", "127.0.0.1", "169.254.169.254", "172.16.0.1", "192.0.0.8", "192.168.1.1", "198.18.0.1", "203.0.113.7", "224.0.0.1", "255.255.255.255", "::",
            "::1", "fe80::1", "fd00::1", "ff02::1", "2001:db8::1", "2001::1", "2002:7f00:1::", "::ffff:127.0.0.1", "::ffff:192.168.1.1", "64:ff9b::7f00:1",
        ] {
            assert!(!is_public(ip.parse().unwrap()), "{ip}");
        }
    }
}
