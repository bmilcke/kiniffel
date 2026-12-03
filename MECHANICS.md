# KIniffel — Mechanics & Tuning Sheet

## Language (i18n)
- **Languages**: German (`Deutsch`) and English (`English`); **default English** (source: user request "eine englischsprachige Version", toggleable)
- **Switch**: small procedural two-flag button (German tricolour + simplified Union Jack, drawn with shapes; no external artwork) in the top-right of the left panel on every screen; click a flag to switch; current language gold-framed; all on-screen texts, category names, status messages, rules and game-over texts are localized (`src/i18n.rs`); untouched default player names are renamed on switch (`Spieler N`↔`Player N`, `Computer N`↔`Computer N`) (source: user request)
- **Flag size**: 26×17 px each (estimated)
- **Saved player names**: names entered in the setup or inline in the scorecard are stored together with the language in `settings.json` and restored on the next start (`src/settings.rs`); self-test and preview modes never overwrite them (source: user request)

This game is built from the user's request for a classic German Kniffel (Yahtzee) game for 1–4 players (Human or Computer AI) with 3D animated dice and an upper-section Bonusstatus tracker.

## Core Dice & Turn Rules
- **Dice count**: `5` six-sided dice (source: user request)
- **Die faces**: `1` to `6` (source: user request)
- **Rolls per turn**: `3` (initial roll + up to 2 rerolls of unheld dice) (source: standard Kniffel rules)
- **Rounds per game**: `13` (one turn per category per player) (source: standard Kniffel rules)
- **Player count**: `1` to `4` players, each selectable as Human (`Mensch`) or Computer (`Computer`) (source: user request)

## Upper Section & Bonusstatus
- **Upper categories**: `Einser (1)`, `Zweier (2)`, `Dreier (3)`, `Vierer (4)`, `Fünfer (5)`, `Sechser (6)` — scored as the sum of matching dice (source: user request / standard Kniffel rules)
- **Target per upper category**: `3 × face value` (`3, 6, 9, 12, 15, 18`), totaling `63` (source: user request)
- **Upper bonus threshold**: `63` points (source: user request)
- **Upper bonus points**: `35` points when upper sum ≥ 63 (source: user request)
- **Bonusstatus formula**: `sum(scored_value - 3 * face)` across all filled upper-section categories (source: user request)
  - Example: 4 Vierer (`16`, target `12`) → `+4`; 2 Fünfen (`10`, target `15`) → `-5`; combined Bonusstatus = `-1`.

## Lower Section Scoring
- **Dreierpasch (3 of a kind)**: sum of all 5 dice if any face appears ≥ 3 times, else `0` (source: standard Kniffel rules)
- **Viererpasch (4 of a kind)**: sum of all 5 dice if any face appears ≥ 4 times, else `0` (source: standard Kniffel rules)
- **Full House**: `25` points for 3 of one face + 2 of another distinct face (or 5 of a kind as Kniffel Joker when Kniffel is already scored with 50) (source: standard Kniffel rules)
- **Kleine Straße (Small Straight)**: `30` points for 4 consecutive faces (`1-2-3-4`, `2-3-4-5`, or `3-4-5-6`) (source: standard Kniffel rules)
- **Große Straße (Large Straight)**: `40` points for 5 consecutive faces (`1-2-3-4-5` or `2-3-4-5-6`) (source: standard Kniffel rules)
- **Kniffel (5 of a kind)**: `50` points when all 5 dice show the same face (source: standard Kniffel rules)
- **Chance**: sum of all 5 dice (source: standard Kniffel rules)

## Display Platform
- **Linux build**: `cargo build --release --target x86_64-unknown-linux-gnu` produces the standalone game binary (estimated; built on macOS)

## Animation, Pacing & Display
- **Default window size**: `1280 × 800` px (estimated)
- **3D die corner radius**: `0.24` unit-cube bevel radius with uniform dark charcoal pips (`0.155` radius for faces `1`–`6`) (source: user follow-up request)
- **Dice roll animation duration**: `0.62` s with parabolic toss, 3D multi-axis spin, and 2 felt bounces (estimated)
- **Die hold slide duration**: `0.18` s smooth lerp between roll zone and hold rail (estimated)
- **Score flash duration**: `0.55` s highlight on newly scored cell (estimated)
- **Game Over confetti burst**: `176` opening confetti pieces (left/right cannons + top cascade) plus secondary pop at `0.62` s and continuous `22` pieces/s gentle flutter until `6.5` s (capped at `230` active pieces), smoothly fading out over the final `1.2` s and stopping completely at `10.0` s (source: user follow-up request).
- **Confetti NOT for computer players** (user follow-up): end-of-game confetti fires only when at least one **human** player shares the top score (`grand_total`). It does **not** fire when a computer player wins strictly, nor in a computer-only game. Human+computer tie for first → confetti fires (a human shares the top score). Implemented in `GameState::confetti_allowed`; verified in `--self-test` (`confetti_rule_check`) and unit logic. Exact reading of "nicht bei Computer-Playern" is estimated (no original evidence; not asked synchronously); chosen reading = confetti never appears *for* computer players, still shown for human winners.
- **Computer AI roll delay**: `0.55` s before rolling (estimated)
- **Computer AI hold preview delay**: `0.55` s displaying held dice before next roll (estimated)
- **Computer AI score commit delay**: `0.65` s highlighting chosen category before committing (estimated)

## Computer AI Strategy
- **Default — exact one-turn expected-value search** (`ev_hold_search = true`): all `2^5 = 32` hold masks are evaluated over both remaining rolls. The search uses the 252 possible sorted five-dice multisets; `V0` = best open-category utility, `V1` = value with one reroll left, `V2` = value with two rerolls left. Ties prefer more held dice. Deterministic, uses only the player's own dice and open categories.
- **Scoring utility**: picks the open category with highest `category_utility` = points + upper-bonus/Kniffel/straight/Full-House/Chance adjustments from `AiParams` (estimated).
- **Upper bonus default weights**: `upper_bonus_weight = 17.5`, `upper_par_weight = 0`, `upper_three_weight = 11.484375`; secures the +35 once an upper category reaches ≥ 63 (measured/tuned on this engine).
- **Zero-sacrifice default weights** (Einser..Sechser): `[4.0, 9.0, 15.0, 21.0, 13.0, 15.5]` (measured/tuned).
- **Held dice are mapped back to original positions**: the search table sorts dice for indexing; hold masks are translated by face value. This prevents holding the wrong physical die when the UI order differs from sorted order (verified by `ev_does_not_hold_dead_pair`).
- **Legacy mode (`ev_hold_search = false`)**: restores the KI.md rule cascade below; used for ablation/backward comparison.
  - **Immediate stops**: scores `Kniffel` immediately when open; scores `Große Straße` immediately when open; scores `Full House` immediately when available (**KI.md rule 4**, estimated reading); extra Kniffel with Kniffel already 50 stops and scores on the best open cell (estimated).
  - **KI.md rule 1 — hold identicals**: with **two or more identical dice, hold (lay out) ALL of them** (no superfluous dice added; two pairs keep both pairs) (source: `KI.md`, person-provided; implementation estimated).
  - **KI.md rule 1 exception — three ascending**: when a straight is still needed (`Kleine Straße` or `Große Straße` open) and there is no triple+, **three ascending dice (e.g. 3,4,5) are kept over two identicals**; a triple+ identical still wins (source: `KI.md`; reading estimated).
  - **KI.md rule 3 — don't break a small straight**: when a straight is still needed, an already-complete **kleine Straße** is not broken: exactly its four straight dice are held, the extra die rerolled; also not broken when only `Große Straße` is still open (source: `KI.md`; reading estimated).
  - **KI.md rule 4 — don't destroy Full House**: a Full House is not rerolled away when `Full House` is still available; it is scored (source: `KI.md`; reading estimated).
  - **No-pair fallback**: with no identical dice, pieces of the nearest 4+ consecutive run are held to chase a straight; otherwise reroll all (estimated).
- **Exact expectation helper**: `expected_utility_after_reroll` still evaluates all 32 masks over exact single-roll distributions (`6^k` outcomes, ≤ 7776 per mask); used by the `probe` tool (estimated). The production policy uses the faster precomputed transition tables instead.

## Controls
- **Click player name (Setup or Scorecard header)**: Rename any player inline (`Tab` cycles players, `×` clears, `Enter`/`Esc` confirms) (source: user follow-up request)
- **Click `Würfeln` / `Space`**: Roll unheld dice (estimated)
- **Click any die / Keys `1`–`5`**: Toggle hold (`Behalten`) on die 1–5 after the first roll (estimated)
- **Hover & Click category cell**: Preview score & Bonusstatus delta, then record score (estimated)
- **Arrow Up/Down + `Enter`**: Keyboard navigation for scoring categories (estimated)
- **`Enter` auto-fill** (user follow-up): during a human turn once at least one roll is done and no die is animating, `Enter` **and Numpad Enter (`KpEnter`)** automatically fill the **darkly underlaid ("dunkel unterlegte") field** with the score for the current dice (category value or `0` scratch). Priority: the currently highlighted/selected open field -> the best-marked field (`rules::best_categories`, `Auswahl.md`) -> any still-open field. No-op before the first roll, while a die is rolling, on a computer turn, or when the field is already used. The selected open field is rendered with a dark underlay (`0.10,0.20,0.14,0.55`); the best field additionally intense green + bold; `Enter` triggers `GameState::enter_auto_fill`. (source: user request; colors estimated)
- **`R` / `Regeln` button**: Toggle rules & Bonusstatus help overlay (estimated)
- **`N` / `Neues Spiel` button**: Return to player setup (estimated)

## Kniffel Rules Fidelity & Known Divergences
- **Base rules**: classic Kniffel (Yahtzee-style), 5 dice, 3 rolls/turn, 13 categories, upper +35 @ ≥63, standard lower-section values (source: standard Kniffel rules)
- **Bonusstatus** (extra requested feature, not in original Kniffel): `sum(score - 3*face)` over *filled* upper cells only; open cells count as nothing yet (source: user request); final Bonusstatus `= upper total - 63`; `≥ 0` ⇔ +35 bonus secured
- **Kniffel-Bonus**: official Kniffel rule — once Kniffel is scored 50, **every further Kniffel adds +100 to the Kniffel row itself** (`KNIFFEL_BONUS_POINTS = 100`; the cell shows 50 → 150 → 250 …) and is included in `Unten gesamt`; there is **no separate Kniffel-Bonus row** (source: standard Kniffel rules; user request). Totals reconcile: `ENDSUMME = Oben mit Bonus + Unten gesamt` (= sum of all 13 cells + upper bonus).
- **Kniffel-Joker**: extra Kniffel while Kniffel already scored 50 → Full House 25 / Kleine Straße 30 / Große Straße 40 full on any open cell, plus +100 added to the Kniffel row; upper matching cell gets its normal value if free; **strict official Joker order NOT enforced** (matching open upper cell first / open lower cell) (estimated)
- **Full House** = 3+2 distinct; 5-of-a-kind scores 0 in Full House unless Kniffel-Joker applies (source: standard Kniffel rules)

## Enterable-Row Highlighting (user requirement)
- **After each roll**, while the active human can score and dice aren't animating, every still-free row in the scorecard where a value **!= 0** can be entered is **greenish underlaid** (`0.30,0.78,0.48,0.24`); filled rows are never highlighted (source: user request)
- **Value tested** = exact cell value that would be written (score_category + Kniffel-Joker); `0` rows are not underlaid (source: user request)
- **Best marked (intense green + bold)**: the free row(s) with the largest enterable value (ties: all tied rows; highest must be > 0) get a **more intense green tone** (`0.14,0.72,0.38,0.52`) and **bold font** (row label + value); computed by `rules::best_categories` (source: user request)
  - Example: dice 3,5,2,5,4 → Kleine Straße (30) intense + bold; Fünfer 10 / Vierer 4 / Dreier 3 / Chance 19 greenish; fields already filled not marked (source: user request)
- **Rule order** (source: `Auswahl.md`, person-provided; applied in `rules::best_categories`):
  1. **Upper section preferred on 3/4 identicals**: with **three or four identical dice**, the matching open upper category (`Einser`..`Sechser` for that face) is marked **best instead of any other pick** (e.g. 3 Vierer → `Vierer`, 4 Fünfer → `Fünfer`); matching contribution `count * face - 3 * face ≥ 0` by construction. **Exceptions**: nothing forced when the hand is a **Full House** or **Kniffel**, and nothing forced when the matching upper field is already filled — then normal points order applies. Kniffel-Joker (extra Kniffel while Kniffel=50) also prefers a matching open upper. (replaces previous "rule 2: upper over Pasch when Bonusstatus ≥ 0"; reading estimated)
  2. **Chance only when nothing else is possible**: `Chance` is only marked **best** if (a) nothing else in the **lower section** can score any points (> 0) with the current dice, and (b) in the **upper section** only areas with **fewer than three identicals** are still possible — no open upper field can reach its par (`count * face ≥ 3 * face`; Bonusstatus can't rise from any open upper field); it stays greenish-underlaid (it always scores total) but loses the intense/bold best mark otherwise. (previously stricter "no other open category scores at all"; reading estimated)
  3. **Viererpasch vor Dreierpasch**: with four identical dice, on a tie `Viererpasch` is marked instead of `Dreierpasch`. (reading estimated)
  4. **Otherwise by points**: the free row(s) with the largest enterable value are marked (ties: all).
- **Kniffel-Bonus +100 is recorded in the Kniffel cell** (second Kniffel = 150) and does not change which cell value counts for "best" (source: user request / estimated)
- **Layer order**: base row → greenish underlay → intense highest → hover/selection → score-flash; the +100 Kniffel bonus sits in the Kniffel cell and does not change which cell value counts for "highest" (source: user request / estimated)
- **Color values**: greenish underlay + intense tone are chosen colors (estimated; no original evidence)

## Runtime Modes (CLI)
- **`--screenshot <file.png>`**: draws ~120 frames, saves window PNG, exits 0; creates parent dirs; keeps drawing while unfocused (source: task)
- **`--self-test <file.json>`**: scripted input drives move/act/hud checks, writes `{"version":1,"steps":[...]}`, exits 0 (source: task)
- **Window-no-focus**: screenshot mode does not activate the app on macOS; this stack (miniquad 0.4.11) exposes no portable no-focus / always-on-bottom API; on Windows always-on-bottom is not wired (estimated; not verifiable on this machine)
- **screenshot frames**: `120` (source: task)
- **window**: `1280×800` logical, `high_dpi` on → e.g. 2560×1600 px on Retina (estimated)
- **`--preview-playing` / `--preview-gameover`**: extra visual inspection previews (estimated)

## Highscores
- **Storage**: `highscores.json` in the same per-user config directory as `settings.json` (macOS `~/Library/Application Support/Kiniffel`, Windows `%APPDATA%\Kiniffel`, Linux `$XDG_CONFIG_HOME/kiniffel` or `~/.config/kiniffel`) (source: user request)
- **Entry**: player name, kind (human/computer), final `grand_total`, local date `YYYY-MM-DD`; one entry per player per completed game (source: user request)
- **Lists**: top 10 humans, top 10 computers and top 10 combined; the combined list is derived from all stored entries (source: user request)
- **Retention**: best 100 entries per kind are kept; sort order is score descending, date descending, name ascending (source: this build)
- **Recording**: only when a real game reaches game over; `--preview-*`, `--self-test` and unit tests never read or write the real file (source: this build)
- **UI**: `Highscores` button in the setup header and a fourth button in the game-over card; overlay tabs Menschen / Computer / Gesamt, closable via button or `Esc` (source: user request)
- **Resilience**: a missing, corrupt or unwritable file is ignored; lists stay empty and the game continues (source: this build)
- **Date source**: local date via `libc::localtime_r` on Unix/macOS and `GetLocalTime` on Windows; no new crates (source: this build)

## Computer-Player AI Optimiser (`kniffel-ai`)
- **Separate program**: `kniffel-ai` (own binary; no rendering; reuses the same `AiParams` + scoring rules as the game) — optimises the computer player empirically instead of trusting hand-written hints. (source: this build; person asked: "kannst Du ein Programm schreiben, mit dem Du die Spieler-KI optimieren kannst?")
- **Tunables**: `AiParams` (serde JSON). 24 scoring weights + 6 per-category zero-sacrifice weights + 9 policy switches (including `ev_hold_search`) + `rollout_samples` reserved. `AiParams::baseline()` now contains the benchmark-tuned built-in values, and `ev_hold_search` is on by default. (source: this build; individual weights measured on this engine)
- **Hold-policy switch**: `ev_hold_search` selects the exact expected-value search (default). Set it to `false` to restore the legacy KI.md rule cascade. `kniffel-ai ablate` can measure the switch like any other bool.
- **KI.md hints remain testable in legacy mode**: every KI.md rule (`ki_rule1_hold_identicals`, `ki_rule1_ascending_exception`, `ki_rule3_protect_straight`, `ki_rule4_protect_fullhouse`) and every early-stop (`stop_early_*`) is a switch; `kniffel-ai ablate` measures each rule on/off. The person noted the original hints may have been a "wrong track"; the tool measures real effect.
- **Commands**:
  - `kniffel-ai defaults` — print baseline params.
  - `kniffel-ai train --iterations N --games M --seed S --objective score|winrate --step X --output FILE [--baseline FILE] [--start FILE]` — coordinate descent maximising objective; writes best params JSON; prints baseline vs optimised.
  - `kniffel-ai ablate --games M --seed S [--baseline FILE]` — toggle each rule off; table of score delta.
  - `kniffel-ai benchmark [FILE] --games M --seed S` / `kniffel-ai eval [FILE] ...` — metrics for a params file vs baseline.
- **Objective**: `score` = mean solo 13-round total; `winrate` = paired winrate (ties 0.5) + 0.001·mean-margin vs baseline. **Reproducible**: fixed seed; common random numbers (same dice sequences across candidates). `estimated`: no published Kniffel-optimal weights; values discovered by this tool on this engine. (source: this build)
- **How the game uses it**: computer player reads `app/ai_optimized.json` / `ai_optimized.json`, or `KNIFFEL_AI_PARAMS=<file>`, else the built-in tuned baseline. Output of `kniffel-ai train --output app/ai_optimized.json` is picked up on next start. The built-in defaults match `ai_optimized.json`, so packaged builds get the tuned policy even without the JSON file. (source: this build)
- **Measured result (2026-12-01, 5,000 reproducible games each)**:
  - legacy rule AI + old tuned weights (`ev_hold_search = false`): **205.18** avg solo, seed `424242`
  - new expected-value AI (`ai_optimized.json` / built-in defaults): **237.39** avg solo, seed `424242`
  - new expected-value AI: **236.12** avg solo, independent seed `777777`
  - legacy vs new on seed `424242`: winrate **0.253** for legacy, avg margin **−32.61** for legacy
  - final 10,000-game check on seed `424242`: new **236.53**, legacy **204.57**
  - Numbers are measured on this engine and vary with seed/sample size.
- **No hidden information / no opponent interaction**: the search uses only the player's own five dice and open categories; Kniffel scoring is per-player independent, so winrate reduces to paired solo scores on identical dice. (source: this build; standard Kniffel has no scoring interaction between players)

## macOS Packaging & GitHub Release (`.dmg`)
- **Packaging script**: `package-macos.sh` (macOS) builds `cargo build --release --bin kiniffel`, wraps it in `dist/KIniffel.app`, generates `AppIcon.icns`, ad-hoc code-signs (`codesign --sign -`, **not notarized**), and creates `dist/KIniffel.dmg` (`hdiutil`, volume `KIniffel`, includes an `/Applications` symlink). Everything is procedural; fonts + window icon are embedded in the binary, so the bundle needs no external assets. (source: this build)
- **App version**: `1.0.0`; **build**: `1` (estimated; no upstream versioning source)
- **Bundle id**: `app.kiniffel` (source: this build; not a registered Apple identifier)
- **Minimum macOS**: `11.0` (estimated; macroquad/miniquad target; Apple Silicon build host)
- **Architecture**: `aarch64-apple-darwin` (this machine, Apple Silicon). CI builds on `macos-latest`. Universal arm64+x86_64 not produced locally (no x86_64-apple-darwin toolchain here); `estimated`.
- **DMG verification**: `hdiutil verify` → checksum VALID; bundled binary `--screenshot` (2560×1600 PNG) and `--self-test` (move/act/hud all pass) re-verified. (source: this build)
- **GitHub Release**: `.github/workflows/release.yml` — on tag `v*` (or manual) on `macos-latest`, runs `package-macos.sh`, attaches `dist/KIniffel.dmg` to a GitHub Release via `softprops/action-gh-release`, `contents: write`. **Not triggered here** (no `gh`, no GitHub token, no network push in this environment); `estimated`, needs the repo + a tag to run.
- **Notarization**: not performed (needs Apple Developer account); first launch on another Mac may require right-click→Open. `estimated`.

## Screenshot no-focus limitation (re-stated)
- `--screenshot` draws ~120 frames and saves a PNG; it does **not** pause when unfocused, but macroquad 0.4.16 / miniquad 0.4.11 exposes **no** portable "open without taking focus / always-on-bottom / activate-ignoring-other-apps" switch, so the window may take focus on macOS. Previously-recorded unknown; not silently dropped. `estimated`.
