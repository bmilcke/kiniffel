//! Small persisted user settings file (UI language and player names).
//!
//! The file lives in the platform's usual per-user configuration directory:
//! - macOS:   `~/Library/Application Support/Kiniffel/settings.json`
//! - Windows: `%APPDATA%\Kiniffel\settings.json`
//! - Linux:   `$XDG_CONFIG_HOME/kiniffel/settings.json` (or `~/.config/kiniffel/settings.json`)

use crate::i18n::Lang;
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};

#[derive(Debug, Serialize, Deserialize, Default)]
struct Settings {
    #[serde(default)]
    lang: Option<String>,
    #[serde(default)]
    player_names: Option<Vec<String>>,
}

pub(crate) fn config_dir() -> Option<PathBuf> {
    if let Ok(dir) = std::env::var("KINIFFEL_CONFIG_DIR") {
        if !dir.trim().is_empty() {
            return Some(PathBuf::from(dir));
        }
    }

    #[cfg(target_os = "windows")]
    {
        for var in ["APPDATA", "LOCALAPPDATA", "USERPROFILE"] {
            if let Ok(dir) = std::env::var(var) {
                if !dir.trim().is_empty() {
                    return Some(PathBuf::from(dir).join("Kiniffel"));
                }
            }
        }
    }

    #[cfg(target_os = "macos")]
    {
        if let Ok(home) = std::env::var("HOME") {
            if !home.trim().is_empty() {
                return Some(
                    PathBuf::from(home)
                        .join("Library")
                        .join("Application Support")
                        .join("Kiniffel"),
                );
            }
        }
    }

    #[cfg(not(any(target_os = "windows", target_os = "macos")))]
    {
        if let Ok(dir) = std::env::var("XDG_CONFIG_HOME") {
            if !dir.trim().is_empty() {
                return Some(PathBuf::from(dir).join("kiniffel"));
            }
        }
        if let Ok(home) = std::env::var("HOME") {
            if !home.trim().is_empty() {
                return Some(PathBuf::from(home).join(".config").join("kiniffel"));
            }
        }
    }

    None
}

fn settings_path() -> Option<PathBuf> {
    config_dir().map(|dir| dir.join("settings.json"))
}

fn load_settings_from(path: &Path) -> Settings {
    std::fs::read_to_string(path)
        .ok()
        .and_then(|text| serde_json::from_str(&text).ok())
        .unwrap_or_default()
}

fn save_settings_to(path: &Path, settings: &Settings) {
    if let Some(parent) = path.parent() {
        if std::fs::create_dir_all(parent).is_err() {
            return;
        }
    }
    if let Ok(json) = serde_json::to_string_pretty(settings) {
        let _ = std::fs::write(path, json);
    }
}

/// Read the language saved by a previous run, if any.
pub fn load_lang() -> Option<Lang> {
    load_lang_from(&settings_path()?)
}

fn load_lang_from(path: &Path) -> Option<Lang> {
    let settings = load_settings_from(path);
    settings.lang.as_deref().and_then(Lang::from_locale)
}

/// Read the player names saved by a previous run, if any.
pub fn load_player_names() -> Option<Vec<String>> {
    load_player_names_from(&settings_path()?)
}

fn load_player_names_from(path: &Path) -> Option<Vec<String>> {
    load_settings_from(path).player_names
}

/// Remember the user's language choice. Errors are intentionally ignored:
/// playing without persistence must always remain possible.
pub fn save_lang(lang: Lang) {
    if let Some(path) = settings_path() {
        save_lang_to(&path, lang);
    }
}

fn save_lang_to(path: &Path, lang: Lang) {
    let mut settings = load_settings_from(path);
    settings.lang = Some(lang.code().to_string());
    save_settings_to(path, &settings);
}

/// Remember the current player names. Errors are intentionally ignored.
pub fn save_player_names(names: &[String]) {
    if let Some(path) = settings_path() {
        save_player_names_to(&path, names);
    }
}

fn save_player_names_to(path: &Path, names: &[String]) {
    let mut settings = load_settings_from(path);
    settings.player_names = Some(names.iter().take(4).cloned().collect());
    save_settings_to(path, &settings);
}

/// Saved choice first, otherwise the operating-system language, otherwise English.
pub fn preferred_lang() -> Lang {
    load_lang().unwrap_or_else(Lang::system_default)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn temp_settings_path(label: &str) -> PathBuf {
        std::env::temp_dir()
            .join(format!(
                "kniffel-settings-test-{}-{}",
                std::process::id(),
                label
            ))
            .join("settings.json")
    }

    #[test]
    fn language_setting_roundtrips() {
        let path = temp_settings_path("lang");

        save_lang_to(&path, Lang::Pt);
        assert_eq!(load_lang_from(&path), Some(Lang::Pt));

        save_lang_to(&path, Lang::Fr);
        assert_eq!(load_lang_from(&path), Some(Lang::Fr));

        let _ = std::fs::remove_dir_all(path.parent().unwrap());
    }

    #[test]
    fn player_names_roundtrip_and_preserve_language() {
        let path = temp_settings_path("names");
        let names = vec![
            "Anna".to_string(),
            "Computer Max".to_string(),
            "Lukas".to_string(),
            "Computer 4".to_string(),
        ];

        save_lang_to(&path, Lang::De);
        save_player_names_to(&path, &names);
        assert_eq!(load_lang_from(&path), Some(Lang::De));
        assert_eq!(load_player_names_from(&path), Some(names.clone()));

        // Saving the language must not wipe the names ...
        save_lang_to(&path, Lang::En);
        assert_eq!(load_player_names_from(&path), Some(names.clone()));

        // ... and saving names must keep the language.
        let changed = vec![
            "Anna".to_string(),
            "Robo".to_string(),
            "Lukas".to_string(),
            "Computer 4".to_string(),
        ];
        save_player_names_to(&path, &changed);
        assert_eq!(load_lang_from(&path), Some(Lang::En));
        assert_eq!(load_player_names_from(&path), Some(changed));

        let _ = std::fs::remove_dir_all(path.parent().unwrap());
    }
}
