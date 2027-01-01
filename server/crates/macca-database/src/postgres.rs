//! PostgreSQL, sur une connexion. Le client est asynchrone : chaque fil a sa petite boucle, qui ne tourne que pendant une demande.

use std::collections::HashMap;
use std::future::Future;
use std::pin::Pin;
use std::str::FromStr;
use std::sync::Arc;
use std::task::{Context, Poll};
use std::time::Duration;

use futures_util::TryStreamExt;
use macca_resources::database::{Answer, Cell, Step};
use tokio::io::{AsyncRead, AsyncWrite, ReadBuf};
use tokio_postgres::config::{Host, SslMode};
use tokio_postgres::error::SqlState;
use tokio_postgres::tls::{ChannelBinding, MakeTlsConnect, NoTls, TlsConnect, TlsStream};
use tokio_postgres::types::private::BytesMut;
use tokio_postgres::types::{Format, FromSql, IsNull, Kind, ToSql, Type};
use tokio_postgres::{Client, Config, Error, SimpleQueryMessage, Socket, Statement};
use tokio_rustls::rustls::client::WebPkiServerVerifier;
use tokio_rustls::rustls::client::danger::{HandshakeSignatureValid, ServerCertVerified, ServerCertVerifier};
use tokio_rustls::rustls::crypto::{CryptoProvider, ring, verify_tls12_signature, verify_tls13_signature};
use tokio_rustls::rustls::pki_types::{CertificateDer, ServerName, UnixTime};
use tokio_rustls::rustls::{ClientConfig, DigitallySignedStruct, RootCertStore, SignatureScheme};

use crate::shared::{CONNECT, Driver, Encryption, Failure, Read, Trouble, decimal, plain};
use crate::{ANSWER_MAX, LIMIT, count, sql};

/// La base arrête elle-même une requête à [`LIMIT`] ; sans réponse ce temps après, elle est tenue pour perdue.
const GRACE: Duration = Duration::from_secs(5);
/// Les requêtes gardées préparées, par connexion.
const KNOWN_MAX: usize = 256;

#[derive(Clone)]
pub struct Opts {
    config: Config,
    tls: Option<Arc<ClientConfig>>,
}

/// `rest` : l'adresse sans son genre ni ses options.
pub fn read(rest: &str, encryption: Encryption) -> Result<Read<Opts>, &'static str> {
    let mut config = Config::from_str(&format!("postgresql://{rest}")).map_err(|_| "address_shape")?;
    let [Host::Tcp(host)] = config.get_hosts() else { return Err("address_shape") };
    let host = host.clone();
    if config.get_user().is_none_or(str::is_empty) {
        return Err("address_shape");
    }
    let base = config.get_dbname().filter(|n| !n.is_empty()).ok_or("address_name")?.to_owned();
    let port = config.get_ports().first().copied().unwrap_or(5432);
    let password = config.get_password().map(|p| String::from_utf8_lossy(p).into_owned());
    config
        .application_name("macca-server")
        .connect_timeout(CONNECT)
        .keepalives_idle(Duration::from_secs(30))
        .ssl_mode(if encryption == Encryption::None { SslMode::Disable } else { SslMode::Require });
    let tls = (encryption != Encryption::None).then(|| Arc::new(client(encryption)));
    Ok(Read { opts: Opts { config, tls }, host, port, base, password })
}

pub struct Link {
    runtime: tokio::runtime::Runtime,
    client: Client,
    known: HashMap<String, Statement>,
}

pub fn open(opts: &Opts) -> Result<(Link, String), Trouble> {
    let runtime = tokio::runtime::Builder::new_current_thread().enable_all().build().map_err(|e| Trouble::Other(e.to_string()))?;
    let connecting = async {
        match &opts.tls {
            Some(tls) => {
                let (client, connection) = opts.config.connect(Encrypted(tls.clone())).await?;
                tokio::spawn(connection);
                Ok(client)
            }
            None => {
                let (client, connection) = opts.config.connect(NoTls).await?;
                tokio::spawn(connection);
                Ok::<_, Error>(client)
            }
        }
    };
    // L'adresse, le chiffrement et le mot de passe : chacun a pu prendre du temps.
    let client = runtime.block_on(async { tokio::time::timeout(2 * CONNECT, connecting).await });
    let client = client.map_err(|_| Trouble::Silent(2 * CONNECT.as_secs()))?.map_err(|e| Trouble::from(&e))?;
    let link = Link { runtime, client, known: HashMap::new() };
    // Les heures avec fuseau se lisent en temps universel, quel que soit le réglage de la base.
    link.wait(true, |c| async move { c.batch_execute(&format!("SET statement_timeout = {}; SET TIME ZONE 'UTC'", LIMIT.as_millis())).await }).map_err(trouble)?;
    let said = link.wait(true, |c| async move { c.simple_query("SHOW server_version").await }).map_err(trouble)?;
    let version = said.iter().find_map(|m| if let SimpleQueryMessage::Row(r) = m { r.get(0) } else { None }).unwrap_or_default();
    let version = format!("PostgreSQL {version}");
    Ok((link, version))
}

fn trouble(f: Failure) -> Trouble {
    match f {
        Failure::Before(t) | Failure::Unknown(t) => t,
        Failure::Said(e) | Failure::Again(e) => Trouble::Other(e),
    }
}

impl From<&Error> for Trouble {
    fn from(e: &Error) -> Trouble {
        if let Some(e) = e.as_db_error() {
            return match e.code() {
                c if *c == SqlState::INVALID_PASSWORD || *c == SqlState::INVALID_AUTHORIZATION_SPECIFICATION => Trouble::User,
                c if *c == SqlState::INVALID_CATALOG_NAME || *c == SqlState::INSUFFICIENT_PRIVILEGE => Trouble::Name,
                c if c.code().starts_with("57P") => Trouble::NotYet(format!("{} ({})", e.message(), c.code())),
                c => Trouble::Other(format!("{} ({})", e.message(), c.code())),
            };
        }
        let mut cause = std::error::Error::source(e);
        while let Some(c) = cause {
            if let Some(io) = c.downcast_ref::<std::io::Error>() {
                return match io.kind() {
                    std::io::ErrorKind::ConnectionRefused => Trouble::Closed,
                    std::io::ErrorKind::TimedOut => Trouble::Silent(CONNECT.as_secs()),
                    // Un certificat refusé arrive ainsi : une erreur du réseau qui en porte une autre.
                    std::io::ErrorKind::InvalidData | std::io::ErrorKind::UnexpectedEof => Trouble::Lost,
                    _ => Trouble::NotYet(io.to_string()),
                };
            }
            cause = c.source();
        }
        Trouble::Lost
    }
}

/// `safe` : la refaire ne change rien, ou rien n'est encore gardé.
fn failure(e: &Error, safe: bool) -> Failure {
    let lost = |t| if safe { Failure::Before(t) } else { Failure::Unknown(t) };
    let Some(said) = e.as_db_error() else { return lost(Trouble::from(e)) };
    let text = format!("{} ({})", said.message(), said.code().code());
    match said.code() {
        c if *c == SqlState::T_R_DEADLOCK_DETECTED || *c == SqlState::T_R_SERIALIZATION_FAILURE => Failure::Again(text),
        // Une table changée depuis que la requête est préparée.
        c if *c == SqlState::FEATURE_NOT_SUPPORTED && said.message().contains("cached plan") => Failure::Again(text),
        // La base s'arrête, ou coupe cette connexion.
        c if c.code().starts_with("57P") => lost(Trouble::NotYet(text)),
        _ => Failure::Said(text),
    }
}

impl Link {
    /// Attend la base, [`LIMIT`] et un peu plus.
    fn wait<'a, T, F: Future<Output = Result<T, Error>>>(&'a self, safe: bool, f: impl FnOnce(&'a Client) -> F) -> Result<T, Failure> {
        let done = self.runtime.block_on(async { tokio::time::timeout(LIMIT + GRACE, f(&self.client)).await });
        match done {
            Ok(Ok(value)) => Ok(value),
            Ok(Err(e)) => Err(failure(&e, safe)),
            Err(_) => Err(if safe { Failure::Before(Trouble::Silent(LIMIT.as_secs())) } else { Failure::Unknown(Trouble::Silent(LIMIT.as_secs())) }),
        }
    }

    /// La requête préparée, gardée pour la suivante.
    fn prepare(&mut self, s: &Step) -> Result<Statement, Failure> {
        let known = self.known.get(&s.sql).cloned();
        let ready = match known {
            Some(ready) => ready,
            None => {
                let text = sql::numbered(&s.sql);
                let ready = self.wait(true, |c| async move { c.prepare(&text).await })?;
                if self.known.len() >= KNOWN_MAX {
                    self.known.clear();
                }
                self.known.insert(s.sql.clone(), ready.clone());
                ready
            }
        };
        count(ready.params().len(), s.values.len()).map_err(Failure::Said)?;
        Ok(ready)
    }

    /// Les lignes rendues, et le nombre de lignes touchées.
    fn ask(&mut self, s: &Step) -> Result<(Statement, Vec<Vec<Cell>>, u64), Failure> {
        let ready = self.prepare(s)?;
        let safe = sql::reads(&s.sql);
        let asked = self.wait(safe, |c| {
            let ready = ready.clone();
            async move {
                let mut stream = std::pin::pin!(c.query_raw(&ready, s.values.iter().map(Sent)).await?);
                let (mut rows, mut size) = (Vec::new(), 0);
                while let Some(row) = stream.try_next().await? {
                    let mut cells = Vec::with_capacity(row.len());
                    for (k, column) in row.columns().iter().enumerate() {
                        match row.try_get::<_, Got>(k) {
                            Ok(got) => cells.push(got.0),
                            Err(_) => return Ok(Err(format!("{}: the type {} has no equal in Lua, ask for it as text ({0}::text)", column.name(), column.type_()))),
                        }
                    }
                    size += cells.iter().map(|c| 16 + if let Cell::Text(t) = c { t.len() } else { 0 }).sum::<usize>();
                    if size > ANSWER_MAX {
                        return Ok(Err(format!("the answer is over {} MB: ask for fewer rows (LIMIT)", ANSWER_MAX >> 20)));
                    }
                    rows.push(cells);
                }
                Ok(Ok((rows, stream.rows_affected().unwrap_or(0))))
            }
        });
        match asked {
            Ok(Ok((rows, touched))) => Ok((ready, rows, touched)),
            Ok(Err(e)) => Err(Failure::Said(e)),
            Err(f) => {
                if matches!(f, Failure::Again(_)) {
                    self.known.clear();
                }
                Err(f)
            }
        }
    }
}

impl Driver for Link {
    fn alive(&mut self) -> bool {
        !self.client.is_closed() && self.wait(true, |c| c.check_connection()).is_ok()
    }

    fn rows(&mut self, s: &Step) -> Result<Answer, Failure> {
        let (ready, rows, _) = self.ask(s)?;
        Ok(Answer::Rows { columns: ready.columns().iter().map(|c| c.name().to_owned()).collect(), rows })
    }

    /// PostgreSQL ne dit pas le numéro donné à une ligne : il vient de `RETURNING id`, la première valeur rendue.
    fn execute(&mut self, s: &Step) -> Result<(u64, Option<i64>), Failure> {
        let (_, rows, touched) = self.ask(s)?;
        if !sql::writes_rows(&s.sql) {
            return Ok((0, None));
        }
        let inserts = matches!(sql::first_word(&s.sql).as_str(), "INSERT" | "WITH");
        Ok((touched, rows.first().and_then(|r| r.first()).and_then(|c| if let Cell::Integer(n) = c { Some(*n) } else { None }).filter(|_| inserts)))
    }

    fn order(&mut self, order: &str, safe: bool) -> Result<(), Failure> {
        let order = order.to_owned();
        self.wait(safe, |c| async move { c.batch_execute(&order).await })
    }
}

/// Une valeur envoyée, en texte : PostgreSQL la lit selon le genre qu'il attend, comme dans une requête écrite à la main.
#[derive(Debug)]
struct Sent<'a>(&'a Cell);

impl ToSql for Sent<'_> {
    fn to_sql(&self, kind: &Type, out: &mut BytesMut) -> Result<IsNull, Box<dyn std::error::Error + Sync + Send>> {
        let number = matches!(*kind, Type::INT2 | Type::INT4 | Type::INT8 | Type::FLOAT4 | Type::FLOAT8 | Type::NUMERIC);
        match self.0 {
            Cell::Null => return Ok(IsNull::Yes),
            // Une colonne de nombres reçoit un vrai ou faux, et l'inverse, comme dans MariaDB et SQLite.
            Cell::Boolean(b) if number => out.extend_from_slice(if *b { b"1" } else { b"0" }),
            Cell::Boolean(b) => out.extend_from_slice(if *b { b"true" } else { b"false" }),
            Cell::Integer(n) if *kind == Type::BOOL => out.extend_from_slice(if *n != 0 { b"true" } else { b"false" }),
            Cell::Integer(n) => out.extend_from_slice(n.to_string().as_bytes()),
            // 1.0 en Lua, pour une colonne d'entiers.
            Cell::Float(n) if n.fract() == 0.0 && n.abs() < 9e15 => out.extend_from_slice(format!("{n:.0}").as_bytes()),
            Cell::Float(n) => out.extend_from_slice(n.to_string().as_bytes()),
            Cell::Text(b) if *kind == Type::BYTEA => {
                out.extend_from_slice(b"\\x");
                for byte in b {
                    out.extend_from_slice(format!("{byte:02x}").as_bytes());
                }
            }
            Cell::Text(b) => out.extend_from_slice(b),
        }
        Ok(IsNull::No)
    }

    fn accepts(_: &Type) -> bool {
        true
    }

    fn encode_format(&self, _: &Type) -> Format {
        Format::Text
    }

    tokio_postgres::types::to_sql_checked!();
}

/// Une valeur lue, telle que PostgreSQL la range.
struct Got(Cell);

impl<'a> FromSql<'a> for Got {
    fn from_sql(kind: &Type, raw: &'a [u8]) -> Result<Got, Box<dyn std::error::Error + Sync + Send>> {
        cell(kind, raw).map(Got).ok_or_else(|| "no equal in Lua".into())
    }

    fn from_sql_null(_: &Type) -> Result<Got, Box<dyn std::error::Error + Sync + Send>> {
        Ok(Got(Cell::Null))
    }

    fn accepts(_: &Type) -> bool {
        true
    }
}

fn cell(kind: &Type, raw: &[u8]) -> Option<Cell> {
    match kind.kind() {
        Kind::Domain(under) => return cell(under, raw),
        Kind::Enum(_) => return Some(Cell::Text(raw.to_vec())),
        _ => {}
    }
    let text = |t: String| Some(Cell::Text(t.into_bytes()));
    match *kind {
        Type::BOOL => Some(Cell::Boolean(*raw.first()? != 0)),
        Type::INT2 => Some(Cell::Integer(i16::from_be_bytes(raw.try_into().ok()?).into())),
        Type::INT4 => Some(Cell::Integer(i32::from_be_bytes(raw.try_into().ok()?).into())),
        Type::INT8 => Some(Cell::Integer(i64::from_be_bytes(raw.try_into().ok()?))),
        Type::OID => Some(Cell::Integer(u32::from_be_bytes(raw.try_into().ok()?).into())),
        Type::FLOAT4 => Some(Cell::Float(plain(f32::from_be_bytes(raw.try_into().ok()?)))),
        Type::FLOAT8 => Some(Cell::Float(f64::from_be_bytes(raw.try_into().ok()?))),
        Type::NUMERIC => numeric(raw).map(|n| decimal(n.into_bytes())),
        Type::TEXT | Type::VARCHAR | Type::BPCHAR | Type::NAME | Type::CHAR | Type::UNKNOWN | Type::JSON | Type::XML | Type::BYTEA => Some(Cell::Text(raw.to_vec())),
        // Un octet de version, puis le texte.
        Type::JSONB => Some(Cell::Text(raw.get(1..)?.to_vec())),
        Type::UUID => {
            let h: String = raw.iter().map(|b| format!("{b:02x}")).collect();
            text(format!("{}-{}-{}-{}-{}", h.get(..8)?, h.get(8..12)?, h.get(12..16)?, h.get(16..20)?, h.get(20..)?))
        }
        Type::DATE => text(day(i32::from_be_bytes(raw.try_into().ok()?).into())),
        Type::TIME => text(clock(i64::from_be_bytes(raw.try_into().ok()?))),
        Type::TIMESTAMP | Type::TIMESTAMPTZ => text(match i64::from_be_bytes(raw.try_into().ok()?) {
            i64::MAX => "infinity".to_owned(),
            i64::MIN => "-infinity".to_owned(),
            t => format!("{} {}", day(t.div_euclid(DAY)), clock(t.rem_euclid(DAY))),
        }),
        // Ce que rend une fonction qui ne rend rien.
        Type::VOID => Some(Cell::Null),
        _ => None,
    }
}

/// Un jour, en millionièmes de seconde.
const DAY: i64 = 86_400_000_000;

/// L'heure, avec ses millionièmes s'il y en a.
fn clock(t: i64) -> String {
    let (s, u) = (t / 1_000_000, t % 1_000_000);
    let whole = format!("{:02}:{:02}:{:02}", s / 3600, s / 60 % 60, s % 60);
    if u == 0 { whole } else { format!("{whole}.{u:06}") }
}

/// Une date, depuis le nombre de jours après le 1er janvier 2000.
fn day(days: i64) -> String {
    // Des années qui commencent en mars : le 29 février tombe à la fin (0000-03-01 est le jour 0).
    let z = days + 730_425;
    let era = z.div_euclid(146_097);
    let d = z.rem_euclid(146_097);
    let y = (d - d / 1460 + d / 36_524 - d / 146_096) / 365;
    let of_year = d - (365 * y + y / 4 - y / 100);
    let m = (5 * of_year + 2) / 153;
    let (month, dom) = (if m < 10 { m + 3 } else { m - 9 }, of_year - (153 * m + 2) / 5 + 1);
    format!("{:04}-{month:02}-{dom:02}", y + era * 400 + i64::from(month <= 2))
}

/// Un nombre exact : des tranches de quatre chiffres, la place de la première, le signe, et les chiffres après la virgule à montrer.
fn numeric(raw: &[u8]) -> Option<String> {
    let word = |k: usize| raw.get(2 * k..2 * k + 2).map(|b| i16::from_be_bytes([b[0], b[1]]));
    let (count, weight, sign, shown) = (word(0)? as usize, i32::from(word(1)?), word(2)? as u16, word(3)? as usize);
    let sign = match sign {
        0 => "",
        0x4000 => "-",
        0xd000 => return Some("Infinity".to_owned()),
        0xf000 => return Some("-Infinity".to_owned()),
        _ => return Some("NaN".to_owned()),
    };
    let group = |place: i32| usize::try_from(weight - place).ok().filter(|k| *k < count).and_then(|k| word(4 + k)).unwrap_or(0);
    let mut out: String = (0..=weight.max(0)).rev().map(|p| format!("{:04}", group(p))).collect();
    let zeros = out.bytes().take_while(|b| *b == b'0').count().min(out.len() - 1);
    out.drain(..zeros);
    if shown > 0 {
        let after: String = (1..=shown.div_ceil(4)).map(|k| format!("{:04}", group(-(k as i32)))).collect();
        out = format!("{out}.{}", &after[..shown]);
    }
    Some(format!("{sign}{out}"))
}

/// Le chiffrement, par rustls et ring, comme le réseau de Macca.
struct Encrypted(Arc<ClientConfig>);

struct Handshake(Arc<ClientConfig>, ServerName<'static>);

struct Ciphered(tokio_rustls::client::TlsStream<Socket>);

impl MakeTlsConnect<Socket> for Encrypted {
    type Stream = Ciphered;
    type TlsConnect = Handshake;
    type Error = tokio_rustls::rustls::pki_types::InvalidDnsNameError;

    fn make_tls_connect(&mut self, host: &str) -> Result<Handshake, Self::Error> {
        Ok(Handshake(self.0.clone(), ServerName::try_from(host.to_owned())?))
    }
}

impl TlsConnect<Socket> for Handshake {
    type Stream = Ciphered;
    type Error = std::io::Error;
    type Future = Pin<Box<dyn Future<Output = std::io::Result<Ciphered>> + Send>>;

    fn connect(self, stream: Socket) -> Self::Future {
        Box::pin(async move { tokio_rustls::TlsConnector::from(self.0).connect(self.1, stream).await.map(Ciphered) })
    }
}

impl TlsStream for Ciphered {
    fn channel_binding(&self) -> ChannelBinding {
        ChannelBinding::none()
    }
}

impl AsyncRead for Ciphered {
    fn poll_read(mut self: Pin<&mut Self>, cx: &mut Context<'_>, buf: &mut ReadBuf<'_>) -> Poll<std::io::Result<()>> {
        Pin::new(&mut self.0).poll_read(cx, buf)
    }
}

impl AsyncWrite for Ciphered {
    fn poll_write(mut self: Pin<&mut Self>, cx: &mut Context<'_>, buf: &[u8]) -> Poll<std::io::Result<usize>> {
        Pin::new(&mut self.0).poll_write(cx, buf)
    }

    fn poll_flush(mut self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<std::io::Result<()>> {
        Pin::new(&mut self.0).poll_flush(cx)
    }

    fn poll_shutdown(mut self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<std::io::Result<()>> {
        Pin::new(&mut self.0).poll_shutdown(cx)
    }
}

fn client(encryption: Encryption) -> ClientConfig {
    #[allow(deprecated)] // sans échange post-quantique, comme notre réseau
    let provider = Arc::new(ring::default_provider());
    let mut roots = RootCertStore::empty();
    roots.extend(webpki_roots::TLS_SERVER_ROOTS.iter().cloned());
    let builder = ClientConfig::builder_with_provider(provider.clone()).with_safe_default_protocol_versions().expect("ring connaît TLS 1.2 et 1.3");
    match encryption {
        Encryption::Unverified => builder.dangerous().with_custom_certificate_verifier(Arc::new(AnyCertificate(provider))),
        _ => builder.with_webpki_verifier(
            WebPkiServerVerifier::builder_with_provider(Arc::new(roots), provider).build().expect("les racines publiques sont là"),
        ),
    }
    .with_no_client_auth()
}

/// `?ssl=unverified` : le certificat de l'exploitant est pris tel quel ; ce qu'il signe est vérifié quand même.
#[derive(Debug)]
struct AnyCertificate(Arc<CryptoProvider>);

impl ServerCertVerifier for AnyCertificate {
    fn verify_server_cert(
        &self,
        _: &CertificateDer<'_>,
        _: &[CertificateDer<'_>],
        _: &ServerName<'_>,
        _: &[u8],
        _: UnixTime,
    ) -> Result<ServerCertVerified, tokio_rustls::rustls::Error> {
        Ok(ServerCertVerified::assertion())
    }

    fn verify_tls12_signature(
        &self,
        message: &[u8],
        cert: &CertificateDer<'_>,
        dss: &DigitallySignedStruct,
    ) -> Result<HandshakeSignatureValid, tokio_rustls::rustls::Error> {
        verify_tls12_signature(message, cert, dss, &self.0.signature_verification_algorithms)
    }

    fn verify_tls13_signature(
        &self,
        message: &[u8],
        cert: &CertificateDer<'_>,
        dss: &DigitallySignedStruct,
    ) -> Result<HandshakeSignatureValid, tokio_rustls::rustls::Error> {
        verify_tls13_signature(message, cert, dss, &self.0.signature_verification_algorithms)
    }

    fn supported_verify_schemes(&self) -> Vec<SignatureScheme> {
        self.0.signature_verification_algorithms.supported_schemes()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn days_and_hours_are_those_of_the_calendar() {
        for (days, seen) in [(0, "2000-01-01"), (59, "2000-02-29"), (60, "2000-03-01"), (-1, "1999-12-31"), (9851, "2026-12-21"), (-36_524, "1900-01-01"), (36_584, "2100-03-01")] {
            assert_eq!(day(days), seen);
        }
        assert_eq!((clock(0).as_str(), clock(62_096_000_050).as_str()), ("00:00:00", "17:14:56.000050"));
    }

    #[test]
    fn an_exact_number_keeps_all_its_digits() {
        let raw = |words: &[i32]| words.iter().flat_map(|w| (*w as u16).to_be_bytes()).collect::<Vec<u8>>();
        for (words, seen) in [
            (&[0, 0, 0, 0][..], "0"),
            (&[0, 0, 0, 2], "0.00"),
            (&[2, 1, 0, 0, 1, 5000], "15000"),
            (&[1, 1, 0, 0, 3], "30000"),
            (&[2, 0, 0x4000, 2, 12, 5000], "-12.50"),
            (&[1, -1, 0, 4, 5], "0.0005"),
            (&[1, -2, 0, 8, 1234], "0.00001234"),
            (&[0, 0, 0xc000, 0], "NaN"),
        ] {
            assert_eq!(numeric(&raw(words)).as_deref(), Some(seen));
        }
    }
}
