//! Les textes du programme serveur, dans la langue du système (`locales/*.json`, clés `macca.server.*`) : le français
//! chez nous, l'anglais par défaut, comme le lanceur.

use macca_locales as i18n;

/// Le texte de la clé `macca.server.<key>`.
pub fn t(key: &str) -> String {
    i18n::text(&format!("macca.server.{key}")).to_string()
}

/// Le même, avec ses valeurs (`{0}`, `{1}`…).
pub fn tf(key: &str, values: &[&dyn std::fmt::Display]) -> String {
    i18n::format(&format!("macca.server.{key}"), values)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Chaque clé employée par le programme existe dans les langues (sinon la clé s'afficherait telle quelle).
    #[test]
    fn each_text_exists() {
        let keys = [
            "usage", "missing_argument", "unknown_argument", "invalid_argument", "cfg_not_found", "folder_not_found", "startup",
            "secrets_created", "secrets_read", "secrets_closed", "secrets_open", "server_newer", "server_recommended", "console_port_taken", "window_skipped", "gitignore_created", "secret_in_convar", "ready", "stopped", "panic", "help_title", "help_1",
            "help_2", "help_3", "help_4", "help_5", "help_6", "help_7", "help_8", "help_9", "no_resources", "help_creations", "creation_broken", "author_replace_intro", "author_replace_done", "sign_done", "sign_same", "sign_taken", "sign_recovery", "sign_recovery_file", "sign_other_deeds", "sign_no_home", "sign_not_resource", "check_unsigned", "check_signed", "check_intact", "check_settled",
            "resource_line", "console_failed", "dev_active", "dev_new", "dev_restarted", "dev_not_started",
            "dev_cfg", "dev_failed", "snapshot_code", "watchdog_error", "watchdog_gave_up",
            "watchdog_restart", "watchdog_frozen", "watchdog_stays", "console_open", "console_closed", "console_unavailable", "console_link", "console_not_running", "console_other_account", "players_closed", "players_unreadable", "players_newer", "firewall_closed", "firewall_closed_files", "firewall_opened", "firewall_refused", "firewall_no_consent", "firewall_ruled", "press_enter", "help_13", "help_14", "help_why", "invalid_convar", "key_failed", "network_failed", "network_listening", "port_default", "console_password_short", "console_remote_open", "console_remote_closed",
            "status_title", "status_line", "no_players", "help_10", "status_content", "marker_failed",
            "recovery_file", "recovery_created", "recovery_exposed", "recovery_failed", "succession_unread", "succession_other", "replace_intro",
            "replace_shape", "replace_typo", "replace_exists", "replace_other", "replace_done", "replace_new_recovery",
            "directory_checking", "directory_listed", "directory_unlisted", "directory_unreachable", "directory_clock", "directory_address", "directory_twin",
            "directory_often", "directory_moderated", "directory_replaced", "directory_refused", "directory_silent", "directory_local",
            "status_resume", "status_resumes", "status_identity", "status_no_identity", "help_11", "web_listening",
            "web_failed", "metrics_open", "metrics_key_short", "game_lists_missing", "versions_unread", "server_deprecated", "server_retired",
            "server_retired_player", "game_deprecated", "game_retired", "game_retired_player",
            "voice_running", "voice_failed", "voice_link_up", "voice_link_inside", "voice_link_down", "voice_key_missing", "voice_key_short", "voice_host_running", "voice_host_game", "voice_host_lost", "voice_host_refused", "voice_cfg", "help_12", "help_notices", "help_rights", "help_profiler", "help_eventmon", "database_up", "database_down", "database_slow", "database_slow_transaction", "database_exposed", "database_left", "database_none", "database_parting_failed", "database_answers", "database_fails", "database_waiting", "database_trouble_user", "database_trouble_name", "database_trouble_closed", "database_trouble_silent", "database_trouble_encryption", "database_address_shape", "database_address_name", "database_address_option", "database_trouble_lost",
        ];
        for key in keys {
            assert!(i18n::lookup(&format!("macca.server.{key}")).is_some(), "macca.server.{key}");
        }
    }

    /// La console du serveur parle la langue de l'exploitant : chaque message vient de `locales/`, aucun n'est écrit en français dans le code.
    #[test]
    fn every_message_of_the_console_is_translated() {
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
        let folders = ["src", "crates/macca-content/src", "crates/macca-database/src", "crates/macca-network/src", "crates/macca-world/src", "../crates/macca-resources/src"];
        // Le joueur d'essai, les programmes d'essai, et ce que le jeu écrit dans ses propres journaux.
        let ours = ["robot.rs", "client.rs", "reception.rs", "layer.rs", "tests.rs"];
        let mut all: Vec<_> = folders.iter().map(|f| root.join(f)).collect();
        let mut said = 0;
        while let Some(path) = all.pop() {
            if path.is_dir() {
                let skipped = path.ends_with("tests") || path.ends_with("bin") || path.ends_with("benches");
                all.extend(std::fs::read_dir(path).unwrap().filter(|_| !skipped).map(|e| e.unwrap().path()));
                continue;
            }
            let name = path.file_name().unwrap().to_string_lossy().into_owned();
            if !name.ends_with(".rs") || ours.contains(&name.as_str()) {
                continue;
            }
            let text = std::fs::read_to_string(&path).unwrap();
            let code = text.split("\nmod tests").next().unwrap();
            for start in ["macca_locales::say(\"", "macca_locales::text(\"macca.server."] {
                for rest in code.split(start).skip(1) {
                    let key = rest.split('"').next().unwrap();
                    assert!(i18n::lookup(&format!("macca.server.{key}")).is_some(), "{name} : macca.server.{key} n'existe pas");
                    said += 1;
                }
            }
            for level in ["info!(", "warn!(", "error!("] {
                for rest in code.split(level).skip(1) {
                    let words = rest.trim_start().strip_prefix('"').and_then(|r| r.split('"').next()).unwrap_or_default();
                    assert!(words.is_ascii() || words.trim_matches(|c: char| !c.is_alphanumeric()).is_ascii(), "{name} : « {words} » est à mettre dans locales/");
                }
            }
        }
        assert!(said > 100, "{said} messages trouvés");
    }
}
