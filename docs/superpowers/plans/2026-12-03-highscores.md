# Highscores Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Persist the best 10 human, best 10 computer and best 10 combined Kniffel results and show them in a tabbed overlay.

**Architecture:** A new `highscores` module owns the JSON file and all filtering/sorting. `GameState` records every player's final score once per completed real game and caches the loaded list. A new `ui.rs` overlay renders three tabs; `main.rs` wires it to a setup-header button and a fourth game-over button.

**Tech Stack:** Rust 2021, `serde`/`serde_json` (already used), `libc` on Unix and `winapi` on Windows for the local date (both already in `Cargo.lock`).

**Spec:** `docs/superpowers/specs/2026-12-03-highscores-design.md`

## Global Constraints

- Top 10 per tab; up to 100 stored entries per kind.
- Entry fields: `name`, `kind` (`Human`/`Computer`), `score`, `date` (`YYYY-MM-DD`, local time).
- Store in `highscores.json` in the same config directory as `settings.json`.
- Read/write failures are ignored; the game must still run.
- Previews (`--preview-*`), `--self-test` and unit tests must not read or write the real file.
- New UI strings in all 6 languages (`de`, `en`, `fr`, `nl`, `es`, `pt`).
- No new crates: add only target-specific direct dependencies already present in `Cargo.lock`.

## Review Focus

- A completed game with 1–4 mixed human/computer players: exactly one entry per player, correct kind and `grand_total`.
- Preview/self-test/unit-test runs: no disk access to the real highscores file.
- Missing, corrupt or unwritable `highscores.json`: game still runs, lists are empty, no panic.
- Long player names and long translations: overlay text stays inside the card and all three tabs plus the close button stay visible.
- More than 100 entries per kind and equal scores: pruning keeps the best entries and ties order deterministically.

---

### Task 1: Highscore storage module

**Files:**
- Create: `src/highscores.rs`
- Modify: `src/settings.rs` (`config_dir` visibility)
- Modify: `src/main.rs` (module declaration only)
- Modify: `Cargo.toml`
- Test: inline `#[cfg(test)] mod tests` in `src/highscores.rs`

**Interfaces:**
- Consumes: `crate::rules::{Player, PlayerKind, Scorecard}`; `crate::settings::config_dir`.
- Produces:
  - `pub enum HighscoreKind { Human, Computer }` — derives `Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize`; serde `rename_all = "lowercase"`; `impl From<PlayerKind> for HighscoreKind`.
  - `pub struct HighscoreEntry { pub name: String, pub kind: HighscoreKind, pub score: u32, pub date: String }` — derives `Debug, Clone, PartialEq, Eq, Serialize, Deserialize`.
  - `pub const TOP_N: usize = 10;`
  - `pub fn entries_for_players(players: &[Player], date: String) -> Vec<HighscoreEntry>`
  - `pub fn record_game(players: &[Player])`
  - `pub fn record_game_to(path: &Path, players: &[Player], date: String)`
  - `pub fn load() -> Vec<HighscoreEntry>`
  - `pub fn top(entries: &[HighscoreEntry], kind: Option<HighscoreKind>, limit: usize) -> Vec<HighscoreEntry>`
  - `pub fn local_date_string() -> String`
  - Internal helpers used by the tests: `fn load_from(path: &Path) -> Vec<HighscoreEntry>`, `fn save_to(path: &Path, entries: &[HighscoreEntry])`, `fn prune(entries: &mut Vec<HighscoreEntry>)`, `const MAX_PER_KIND: usize = 100`.
  - `pub(crate) fn config_dir() -> Option<PathBuf>` (changed visibility in `settings.rs`)

- [ ] **Step 1: Add target-specific dependencies**

Append to `Cargo.toml`:

```toml
[target.'cfg(unix)'.dependencies]
libc = "0.2"

[target.'cfg(windows)'.dependencies]
winapi = { version = "0.3", features = ["minwindef", "minwinbase", "sysinfoapi"] }
```

- [ ] **Step 2: Declare the module and expose the config directory**

In `src/main.rs`, add `mod highscores;` next to the other module declarations.
In `src/settings.rs`, change `fn config_dir()` to `pub(crate) fn config_dir()`.

- [ ] **Step 3: Write the failing tests**

Create `src/highscores.rs` with the type/function signatures and `todo!()` bodies, plus this test module:

```rust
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
        Player { name: name.into(), kind, color_index: 0, card }
    }

    fn entry(kind: HighscoreKind, score: u32, name: &str, date: &str) -> HighscoreEntry {
        HighscoreEntry { name: name.into(), kind, score, date: date.into() }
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
            entries.push(entry(HighscoreKind::Human, i, &format!("H{i}"), "2026-01-01"));
            entries.push(entry(
                HighscoreKind::Computer,
                i + 100,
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
        assert_eq!(all[0].score, 112);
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
```

- [ ] **Step 4: Run the tests to verify they fail**

Run: `cargo test highscores -- --nocapture`
Expected: FAIL with `not yet implemented` panics from the `todo!()` bodies.

- [ ] **Step 5: Implement the module**

Implement the data model, JSON helpers and sorting:

- `highscores_path()` = `config_dir().map(|d| d.join("highscores.json"))`.
- `HighscoreFile { #[serde(default)] entries: Vec<HighscoreEntry> }`.
- `load_from(path)` reads JSON and returns `entries` or `Vec::new()` on any error.
- `save_to(path, entries)` creates the parent directory and writes pretty JSON; ignores errors.
- `entries_for_players` maps every player to one entry with `p.card.grand_total()` and `HighscoreKind::from(p.kind)`.
- `record_game_to(path, players, date)` loads existing entries, extends with `entries_for_players`, prunes, saves.
- `prune(entries)` retains `top(entries, Some(Human), 100)` followed by `top(..., Some(Computer), 100)` (constant `MAX_PER_KIND = 100`).
- `top(entries, kind, limit)` filters by kind if `Some`, sorts by `score` descending, then `date` descending, then `name` ascending, and truncates to `limit`.
- `load()` reads the real path; `record_game(players)` writes the real path using `local_date_string()`.

Date helpers:

```rust
#[cfg(unix)]
pub fn local_date_string() -> String {
    unsafe {
        let now = libc::time(std::ptr::null_mut());
        let mut tm: libc::tm = std::mem::zeroed();
        if libc::localtime_r(&now, &mut tm).is_null() {
            return "0000-00-00".to_string();
        }
        format!("{:04}-{:02}-{:02}", tm.tm_year + 1900, tm.tm_mon + 1, tm.tm_mday)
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
```

- [ ] **Step 6: Run the tests to verify they pass**

Run: `cargo test highscores`
Expected: all highscores tests PASS.

- [ ] **Step 7: Format and commit**

Run: `cargo fmt --check && cargo test highscores`
Then:
```bash
git add Cargo.toml src/highscores.rs src/settings.rs src/main.rs
git commit -m "feat: add persistent highscore storage"
```

---

### Task 2: Record highscores when a game ends

**Files:**
- Modify: `src/main.rs`
- Test: `src/main.rs` (`mod tests`)

**Interfaces:**
- Consumes: `highscores::{load, record_game, HighscoreEntry}`.
- Produces:
  - `GameState.highscores: Vec<HighscoreEntry>`
  - `GameState.persist_data: bool` (renamed from `persist_player_names`; the existing method `persist_player_names()` keeps its name).
  - `GameState::new(deterministic_seed, persist_data)`.

- [ ] **Step 1: Write the failing test**

Add to `mod tests` in `src/main.rs`:

```rust
#[test]
fn preview_game_over_does_not_load_or_record_highscores() {
    let mut g = GameState::new(Some(7), false);
    assert!(g.highscores.is_empty());
    g.players = vec![Player::new("A".into(), PlayerKind::Human, 0)];
    g.players[0].card.set(Category::Chance, 123);
    g.enter_game_over(1280.0, 800.0);
    assert!(g.highscores.is_empty());
}
```

- [ ] **Step 2: Run the test to verify it fails**

Run: `cargo test preview_game_over_does_not_load_or_record_highscores`
Expected: compile error: `highscores` field does not exist.

- [ ] **Step 3: Implement loading and recording**

- Rename the `GameState` field and constructor parameter `persist_player_names` to `persist_data`; update the three call sites (field initializer, `persist_player_names()` method, `main` local variable).
- Add `highscores: Vec<HighscoreEntry>` to `GameState`.
- In `GameState::new`, load with `if persist_data { highscores::load() } else { Vec::new() }`.
- In `enter_game_over`, before changing the mode, record once:

```rust
if self.persist_data && !matches!(self.mode, ScreenMode::GameOver { .. }) {
    highscores::record_game(&self.players);
    self.highscores = highscores::load();
}
```

- [ ] **Step 4: Run the tests to verify they pass**

Run: `cargo test preview_game_over_does_not_load_or_record_highscores && cargo test`
Expected: PASS; all existing tests still pass.

- [ ] **Step 5: Commit**

```bash
git add src/main.rs
git commit -m "feat: record highscores when a game ends"
```

---

### Task 3: Localized highscore strings

**Files:**
- Modify: `src/i18n.rs`
- Test: existing `every_key_is_translated_in_every_language`

**Interfaces:**
- Produces these keys through `t(lang, key)`:
  - `highscores`
  - `hs_tab_humans`
  - `hs_tab_computers`
  - `hs_tab_all`
  - `hs_name`
  - `hs_points`
  - `hs_date`
  - `hs_empty`
  - `hs_close`

- [ ] **Step 1: Add the German strings**

In `fn de`, after the game-over keys:

```rust
"highscores" => "Highscores",
"hs_tab_humans" => "Menschen",
"hs_tab_computers" => "Computer",
"hs_tab_all" => "Gesamt",
"hs_name" => "Name",
"hs_points" => "Punkte",
"hs_date" => "Datum",
"hs_empty" => "Noch keine Einträge.",
"hs_close" => "Schließen",
```

- [ ] **Step 2: Add the other five languages**

Use these exact translations:

| key | en | fr | nl | es | pt |
|---|---|---|---|---|---|
| `highscores` | `Highscores` | `Meilleurs scores` | `Topscores` | `Mejores puntuaciones` | `Melhores pontuações` |
| `hs_tab_humans` | `Humans` | `Humains` | `Mensen` | `Humanos` | `Humanos` |
| `hs_tab_computers` | `Computers` | `Ordinateurs` | `Computers` | `Ordenadores` | `Computadores` |
| `hs_tab_all` | `All` | `Tous` | `Totaal` | `Todos` | `Todos` |
| `hs_name` | `Name` | `Nom` | `Naam` | `Nombre` | `Nome` |
| `hs_points` | `Points` | `Points` | `Punten` | `Puntos` | `Pontos` |
| `hs_date` | `Date` | `Date` | `Datum` | `Fecha` | `Data` |
| `hs_empty` | `No entries yet.` | `Aucune entrée.` | `Nog geen resultaten.` | `Aún no hay resultados.` | `Ainda sem resultados.` |
| `hs_close` | `Close` | `Fermer` | `Sluiten` | `Cerrar` | `Fechar` |

- [ ] **Step 3: Add the keys to the `KEYS` list**

Append all nine keys to the `KEYS` constant in `mod tests`.

- [ ] **Step 4: Run the i18n test**

Run: `cargo test every_key_is_translated_in_every_language`
Expected: PASS.

- [ ] **Step 5: Commit**

```bash
git add src/i18n.rs
git commit -m "feat: add highscore translations"
```

---

### Task 4: Highscore overlay and entry points

**Files:**
- Modify: `src/ui.rs`
- Modify: `src/main.rs`
- Modify: `MECHANICS.md`
- Modify: `mechanics.json`
- Test: new `truncate_name` test in `src/ui.rs`; existing suite for the rest

**Interfaces:**
- Consumes: `crate::highscores::{top, HighscoreEntry, HighscoreKind, TOP_N}`.
- Produces in `src/ui.rs`:
  - `pub enum HighscoreTab { Humans, Computers, All }` — `Debug, Clone, Copy, PartialEq, Eq, Default` with `#[default] All`.
  - `pub enum HighscoreAction { None, Close, Tab(HighscoreTab) }`
  - `pub fn draw_highscores_overlay(fonts: &Fonts, sw: f32, sh: f32, entries: &[HighscoreEntry], tab: HighscoreTab, mouse: Vec2, mouse_clicked: bool, lang: Lang) -> HighscoreAction`
  - `Layout.highscores_btn: Rect` — same rectangle as `new_game_btn`.
  - `GameOverAction::Highscores`
- Produces in `src/main.rs`:
  - `GameState.show_highscores: bool`
  - `GameState.highscore_tab: HighscoreTab`
  - `GameState::open_highscores(&mut self)`

- [ ] **Step 1: Write the failing `truncate_name` test**

At the end of `src/ui.rs`, add:

```rust
#[cfg(test)]
mod tests {
    use super::truncate_name;

    #[test]
    fn long_names_are_truncated_for_highscore_rows() {
        assert_eq!(truncate_name("Anna", 10), "Anna");
        let long = truncate_name("Ein sehr langer Spielername", 12);
        assert_eq!(long.chars().count(), 12);
        assert!(long.ends_with('…'));
    }
}
```

Run: `cargo test long_names_are_truncated_for_highscore_rows`
Expected: PASS if `truncate_name` already behaves this way; if it fails, adjust the assertion to the actual truncation contract before continuing.

- [ ] **Step 2: Implement the overlay types and draw function**

Add to `src/ui.rs`:

- `HighscoreTab` and `HighscoreAction` as defined above.
- `draw_highscores_overlay`:
  - Dim the full screen (`rgba(0.02, 0.05, 0.04, 0.66)`).
  - Center a card `w = 620.min(sw - 40)`, `h = 600.min(sh - 40)`.
  - Title at the top using `highscores`.
  - Three tab buttons under the title, equal width, active tab in green, inactive in grey; return `HighscoreAction::Tab(...)` on click.
  - Compute rows with `highscores::top(entries, kind, TOP_N)` where `kind` is `Some(Human)`, `Some(Computer)` or `None`.
  - Header row with `hs_name`, `hs_points`, `hs_date`.
  - Up to `TOP_N` rows: rank `1.`..`10.`, `truncate_name(&e.name, 22)`, score, date; alternate row background.
  - If the filtered list is empty, centered `hs_empty`.
  - Close button at the bottom using `hs_close`; return `HighscoreAction::Close` on click.
  - Keep the row height dynamic: `((list_bottom - list_top) / TOP_N as f32).clamp(24.0, 36.0)` so 10 rows fit on 600 px-high screens.

- [ ] **Step 3: Add the layout rectangle and game-over button**

- In `Layout::compute`, add `highscores_btn: new_game_btn` (same `Rect`).
- In `draw_game_over_overlay`, change the three buttons to four: `gap = 8.0`, `w = (card_w - pad * 2 - gap * 3) / 4`, labels `play_again`, `new_setup`, `inspect_board`, `highscores`; return `GameOverAction::Highscores` for the fourth.

- [ ] **Step 4: Wire the overlay into `GameState` and input**

- Add the fields and `open_highscores`:

```rust
fn open_highscores(&mut self) {
    self.in_game_name_editor.blur();
    self.setup.editor.blur();
    self.show_rules = false;
    self.show_lang_dialog = false;
    self.show_highscores = true;
    if self.persist_data {
        self.highscores = highscores::load();
    }
}
```

- In `main`, update `ui_clicked` to exclude `game.show_highscores`.
- In the setup branch, draw `layout.highscores_btn` with label `highscores` and call `game.open_highscores()` on click.
- In the game-over action match, handle `GameOverAction::Highscores => game.open_highscores()`.
- After the game-over match and before the rules overlay, draw:

```rust
if game.show_highscores {
    match draw_highscores_overlay(
        &fonts,
        sw,
        sh,
        &game.highscores,
        game.highscore_tab,
        mouse,
        mouse_clicked,
        game.lang,
    ) {
        HighscoreAction::Close => game.show_highscores = false,
        HighscoreAction::Tab(tab) => game.highscore_tab = tab,
        HighscoreAction::None => {}
    }
}
```

- Add `!game.show_highscores` to the gameplay keyboard-shortcut condition and an `Esc` branch that closes the overlay before the rules branch.
- Reset `show_highscores = false` in `start_game` and `return_to_setup` for safety.
- Import the new UI types in `main.rs`.

- [ ] **Step 5: Update the documentation**

Add a `## Highscores` section to `MECHANICS.md` covering storage path, entry fields, top-10 tabs, recording rule and the 100-per-kind cap. Add matching entries to `mechanics.json` (for example `highscores stored`, `highscore tabs`, `highscores recorded on completed game only`).

- [ ] **Step 6: Verify everything**

Run:
```bash
cargo fmt --check
cargo test
cargo build
```
Expected: format clean, all tests pass, build succeeds.

- [ ] **Step 7: Commit**

```bash
git add src/ui.rs src/main.rs MECHANICS.md mechanics.json
git commit -m "feat: add tabbed highscores overlay"
```
