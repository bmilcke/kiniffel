//! Persistent top-10 highscore lists (humans, computers, combined).
//!
//! Stored as `highscores.json` in the same per-user config directory as
//! `settings.json`. Read/write errors are ignored so the game always runs.

use crate::rules::{Player, PlayerKind};
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};

pub const TOP_N: usize = 10;
const MAX_PER_KIND: usize = 100;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum HighscoreKind {
    Human,
    Computer,
}

impl From<PlayerKind> for HighscoreKind {
    fn from(kind: PlayerKind) -> Self {
        match kind {
            PlayerKind::Human => HighscoreKind::Human,
            PlayerKind::Computer => HighscoreKind::Computer,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct HighscoreEntry {
    pub name: String,
    pub kind: HighscoreKind,
    pub score: u32,
    pub date: String,
}

#[derive(Debug, Serialize, Deserialize, Default)]
struct HighscoreFile {
    #[serde(default)]
    entries: Vec<HighscoreEntry>,
}

fn highscores_path() -> Option<PathBuf> {
    crate::settings::config_dir().map(|dir| dir.join("highscores.json"))
}

fn load_from(path: &Path) -> Vec<HighscoreEntry> {
    std::fs::read_to_string(path)
        .ok()
        .and_then(|text| serde_json::from_str::<HighscoreFile>(&text).ok())
        .map(|file| file.entries)
        .unwrap_or_default()
}

fn save_to(path: &Path, entries: &[HighscoreEntry]) {
    if let Some(parent) = path.parent() {
        if std::fs::create_dir_all(parent).is_err() {
            return;
        }
    }
    let file = HighscoreFile {
        entries: entries.to_vec(),
    };
    if let Ok(json) = serde_json::to_string_pretty(&file) {
        let _ = std::fs::write(path, json);
    }
}

fn prune(entries: &mut Vec<HighscoreEntry>) {
    let mut humans = top(entries, Some(HighscoreKind::Human), MAX_PER_KIND);
    let mut computers = top(entries, Some(HighscoreKind::Computer), MAX_PER_KIND);
    humans.append(&mut computers);
    *entries = humans;
}

pub fn entries_for_players(players: &[Player], date: String) -> Vec<HighscoreEntry> {
    players
        .iter()
        .map(|p| HighscoreEntry {
            name: p.name.clone(),
            kind: HighscoreKind::from(p.kind),
            score: p.card.grand_total(),
            date: date.clone(),
        })
        .collect()
}

pub fn record_game(players: &[Player]) {
    if let Some(path) = highscores_path() {
        record_game_to(&path, players, local_date_string());
    }
}

pub fn record_game_to(path: &Path, players: &[Player], date: String) {
    let mut entries = load_from(path);
    entries.extend(entries_for_players(players, date));
    prune(&mut entries);
    save_to(path, &entries);
}

pub fn load() -> Vec<HighscoreEntry> {
    highscores_path()
        .map(|path| load_from(&path))
        .unwrap_or_default()
}

pub fn top(
    entries: &[HighscoreEntry],
    kind: Option<HighscoreKind>,
    limit: usize,
) -> Vec<HighscoreEntry> {
    let mut out: Vec<HighscoreEntry> = entries
        .iter()
        .filter(|entry| kind.map_or(true, |k| entry.kind == k))
        .cloned()
        .collect();
    out.sort_by(|a, b| {
        b.score
            .cmp(&a.score)
            .then_with(|| b.date.cmp(&a.date))
            .then_with(|| a.name.cmp(&b.name))
    });
    out.truncate(limit);
    out
}

#[cfg(unix)]
pub fn local_date_string() -> String {
    unsafe {
        let now = libc::time(std::ptr::null_mut());
        let mut tm: libc::tm = std::mem::zeroed();
        if libc::localtime_r(&now, &mut tm).is_null() {
            return "0000-00-00".to_string();
        }
        format!(
            "{:04}-{:02}-{:02}",
            tm.tm_year + 1900,
            tm.tm_mon + 1,
            tm.tm_mday
        )
    }
}

#[cfg(windows)]
pub fn local_date_string() -> String {
    unsafe {
        let mut st: winapi::um::minwinbase::SYSTEMTIME = std::mem::zeroed();
        winapi::um::sysinfoapi::GetLocalTime(&mut st);
        format!("{:04}-{:02}-{:02}", st.wYear, st.wMonth, st.wDay)
    }
}

#[cfg(not(any(unix, windows)))]
pub fn local_date_string() -> String {
    "0000-00-00".to_string()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::rules::{Category, PlayerKind, Scorecard};
    use std::path::PathBuf;

    fn temp_path(label: &str) -> PathBuf {
        std::env::temp_dir()
            .join(format!(
                "kniffel-highscores-test-{}-{}",
                std::process::id(),
                label
            ))
            .join("highscores.json")
    }

    fn player(name: &str, kind: PlayerKind, score: u32) -> Player {
        let mut card = Scorecard::default();
        card.set(Category::Chance, score);
        Player {
            name: name.into(),
            kind,
            color_index: 0,
            card,
        }
    }

    fn entry(kind: HighscoreKind, score: u32, name: &str, date: &str) -> HighscoreEntry {
        HighscoreEntry {
            name: name.into(),
            kind,
            score,
            date: date.into(),
        }
    }

    #[test]
    fn record_and_load_roundtrip() {
        let path = temp_path("roundtrip");
        let players = vec![
            player("Anna", PlayerKind::Human, 312),
            player("Robo", PlayerKind::Computer, 245),
        ];
        record_game_to(&path, &players, "2026-12-03".into());
        let loaded = load_from(&path);
        assert_eq!(loaded.len(), 2);
        assert_eq!(loaded[0].name, "Anna");
        assert_eq!(loaded[0].kind, HighscoreKind::Human);
        assert_eq!(loaded[0].score, 312);
        assert_eq!(loaded[0].date, "2026-12-03");
        assert_eq!(loaded[1].kind, HighscoreKind::Computer);
        let _ = std::fs::remove_dir_all(path.parent().unwrap());
    }

    #[test]
    fn missing_or_corrupt_file_loads_empty() {
        let path = temp_path("corrupt");
        assert!(load_from(&path).is_empty());
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(&path, "not json").unwrap();
        assert!(load_from(&path).is_empty());
        let _ = std::fs::remove_dir_all(path.parent().unwrap());
    }

    #[test]
    fn top_filters_and_sorts_by_score() {
        let mut entries = Vec::new();
        for i in 1..=12u32 {
            entries.push(entry(
                HighscoreKind::Human,
                i,
                &format!("H{i}"),
                "2026-01-01",
            ));
            entries.push(entry(
                HighscoreKind::Computer,
                i + 5,
                &format!("C{i}"),
                "2026-01-01",
            ));
        }
        let humans = top(&entries, Some(HighscoreKind::Human), TOP_N);
        assert_eq!(humans.len(), 10);
        assert_eq!(humans[0].score, 12);
        assert_eq!(humans[9].score, 3);
        assert!(humans.iter().all(|e| e.kind == HighscoreKind::Human));

        let all = top(&entries, None, TOP_N);
        assert_eq!(all.len(), 10);
        assert_eq!(all[0].score, 17);
        assert!(all.iter().any(|e| e.kind == HighscoreKind::Human));
        assert!(all.iter().any(|e| e.kind == HighscoreKind::Computer));
    }

    #[test]
    fn equal_scores_order_date_then_name() {
        let entries = vec![
            entry(HighscoreKind::Human, 200, "Zoe", "2026-01-01"),
            entry(HighscoreKind::Human, 200, "Anna", "2026-01-01"),
            entry(HighscoreKind::Human, 200, "Bea", "2026-02-01"),
        ];
        let top3 = top(&entries, None, 3);
        assert_eq!(
            top3.iter().map(|e| e.name.as_str()).collect::<Vec<_>>(),
            vec!["Bea", "Anna", "Zoe"]
        );
    }

    #[test]
    fn record_keeps_only_best_per_kind() {
        let path = temp_path("prune");
        let humans: Vec<Player> = (0..105)
            .map(|i| player(&format!("H{i}"), PlayerKind::Human, i))
            .collect();
        record_game_to(&path, &humans, "2026-12-03".into());
        let loaded = load_from(&path);
        assert_eq!(
            loaded
                .iter()
                .filter(|e| e.kind == HighscoreKind::Human)
                .count(),
            100
        );
        assert_eq!(top(&loaded, Some(HighscoreKind::Human), 1)[0].score, 104);
        let _ = std::fs::remove_dir_all(path.parent().unwrap());
    }

    #[test]
    fn equal_scores_prune_deterministically_per_kind() {
        let path = temp_path("tie-prune");
        let mut players: Vec<Player> = (0..95)
            .map(|i| player(&format!("H{i:03}"), PlayerKind::Human, 200))
            .collect();
        players.extend((0..10).map(|i| player(&format!("T{i:02}"), PlayerKind::Human, 100)));
        players.extend((0..5).map(|i| player(&format!("C{i}"), PlayerKind::Computer, 150)));

        record_game_to(&path, &players, "2026-12-03".into());
        let loaded = load_from(&path);
        let humans: Vec<&HighscoreEntry> = loaded
            .iter()
            .filter(|e| e.kind == HighscoreKind::Human)
            .collect();
        let computers: Vec<&HighscoreEntry> = loaded
            .iter()
            .filter(|e| e.kind == HighscoreKind::Computer)
            .collect();
        assert_eq!(humans.len(), 100);
        assert_eq!(computers.len(), 5);
        assert_eq!(humans.iter().filter(|e| e.score == 200).count(), 95);
        assert_eq!(humans.iter().filter(|e| e.score == 100).count(), 5);
        let kept_ties: Vec<&str> = humans
            .iter()
            .filter(|e| e.score == 100)
            .map(|e| e.name.as_str())
            .collect();
        assert_eq!(kept_ties, vec!["T00", "T01", "T02", "T03", "T04"]);

        // A second file written from the same data must keep the same set and order.
        let path2 = temp_path("tie-prune-2");
        record_game_to(&path2, &players, "2026-12-03".into());
        assert_eq!(load_from(&path2), loaded);
        let _ = std::fs::remove_dir_all(path.parent().unwrap());
        let _ = std::fs::remove_dir_all(path2.parent().unwrap());
    }

    #[test]
    fn local_date_has_iso_shape() {
        let date = local_date_string();
        assert_eq!(date.len(), 10, "date {date}");
        assert!(date.as_bytes()[4] == b'-', "date {date}");
        assert!(date.as_bytes()[7] == b'-', "date {date}");
        assert!(
            date.chars()
                .enumerate()
                .all(|(i, c)| i == 4 || i == 7 || c.is_ascii_digit()),
            "date {date}"
        );
    }
}
