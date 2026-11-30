//! Small persisted user settings file (currently only the UI language).
//!
//! The file lives in the platform's usual per-user configuration directory:
//! - macOS:   `~/Library/Application Support/Kniffel/settings.json`
//! - Windows: `%APPDATA%\Kniffel\settings.json`
//! - Linux:   `$XDG_CONFIG_HOME/kniffel/settings.json` (or `~/.config/kniffel/settings.json`)

use crate::i18n::Lang;
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};

#[derive(Debug, Serialize, Deserialize, Default)]
struct Settings {
    #[serde(default)]
    lang: Option<String>,
}

fn config_dir() -> Option<PathBuf> {
    if let Ok(dir) = std::env::var("KNIFFEL_CONFIG_DIR") {
        if !dir.trim().is_empty() {
            return Some(PathBuf::from(dir));
        }
    }

    #[cfg(target_os = "windows")]
    {
        for var in ["APPDATA", "LOCALAPPDATA", "USERPROFILE"] {
            if let Ok(dir) = std::env::var(var) {
                if !dir.trim().is_empty() {
                    return Some(PathBuf::from(dir).join("Kniffel"));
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
                        .join("Kniffel"),
                );
            }
        }
    }

    #[cfg(not(any(target_os = "windows", target_os = "macos")))]
    {
        if let Ok(dir) = std::env::var("XDG_CONFIG_HOME") {
            if !dir.trim().is_empty() {
                return Some(PathBuf::from(dir).join("kniffel"));
            }
        }
        if let Ok(home) = std::env::var("HOME") {
            if !home.trim().is_empty() {
                return Some(PathBuf::from(home).join(".config").join("kniffel"));
            }
        }
    }

    None
}

fn settings_path() -> Option<PathBuf> {
    config_dir().map(|dir| dir.join("settings.json"))
}

/// Read the language saved by a previous run, if any.
pub fn load_lang() -> Option<Lang> {
    load_lang_from(&settings_path()?)
}

fn load_lang_from(path: &Path) -> Option<Lang> {
    let text = std::fs::read_to_string(path).ok()?;
    let settings: Settings = serde_json::from_str(&text).ok()?;
    settings.lang.as_deref().and_then(Lang::from_locale)
}

/// Remember the user's language choice. Errors are intentionally ignored:
/// playing without persistence must always remain possible.
pub fn save_lang(lang: Lang) {
    if let Some(path) = settings_path() {
        save_lang_to(&path, lang);
    }
}

fn save_lang_to(path: &Path, lang: Lang) {
    if let Some(parent) = path.parent() {
        if std::fs::create_dir_all(parent).is_err() {
            return;
        }
    }
    let settings = Settings {
        lang: Some(lang.code().to_string()),
    };
    if let Ok(json) = serde_json::to_string_pretty(&settings) {
        let _ = std::fs::write(path, json);
    }
}

/// Saved choice first, otherwise the operating-system language, otherwise English.
pub fn preferred_lang() -> Lang {
    load_lang().unwrap_or_else(Lang::system_default)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn language_setting_roundtrips() {
        let dir = std::env::temp_dir().join(format!(
            "kniffel-settings-test-{}-{}",
            std::process::id(),
            line!()
        ));
        let path = dir.join("settings.json");

        save_lang_to(&path, Lang::Pt);
        assert_eq!(load_lang_from(&path), Some(Lang::Pt));

        save_lang_to(&path, Lang::Fr);
        assert_eq!(load_lang_from(&path), Some(Lang::Fr));

        let _ = std::fs::remove_dir_all(&dir);
    }
}
