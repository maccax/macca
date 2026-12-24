//! The language of the texts shown to people (`locales/*.json`). English unless another language is asked for, by the
//! program, by the launcher of the player, by `MACCA_MENU_LANGUAGE`, or by the system.
use std::fmt::Display;
use std::sync::OnceLock;

/// The environment variable that chooses the language (`en`, `fr`…); `auto` follows the system.
pub const LANGUAGE: &str = "MACCA_MENU_LANGUAGE";
/// The language chosen in the launcher, which gives it to the game; it comes before [`LANGUAGE`].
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
        choose(explicit, given().or(variable.as_deref()), &system_languages())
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

/// Of the system, the first language our texts have; of a request, that one or English.
fn choose(explicit: Option<&str>, variable: Option<&str>, system: &[String]) -> &'static Language {
    let asked = [explicit, variable].into_iter().flatten().map(str::trim).find(|w| !w.is_empty());
    let found = match asked {
        Some(w) if !w.eq_ignore_ascii_case("auto") => matching(w),
        _ => system.iter().find_map(|w| matching(w)),
    };
    found.unwrap_or(&LANGUAGES[0])
}

/// The languages Windows shows itself in, the preferred one first. Not the one of its dates and numbers: people read Windows in
/// one language and live in the country of another.
#[cfg(windows)]
fn system_languages() -> Vec<String> {
    #[link(name = "kernel32")]
    unsafe extern "system" {
        fn GetUserPreferredUILanguages(flags: u32, count: *mut u32, names: *mut u16, length: *mut u32) -> i32;
    }
    const BY_NAME: u32 = 8; // MUI_LANGUAGE_NAME
    let (mut count, mut names, mut length) = (0u32, [0u16; 512], 512u32);
    // SAFETY: the length given is the one of the buffer. When it is too short, the call fails and writes nothing.
    if unsafe { GetUserPreferredUILanguages(BY_NAME, &mut count, names.as_mut_ptr(), &mut length) } == 0 {
        return Vec::new();
    }
    // Names one after the other, each closed by a zero.
    names[..length as usize].split(|&c| c == 0).filter(|n| !n.is_empty()).map(String::from_utf16_lossy).collect()
}

#[cfg(not(windows))]
fn system_languages() -> Vec<String> {
    ["LC_ALL", "LC_MESSAGES", "LANG"].iter().find_map(|v| std::env::var(v).ok().filter(|s| !s.is_empty())).into_iter().collect()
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

/// The text of a key in every language we have: for the tests that measure the room it takes.
pub fn in_every_language(key: &str) -> impl Iterator<Item = &'static str> {
    LANGUAGES.iter().filter_map(move |l| (l.text)(key))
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

    fn system(tags: &[&str]) -> Vec<String> {
        tags.iter().map(|t| (*t).to_owned()).collect()
    }

    #[test]
    fn english_by_default() {
        assert_eq!(choose(None, None, &[]).tag, "en");
        assert_eq!(choose(None, None, &system(&["ja-JP"])).tag, "en");
        assert_eq!(choose(Some("xx"), None, &system(&["fr-FR"])).tag, "en");
    }

    #[test]
    fn the_program_then_the_variable_then_the_system() {
        assert_eq!(choose(Some("fr"), Some("en"), &[]).tag, "fr");
        assert_eq!(choose(Some(" "), Some("fr_CA.UTF-8"), &system(&["en-US"])).tag, "fr");
        assert_eq!(choose(None, Some("auto"), &system(&["fr-BE"])).tag, "fr");
        // Windows in Japanese, then in French: the French we have, before English.
        assert_eq!(choose(None, None, &system(&["ja-JP", "fr-FR", "en-US"])).tag, "fr");
    }

    #[test]
    fn windows_says_its_languages() {
        let all = system_languages();
        assert!(!cfg!(windows) || !all.is_empty() && all.iter().all(|t| code(t).is_some()), "{all:?}");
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
