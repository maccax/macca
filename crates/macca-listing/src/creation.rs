//! La fiche d'une création (`docs/scripting/signing.md`) : qui l'a faite, quelle édition c'est, et l'empreinte de chacun de ses fichiers, signées par la clé de son auteur.
use serde::{Deserialize, Serialize};

use crate::announcement::line;
use crate::envelope::{Broken, Purpose, from_hex, open_any};
use crate::succession::Trust;

/// Dans le dossier de la ressource.
pub const SHEET_FILE: &str = "creation.json";
/// Une fiche plus lourde, ou qui nomme plus de fichiers, n'est pas lue.
pub const SHEET_MAX: usize = 8 << 20;
pub const SHEET_FILES: usize = 16_384;

/// Un champ inconnu est ignoré, un champ absent prend sa valeur par défaut.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Sheet {
    pub format: u32,
    /// Tiré à la première signature, ne change plus : le nom d'une ressource, lui, se change et se copie. 32 chiffres hexadécimaux.
    pub id: String,
    pub name: String,
    pub version: String,
    pub author: String,
    /// L'édition : elle ne fait que monter.
    pub number: u64,
    /// Ce que l'auteur permet, en clair.
    pub terms: String,
    pub files: Vec<SheetFile>,
    /// Les actes de la clé de l'auteur, comme ceux d'un serveur : une clé volée ne lui prend pas ses créations.
    pub succession: Vec<String>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct SheetFile {
    /// Relatif au dossier, séparé par `/`.
    pub path: String,
    pub hash: String,
    /// Fait pour être réglé par l'exploitant (`editable_files`).
    #[serde(skip_serializing_if = "is_false")]
    pub editable: bool,
}

#[allow(clippy::trivially_copy_pass_by_ref)]
fn is_false(b: &bool) -> bool {
    !*b
}

impl Sheet {
    /// Ouvre une fiche ; rend aussi la clé qui l'a signée. Ses textes tiennent sur une ligne : ils vont à la console.
    pub fn open(envelope: &[u8]) -> Result<([u8; 32], Sheet), Broken> {
        if envelope.len() > SHEET_MAX {
            return Err(Broken::Unreadable);
        }
        let (key, mut sheet) = open_any::<Sheet>(Purpose::Creation, envelope)?;
        // Un chemin de la fiche se montre dans la console : ni retour à la ligne, ni couleur, ni sortie du dossier.
        let plain = |f: &SheetFile| f.path.len() <= 512 && !f.path.contains(['\\', ':']) && !f.path.chars().any(char::is_control) && f.path.split('/').all(|s| !s.is_empty() && s != "." && s != "..");
        if from_hex::<16>(&sheet.id).is_none() || sheet.files.len() > SHEET_FILES || !sheet.files.iter().all(plain) {
            return Err(Broken::Unreadable);
        }
        for (text, max) in [(&mut sheet.name, 128), (&mut sheet.version, 64), (&mut sheet.author, 64), (&mut sheet.terms, 512)] {
            *text = line(text, max);
        }
        Ok((key, sheet))
    }

    /// La clé de l'auteur et celle de secours qui la nomme ; sans actes, ou avec ceux d'une autre clé, la signature seule.
    pub fn trust(&self, key: [u8; 32]) -> Trust {
        Trust::told_by(&self.succession).filter(|t| t.key == key).unwrap_or(Trust { key, recovery: [0; 32], number: 0 })
    }
}
