# Kniffel — Mechanics & Tuning Sheet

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
- **Keep only what helps**: never keeps superfluous dice; with a pair or better keeps every die showing the most frequent face (tie: higher face) to chase Kniffel/Pasch/upper Par-3; with no pair keeps pieces of the nearest 4+ consecutive run to chase a straight; otherwise rerolls all (estimated)
- **Immediate stops**: scores `Kniffel` immediately when open; scores `Große Straße` immediately when open (estimated)
- **Scoring utility**: picks the open category with highest `category_utility` = points + adjustments (estimated)
- **Upper bonus weight**: `+1.35` bonus multiplier per par-point while upper bonus is still reachable, strongly pursuing ≥ 63 upper total; `+35` once a category reaches/secures ≥ 63 (estimated)
- **Zero-sacrifice preference**: avoids zeroing `Kniffel`, `Große Straße`, `Kleine Straße`, and `Full House` early; prefers sacrificing `Einser` or `Zweier` when forced to cross out a category (estimated)
- **Exact expectation helper**: `expected_utility_after_reroll` evaluates all `2^5 = 32` keep/reroll masks across exact single-roll dice distributions (`6^k` outcomes, ≤ `6^5 = 7776` per mask); used by the `probe` tool (estimated)

## Controls
- **Click player name (Setup or Scorecard header)**: Rename any player inline (`Tab` cycles players, `×` clears, `Enter`/`Esc` confirms) (source: user follow-up request)
- **Click `Würfeln` / `Space`**: Roll unheld dice (estimated)
- **Click any die / Keys `1`–`5`**: Toggle hold (`Behalten`) on die 1–5 after the first roll (estimated)
- **Hover & Click category cell**: Preview score & Bonusstatus delta, then record score (estimated)
- **Arrow Up/Down + `Enter`**: Keyboard navigation for scoring categories (estimated)
- **`R` / `Regeln` button**: Toggle rules & Bonusstatus help overlay (estimated)
- **`N` / `Neues Spiel` button**: Return to player setup (estimated)

## Kniffel Rules Fidelity & Known Divergences
- **Base rules**: classic Kniffel (Yahtzee-style), 5 dice, 3 rolls/turn, 13 categories, upper +35 @ ≥63, standard lower-section values (source: standard Kniffel rules)
- **Bonusstatus** (extra requested feature, not in original Kniffel): `sum(score - 3*face)` over *filled* upper cells only; open cells count as nothing yet (source: user request); final Bonusstatus `= upper total - 63`; `≥ 0` ⇔ +35 bonus secured
- **Kniffel-Bonus**: official Kniffel rule — once Kniffel is scored 50, **every further Kniffel rolled adds +100** on top of the cell value (`KNIFFEL_BONUS_POINTS = 100`); counted per player, added to Endsumme, shown via status message (source: standard Kniffel rules); only applies while Kniffel field already has 50
- **Kniffel-Joker**: extra Kniffel while Kniffel already scored 50 → Full House 25 / Kleine Straße 30 / Große Straße 40 full on any open cell, plus +100 Kniffel-Bonus; upper matching cell gets its normal value if free; **strict official Joker order NOT enforced** (matching open upper cell first / open lower cell) (estimated)
- **Full House** = 3+2 distinct; 5-of-a-kind scores 0 in Full House unless Kniffel-Joker applies (source: standard Kniffel rules)

## Enterable-Row Highlighting (user requirement)
- **After each roll**, while the active human can score and dice aren't animating, every still-free row in the scorecard where a value **!= 0** can be entered is **greenish underlaid** (`0.30,0.78,0.48,0.24`); filled rows are never highlighted (source: user request)
- **Value tested** = exact cell value that would be written (score_category + Kniffel-Joker); `0` rows are not underlaid (source: user request)
- **Best marked (intense green + bold)**: the free row(s) with the largest enterable value (ties: all tied rows; highest must be > 0) get a **more intense green tone** (`0.14,0.72,0.38,0.52`) and **bold font** (row label + value); computed by `rules::best_categories` (source: user request)
  - Example: dice 3,5,2,5,4 → Kleine Straße (30) intense + bold; Fünfer 10 / Vierer 4 / Dreier 3 / Chance 19 greenish; fields already filled not marked (source: user request)
- **Rule 1 — Chance only when nothing else is possible** (user): `Chance` is only marked **best** if no other open category can score any points (> 0) with the current dice; it stays greenish-underlaid (it always scores total) but loses the intense/bold best mark (source: user request)
- **Rule 2 — upper section preferred over Pasch** (user): when `Dreierpasch` or `Viererpasch` would be marked best AND the open matching upper category (`Einser`..`Sechser` for the face with ≥ 3 dice) has **Bonusstatus ≥ 0** once filled with the matching dice (`count * face - 3 * face >= 0`, i.e. at least Par 3), mark the upper category **instead** and drop the Pasch mark (source: user request)
  - If the matching upper field is already filled, or its contribution would be < 0, the Pasch mark is kept (source: user request / estimated)
- **Kniffel-Bonus +100 is shown separately** and does not change which cell value counts for "best" (source: user request / estimated)
- **Layer order**: base row → greenish underlay → intense highest → hover/selection → score-flash; Kniffel-Bonus +100 is shown separately and does not change which cell value counts for "highest" (source: user request / estimated)
- **Color values**: greenish underlay + intense tone are chosen colors (estimated; no original evidence)

## Runtime Modes (CLI)
- **`--screenshot <file.png>`**: draws ~120 frames, saves window PNG, exits 0; creates parent dirs; keeps drawing while unfocused (source: task)
- **`--self-test <file.json>`**: scripted input drives move/act/hud checks, writes `{"version":1,"steps":[...]}`, exits 0 (source: task)
- **Window-no-focus**: screenshot mode does not activate the app on macOS; this stack (miniquad 0.4.11) exposes no portable no-focus / always-on-bottom API; on Windows always-on-bottom is not wired (estimated; not verifiable on this machine)
- **screenshot frames**: `120` (source: task)
- **window**: `1280×800` logical, `high_dpi` on → e.g. 2560×1600 px on Retina (estimated)
- **`--preview-playing` / `--preview-gameover`**: extra visual inspection previews (estimated)
