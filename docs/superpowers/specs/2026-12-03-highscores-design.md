# Highscores — Design

## Intent

After every completed game, keep the best results so they can be compared later.
The lists must separate human and computer players and also offer one combined list.

## Goals

- Top 10 results for **human** players.
- Top 10 results for **computer** players.
- Top 10 results for **all** players combined.
- Each entry shows **name, points, date**.
- Lists persist across app restarts.

## Non-goals

- Online / shared leaderboards.
- Reset button.
- More than 10 displayed entries.
- Recording unfinished games or preview/self-test runs.

## Data

`src/highscores.rs`:

```rust
pub enum HighscoreKind { Human, Computer }

pub struct HighscoreEntry {
    pub name: String,
    pub kind: HighscoreKind,
    pub score: u32,
    pub date: String, // YYYY-MM-DD, local time
}
```

- Stored in `highscores.json` in the same per-user config directory as
  `settings.json` (`$XDG_CONFIG_HOME/kiniffel`, `~/Library/Application Support/Kiniffel`,
  `%APPDATA%\Kiniffel`).
- Written with `serde_json`; read/write failures are ignored (the game must still run).
- One entry per player per completed game.
- Keep at most 100 entries per kind; the combined list is derived from those entries.
- Sorting: score descending, then date descending, then name ascending (deterministic ties).

## Recording

- `GameState::enter_game_over` records all current players once, only when the app is
  running with persistence enabled (not `--preview-*`, not `--self-test`, not unit tests).
- The list is reloaded into `GameState` after recording.

## UI

- A "Highscores" button in the setup header (the slot the "Neues Spiel" button uses while
  playing).
- A fourth button in the game-over card.
- A modal overlay with three tabs: **Menschen**, **Computer**, **Gesamt**.
  Default tab: **Gesamt**.
- Each tab shows up to 10 rows: rank, name (truncated if long), points, date.
- Empty list shows a localized "No entries yet" message.
- Close via button or `Esc`.
- Opening the overlay closes the rules/language dialogs; underlying clicks are blocked.
- Localized in all 6 languages (`de`, `en`, `fr`, `nl`, `es`, `pt`).

## Date

Local date without adding new crates:
- Unix/macOS: `libc::localtime_r`.
- Windows: `winapi::um::sysinfoapi::GetLocalTime`.
- Both crates are already in `Cargo.lock`; they become direct target-specific dependencies.

## Verification

- Round-trip persistence (including corrupt/missing file).
- Top-10 filtering, sorting and combined list.
- Pruning to 100 per kind.
- Date string shape `YYYY-MM-DD`.
- Existing i18n all-keys-in-all-languages test covers the new strings.
- `cargo fmt --check`, `cargo test`, `cargo build`.
