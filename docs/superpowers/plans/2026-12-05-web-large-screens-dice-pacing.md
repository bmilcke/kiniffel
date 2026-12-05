# Web Large-Screen Layout, Dice Animation and Turn Pacing Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Make the web version use tablet width with two player sheets, make computer turns readable, restrict auto-scroll to throw 3, and replace the flat dice with animated CSS 3D cubes.

**Architecture:** Keep the dependency-free static PWA. Add a tiny UMD dice-math module, move the AI result hold into `game.js` as an `ai-end` phase, expose testable helpers for the secondary player and scroll target, then wire a responsive two-column game screen and a CSS 3D die renderer in `app.js`/`styles.css`.

**Tech Stack:** Vanilla JavaScript, CSS 3D transforms, Node's built-in test runner.

**Spec:** `docs/superpowers/specs/2026-12-05-web-large-screens-dice-pacing-design.md`

## Global Constraints

- No runtime dependency, build step, or bundler. Plain `<script>` files only.
- The app must stay usable on iPhone in one column, and on iPad at 768px and 1024px.
- New visible text must exist in all seven languages (`de`, `en`, `fr`, `nl`, `es`, `pt`, `it`). Prefer reusing existing keys.
- `web/index.html` assets stay relative and keep the `?v=__BUILD__` stamp. The Pages workflow handles stamping.
- Script load order in `index.html` and `web/tests/shell.test.js` must stay in sync.
- Run tests with `node --test web/tests/*.test.js`.
- AI timings: cup `0.7`, think `0.9`, hold `0.7`, highlight `1.1`, end `1.2` seconds.
- Dice rotation is expressed in CSS degrees and rendered as `rotateX(...) rotateY(...) rotateZ(...)`.
- `prefers-reduced-motion: reduce` must skip motion; a browser without `transform-style: preserve-3d` must fall back to flat dice.
- Do not change scoring, AI decisions, highscores, or the Rust app.

## Review Focus

- A reroll lands on the same value as before; the die must still visibly tumble rather than look untouched.
- A browser without CSS 3D or a user with reduced motion must still show the final face, not a blank or spinning die.
- A one-player game on a wide screen must not show a duplicate sheet; a two-player game must show the other player.
- A third throw where Chance is the only best row must not scroll; another best row still should.
- An AI turn that scores the winning point must go to game over immediately, not sit in a hold phase.

---

### Task 1: Dice rotation math module

**Files:**
- Create: `web/js/dice.js`
- Create: `web/tests/dice.test.js`
- Modify: `web/index.html` (script list)
- Modify: `web/tests/shell.test.js` (expected script order)

**Interfaces:**
- Consumes: nothing.
- Produces: `window.KIniffelDice` / CommonJS export with:
  - `BASE_ROTATION`: object keyed by face value `1..6`, each `{ x, y, z }` in degrees
  - `restRotation(value: number, index: number): { x, y, z }`
  - `rollTo(from: { x, y, z }, value: number, index: number, random?: () => number): { from, to, target }`
  - `supports3d(win: object): boolean`

- [ ] **Step 1: Write the failing dice math tests**

Create `web/tests/dice.test.js`:

```js
const assert = require('node:assert/strict');
const test = require('node:test');
const Dice = require('../js/dice.js');

test('base rotations put each value on the expected cube face', () => {
  assert.deepEqual(Dice.BASE_ROTATION[1], { x: 0, y: 0, z: 0 });
  assert.deepEqual(Dice.BASE_ROTATION[6], { x: 0, y: 180, z: 0 });
  assert.deepEqual(Dice.BASE_ROTATION[3], { x: 0, y: -90, z: 0 });
  assert.deepEqual(Dice.BASE_ROTATION[4], { x: 0, y: 90, z: 0 });
  assert.deepEqual(Dice.BASE_ROTATION[2], { x: -90, y: 0, z: 0 });
  assert.deepEqual(Dice.BASE_ROTATION[5], { x: 90, y: 0, z: 0 });
});

test('a repeated value still gets full spins', () => {
  const from = Dice.restRotation(3, 0);
  const roll = Dice.rollTo(from, 3, 0, () => 0);
  assert.ok(roll.to.x - from.x >= 720, 'x spins at least two turns');
  assert.ok(roll.to.y - from.y >= 720, 'y spins at least two turns');
  assert.ok(roll.to.z - from.z >= 360, 'z spins at least one turn');
});

test('the target rotation is the resting rotation for the new value', () => {
  const roll = Dice.rollTo({ x: 0, y: 0, z: 0 }, 6, 2, () => 0.5);
  assert.deepEqual(roll.target, Dice.restRotation(6, 2));
});

test('3d support is detected from CSS.supports', () => {
  assert.equal(Dice.supports3d({ CSS: { supports: () => true } }), true);
  assert.equal(Dice.supports3d({ CSS: { supports: () => false } }), false);
  assert.equal(Dice.supports3d({}), false);
});
```

- [ ] **Step 2: Run the test and verify it fails**

Run: `node --test web/tests/dice.test.js`
Expected: FAIL because `../js/dice.js` cannot be found.

- [ ] **Step 3: Implement the dice module**

Create `web/js/dice.js` as a UMD module matching the existing `rules.js`/`game.js` pattern. Implement:

- `BASE_ROTATION` exactly as asserted above.
- `restRotation(value, index)`: base rotation plus a small deterministic tilt, e.g.
  `x = base.x + (index % 2 === 0 ? 8 : -8)`, `y = base.y + ((index % 3) - 1) * 5`,
  `z = 0`.
- `rollTo(from, value, index, random = Math.random)`: compute `target = restRotation(value, index)`,
  choose `turns = 2 + Math.floor(random() * 2)`, then increase each angle by
  whole 360° steps until `to.x >= from.x + turns * 360`, `to.y >= from.y + turns * 360`,
  and `to.z >= from.z + 360`.
- `supports3d(win)`: return `Boolean(win && win.CSS && win.CSS.supports && win.CSS.supports('transform-style', 'preserve-3d'))`.

- [ ] **Step 4: Run the dice math tests and verify they pass**

Run: `node --test web/tests/dice.test.js`
Expected: PASS for all four tests.

- [ ] **Step 5: Wire the module into the page and shell test**

In `web/index.html`, add `<script src="js/dice.js?v=__BUILD__"></script>` after `js/game.js` and before `js/confetti.js`.

Update the expected list in `web/tests/shell.test.js` to:

```js
[
  'js/i18n.js',
  'js/rules.js',
  'js/ai.js',
  'js/storage.js',
  'js/game.js',
  'js/dice.js',
  'js/confetti.js',
  'js/app.js',
]
```

Update the browser-like context test in `web/tests/shell.test.js` to include
`'dice.js'` in the loaded file list and assert that `context.KIniffelDice` is
an object.

- [ ] **Step 6: Run the shell and dice tests**

Run: `node --test web/tests/shell.test.js web/tests/dice.test.js`
Expected: PASS.

- [ ] **Step 7: Commit**

```bash
git add web/js/dice.js web/tests/dice.test.js web/index.html web/tests/shell.test.js
git commit -m "feat(web): add testable CSS 3D dice rotation math"
```

---

### Task 2: Turn state, AI pacing and scroll helpers

**Files:**
- Modify: `web/js/game.js`
- Modify: `web/tests/game.test.js`

**Interfaces:**
- Consumes: `Rules` (already present).
- Produces:
  - `Game.AI_TIMINGS` = `{ cup: 0.7, think: 0.9, hold: 0.7, highlight: 1.1, end: 1.2 }`
  - `state.lastActive: number | null`
  - `Game.secondaryPlayerIndex(state): number | null`
  - `Game.autoScrollCategory(state): number | null`
  - `Game.commitSelected(state, options?: { holdTurn?: boolean })`
  - `tickAI` returns `{ type: 'turn-start' }` when the `ai-end` hold expires.

- [ ] **Step 1: Write the failing game-state tests**

Add these tests to `web/tests/game.test.js` and update the existing AI timer assertions to use `Game.AI_TIMINGS`:

```js
test('human commits still advance immediately and record the previous player', () => {
  const state = newGame();
  assert.equal(state.lastActive, null);
  Game.rollUnheld(state);
  Game.selectCategory(state, Rules.CAT.CHANCE);
  Game.commitSelected(state);
  assert.equal(state.active, 1);
  assert.equal(state.lastActive, 0);
});

test('a held AI commit keeps the result on screen until the end delay', () => {
  const state = newGame([{ name: 'A', kind: 'human' }, { name: 'Bot', kind: 'computer' }]);
  Game.rollUnheld(state);
  Game.selectCategory(state, Rules.CAT.CHANCE);
  Game.commitSelected(state);
  for (let i = 0; i < 20 && state.phase !== 'ai-highlight'; i += 1) {
    Game.tickAI(state, 10);
  }
  const result = Game.tickAI(state, 10);
  assert.equal(result.type, 'committed');
  assert.equal(state.active, 1, 'still the computer while the result is held');
  assert.equal(state.phase, 'ai-end');
  assert.equal(state.aiTimer, Game.AI_TIMINGS.end);

  const next = Game.tickAI(state, Game.AI_TIMINGS.end + 0.01);
  assert.equal(next.type, 'turn-start');
  assert.equal(state.active, 0);
  assert.equal(state.lastActive, 1);
  assert.equal(state.phase, 'human');
});

test('auto-scroll waits for the third throw and skips Chance-only results', () => {
  const state = newGame();
  state.dice = [1, 1, 2, 2, 6];
  state.rollsUsed = 1;
  assert.equal(Game.autoScrollCategory(state), null);

  state.rollsUsed = 3;
  assert.equal(Game.autoScrollCategory(state), null, 'Chance is the only best row');

  state.dice = [6, 6, 6, 6, 6];
  assert.equal(Game.autoScrollCategory(state), Rules.CAT.KNIFFEL);
});

test('secondary player is hidden for solo, other player for two, last player for three or more', () => {
  const solo = newGame([{ name: 'A', kind: 'human' }]);
  assert.equal(Game.secondaryPlayerIndex(solo), null);

  const two = newGame([{ name: 'A', kind: 'human' }, { name: 'B', kind: 'human' }]);
  assert.equal(Game.secondaryPlayerIndex(two), 1);

  const three = newGame([
    { name: 'A', kind: 'human' },
    { name: 'B', kind: 'human' },
    { name: 'C', kind: 'human' },
  ]);
  assert.equal(Game.secondaryPlayerIndex(three), 1, 'next player before the first turn');
  three.lastActive = 2;
  assert.equal(Game.secondaryPlayerIndex(three), 2);
  three.lastActive = three.active;
  assert.equal(Game.secondaryPlayerIndex(three), 1);
});

test('a held commit that finishes the game goes straight to game over', () => {
  const state = newGame([{ name: 'A', kind: 'human' }]);
  const card = state.players[0].card;
  for (const cat of Rules.ALL.slice(0, 12)) Rules.set(card, cat, 0);
  Game.rollUnheld(state);
  Game.selectCategory(state, Rules.CAT.CHANCE);
  const result = Game.commitSelected(state, { holdTurn: true });
  assert.equal(result.gameOver, true);
  assert.equal(state.screen, 'gameover');
});
```

Update the existing `AI turn rolls, holds, highlights and commits` test so it expects:

- `state.aiTimer === Game.AI_TIMINGS.cup` after the human commit.
- `Game.AI_TIMINGS.think` after a roll.
- `Game.AI_TIMINGS.hold` after holding.
- `Game.AI_TIMINGS.highlight` after the highlight.
- The `highlight` tick returns `committed` but `state.active` is still `1` and
  `state.phase === 'ai-end'`.
- A following `Game.tickAI(state, Game.AI_TIMINGS.end + 0.01)` returns
  `turn-start` and advances to player `0`.

- [ ] **Step 2: Run the game tests and verify they fail**

Run: `node --test web/tests/game.test.js`
Expected: FAIL because `Game.AI_TIMINGS`, `state.lastActive`, `Game.secondaryPlayerIndex`, `Game.autoScrollCategory`, and the `ai-end` phase do not exist.

- [ ] **Step 3: Implement turn state and pacing in `game.js`**

Add the timings constant, `lastActive: null` in `createGame`, and `advanceTurn(state)`:

```js
const AI_TIMINGS = Object.freeze({
  cup: 0.7,
  think: 0.9,
  hold: 0.7,
  highlight: 1.1,
  end: 1.2,
});

function advanceTurn(state) {
  state.lastActive = state.active;
  state.active = (state.active + 1) % state.players.length;
  if (state.active === 0) state.round += 1;
  beginTurn(state);
}
```

Use `AI_TIMINGS.cup`, `.think`, `.hold`, `.highlight` in `beginTurn` and `tickAI`.
Change `commitSelected(state, options)` so after writing the score:

```js
if (state.players.every((entry) => Rules.isComplete(entry.card))) {
  state.screen = 'gameover';
  result.gameOver = true;
  return result;
}

if (options && options.holdTurn) {
  state.phase = 'ai-end';
  state.aiTimer = AI_TIMINGS.end;
  return result;
}

advanceTurn(state);
return result;
```

In `tickAI`:

- `ai-highlight` calls `commitSelected(state, { holdTurn: true })`.
- Add `case 'ai-end': advanceTurn(state); return { type: 'turn-start' };`.

Implement the helpers:

```js
function secondaryPlayerIndex(state) {
  const count = state.players.length;
  if (count < 2) return null;
  if (count === 2) return (state.active + 1) % 2;
  if (state.lastActive !== null && state.lastActive !== state.active) {
    return state.lastActive;
  }
  return (state.active + 1) % count;
}

function autoScrollCategory(state) {
  if (!state || state.screen !== 'playing' || state.rollsUsed < 3) return null;
  const card = state.players[state.active].card;
  const target = Rules.bestCategories(card, state.dice)
    .find((cat) => cat !== Rules.CAT.CHANCE);
  return target === undefined ? null : target;
}
```

Export `AI_TIMINGS`, `secondaryPlayerIndex`, and `autoScrollCategory` from the game module.

- [ ] **Step 4: Run the game tests and verify they pass**

Run: `node --test web/tests/game.test.js`
Expected: PASS.

- [ ] **Step 5: Commit**

```bash
git add web/js/game.js web/tests/game.test.js
git commit -m "feat(web): pace AI turns and expose layout/scroll helpers"
```

---

### Task 3: Two-sheet game screen markup and responsive CSS

**Files:**
- Modify: `web/index.html`
- Modify: `web/styles.css`
- Modify: `web/tests/shell.test.js`

**Interfaces:**
- Consumes: existing game IDs (`game-status`, `game-meta`, `dice-row`, `roll-button`, `confirm-bar`, `scorecard`, `game-summary`, `player-strip`).
- Produces these DOM hooks for Task 4:
  - `.game-table`, `.game-sheets`
  - `#active-sheet-name`, `#active-sheet-total`, `#active-sheet-badge`
  - `#secondary-sheet`, `#secondary-sheet-name`, `#secondary-sheet-total`, `#secondary-scorecard`
  - `.sheet-panel`, `.sheet-head`, `.sheet-name`, `.sheet-meta`, `.sheet-total`, `.sheet-badge`

- [ ] **Step 1: Write the failing shell assertions**

Add to `web/tests/shell.test.js`:

```js
test('game screen has a control rail and two sheet panels', () => {
  assert.match(html, /class=["'][^"']*game-table/);
  assert.match(html, /class=["'][^"']*game-sheets/);
  assert.match(html, /id=["']secondary-sheet["']/);
  assert.match(html, /id=["']secondary-scorecard["']/);
  assert.match(html, /id=["']active-sheet-name["']/);
  assert.match(html, /id=["']active-sheet-total["']/);
});

test('wide layout uses a two-column breakpoint', () => {
  const css = fs.readFileSync(path.join(webRoot, 'styles.css'), 'utf8');
  assert.match(css, /@media\s*\(min-width:\s*760px\)/);
  assert.match(css, /\.game-sheets\s*\{[^}]*grid-template-columns/);
});
```

- [ ] **Step 2: Run the shell test and verify it fails**

Run: `node --test web/tests/shell.test.js`
Expected: FAIL on the missing classes and IDs.

- [ ] **Step 3: Restructure the game screen markup**

Replace the contents of `#game-screen` (keeping the header and player strip) with this shape:

```html
<header class="topbar">
  <h1 id="game-title">KIniffel</h1>
  <button id="menu-button" class="icon-button" type="button" data-i18n="menu">Menü</button>
</header>
<div id="player-strip" class="player-strip"></div>
<div class="game-table">
  <p id="game-status" class="status-line"></p>
  <p id="game-meta" class="game-meta"></p>
  <div id="dice-row" class="dice-row"></div>
  <button id="roll-button" class="primary-button" type="button" data-i18n="roll_btn">Würfeln</button>
  <div id="confirm-bar" class="confirm-bar hidden">
    <button id="confirm-score" class="primary-button" type="button"></button>
    <button id="cancel-score" class="secondary-button" type="button" data-i18n="cancel">Abbrechen</button>
  </div>
</div>
<div class="game-sheets">
  <section class="sheet-panel active-sheet">
    <header class="sheet-head">
      <span id="active-sheet-name" class="sheet-name"></span>
      <span class="sheet-meta">
        <span id="active-sheet-badge" class="sheet-badge"></span>
        <strong id="active-sheet-total" class="sheet-total"></strong>
      </span>
    </header>
    <div id="scorecard" class="scorecard"></div>
  </section>
  <section id="secondary-sheet" class="sheet-panel secondary-sheet">
    <header class="sheet-head">
      <span id="secondary-sheet-name" class="sheet-name"></span>
      <strong id="secondary-sheet-total" class="sheet-total"></strong>
    </header>
    <div id="secondary-scorecard" class="scorecard"></div>
  </section>
</div>
<div id="game-summary" class="game-summary"></div>
```

- [ ] **Step 4: Add the responsive layout CSS**

In `web/styles.css`:

- Let `.app-frame` grow to `max-width: 1180px`; keep the phone width comfortable by leaving the existing padding rules.
- Centre `#setup-screen` and `#gameover-screen` with a narrower max-width on wide screens.
- Keep `#game-screen` as a flex column on phones.
- At `@media (min-width: 760px)`:
  - Make `#game-screen` a grid:
    ```css
    grid-template-columns: minmax(300px, 0.85fr) minmax(0, 1.6fr);
    grid-template-areas:
      "topbar topbar"
      "strip strip"
      "table sheets"
      "summary sheets";
    ```
  - Assign `grid-area` explicitly: `#game-screen > .topbar` → `topbar`,
    `#player-strip` → `strip`, `.game-table` → `table`, `.game-sheets` →
    `sheets`, `#game-summary` → `summary`.
  - `.game-sheets` is a two-column grid with a gap and `min-height: 0`.
  - `.game-sheets.single` collapses to one column; Task 4 adds this class when
    there is no secondary player.
  - `#secondary-sheet` is visible by default on wide screens, but still respects `.hidden`.
  - `.sheet-panel` is a flex column with `min-height: 0`; its `.scorecard` keeps `flex: 1 1 0; overflow-y: auto`.
  - Reduce `.score-row` padding/font size slightly in the wide sheets so two full 19-row cards fit an iPad portrait. Keep mobile rows at 44px.
- On phones (`max-width: 759px`), hide `#secondary-sheet` and keep the existing single-column order: table, active sheet, summary.
- Add the sheet header styles: `.sheet-head` flex row, name truncated, total emphasised, `.sheet-badge` small gold uppercase text.

- [ ] **Step 5: Run the shell test and verify it passes**

Run: `node --test web/tests/shell.test.js`
Expected: PASS.

- [ ] **Step 6: Commit**

```bash
git add web/index.html web/styles.css web/tests/shell.test.js
git commit -m "feat(web): add responsive two-sheet game layout"
```

---

### Task 4: Render the two sheets and gate auto-scroll

**Files:**
- Modify: `web/js/app.js`
- Modify: `web/tests/shell.test.js`

**Interfaces:**
- Consumes: `Game.secondaryPlayerIndex`, `Game.autoScrollCategory`, and the DOM hooks from Task 3.
- Produces:
  - `renderSheetHeaders()`
  - `renderSecondarySheet()`
  - category rows carrying `data-category="<number>"`
  - `scrollBestIntoView()` scrolling only to `Game.autoScrollCategory(state.game)`

- [ ] **Step 1: Write the failing app source assertions**

Add to `web/tests/shell.test.js`:

```js
test('app renders the secondary sheet and uses the scroll helper', () => {
  const app = fs.readFileSync(path.join(webRoot, 'js', 'app.js'), 'utf8');
  assert.match(app, /secondary-scorecard/);
  assert.match(app, /Game\.secondaryPlayerIndex/);
  assert.match(app, /Game\.autoScrollCategory/);
  assert.match(app, /dataset\.category/);
});
```

- [ ] **Step 2: Run the shell test and verify it fails**

Run: `node --test web/tests/shell.test.js`
Expected: FAIL on the missing references.

- [ ] **Step 3: Implement the sheet rendering and scroll gate in `app.js`**

Add:

```js
function renderSheetHeaders() {
  const game = state.game;
  const active = game.players[game.active];
  document.getElementById('active-sheet-name').textContent = active.name;
  document.getElementById('active-sheet-total').textContent = String(Game.playerTotal(game, game.active));
  document.getElementById('active-sheet-badge').textContent = t('active');

  const index = Game.secondaryPlayerIndex(game);
  const panel = document.getElementById('secondary-sheet');
  const sheets = document.querySelector('.game-sheets');
  sheets.classList.toggle('single', index === null);
  if (index === null) {
    panel.classList.add('hidden');
    return;
  }
  panel.classList.remove('hidden');
  document.getElementById('secondary-sheet-name').textContent = game.players[index].name;
  document.getElementById('secondary-sheet-total').textContent = String(Game.playerTotal(game, index));
}

function renderSecondarySheet() {
  const index = Game.secondaryPlayerIndex(state.game);
  if (index === null) return;
  renderScorecard(state.game.players[index].card, {
    container: document.getElementById('secondary-scorecard'),
    interactive: false,
    dice: state.game.dice,
    rollsUsed: 0,
    selected: null,
  });
}
```

Call both from `renderGame()` after `renderPlayerStrip()` and before `renderSummary()`.

In `appendRow`, accept `options.category` and set:

```js
if (options.category !== undefined) row.dataset.category = String(options.category);
```

Pass `category: cat` from the category loop in `renderScorecard`.

In `setStatus()`, add a case for the new hold phase that reuses the existing
translation key, so the human reads what the computer just scored:

```js
case 'ai-end': {
  const scored = state.game.lastScored;
  status.textContent = scored
    ? t('status_ai_scores', [player.name, scored.points, t(Rules.meta(scored.category).labelKey)])
    : t('ai_playing', [player.name]);
  break;
}
```

Replace the body of `scrollBestIntoView()` with:

```js
function scrollBestIntoView() {
  if (!state.scrollToBest) return;
  state.scrollToBest = false;
  const category = Game.autoScrollCategory(state.game);
  if (category === null) return;
  const container = document.getElementById('scorecard');
  const row = container.querySelector(`.score-row[data-category="${category}"]`);
  if (!row) return;

  const containerRect = container.getBoundingClientRect();
  const rowRect = row.getBoundingClientRect();
  const margin = 8;
  const fullyVisible =
    rowRect.top >= containerRect.top + margin &&
    rowRect.bottom <= containerRect.bottom - margin;
  if (fullyVisible) return;

  const reduced = window.matchMedia && window.matchMedia('(prefers-reduced-motion: reduce)').matches;
  row.scrollIntoView({ block: 'center', behavior: reduced ? 'auto' : 'smooth' });
}
```

In `animateRoll`, replace both places that set `state.scrollToBest = true`
(the reduced-motion early return and the post-animation timeout) with:

```js
state.scrollToBest = Boolean(Game.autoScrollCategory(state.game));
```

In the `requestAnimationFrame` loop, remove the line that sets
`state.scrollToBest = true` when an AI `rolled` event arrives. AI rolls must
never auto-scroll.

- [ ] **Step 4: Run the web tests**

Run: `node --test web/tests/*.test.js`
Expected: PASS.

- [ ] **Step 5: Commit**

```bash
git add web/js/app.js web/tests/shell.test.js
git commit -m "feat(web): render opponent sheet and gate best-row scrolling"
```

---

### Task 5: CSS 3D dice rendering and animation

**Files:**
- Modify: `web/js/app.js`
- Modify: `web/styles.css`
- Modify: `web/tests/shell.test.js`

**Interfaces:**
- Consumes: `window.KIniffelDice` from Task 1, `#dice-row`, `game.dice`, `game.held`.
- Produces:
  - `state.dieAngles: Array<{ x, y, z }>`
  - `state.dieTargets: Array<{ x, y, z }>`
  - `state.dieRollFrom: Array<{ x, y, z }>`
  - `state.animating: boolean`
  - `state.pendingAiEvent: object | null`
  - `animateRoll(options: { autoScroll?: boolean })`
  - dice DOM built as `.die.die-3d` with `.die-cube`/`.die-face`, or `.die.die-flat` fallback.

- [ ] **Step 1: Write the failing dice UI assertions**

Add to `web/tests/shell.test.js`:

```js
test('the web shell ships CSS 3D dice with a flat fallback', () => {
  const css = fs.readFileSync(path.join(webRoot, 'styles.css'), 'utf8');
  const app = fs.readFileSync(path.join(webRoot, 'js', 'app.js'), 'utf8');
  assert.match(css, /preserve-3d/);
  assert.match(css, /\.die-cube/);
  assert.match(css, /@keyframes\s+die-3d-tumble/);
  assert.match(css, /\.die-flat/);
  assert.match(app, /KIniffelDice/);
});
```

- [ ] **Step 2: Run the shell test and verify it fails**

Run: `node --test web/tests/shell.test.js`
Expected: FAIL on the missing dice CSS and app reference.

- [ ] **Step 3: Implement the 3D dice renderer in `app.js`**

At the top of `app.js`, add `const Dice = window.KIniffelDice;`.

Add state fields:

```js
dieAngles: [],
dieTargets: [],
dieRollFrom: [],
pendingAiEvent: null,
```

Add helpers:

- `ensureDieAngles()`: if `state.dieAngles.length !== 5`, fill it with
  `state.game.dice.map((value, index) => Dice.restRotation(value, index))`.
- `dieFace(value)`: create `span.die-face.face-<value>` containing `pipGrid(value)`.
- `createDie3d(index)`: create the button, `.die-cube`, and all six faces.
- `createDieFlat(index)`: the old flat button with a direct `pipGrid`.
- `prefersReducedMotion()`: read `matchMedia('(prefers-reduced-motion: reduce)')`.

`renderDice()` should:

- Call `ensureDieAngles()`.
- Use `Dice.supports3d(window)` to choose 3D or flat.
- For 3D resting dice, set `--rx`, `--ry`, `--rz` from `state.dieAngles[index]`
  (append `deg`, e.g. `element.style.setProperty('--rx', `${angle.x}deg`)`).
- For 3D rolling dice, set `--from-x/y/z` from `state.dieRollFrom[index]` and
  `--to-x/y/z` from `state.dieAngles[index]` (also with `deg`), and add
  `.die-rolling` only to unheld dice.
- Keep the existing held class/label, disabled state, click handler, and
  `aria-label`.
- Add `.rolling` to `#dice-row` only in the flat fallback while animating.

`animateRoll({ autoScroll })` should:

- Read `prefersReducedMotion()` and `Dice.supports3d(window)`.
- Copy the current angles into `state.dieTargets` first so held dice keep
  their target. For each unheld die in 3D mode, compute
  `Dice.rollTo(state.dieAngles[i], game.dice[i], i, Math.random)`; store
  `state.dieRollFrom = state.dieAngles.slice()` and set
  `state.dieAngles[i] = roll.to`, `state.dieTargets[i] = roll.target`.
- If motion is reduced, render the final state immediately: in 3D mode set
  `state.dieAngles[i] = roll.target` for each unheld die, set
  `state.animating = false`, set
  `state.scrollToBest = autoScroll ? Boolean(Game.autoScrollCategory(state.game)) : false`,
  call `renderGame()`, and return.
- Otherwise set `state.animating = true`, call `renderGame()`, and use
  `window.setTimeout` for `800ms` (3D) or the existing `300ms` flat shake
  (3D unsupported).
- On timeout: set `state.animating = false`, replace `state.dieAngles` with
  `state.dieTargets` in 3D mode, set `state.scrollToBest` only when
  `autoScroll` is true, call `renderGame()`, then process
  `state.pendingAiEvent` if present.

Update the human roll button handler to call
`animateRoll({ autoScroll: true })`.

In the animation frame loop:

- Run `Game.tickAI` normally.
- When an event arrives while `state.animating`, store it in
  `state.pendingAiEvent` and do not render yet.
- Otherwise handle it:
  - `rolled` → `state.aiEvent = event; animateRoll({ autoScroll: false });`
  - `committed` + `gameOver` → `renderGameOver()`
  - anything else → `state.aiEvent = event; renderGame();`
- After an animation finishes, handle the pending event through the same helper.

Also reset `state.dieAngles = []`, `state.dieTargets = []`,
`state.dieRollFrom = []`, and `state.animating = false` when starting a game,
playing again, or returning to setup.

- [ ] **Step 4: Add the 3D dice CSS**

In `web/styles.css`:

- Set `--die-size` on `.dice-row` (about `clamp(50px, 14vw, 64px)` on phones,
  `clamp(50px, 5.5vw, 60px)` in the wide layout) and `perspective: 900px`.
- `.die` becomes a transparent button of size `var(--die-size)` with no border,
  padding, or background.
- `.die-flat` keeps the old cream face, border, radius, padding, and shadow.
- `.die-3d` sets `--die-half: calc(var(--die-size) / 2)` and contains
  `.die-cube` with `transform-style: preserve-3d` and
  `transform: rotateX(var(--rx, 0deg)) rotateY(var(--ry, 0deg)) rotateZ(var(--rz, 0deg))`.
- `.die-face` is absolutely positioned, cream, rounded, with
  `backface-visibility: hidden`, and the six faces use:
  ```css
  .face-1 { transform: rotateY(0deg) translateZ(var(--die-half)); }
  .face-6 { transform: rotateY(180deg) translateZ(var(--die-half)); }
  .face-3 { transform: rotateY(90deg) translateZ(var(--die-half)); }
  .face-4 { transform: rotateY(-90deg) translateZ(var(--die-half)); }
  .face-2 { transform: rotateX(90deg) translateZ(var(--die-half)); }
  .face-5 { transform: rotateX(-90deg) translateZ(var(--die-half)); }
  ```
- `.die-rolling .die-cube` uses
  `animation: die-3d-tumble 800ms cubic-bezier(0.2, 0.75, 0.25, 1) both;`
  with keyframes from `--from-*` to `--to-*`.
- Keep the old shake animation under `.die-flat` only.
- Keep the held lift/halo and label; add a gold outline/filter for held 3D dice.
- In `@media (prefers-reduced-motion: reduce)`, disable the tumble and shake.

- [ ] **Step 5: Run the web tests**

Run: `node --test web/tests/*.test.js`
Expected: PASS.

- [ ] **Step 6: Commit**

```bash
git add web/js/app.js web/styles.css web/tests/shell.test.js
git commit -m "feat(web): animate dice as CSS 3D cubes"
```

---

### Task 6: Documentation and final verification

**Files:**
- Modify: `web/README.md`

**Interfaces:**
- Consumes: everything above.
- Produces: documented tablet layout and dice behaviour; a clean test run.

- [ ] **Step 1: Document the new behaviour**

Add a short section to `web/README.md`:

```markdown
## Tablet and dice

On screens 760px and wider the game uses a two-column layout: dice and actions
on the left, the active player's sheet plus the previous player's sheet on the
right. One-player games show only the active sheet.

Dice are CSS 3D cubes where the browser supports `transform-style: preserve-3d`.
Other browsers, and users who prefer reduced motion, get flat dice without the
tumble. The roll animation lasts about 0.8s and deliberately shows several
faces even when the result does not change.
```

- [ ] **Step 2: Run the full test suite**

Run: `node --test web/tests/*.test.js`
Expected: all tests PASS.

- [ ] **Step 3: Run the manual browser checks**

Start the local server:

```sh
python3 -m http.server -d web 8080
```

Check at phone width (about 390px), iPad portrait (768px), and iPad landscape
(1024px+):

- Phone: one column, second sheet hidden, dice usable.
- iPad: dice/actions left; two sheets right; solo game shows one sheet.
- Roll three times: scorecard scrolls to the best row only on throw 3.
- Force a Chance-only best result: no scroll.
- Watch a computer turn: you can read the category and points before the next
  player becomes active.
- Roll the same value twice: the die still visibly tumbles.
- Enable reduced motion: no tumble, final face visible.

- [ ] **Step 4: Commit**

```bash
git add web/README.md
git commit -m "docs(web): describe tablet layout and 3D dice"
```

---

## Self-Review

- Spec coverage: two-sheet wide layout (Task 3/4), previous-player fallback
  (Task 2/4), scroll gate and Chance exception (Task 2/4), AI pacing and hold
  (Task 2), CSS 3D dice and fallback (Task 1/5), tests and docs (Tasks 1–6).
- Review-focus coverage: repeated value (Task 1 test), unsupported 3D/reduced
  motion (Task 1 `supports3d` test plus Task 5 CSS), solo/two-player secondary
  sheet (Task 2 test), Chance-only scroll (Task 2 test), AI game-winning commit
  (Task 2 test).
- Type consistency: `Rotation` is always `{ x, y, z }`; `secondaryPlayerIndex`
  and `autoScrollCategory` return `number | null`; `AI_TIMINGS` keys are used
  consistently.
