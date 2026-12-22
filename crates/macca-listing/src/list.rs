//! Ce que l'annuaire donne au lanceur : la liste entière, et le serveur d'un code. Signés tous les deux : un cache peut les porter sans qu'on ait à
//! lui faire confiance.
use serde::{Deserialize, Serialize};

use crate::Code;

/// Un serveur de la liste. `key` et `addresses` sont prouvées : il a répondu là, avec cette clé. Le reste vient de son annonce, signée par elle.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Listed {
    #[serde(deserialize_with = "crate::code::lenient")]
    pub code: Option<Code>,
    pub key: String,
    /// À essayer dans cet ordre ; une seule aujourd'hui.
    pub addresses: Vec<String>,
    pub name: String,
    #[serde(skip_serializing_if = "String::is_empty")]
    pub description: String,
    #[serde(skip_serializing_if = "String::is_empty")]
    pub locale: String,
    #[serde(skip_serializing_if = "String::is_empty")]
    pub game_type: String,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub tags: Vec<String>,
    pub players: u32,
    pub slots: u32,
    #[serde(skip_serializing_if = "is_zero")]
    pub boosts: u32,
    #[serde(skip_serializing_if = "is_false")]
    pub verified: bool,
    #[serde(skip_serializing_if = "String::is_empty")]
    pub version: String,
    #[serde(skip_serializing_if = "String::is_empty")]
    pub game: String,
    pub resources: u32,
    pub download_bytes: u64,
    /// La première fois que l'annuaire l'a vu, en secondes UTC.
    pub since: u64,
    /// Les actes de ses clés, s'il en a changé : un lanceur qui connaît sa clé de secours suit la nouvelle, même si l'ancienne répond encore.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub succession: Vec<String>,
}

/// La liste entière.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct List {
    pub format: u32,
    pub directory: String,
    /// Ne fait que monter : le lanceur refuse une liste plus ancienne que la sienne.
    pub number: u64,
    /// Quand elle a été faite, en secondes UTC.
    pub time: u64,
    pub servers: Vec<Listed>,
}

/// Le serveur d'un code, listé ou non. `code` est celui qu'on a demandé : une réponse ne sert pas pour un autre.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Found {
    pub format: u32,
    pub directory: String,
    pub time: u64,
    #[serde(deserialize_with = "crate::code::lenient")]
    pub code: Option<Code>,
    pub key: String,
    pub addresses: Vec<String>,
    pub name: String,
    /// Comme dans la liste.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub succession: Vec<String>,
}

fn is_zero(n: &u32) -> bool {
    *n == 0
}

fn is_false(b: &bool) -> bool {
    !b
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_server_travels_light() {
        let s = Listed { code: Code::parse("k7m2xq"), key: "ab".repeat(32), addresses: vec!["51.77.10.4:30130".into()], name: "Sunset".into(), slots: 64, ..Listed::default() };
        let text = serde_json::to_string(&s).unwrap();
        assert!(!text.contains("description") && !text.contains("boosts") && text.contains("downloadBytes"), "{text}");
        assert_eq!(serde_json::from_str::<Listed>(&text).unwrap(), s);
        assert!(serde_json::from_str::<List>(r#"{"format":1,"number":7,"servers":[{"name":"A","new":true,"code":"k7m2xqé"}]}"#).is_ok_and(|l| l.servers[0].name == "A"));
    }
}
