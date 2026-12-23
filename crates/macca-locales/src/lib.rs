//! The language of the texts shown to people (`locales/*.json`). English unless another language is asked for, by the
//! program, by the launcher of the player, by `MACCA_MENU_LANGUAGE`, or by the system.
use std::fmt::Display;
use std::sync::OnceLock;

/// The environment variable that chooses the language (`en`, `fr`…); `auto` follows the system.
pub const LANGUAGE: &str = "MACCA_MENU_LANGUAGE";
/// The language chosen in the launcher, which gives it to the game (`docs/contracts/launch.md`); it comes before [`LANGUAGE`].
pub const PLAYER_LANGUAGE: &str = "MACCA_LANGUAGE";

struct Language {
    tag: &'static str,
    name: &'static str,
    /// Its tag and aliases, in lower case.
    tags: &'static [&'static str],
    text: fn(&str) -> Option<&'static str>,
}

include!(concat!(env!("OUT_DIR"), "/languages.rs"));

static CHOSEN: OnceLock<&Language> = OnceLock::new();

/// The language for `wanted` (`fr_FR.UTF-8`, `fr-CA`, `fr`): the exact tag first, then without its last part.
fn matching(wanted: &str) -> Option<&'static Language> {
    let plain = wanted.split(['.', '@']).next()?.trim().replace('_', "-").to_lowercase();
    let mut parts: Vec<&str> = plain.split('-').collect();
    while !parts.is_empty() {
        let tag = parts.join("-");
        if let Some(found) = LANGUAGES.iter().find(|l| l.tags.contains(&tag.as_str())) {
            return Some(found);
        }
        parts.pop();
    }
    None
}

/// Chooses the language once, at startup; later calls change nothing.
pub fn initialize(explicit: Option<&str>) {
    CHOSEN.get_or_init(|| {
        let variable = std::env::var(LANGUAGE).ok();
        choose(explicit, given().or(variable.as_deref()), system_language().as_deref())
    });
}

/// The code the launcher gives, if it reads as one.
fn given() -> Option<&'static str> {
    static GIVEN: OnceLock<Option<String>> = OnceLock::new();
    GIVEN.get_or_init(|| std::env::var(PLAYER_LANGUAGE).ok().as_deref().and_then(code).map(str::to_owned)).as_deref()
}

/// `fr`, `zh-Hans`: letters, digits and dashes, a few of them.
fn code(tag: &str) -> Option<&str> {
    let tag = tag.trim();
    ((2..=16).contains(&tag.len()) && tag.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-')).then_some(tag)
}

fn choose(explicit: Option<&str>, variable: Option<&str>, system: Option<&str>) -> &'static Language {
    let asked = [explicit, variable].into_iter().flatten().map(str::trim).find(|w| !w.is_empty());
    let wanted = match asked {
        Some(w) if !w.eq_ignore_ascii_case("auto") => Some(w),
        _ => system,
    };
    wanted.and_then(matching).unwrap_or(&LANGUAGES[0])
}

#[cfg(windows)]
fn system_language() -> Option<String> {
    #[link(name = "kernel32")]
    unsafe extern "system" {
        fn GetUserDefaultLocaleName(name: *mut u16, length: i32) -> i32;
    }
    let mut name = [0u16; 85]; // LOCALE_NAME_MAX_LENGTH
    // SAFETY: the buffer holds the length given.
    let written = unsafe { GetUserDefaultLocaleName(name.as_mut_ptr(), name.len() as i32) };
    // The length written counts the final zero.
    (written > 1).then(|| String::from_utf16_lossy(&name[..written as usize - 1]))
}

#[cfg(not(windows))]
fn system_language() -> Option<String> {
    ["LC_ALL", "LC_MESSAGES", "LANG"].iter().find_map(|v| std::env::var(v).ok().filter(|s| !s.is_empty()))
}

/// The languages there are: tag and name.
pub fn languages() -> impl Iterator<Item = (&'static str, &'static str)> {
    LANGUAGES.iter().map(|l| (l.tag, l.name))
}

/// The tag of the chosen language (`fr`, `en`...), once `initialize` has run.
pub fn selected_tag() -> Option<&'static str> {
    CHOSEN.get().map(|l| l.tag)
}

/// The language of the player, even one our texts do not have (`de`); without a launcher, the one of our texts.
pub fn player_language() -> &'static str {
    given().or_else(selected_tag).unwrap_or("en")
}

/// The text of a key, in the chosen language, else in English.
pub fn lookup(key: &str) -> Option<&'static str> {
    CHOSEN.get().and_then(|l| (l.text)(key)).or_else(|| (LANGUAGES[0].text)(key))
}

/// The text of a key; a key nobody wrote shows itself.
pub fn text(key: &str) -> &str {
    lookup(key).unwrap_or(key)
}

/// The text of a key with its values: `{0}` is the first one. Braces that name no value stay as written.
pub fn format(key: &str, values: &[&dyn Display]) -> String {
    fill(text(key), values)
}

/// A text of the server's console, `macca.server.<key>`, with its values.
pub fn say(key: &str, values: &[&dyn Display]) -> String {
    format(&format!("macca.server.{key}"), values)
}

fn fill(text: &str, values: &[&dyn Display]) -> String {
    let mut out = String::new();
    for (rank, piece) in text.split('{').enumerate() {
        if rank == 0 {
            out += piece;
            continue;
        }
        let value = piece.find('}').and_then(|end| Some((end, values.get(piece[..end].parse::<usize>().ok()?)?)));
        match value {
            Some((end, v)) => {
                out += &v.to_string();
                out += &piece[end + 1..];
            }
            None => {
                out.push('{');
                out += piece;
            }
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn english_by_default() {
        assert_eq!(choose(None, None, None).tag, "en");
        assert_eq!(choose(None, None, Some("ja-JP")).tag, "en");
        assert_eq!(choose(Some("xx"), None, Some("fr-FR")).tag, "en");
    }

    #[test]
    fn the_program_then_the_variable_then_the_system() {
        assert_eq!(choose(Some("fr"), Some("en"), None).tag, "fr");
        assert_eq!(choose(Some(" "), Some("fr_CA.UTF-8"), Some("en-US")).tag, "fr");
        assert_eq!(choose(None, Some("auto"), Some("fr-BE")).tag, "fr");
    }

    #[test]
    fn a_code_of_the_launcher_is_short_and_plain() {
        assert_eq!((code(" fr "), code("zh-Hans"), code("pt-BR")), (Some("fr"), Some("zh-Hans"), Some("pt-BR")));
        assert_eq!((code("f"), code("fr_FR"), code("a language that is too long"), code("")), (None, None, None, None));
    }

    #[test]
    fn values_take_their_place() {
        assert_eq!(fill("{0} of {1}, {0}", &[&1, &"two"]), "1 of two, 1");
        assert_eq!(fill("{2} {x} {} { end", &[&1]), "{2} {x} {} { end");
        assert_eq!(fill("plain", &[]), "plain");
    }

    #[test]
    fn each_language_has_a_name() {
        assert!(languages().all(|(tag, name)| !tag.is_empty() && !name.is_empty()));
    }
}
