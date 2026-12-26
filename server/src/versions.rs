//! La liste signée des versions (`crates/macca-versions`), relue au démarrage puis toutes les six heures : la version de ce serveur et celle
//! du jeu qu'il demande. Dépréciée : l'exploitant est prévenu, avec la date du retrait. Retirée : les nouveaux joueurs sont refusés, avec la
//! raison ; ceux qui jouent restent. Plus ancienne que la recommandée ou que la dernière sortie : la console le dit. Illisible (CDN en panne, pas d'Internet) : rien ne change.

use std::sync::{Arc, Mutex};
use std::time::Duration;

use macca_network::ServerMonitor;
use macca_versions::{Kind, List, Mark, Status};

use crate::texts;

const AGAIN: Duration = Duration::from_secs(6 * 3600);

/// Où en est la version de ce serveur : ce qu'elle est, et celle où aller, s'il y en a une.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Standing {
    pub mark: Option<Mark>,
    pub newer: Option<(Mark, String)>,
}

static STANDING: Mutex<Standing> = Mutex::new(Standing { mark: None, newer: None });

pub fn standing() -> Standing {
    STANDING.lock().unwrap_or_else(|e| e.into_inner()).clone()
}

/// Le dossier d'un miroir local : `file:///G:/…` sous Windows, `file:///mnt/…` sous Linux (la barre du début est celle du chemin).
fn local(base: &str) -> Option<std::path::PathBuf> {
    let rest = base.strip_prefix("file://")?;
    Some(std::path::PathBuf::from(if cfg!(windows) { rest.trim_start_matches('/') } else { rest }))
}

fn fetch() -> Result<List, String> {
    let base = std::env::var("MACCA_UPDATE_URL").unwrap_or_else(|_| macca_versions::CDN.to_owned());
    let raw = if let Some(dir) = local(&base) {
        let path = dir.join(macca_versions::PATH);
        std::fs::read(&path).map_err(|e| format!("{} : {e}", path.display()))?
    } else {
        let config = ureq::Agent::config_builder()
            .timeout_global(Some(Duration::from_secs(5)))
            .tls_config(ureq::tls::TlsConfig::builder().unversioned_rustls_crypto_provider(Arc::new(macca_network::crypto_provider())).build())
            .user_agent(concat!("Macca-Server/", env!("CARGO_PKG_VERSION")))
            .build();
        let agent: ureq::Agent = config.into();
        let url = format!("{}/{}", base.trim_end_matches('/'), macca_versions::PATH);
        let mut answer = agent.get(&url).call().map_err(|e| e.to_string())?;
        answer.body_mut().with_config().limit(macca_versions::MAX_BYTES).read_to_vec().map_err(|e| e.to_string())?
    };
    macca_versions::open(&raw, &macca_versions::PUBLIC_KEY)
}

/// Ce que la liste dit de ce serveur : les lignes du journal (avertissement ou erreur), et le refus des nouveaux joueurs s'il y en a un.
pub fn verdict(list: &List, server: &str, game: &str) -> (Vec<(bool, String)>, Option<String>) {
    let lang = macca_locales::selected_tag().unwrap_or("en");
    let (mut lines, mut refusal) = (Vec::new(), None);
    for (kind, version) in [(Kind::Server, server), (Kind::Game, game)] {
        match list.status(kind, version) {
            Status::Accepted => {}
            Status::Deprecated { until, reason } => {
                lines.push((false, texts::tf(&format!("{}_deprecated", kind.name()), &[&version, &until, &reason.text(lang)])));
            }
            Status::Retired { reason, .. } => {
                lines.push((true, texts::tf(&format!("{}_retired", kind.name()), &[&version, &reason.text(lang)])));
                refusal.get_or_insert_with(|| texts::tf(&format!("{}_retired_player", kind.name()), &[&version, &reason.text(lang)]));
            }
        }
    }
    (lines, refusal)
}

/// Relit la liste dans un fil à part : rien n'attend le CDN.
pub fn watch(monitor: ServerMonitor, game: String) {
    let _ = std::thread::Builder::new().name("macca-versions".into()).spawn(move || {
        loop {
            match fetch() {
                Ok(list) => {
                    let (lines, refusal) = verdict(&list, env!("CARGO_PKG_VERSION"), &game);
                    for (error, line) in lines {
                        if error {
                            tracing::error!("{line}");
                        } else {
                            tracing::warn!("{line}");
                        }
                    }
                    monitor.refuse_new_players(refusal);
                    let ours = env!("CARGO_PKG_VERSION");
                    let now = Standing { mark: list.mark(Kind::Server, ours), newer: list.newer(Kind::Server, ours).map(|(mark, v)| (mark, v.to_owned())) };
                    let before = std::mem::replace(&mut *STANDING.lock().unwrap_or_else(|e| e.into_inner()), now.clone());
                    if let Some((mark, version)) = now.newer.filter(|n| before.newer.as_ref() != Some(n)) {
                        let key = if mark == Mark::Recommended { "server_recommended" } else { "server_newer" };
                        tracing::info!("{}", texts::tf(key, &[&version, &ours]));
                    }
                }
                // Un miroir choisi (MACCA_UPDATE_URL) qui ne se lit pas se dit ; le CDN muet (pas d'Internet) reste discret.
                Err(e) if std::env::var_os("MACCA_UPDATE_URL").is_some() => tracing::warn!("{}", texts::tf("versions_unread", &[&e])),
                Err(e) => tracing::debug!("{}", texts::tf("versions_unread", &[&e])),
            }
            std::thread::sleep(AGAIN);
        }
    });
}

#[cfg(test)]
mod tests {
    #[test]
    fn a_local_mirror_keeps_its_path() {
        assert_eq!(super::local("https://cdn"), None);
        #[cfg(windows)]
        assert_eq!(super::local("file:///G:/miroir"), Some("G:/miroir".into()));
        #[cfg(unix)]
        assert_eq!(super::local("file:///mnt/miroir"), Some("/mnt/miroir".into()));
    }

    #[test]
    fn a_retired_version_refuses_new_players_and_says_why() {
        let tsv = "server\t0.0.1\tdeprecated\t2027-01-15\tUn défaut.\tA fault.\ngame\tdev\tretired\t2026-12-21\tRemplacée.\tReplaced.\n";
        let content = macca_versions::content_from_tsv(tsv, "0").unwrap();
        let list = macca_versions::parse(&content).unwrap();
        let (lines, refusal) = super::verdict(&list, "0.0.1", "dev");
        assert_eq!(lines.iter().map(|l| l.0).collect::<Vec<_>>(), [false, true]);
        assert!(lines[0].1.contains("2027-01-15") && lines[1].1.contains("dev"));
        assert!(refusal.is_some_and(|r| r.contains("dev")));
        assert_eq!(super::verdict(&list, "0.0.2", "pc-1"), (Vec::new(), None));
    }
}
