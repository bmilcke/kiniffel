# Web: large-screen layout, dice animation and turn pacing

Date: 2026-12-05
Status: awaiting approval

## Intent and why

The web version is currently phone-first: the whole game is capped at 520px
wide, the dice are flat pips with a short shake, auto-scroll jumps after every
roll, and computer turns move on before a human can follow them. On an iPad
this wastes most of the screen. The goal is to make the browser version feel
at home on a tablet and to make each roll and each computer turn readable,
without giving up the dependency-free static PWA.

## Goals

- Use tablet width: on wide screens show two player sheets side by side, with
  the current player on the left and the previous player on the right. In a
  two-player game the right sheet is the other player. On a phone keep the
  current single-sheet layout.
- Auto-scroll the scorecard to the best category only after the third throw.
  Never auto-scroll when Chance is the only best category.
- Slow computer turns enough to follow: keep the scored result on screen for
  about 1.2s, and lengthen the individual cup/think/hold/highlight steps.
- Replace the flat dice with CSS 3D cubes that visibly tumble through several
  faces on every throw, including when the result is unchanged.
- Keep the static web app dependency-free, keep the phone experience intact,
  and keep the existing scoring/AI behaviour unchanged.

## Non-goals

- No WebGL, Three.js, build step, or runtime dependency.
- No physically simulated dice, rounded-cube geometry, or lighting model.
- No changes to game rules, AI decisions, scoring, highscores, or the desktop
  Rust app.
- No redesign of the setup, rules, language, peek, or highscores overlays.

## Anti-goals

- Breaking the iPhone one-column layout or making the active scorecard hard to
  reach on a phone.
- Making computer turns so slow that a game drags (target: roughly 5.5s for a
  two-roll computer turn and about 7s for a three-roll turn, not more than
  about 8s).
- Animating dice when the user asked for reduced motion.
- Hiding the active sheet behind a peek overlay on a tablet.
- Losing the service-worker/asset build stamping.

## Constraints

- Vanilla JS UMD modules loaded as plain scripts; `web/tests/shell.test.js`
  asserts script order and asset paths.
- Tests run with `node --test web/tests/*.test.js`.
- Deployment is GitHub Pages; the Pages workflow stamps `__BUILD__` and the
  service-worker cache name.
- iOS Safari must be able to run the dice animation; CSS 3D transforms with
  `transform-style: preserve-3d` are the baseline.
- Any new visible string must exist in all seven languages (`de`, `en`, `fr`,
  `nl`, `es`, `pt`, `it`). Prefer reusing existing keys.

## Approaches considered

### Large-screen layout

- **A. Dice left, one scorecard right, upper/lower split inside the sheet.**
  Uses width efficiently and keeps all rows visible, but does not show another
  player's sheet.
- **B. Dice left, two player sheets right.** Current player and previous player
  side by side. Chosen: it matches the request, lets you watch the player who
  just acted, and still leaves a control rail. Cost: two sheets are narrower
  than one, so row padding and type need to shrink on a 768px portrait iPad.
- **C. Rust desktop style with all players as columns.** Best overview for two
  players, cramped for four on portrait iPad.

Decision: B, with the "previous player" fallback described below.

### Dice animation

- **CSS 3D cubes.** Six pip faces, perspective, multi-axis tumble, flat
  fallback. Chosen: no dependency, works on iPad Safari, small change surface.
- **Canvas/WebGL port of the Rust renderer.** Closer to the desktop look, but a
  separate mini-project with a fallback path and more battery use.

Decision: CSS 3D cubes.

### Computer-turn pacing

- **App-level delay.** Easy to add in `app.js`, but the authoritative game
  state would already have moved to the next player while the UI still showed
  the old one.
- **Game-level end phase.** Chosen: `game.js` holds the turn in a new
  `ai-end` phase, then advances. Testable without a DOM and keeps state and
  display consistent.

Decision: game-level `ai-end` phase.

## Design

### 1. Two-sheet wide layout

Restructure the game screen so the top bar and player strip span the width,
the left column holds the dice and actions, and the right column holds the
sheets:

```
#game-screen
  header.topbar
  #player-strip
  .game-table          status, meta, dice row, roll button, confirm bar
  .game-sheets         .sheet-panel.active + .sheet-panel.secondary
  #game-summary        sticky summary (left column on wide screens)
```

- Phone (`< 760px`): one column in the existing order; `.sheet-panel.secondary`
  is hidden; `#scorecard` is the active player's card as today.
- Wide (`>= 760px`): `.app-frame` may grow to about 1180px. `#game-screen`
  becomes a CSS grid with the table on the left (roughly 280–360px) and the
  two sheets on the right. `#game-summary` sits under the table in the left
  column. `.game-sheets` is a two-column grid; both sheets scroll
  independently if needed.
- Each `.sheet-panel` gets a small header with the player name and total.
  The active panel also shows the existing localized "active" badge. The
  secondary header is intentionally plain: name and total only, so no new
  translation key is needed.
- Each panel keeps the full existing scorecard: 13 category rows plus the six
  summary rows. Wide layouts reduce row padding and font size enough that two
  full sheets fit an iPad portrait screen; if they still do not fit, each
  panel scrolls independently. The active sheet remains the interactive one;
  the secondary sheet is read-only.
- A one-player game has no second person, so the secondary panel is hidden and
  the active panel uses the full right column.
- Setup and game-over screens get a narrower centred max-width on wide screens
  so they do not stretch into an unreadable form.

### 2. Previous-player sheet

- Add `lastActive` to the game state. It starts as `null`.
- `advanceTurn()` records the outgoing `active` as `lastActive`, then advances
  the active player and round exactly as `commitSelected()` does today.
- The secondary sheet is:
  - hidden in a one-player game; or
  - the other player in a two-player game; or
  - `lastActive` when it differs from the active player; or
  - the next player before anyone has had a turn.
- Clicking the player strip still opens the existing peek overlay for any
  player; the secondary sheet is additional context, not a replacement.

### 3. Scroll to the best category only after throw 3

- `state.scrollToBest` is set only when a human roll finishes with
  `rollsUsed === 3`.
- Computer rolls never set it.
- `scrollBestIntoView()` collects the best rows and targets a non-Chance best
  row. If Chance is the only best row, it does nothing. If there is another
  best row, that row is scrolled to.
- Category rows get a `data-category` attribute so the Chance exception can be
  detected without relying on row order.

### 4. Readable computer turns

Add a short end phase to the AI loop:

- New constants in `game.js`:
  - cup / first wait: about 0.7s
  - think after a roll: about 0.9s (this deliberately covers the 0.8s roll
    animation)
  - hold-and-reroll wait: about 0.7s
  - highlight the chosen category: about 1.1s
  - after committing, keep the result visible: about 1.2s
- A two-roll computer turn is therefore about 5.5s, a three-roll turn about
  7s.
- `commitSelected(state, options)` accepts `{ holdTurn: true }`. With that
  option it writes the score and sets `phase = 'ai-end'` with the end timer,
  but does not advance the player. Without it, human commits advance exactly
  as today.
- `tickAI` handles `ai-end`: when the timer expires it calls `advanceTurn()`
  and returns a `turn-start` event. App rendering then shows the next player.
- The existing `ai-wait-roll`, `ai-thinking`, `ai-wait-hold` and
  `ai-highlight` phases remain, just slower. Status texts stay as they are.
- The result stays on the active sheet during `ai-end`, so the human sees the
  category and points before the next turn appears.

### 5. CSS 3D dice

- Detect 3D support with `CSS.supports('transform-style', 'preserve-3d')`.
- When supported, a die is a button containing a `.die-cube` with six
  `.die-face` elements. Each face carries the existing 3x3 pip grid for its
  value. Faces are arranged as front 1, back 6, right 3, left 4, top 2,
  bottom 5 (opposite faces sum to 7).
- The cube is shown with a fixed perspective and a small per-die resting tilt
  so two or three faces are visible, giving depth. Held dice keep the existing
  gold lift/halo.
- A roll spins each unheld die for about 0.8s through multiple axes and several
  full turns, then settles on the final value. Held dice do not spin.
- The app keeps each die's current rotation angles in state. A roll starts from
  those angles and adds two or three full turns plus the rotation that brings
  the new value to the front, so a repeated value still visibly tumbles.
- After the animation the app renders the resting orientation; there is no
  visible snap because the final rendered angles equal the animation end.
- If 3D transforms are unavailable, fall back to the current flat die and
  shake. With `prefers-reduced-motion: reduce`, skip the tumble and show the
  final face immediately.
- Computer rolls use the same animation. The post-roll think delay is longer
  than the roll animation, and any AI event that arrives during an animation
  is queued until the animation finishes, so the animation is never cut off
  by the next AI phase.
- Build only six faces per die (54 pip spans per die at most). This is small
  enough for the current full re-render on each action and avoids a separate
  rendering framework.

### 6. Tests and verification

- Update `web/tests/game.test.js` for the new timers and `ai-end` phase.
- Add tests that:
  - `holdTurn` leaves the active player and card result in place and enters
    `ai-end`;
  - the end delay advances to the next player and records `lastActive`;
  - a completed game still ends directly without an end phase;
  - the existing human commit path is unchanged.
- Extend `web/tests/shell.test.js` for the new containers. A small
  `web/js/dice.js` UMD helper may hold the rotation math so it can be tested
  without a DOM; if added, update the shell script-order expectation.
- Run `node --test web/tests/*.test.js`.
- Manual browser check at phone width, iPad portrait (768px), and iPad
  landscape (1024px+); verify active/secondary sheets, scroll timing, AI
  pacing, and dice on both 3D and fallback paths.

## Decisions left to the builder

- Exact breakpoint value around 760px and exact left/right column proportions.
- Exact die size, perspective value, easing, and number of tumble turns within
  the 0.7–0.9s target.
- Whether the secondary header gets a subtle "last turn" label once nobody
  needs to translate it, or stays name-and-total only.
- Whether flat fallback dice also cycle faces during the shake, or only shake.
- Small visual details: shadow strength, resting tilt per die, and held-die
  halo.
