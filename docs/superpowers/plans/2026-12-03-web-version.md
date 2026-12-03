# KIniffel Web Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Build a static, touch-first browser version of KIniffel that runs on an iPhone 12 mini in Safari, with the desktop rules and expected-value AI.

**Architecture:** Vanilla HTML/CSS/JavaScript under `web/`, no build step. Pure game logic (`rules`, `ai`, `game`, `storage`, `i18n`) lives in UMD-style modules that run in the browser and in Node's test runner. `app.js` owns the DOM, rendering and the animation-frame loop. A GitHub Pages workflow deploys `web/`.

**Tech Stack:** HTML, CSS, vanilla JavaScript, Node's built-in `node:test`, GitHub Actions Pages deployment, a small service worker.

**Spec:** `docs/superpowers/specs/2026-12-03-web-version-design.md`

## Global Constraints

- Target iPhone 12 mini: 375 × 812 CSS px, portrait, Safari, safe-area insets.
- Touch targets at least 44 × 44 px; no hover-only meaning.
- 1–4 players, each human or computer; human + computer is the default setup.
- All visible text comes from `web/js/i18n.js`; six languages: `de`, `en`, `fr`, `nl`, `es`, `pt`.
- German is used when the browser asks for German, otherwise English; a saved explicit choice wins.
- No build step, no runtime dependencies, no CDNs, no external fonts, no analytics.
- All asset paths relative, because GitHub Pages serves under `/kiniffel/`.
- Desktop app behaviour, UI and release binaries stay unchanged. The only Rust change is a fixture-export mode on the dev-only `probe` binary.
- Rules, scoring and AI must match `src/rules.rs` and `src/ai.rs`.
- Highscores/settings use `localStorage` keys `kiniffel.settings.v1` and `kiniffel.highscores.v1`.
- Commit after every task with a conventional commit message.

## Review Focus

These are the inputs/conditions most likely to bite a player. Each one has a test in the task that owns the code.

1. **Duplicate dice and hold masks:** the AI indexes sorted dice but must hold the original physical dice, e.g. `[5,6,3,6,1]` holds the two 6s at indices 1 and 3. Tested in Task 5.
2. **Extra Kniffel after Kniffel is already 50:** the +100 goes into the Kniffel row, and Joker values apply to lower categories. Tested in Tasks 2 and 7.
3. **AI running behind an overlay:** opening menu/rules/highscores/peek must freeze the AI, and no score may be committed unseen. Tested in Task 8.
4. **Corrupt or unavailable `localStorage`:** the game must start with defaults instead of throwing. Tested in Task 6.
5. **All five dice held with rerolls left:** the roll button disables and says "Alle Würfel gehalten"; the person can still score. Tested in Task 7 and checked manually in Task 10.

---

### Task 1: Static Skeleton and Translation Table

**Files:**
- Create: `web/index.html`
- Create: `web/styles.css`
- Create: `web/js/i18n.js`
- Create: `web/tests/i18n.test.js`
- Create: `web/tests/shell.test.js`
- Create: `web/package.json`

**Interfaces:**
- Consumes: nothing.
- Produces:
  - `KIniffelI18n.LANGS: string[]`
  - `KIniffelI18n.STRINGS: Record<string, Record<string, string>>`
  - `KIniffelI18n.detectLang(browserLanguages: string[]|string, savedLang: string|null): string`
  - `KIniffelI18n.t(lang: string, key: string, values?: Array<string|number>): string`
  - `KIniffelI18n.defaultPlayerName(lang: string, kind: 'human'|'computer', slotIndex: number): string`
  - `KIniffelI18n.languageName(lang: string): string`
  - `KIniffelI18n.hasKey(lang: string, key: string): boolean`

- [ ] **Step 1: Create the failing i18n test**

Create `web/tests/i18n.test.js`. It loads the module with `require('../js/i18n.js')` and asserts:

```js
const assert = require('node:assert/strict');
const test = require('node:test');
const I18n = require('../js/i18n.js');

test('all six languages have exactly the same keys', () => {
  const reference = Object.keys(I18n.STRINGS.de).sort();
  for (const lang of I18n.LANGS) {
    assert.deepEqual(Object.keys(I18n.STRINGS[lang]).sort(), reference);
  }
});

test('placeholder counts match across languages', () => {
  for (const key of Object.keys(I18n.STRINGS.de)) {
    const expected = (I18n.STRINGS.de[key].match(/\{\}/g) || []).length;
    for (const lang of I18n.LANGS) {
      const actual = (I18n.STRINGS[lang][key].match(/\{\}/g) || []).length;
      assert.equal(actual, expected, `${lang}.${key}`);
    }
  }
});

test('detectLang prefers a saved valid language', () => {
  assert.equal(I18n.detectLang(['en-US'], 'de'), 'de');
  assert.equal(I18n.detectLang(['fr-FR'], 'not-a-language'), 'fr');
  assert.equal(I18n.detectLang(['pt-BR', 'en-US'], null), 'pt');
  assert.equal(I18n.detectLang(['ja-JP'], null), 'en');
});

test('t replaces placeholders in order and returns the key when missing', () => {
  assert.equal(I18n.t('de', 'bonus_progress', [26]), '26/63 Pkt. (ab 63: +35)');
  assert.equal(I18n.t('en', 'missing_key'), 'missing_key');
});

test('default player names follow kind, slot and language', () => {
  assert.equal(I18n.defaultPlayerName('de', 'human', 0), 'Spieler 1');
  assert.equal(I18n.defaultPlayerName('de', 'computer', 1), 'Computer 2');
  assert.equal(I18n.defaultPlayerName('fr', 'human', 2), 'Joueur 3');
});
```

- [ ] **Step 2: Run the test to verify it fails**

Run: `node --test web/tests/i18n.test.js`
Expected: FAIL because `web/js/i18n.js` does not exist.

- [ ] **Step 3: Implement the translation module**

Create `web/js/i18n.js` as a UMD-style module:

```js
(function (root, factory) {
  if (typeof module === 'object' && module.exports) module.exports = factory();
  else root.KIniffelI18n = factory();
})(typeof globalThis !== 'undefined' ? globalThis : this, function () {
  const LANGS = ['de', 'en', 'fr', 'nl', 'es', 'pt'];
  const STRINGS = { de: {}, en: {}, fr: {}, nl: {}, es: {}, pt: {} };

  // Port every key from src/i18n.rs here. Keep the same key names.
  // Rewrite desktop-only values for touch:
  //   "roll_btn": remove "[Leertaste]"
  //   "start_game": remove "[Enter]"
  //   "hold_rail": remove "Tasten 1–5" and use "Tippen"
  //   "status_your_turn": remove "Leertaste"
  //   "click_to_rename": "Tippen zum Ändern"
  // Do not change src/i18n.rs.

  // Add these keys in all six languages:
  // menu, close, cancel, confirm, enter_score ("Eintragen: {}"),
  // select_category, tap_die_hold, peek_title ("Spielblock von {}"),
  // language, new_game_confirm, back, best_field, scratch,
  // install_hint, offline_ready, player_kind

  function detectLang(browserLanguages, savedLang) { /* implement */ }
  function t(lang, key, values = []) { /* replace {} in order */ }
  function defaultPlayerName(lang, kind, slotIndex) {
    const key = kind === 'computer' ? 'computer_default' : 'player_default';
    return t(lang, key, [slotIndex + 1]);
  }
  function languageName(lang) { /* German/English/French/… */ }
  function hasKey(lang, key) { return Boolean(STRINGS[lang] && key in STRINGS[lang]); }

  return { LANGS, STRINGS, detectLang, t, defaultPlayerName, languageName, hasKey };
});
```

`detectLang` rules: saved valid language → return it; otherwise scan the browser list in order, match the language prefix (`de-DE` → `de`); otherwise return `'en'`.

Every later UMD module resolves its dependencies the same way:

```js
const Rules = (typeof module === 'object' && module.exports)
  ? require('./rules.js')
  : root.KIniffelRules;
```

Use the same pattern for `KIniffelAI`, `KIniffelGame`, `KIniffelStorage` and `KIniffelI18n`.

- [ ] **Step 4: Create the shell and its test**

`web/index.html` contains the six-screen containers (`setup`, `game`, `gameover` plus overlay roots), `<meta name="viewport" content="width=device-width, initial-scale=1, viewport-fit=cover">`, language/theme meta tags, and scripts in this order:

```html
<script src="js/i18n.js"></script>
<script src="js/rules.js"></script>
<script src="js/ai.js"></script>
<script src="js/storage.js"></script>
<script src="js/game.js"></script>
<script src="js/confetti.js"></script>
<script src="js/app.js"></script>
```

`web/styles.css` starts with CSS custom properties for the felt/cream/gold palette, `box-sizing: border-box`, safe-area padding variables, and a centered `max-width: 520px` app frame. No final visuals yet.

`web/package.json`:

```json
{
  "name": "kiniffel-web",
  "private": true,
  "scripts": { "test": "node --test tests" }
}
```

`web/tests/shell.test.js` reads `web/index.html` and asserts:

- the viewport meta includes `viewport-fit=cover`,
- scripts appear in the exact order above,
- no asset URL starts with `/` (Pages subpath safety),
- every `data-i18n="..."` key exists in `I18n.STRINGS.de`.

Do not assert yet that every referenced script file exists: `rules.js`, `ai.js`, `storage.js`, `game.js`, `confetti.js` and `app.js` are created by later tasks.

- [ ] **Step 5: Run the tests to verify they pass**

Run: `node --test web/tests/i18n.test.js web/tests/shell.test.js`
Expected: PASS.

- [ ] **Step 6: Commit**

```bash
git add web/index.html web/styles.css web/js/i18n.js web/tests/i18n.test.js web/tests/shell.test.js web/package.json
git commit -m "feat(web): add static shell and translations"
```

---

### Task 2: Scoring Rules and Scorecard Totals

**Files:**
- Create: `web/js/rules.js`
- Create: `web/tests/rules.test.js`

**Interfaces:**
- Consumes: nothing.
- Produces `KIniffelRules`:
  - `CAT` constants: `EINSER:0, ZWEIER:1, DREIER:2, VIERER:3, FUENFER:4, SECHSER:5, DREIERPASCH:6, VIERERPASCH:7, FULL_HOUSE:8, KLEINE_STRASSE:9, GROSSE_STRASSE:10, KNIFFEL:11, CHANCE:12`
  - `ALL`, `UPPER`, `LOWER`: category-index arrays
  - `meta(cat): { key, upper, face, par, labelKey, hintKey }`
  - `createCard(): { scores: Array<number|null> }`
  - `scoreCategory(dice: number[5], cat: number, kniffelScored50?: boolean): number`
  - `diceCounts(dice): number[6]`
  - `isKniffel(dice): boolean`
  - `isFullHouse(dice): boolean`
  - `kniffelExtraBonus(dice, card): number`
  - `get(card, cat)`, `isFilled(card, cat)`, `set(card, cat, points)`
  - `kniffelScored50(card)`, `addExtraKniffel(card): number`
  - `upperSum(card)`, `upperBonus(card)`, `upperTotalWithBonus(card)`, `lowerSum(card)`, `grandTotal(card)`
  - `bonusStatus(card)`, `upperCategoryParDelta(card, cat)`, `previewParDelta(cat, points)`
  - `maxPossibleUpperSum(card)`, `bonusReachable(card)`, `filledCount(card)`, `isComplete(card)`

- [ ] **Step 1: Write the failing scoring tests**

Create `web/tests/rules.test.js` with a helper:

```js
function cardWith(parts) {
  const card = Rules.createCard();
  for (const [cat, value] of Object.entries(parts)) Rules.set(card, Number(cat), value);
  return card;
}
```

Tests and expected values:

```js
const C = Rules.CAT;
assert.equal(Rules.scoreCategory([1,1,1,1,1], C.EINSER), 5);
assert.equal(Rules.scoreCategory([2,2,3,4,5], C.ZWEIER), 4);
assert.equal(Rules.scoreCategory([3,3,3,2,2], C.DREIERPASCH), 13);
assert.equal(Rules.scoreCategory([4,4,4,4,2], C.VIERERPASCH), 18);
assert.equal(Rules.scoreCategory([2,2,3,3,3], C.FULL_HOUSE), 25);
assert.equal(Rules.scoreCategory([6,6,6,6,6], C.FULL_HOUSE), 0);
assert.equal(Rules.scoreCategory([1,2,3,4,6], C.KLEINE_STRASSE), 30);
assert.equal(Rules.scoreCategory([2,3,4,5,6], C.GROSSE_STRASSE), 40);
assert.equal(Rules.scoreCategory([5,5,5,5,5], C.KNIFFEL), 50);
assert.equal(Rules.scoreCategory([3,5,2,5,4], C.CHANCE), 19);
```

Joker and extra Kniffel:

```js
assert.equal(Rules.scoreCategory([6,6,6,6,6], C.FULL_HOUSE, true), 25);
assert.equal(Rules.scoreCategory([6,6,6,6,6], C.KLEINE_STRASSE, true), 30);
assert.equal(Rules.scoreCategory([6,6,6,6,6], C.GROSSE_STRASSE, true), 40);
const kniffelCard = cardWith({ 11: 50 });
assert.equal(Rules.kniffelExtraBonus([6,6,6,6,6], kniffelCard), 100);
assert.equal(Rules.addExtraKniffel(kniffelCard), 150);
assert.equal(Rules.kniffelExtraBonus([6,6,6,6,5], kniffelCard), 0);
```

Totals:

```js
const full = cardWith({ 0:3,1:6,2:9,3:12,4:15,5:18,6:20,7:0,8:25,9:30,10:40,11:50,12:19 });
assert.equal(Rules.upperSum(full), 63);
assert.equal(Rules.upperBonus(full), 35);
assert.equal(Rules.upperTotalWithBonus(full), 98);
assert.equal(Rules.lowerSum(full), 184);
assert.equal(Rules.grandTotal(full), 282);
assert.equal(Rules.bonusStatus(full), 0);

const negative = cardWith({ 3:16, 4:10 });
assert.equal(Rules.bonusStatus(negative), -1);
```

Also test `isComplete` only when all 13 slots are filled, and `previewParDelta(C.VIERER, 16) === 4`.

- [ ] **Step 2: Run the test to verify it fails**

Run: `node --test web/tests/rules.test.js`
Expected: FAIL because `web/js/rules.js` does not exist.

- [ ] **Step 3: Implement `web/js/rules.js`**

Port `src/rules.rs` exactly. Keep the scoring logic in one `scoreCategory` function with a category switch. `kniffelScored50` must be true only when the Kniffel cell is `>= 50`. `addExtraKniffel` adds 100 to the current Kniffel cell and returns the new value.

`meta(cat)` values:

- upper categories 0–5: `face = cat+1`, `par = 3*face`, `labelKey = cat_einser…cat_sechser`, `hintKey = ''`
- lower categories: `hint_all_dice` for Dreierpasch/Viererpasch/Chance, `hint_25`, `hint_30`, `hint_40`, `hint_50` for Full House/Kleine/Große/Kniffel.

Use plain objects and pure functions; no DOM access. Export the namespace through `module.exports` in Node.

- [ ] **Step 4: Run the tests to verify they pass**

Run: `node --test web/tests/rules.test.js`
Expected: PASS.

- [ ] **Step 5: Commit**

```bash
git add web/js/rules.js web/tests/rules.test.js
git commit -m "feat(web): port scoring rules and scorecard totals"
```

---

### Task 3: Enterable and Best-Category Marking

**Files:**
- Modify: `web/js/rules.js`
- Modify: `web/tests/rules.test.js`

**Interfaces:**
- Consumes: Task 2's `KIniffelRules`.
- Produces:
  - `enterableValues(card, dice): Array<{ category: number, value: number }>`
  - `maxEnterableValue(card, dice): number`
  - `bestCategories(card, dice): number[]`

- [ ] **Step 1: Write the failing best-category tests**

Append to `web/tests/rules.test.js`:

```js
test('bestCategories applies rules A-D', () => {
  const empty = Rules.createCard();
  assert.deepEqual(Rules.bestCategories(empty, [3,5,2,5,4]), [C.KLEINE_STRASSE]);
  assert.deepEqual(Rules.bestCategories(empty, [4,4,4,2,3]), [C.VIERER]);
  assert.deepEqual(Rules.bestCategories(empty, [4,4,4,2,2]), [C.FULL_HOUSE]);
  assert.deepEqual(Rules.bestCategories(empty, [5,5,5,5,5]), [C.KNIFFEL]);
  assert.deepEqual(Rules.bestCategories(empty, [1,1,2,2,3]), [C.CHANCE]);
  assert.deepEqual(Rules.bestCategories(empty, [1,2,3,4,5]), [C.GROSSE_STRASSE]);
});

test('three identicals prefer the matching open upper field', () => {
  const card = Rules.createCard();
  assert.deepEqual(Rules.bestCategories(card, [4,4,4,2,3]), [C.VIERER]);
});

test('a filled matching upper field falls back to points order', () => {
  const card = Rules.createCard();
  Rules.set(card, C.VIERER, 0);
  assert.deepEqual(Rules.bestCategories(card, [4,4,4,2,3]), [C.DREIERPASCH]);
});

test('four identicals prefer Viererpasch over Dreierpasch on a tie', () => {
  const card = Rules.createCard();
  Rules.set(card, C.SECHSER, 0);
  assert.deepEqual(Rules.bestCategories(card, [6,6,6,6,2]), [C.VIERERPASCH]);
});

test('Kniffel joker prefers the matching open upper field', () => {
  const card = Rules.createCard();
  Rules.set(card, C.KNIFFEL, 50);
  assert.deepEqual(Rules.bestCategories(card, [3,3,3,3,3]), [C.DREIER]);
});
```

- [ ] **Step 2: Run the tests to verify they fail**

Run: `node --test web/tests/rules.test.js`
Expected: FAIL with `Rules.enterableValues is not a function` or `Rules.bestCategories is not a function`.

- [ ] **Step 3: Implement the marking functions**

Port `enterable_values`, `max_enterable_value`, and `best_categories` from `src/rules.rs`, preserving the order of rules A–D:

1. matching open upper for 3/4 identicals, except Full House and plain Kniffel;
2. Kniffel-joker matching open upper;
3. points-max candidates;
4. Viererpasch before Dreierpasch on a tie;
5. Chance removed unless nothing in the lower section scores and no open upper field can reach par.

`enterableValues` only returns open categories, and values are the exact points `scoreCategory` would write (including the joker flag from the card).

- [ ] **Step 4: Run the tests to verify they pass**

Run: `node --test web/tests/rules.test.js`
Expected: PASS.

- [ ] **Step 5: Commit**

```bash
git add web/js/rules.js web/tests/rules.test.js
git commit -m "feat(web): mark enterable and best scorecard fields"
```

---

### Task 4: AI Category Utility

**Files:**
- Create: `web/js/ai.js`
- Create: `web/tests/ai.test.js`

**Interfaces:**
- Consumes: `KIniffelRules`.
- Produces `KIniffelAI`:
  - `BASELINE: object` with the exact values from `AiParams::baseline()` in `src/ai.rs`
  - `categoryUtility(dice, cat, card, params = BASELINE): number`
  - `chooseBestCategory(dice, card, params = BASELINE): number`
  - `bestOpenUtility(dice, card, params = BASELINE): number`

- [ ] **Step 1: Write the failing AI utility tests**

Create `web/tests/ai.test.js`:

```js
const assert = require('node:assert/strict');
const test = require('node:test');
const Rules = require('../js/rules.js');
const AI = require('../js/ai.js');

test('baseline matches the tuned desktop weights', () => {
  assert.equal(AI.BASELINE.upper_bonus_weight, 17.5);
  assert.equal(AI.BASELINE.upper_three_weight, 11.484375);
  assert.deepEqual(AI.BASELINE.zero_sacrifice_upper, [4.0, 9.0, 15.0, 21.0, 13.0, 15.5]);
  assert.equal(AI.BASELINE.stop_early_kniffel, true);
  assert.equal(AI.BASELINE.ev_hold_search, true);
});

test('category utility includes par and bonus weights', () => {
  const card = Rules.createCard();
  assert.equal(AI.categoryUtility([4,4,4,4,4], Rules.CAT.VIERER, card), 31.484375);
  assert.equal(AI.categoryUtility([4,4,4,4,4], Rules.CAT.KNIFFEL, card), 78);
  assert.equal(AI.categoryUtility([3,5,2,5,4], Rules.CAT.KLEINE_STRASSE, card), 30);
  assert.equal(AI.categoryUtility([2,3,4,5,6], Rules.CAT.EINSER, card), -4);
});

test('sealing the upper bonus is worth +35 weight', () => {
  const card = Rules.createCard();
  Rules.set(card, Rules.CAT.ZWEIER, 6);
  Rules.set(card, Rules.CAT.DREIER, 9);
  Rules.set(card, Rules.CAT.VIERER, 12);
  Rules.set(card, Rules.CAT.FUENFER, 15);
  Rules.set(card, Rules.CAT.SECHSER, 18);
  assert.equal(AI.categoryUtility([1,1,1,1,1], Rules.CAT.EINSER, card), 22.5);
});

test('chooseBestCategory picks the strongest open category', () => {
  const empty = Rules.createCard();
  assert.equal(AI.chooseBestCategory([6,6,6,6,6], empty), Rules.CAT.KNIFFEL);
  assert.equal(AI.chooseBestCategory([3,5,2,5,4], empty), Rules.CAT.KLEINE_STRASSE);

  const joker = Rules.createCard();
  Rules.set(joker, Rules.CAT.KNIFFEL, 50);
  assert.equal(AI.chooseBestCategory([6,6,6,6,6], joker), Rules.CAT.GROSSE_STRASSE);
});
```

- [ ] **Step 2: Run the test to verify it fails**

Run: `node --test web/tests/ai.test.js`
Expected: FAIL because `web/js/ai.js` does not exist.

- [ ] **Step 3: Implement the utility functions**

Port `category_utility_p`, `choose_best_category_p` and `best_open_utility_p` from `src/ai.rs`. Copy the baseline object exactly. Do not implement the legacy KI.md cascade yet. `chooseBestCategory` iterates `Rules.ALL` in order and keeps the first category with the strictly highest utility, matching Rust's `>` comparison.

- [ ] **Step 4: Run the tests to verify they pass**

Run: `node --test web/tests/ai.test.js`
Expected: PASS.

- [ ] **Step 5: Commit**

```bash
git add web/js/ai.js web/tests/ai.test.js
git commit -m "feat(web): port AI category utility"
```

---

### Task 5: Exact Expected-Value Hold Search and Rust Fixtures

**Files:**
- Modify: `web/js/ai.js`
- Modify: `web/tests/ai.test.js`
- Create: `web/tests/fixtures/ai.json`
- Modify: `src/bin/probe.rs`

**Interfaces:**
- Consumes: Task 4's `KIniffelAI`, `KIniffelRules`.
- Produces:
  - `expectedUtilityAfterReroll(dice, holdMask, card, params = BASELINE): number`
  - `chooseHoldOrScore(dice, rollsUsed, card, params = BASELINE): { type: 'reroll', hold: boolean[5] } | { type: 'score', category: number }`

- [ ] **Step 1: Write the failing hold-search tests**

Append to `web/tests/ai.test.js`:

```js
test('EV search holds the pair and maps duplicates to original positions', () => {
  const empty = Rules.createCard();
  assert.deepEqual(
    AI.chooseHoldOrScore([6,6,5,3,1], 1, empty),
    { type: 'reroll', hold: [true, true, false, false, false] }
  );
  assert.deepEqual(
    AI.chooseHoldOrScore([5,6,3,6,1], 1, empty),
    { type: 'reroll', hold: [false, true, false, true, false] }
  );
  assert.deepEqual(
    AI.chooseHoldOrScore([4,4,2,3,1], 1, empty),
    { type: 'reroll', hold: [true, false, true, true, true] }
  );
});

test('EV search scores immediately on an open Kniffel or after three rolls', () => {
  const empty = Rules.createCard();
  assert.deepEqual(
    AI.chooseHoldOrScore([6,6,6,6,6], 1, empty),
    { type: 'score', category: Rules.CAT.KNIFFEL }
  );
  assert.deepEqual(
    AI.chooseHoldOrScore([3,5,2,5,4], 3, empty),
    { type: 'score', category: Rules.CAT.KLEINE_STRASSE }
  );
});

test('AI decisions match the Rust fixtures', () => {
  const fixtures = require('./fixtures/ai.json');
  for (const item of fixtures.cases) {
    const card = Rules.createCard();
    item.scores.forEach((value, index) => {
      if (value !== null) Rules.set(card, index, value);
    });
    const actual = AI.chooseHoldOrScore(item.dice, item.rollsUsed, card);
    const expected = item.hold
      ? { type: 'reroll', hold: item.hold }
      : { type: 'score', category: item.category };
    assert.deepEqual(actual, expected, JSON.stringify(item));
  }
});
```

- [ ] **Step 2: Run the tests to verify they fail**

Run: `node --test web/tests/ai.test.js`
Expected: FAIL because `AI.chooseHoldOrScore` is not a function.

- [ ] **Step 3: Implement the hand tables and search**

Port from `src/ai.rs`:

- `HAND_COUNT = 252`, generate sorted hands recursively.
- `counts_key` and `index_by_counts` (base-6 count vector).
- `reroll_outcomes`: for `k = 0..5` unheld dice, group all `6^k` outcomes by sorted face counts and probability.
- `HandTables`: per hand and mask, store outcome index/probability ranges.
- `buildV0(card, params)`: `best_open_utility` for all 252 hands.
- `buildV1(v0)`: `best_mask` expected value for all 252 hands.
- `chooseHoldOrScore`: if `rollsUsed >= 3` return score with `chooseBestCategory`; otherwise sort dice, index the hand, build V1 when `rollsUsed <= 1` else V0, pick the best mask with the Rust tie rule (`value > best + 1e-6` or within `1e-6` and more held dice), and if the mask is `0b11111` return score with `chooseBestCategory`. Otherwise map the sorted mask back to original dice positions by face value.

Cache `HandTables` lazily in the module. V0/V1 may be recomputed per call first; caching per card/turn is a later optimization.

- [ ] **Step 4: Add the Rust fixture exporter**

Modify `src/bin/probe.rs` so it accepts:

```bash
cargo run --bin probe -- --fixtures web/tests/fixtures/ai.json
```

Use `serde_json` (already a dependency). The JSON shape:

```json
{
  "version": 1,
  "cases": [
    {
      "dice": [6,6,5,3,1],
      "rollsUsed": 1,
      "scores": [null,null,null,null,null,null,null,null,null,null,null,null,null],
      "hold": [true,true,false,false,false],
      "category": null
    }
  ]
}
```

For score decisions, write `"hold": null` and the category index. Generate at least these 12 hands × 4 card states × rolls 1,2,3:

Hands: `[1,1,1,1,1]`, `[6,6,6,6,6]`, `[3,5,2,5,4]`, `[6,6,5,3,1]`, `[4,4,2,3,1]`, `[1,2,3,4,5]`, `[2,3,4,5,6]`, `[1,2,3,4,6]`, `[2,2,3,3,3]`, `[6,6,6,6,2]`, `[1,1,2,2,3]`, `[5,5,5,2,2]`.

Card states: empty; Kniffel cell 50; upper partial (`[3,6,9,12,15,18]` filled); lower partial (`[20,0,25,30,40,50,19]` filled).

Run the exporter once and commit the JSON:

```bash
cargo run --bin probe -- --fixtures web/tests/fixtures/ai.json
```

- [ ] **Step 5: Run the tests to verify they pass**

Run: `node --test web/tests/ai.test.js`
Expected: PASS, including all fixture cases.

Also run `cargo test` to confirm the desktop crate still builds and tests.

- [ ] **Step 6: Commit**

```bash
git add web/js/ai.js web/tests/ai.test.js web/tests/fixtures/ai.json src/bin/probe.rs
git commit -m "feat(web): port exact AI hold search with parity fixtures"
```

---

### Task 6: Settings and Highscore Storage

**Files:**
- Create: `web/js/storage.js`
- Create: `web/tests/storage.test.js`

**Interfaces:**
- Consumes: nothing.
- Produces `KIniffelStorage`:
  - `SETTINGS_KEY = 'kiniffel.settings.v1'`
  - `HIGHSCORES_KEY = 'kiniffel.highscores.v1'`
  - `defaultSettings(): { lang: null, playerCount: 2, players: [{name:'',kind:'human'},{name:'',kind:'computer'}] }`
  - `loadSettings(store): settings`
  - `saveSettings(store, settings): boolean`
  - `loadHighscores(store): Array<{name, kind, score, date}>`
  - `recordGame(store, results, dateString): Array<entry>` where `results = [{name, kind, score}]`
  - `topEntries(entries, kind, limit = 10): Array<entry>`
  - `pruneHighscores(entries): Array<entry>` (max 100 per kind)
  - `localDateString(date = new Date()): string`

- [ ] **Step 1: Write the failing storage tests**

Create `web/tests/storage.test.js` with a memory storage helper:

```js
function memoryStore(initial = {}) {
  const data = new Map(Object.entries(initial));
  return {
    getItem: (k) => data.has(k) ? data.get(k) : null,
    setItem: (k, v) => data.set(k, String(v)),
    removeItem: (k) => data.delete(k),
  };
}
```

Tests:

- default settings: `playerCount === 2`, first kind `human`, second `computer`, `lang === null`;
- save/load round-trip of `{ lang:'fr', playerCount:3, players:[...] }`;
- corrupt JSON in `SETTINGS_KEY` returns defaults without throwing;
- `saveSettings` returns `false` when `setItem` throws;
- `recordGame` appends one entry per result and keeps 100 per kind;
- `topEntries` sorts score desc, date desc, name asc and filters by kind;
- `localDateString(new Date(2026, 11, 3)) === '2026-12-03'`;
- `loadHighscores` returns `[]` for corrupt data.

- [ ] **Step 2: Run the test to verify it fails**

Run: `node --test web/tests/storage.test.js`
Expected: FAIL because `web/js/storage.js` does not exist.

- [ ] **Step 3: Implement `web/js/storage.js`**

Wrap every storage access in `try/catch`. Validate loaded JSON shape; drop malformed entries and entries with scores that are not non-negative integers. `recordGame` merges new results with loaded entries, prunes to 100 per kind, saves, and returns the saved list. `topEntries` returns at most `limit` entries. `localDateString` uses local date components, not `toISOString()`.

- [ ] **Step 4: Run the tests to verify they pass**

Run: `node --test web/tests/storage.test.js`
Expected: PASS.

- [ ] **Step 5: Commit**

```bash
git add web/js/storage.js web/tests/storage.test.js
git commit -m "feat(web): persist settings and highscores"
```

---

### Task 7: Human Turn Engine

**Files:**
- Create: `web/js/game.js`
- Create: `web/tests/game.test.js`

**Interfaces:**
- Consumes: `KIniffelRules`.
- Produces `KIniffelGame`:
  - `createGame({ players, rng }): state`
  - `beginTurn(state)`
  - `rollUnheld(state): boolean`
  - `toggleHold(state, index): boolean`
  - `selectCategory(state, cat): boolean`
  - `previewSelection(state): { category, points, parDelta, extraKniffel } | null`
  - `commitSelected(state): { committed, category, points, extraKniffel, gameOver }`
  - `canRoll(state): boolean`
  - `allHeld(state): boolean`
  - `playerTotal(state, index): number`

State shape:

```js
{
  screen: 'playing' | 'gameover',
  players: [{ name, kind: 'human'|'computer', card }],
  active: 0,
  round: 1,
  rollsUsed: 0,
  dice: [1, 4, 4, 5, 6],
  held: [false, false, false, false, false],
  selected: null,
  lastScored: null,
  rng: () => 1
}
```

- [ ] **Step 1: Write the failing turn-engine tests**

Create `web/tests/game.test.js` with helpers:

```js
function fixedRng(values) {
  let i = 0;
  return () => values[i++ % values.length];
}
function newGame(players = [
  { name: 'A', kind: 'human' },
  { name: 'B', kind: 'human' },
], values = [1,2,3,4,5,6]) {
  return Game.createGame({ players, rng: fixedRng(values) });
}
```

Tests:

- `rollUnheld` rolls all five, sets `rollsUsed=1`; a second roll only changes unheld dice.
- `toggleHold` before the first roll does nothing; after roll 1 it toggles; with `rollsUsed=3` it does nothing.
- all five held with rerolls left: `allHeld(state) === true`, `rollUnheld(state) === false`, `rollsUsed` unchanged, `canRoll(state) === false`.
- `selectCategory` before a roll does nothing; after a roll it selects an open category; a filled category cannot be selected.
- `previewSelection` for `[3,5,2,5,4]` and `KLEINE_STRASSE` returns 30; for `VIERER` returns 0 with par delta -12.
- committing after the first roll is allowed and advances to player 2 without incrementing the round.
- committing player 2 advances to player 1 and increments `round` to 2.
- extra Kniffel: card Kniffel 50, dice `[6,6,6,6,6]`, commit Chance → Chance 30, Kniffel 150, `extraKniffel === 100`.
- game over: a one-player game with 12 filled cells; committing the last cell sets `screen === 'gameover'` and `gameOver === true`.
- `playerTotal` equals `Rules.grandTotal`.
- rolling clears `selected`.

- [ ] **Step 2: Run the test to verify it fails**

Run: `node --test web/tests/game.test.js`
Expected: FAIL because `web/js/game.js` does not exist.

- [ ] **Step 3: Implement the human turn engine**

Implement `createGame`, `beginTurn`, `rollUnheld`, `toggleHold`, `selectCategory`, `previewSelection`, `commitSelected`, `canRoll`, `allHeld`, `playerTotal` exactly as the tests describe. `commitSelected` follows `GameState::commit_score`:

1. guard `rollsUsed > 0`, selected category open and screen playing;
2. compute points with the joker flag;
3. write the cell;
4. if `kniffelExtraBonus` is 100, add it to the Kniffel row;
5. if every card is complete, set `screen='gameover'` and return;
6. otherwise advance `active`, increment `round` when wrapping to player 0, and call `beginTurn`.

`beginTurn` resets `rollsUsed`, `held`, `selected`, and `lastScored`.

- [ ] **Step 4: Run the tests to verify they pass**

Run: `node --test web/tests/game.test.js`
Expected: PASS.

- [ ] **Step 5: Commit**

```bash
git add web/js/game.js web/tests/game.test.js
git commit -m "feat(web): add human turn engine"
```

---

### Task 8: AI Turn Loop and Overlay Pause

**Files:**
- Modify: `web/js/game.js`
- Modify: `web/tests/game.test.js`

**Interfaces:**
- Consumes: Task 7's game state, `KIniffelAI`.
- Produces:
  - `createGame({ players, rng, ai })` where `ai` defaults to `KIniffelAI` and must expose `chooseHoldOrScore` and `chooseBestCategory`
  - `tickAI(state, dt): { type, ... } | null`
  - `setPaused(state, paused)`
  - state fields `phase` (`'human'|'ai-wait-roll'|'ai-thinking'|'ai-wait-hold'|'ai-highlight'`), `aiTimer`, `paused`

- [ ] **Step 1: Write the failing AI-loop tests**

Append to `web/tests/game.test.js` with a stub AI:

```js
function stubAI(decisions) {
  let i = 0;
  return {
    chooseHoldOrScore: () => decisions[i++],
    chooseBestCategory: () => Rules.CAT.CHANCE,
  };
}
```

Tests:

- a game with `[human, computer]` starts on the human; `tickAI(state, 1)` does nothing.
- after committing the human turn, the computer gets `phase='ai-wait-roll'` and `aiTimer=0.55`.
- `tickAI(state, 0.56)` rolls, sets `phase='ai-thinking'`, `aiTimer=0.45`.
- `tickAI(state, 0.46)` with a reroll decision sets `held` to the returned flags, `phase='ai-wait-hold'`, `aiTimer=0.55`.
- `tickAI(state, 0.56)` rolls again and returns to `ai-thinking`.
- `tickAI(state, 0.46)` with a score decision sets `selected`, `phase='ai-highlight'`, `aiTimer=0.65`.
- `tickAI(state, 0.66)` commits the score and advances to the human.
- `setPaused(state, true)` then `tickAI(state, 10)` does nothing and the timer/dice are unchanged; `setPaused(state, false)` resumes.
- when the active player is human, `tickAI` never changes dice or cards.

- [ ] **Step 2: Run the tests to verify they fail**

Run: `node --test web/tests/game.test.js`
Expected: FAIL because `Game.tickAI` is not a function.

- [ ] **Step 3: Implement the AI loop**

Mirror `GameState::step_ai`:

- `ai-wait-roll`: `rollUnheld`, then `ai-thinking`, timer 0.45;
- `ai-thinking`: call `ai.chooseHoldOrScore(dice, rollsUsed, card)`;
  - reroll with an unheld die and `rollsUsed < 3`: set `held`, `ai-wait-hold`, timer 0.55;
  - otherwise: `selected = ai.chooseBestCategory(...)`, `ai-highlight`, timer 0.65;
- `ai-wait-hold`: `rollUnheld`, then `ai-thinking`, timer 0.45;
- `ai-highlight`: `commitSelected`, return the commit result.

`beginTurn` sets the AI phase/timer for computer players. `tickAI` returns `null` when the screen is not playing, the game is paused, `dt <= 0`, or the active player is human. Clamp `dt` to `0.25` in `app.js`, not in the engine.

- [ ] **Step 4: Run the tests to verify they pass**

Run: `node --test web/tests/game.test.js`
Expected: PASS.

- [ ] **Step 5: Commit**

```bash
git add web/js/game.js web/tests/game.test.js
git commit -m "feat(web): add AI turn loop and pause support"
```

---

### Task 9: Setup Screen

**Files:**
- Modify: `web/index.html`
- Modify: `web/styles.css`
- Create: `web/js/app.js`
- Modify: `web/tests/shell.test.js`

**Interfaces:**
- Consumes: all earlier modules.
- Produces: the setup screen DOM and app state:
  - `state.lang`
  - `state.settings`
  - `state.setup`
  - `renderSetup()`, `startGame()`

- [ ] **Step 1: Add the failing shell assertions**

Extend `web/tests/shell.test.js`:

- `index.html` contains `id="setup-screen"`, `id="game-screen"`, `id="gameover-screen"`.
- it contains a `#setup-slots` container.
- `web/js/app.js` exists and references `KIniffelI18n`, `KIniffelRules`, `KIniffelAI`, `KIniffelStorage`, `KIniffelGame`.

- [ ] **Step 2: Run the shell test to verify it fails**

Run: `node --test web/tests/shell.test.js`
Expected: FAIL because `app.js` or the screen containers are missing.

- [ ] **Step 3: Build the setup screen**

`index.html` setup screen contains:

- app title,
- language button,
- highscores button,
- player-count control (1–4, default 2),
- four slot rows in `#setup-slots` (only the active count visible),
- each slot: name input, Human/Computer segmented toggle,
- start button.

`app.js` initializes:

```js
const saved = Storage.loadSettings(localStorage);
const state = {
  lang: I18n.detectLang(navigator.languages, saved.lang),
  settings: saved,
  setup: { playerCount: saved.playerCount, players: saved.players },
  game: null,
  overlay: null,
  highscores: [],
};
```

Render slot names with `I18n.defaultPlayerName` when blank. Save settings on name edit, kind toggle and count change. The start button builds `{name, kind}` players, calls `Game.createGame`, switches to the game screen and calls `renderGame()`.

Use `data-i18n` on static labels and `I18n.t` in dynamic renders. Do not put visible German/English text in the HTML.

- [ ] **Step 4: Style the setup screen**

Mobile-first: 44 px controls, safe-area top/bottom padding, a single column, segmented Human/Computer control, gold start button. On width ≥ 520 px the app stays centered. Verify no horizontal scroll at 320, 375 and 430 px.

- [ ] **Step 5: Run the tests and a manual smoke check**

Run: `node --test web/tests/shell.test.js`
Expected: PASS.

Run: `python3 -m http.server -d web 8080`
Open `http://localhost:8080` and verify:

- the setup screen renders in German with a German browser,
- 1–4 slots work,
- names and kinds persist after reload,
- the language button switches all visible setup text,
- start creates a game state (the game screen may still be a stub).

- [ ] **Step 6: Commit**

```bash
git add web/index.html web/styles.css web/js/app.js web/tests/shell.test.js
git commit -m "feat(web): add setup screen"
```

---

### Task 10: Game Screen and Human Scoring

**Files:**
- Modify: `web/index.html`
- Modify: `web/styles.css`
- Modify: `web/js/app.js`

**Interfaces:**
- Consumes: Tasks 1–9.
- Produces:
  - `renderGame()`
  - `renderScorecard(card, options)`
  - `renderDice()`
  - handlers for roll, die tap, row tap, confirm, cancel

- [ ] **Step 1: Add the game-screen markup**

Inside `#game-screen`:

- header with title, player chips and menu button,
- status line with round/roll,
- dice row (`#dice-row`) and primary action (`#roll-button`),
- scorecard container (`#scorecard`),
- confirmation bar (`#confirm-bar`) with confirm/cancel,
- sticky summary (`#game-summary`).

- [ ] **Step 2: Implement the renderers**

`renderGame` reads `state.game` and:

- renders player chips with name, total and active state; the active chip has "Am Zug";
- renders round/roll status;
- renders five `<button class="die">` with pip layouts; held dice get `aria-pressed="true"` and the "Gehalten" label;
- renders the active player's scorecard: 13 category rows plus upper sum, bonus status, bonus, lower total, grand total;
- computes `Rules.enterableValues` and `Rules.bestCategories` after at least one roll; adds `enterable` and `best` classes; filled rows are muted;
- shows the selected row's preview and the confirm bar with `I18n.t(lang, 'enter_score', [points])`;
- disables the roll button during AI turns, while dice animate, when no rerolls remain, or when `Game.allHeld(state)`;
- shows `all_held` when all five dice are held with rerolls left.

- [ ] **Step 3: Wire the human interactions**

- Roll button → `Game.rollUnheld(state.game)` then `renderGame()`.
- Die tap → `Game.toggleHold(state.game, index)` then `renderGame()`.
- Row tap → `Game.selectCategory(state.game, cat)` then `renderGame()`.
- Confirm → `Game.commitSelected(state.game)`; if `gameOver`, call the game-over renderer from Task 13; otherwise `renderGame()`.
- Cancel → clear `state.game.selected`, `renderGame()`.
- Animate dice with a CSS class for ~300 ms; disable the roll button during it. Under `prefers-reduced-motion`, skip the animation.

- [ ] **Step 4: Style the game screen**

Port the felt/cream/gold look with simple 2D dice (CSS pips). Keep five dice on one row at 375 px. The scorecard scrolls vertically; the summary stays visible. Use at least 34 px rows with 44 px hit areas. Add greenish underlay and intense green + bold + arrow for best fields.

- [ ] **Step 5: Manual verification**

Run: `python3 -m http.server -d web 8080`
Open at 375 × 812 (responsive mode) and verify:

- rolling, holding and rerolling,
- scoring after roll 1, 2 or 3,
- preview and confirm/cancel,
- zero-score rows,
- all five held disables the roll button,
- best/enterable highlights match the desktop example `[3,5,2,5,4]`,
- totals and Bonusstatus update,
- a 1-player game reaches game over.

- [ ] **Step 6: Commit**

```bash
git add web/index.html web/styles.css web/js/app.js
git commit -m "feat(web): add playable game screen"
```

---

### Task 11: Computer Player in the UI

**Files:**
- Modify: `web/js/app.js`
- Modify: `web/styles.css`

**Interfaces:**
- Consumes: Task 8's `Game.tickAI`.
- Produces: animation-frame loop, AI status text, paused overlay state.

- [ ] **Step 1: Add the animation-frame loop**

In `app.js`:

```js
let last = performance.now();
function frame(now) {
  const dt = Math.min(0.25, (now - last) / 1000);
  last = now;
  if (state.game && !state.overlay) {
    const event = Game.tickAI(state.game, dt);
    if (event) renderGame();
  }
  requestAnimationFrame(frame);
}
requestAnimationFrame(frame);
```

When `state.overlay` is set (menu/rules/language/highscores/peek/confirm/new-game), call `Game.setPaused(state.game, true)`; clear it when the overlay closes. Ensure repeated overlays use a counter or a single `state.overlay` id.

- [ ] **Step 2: Render AI state**

- Disable dice, roll button and scorecard while the active player is a computer.
- Show `status_ai_cup`, `status_ai_rolling`, `status_ai_holds`, `status_ai_reroll_all`, `status_ai_scores` and `ai_thinking` as appropriate.
- Highlight the AI's chosen category during `ai-highlight`.
- Keep the computer's scorecard visible and read-only.
- Do not block the paint while the AI computes; the tick runs after the previous frame.

- [ ] **Step 3: Manual verification**

Run: `python3 -m http.server -d web 8080`
Set up human + computer and verify:

- the computer's full turn plays with visible dice and score updates,
- the page stays responsive,
- opening the menu during the AI turn freezes it; closing resumes,
- no score is committed while an overlay is open,
- the turn returns to the human,
- a computer-only game can be played to game over.

- [ ] **Step 4: Commit**

```bash
git add web/js/app.js web/styles.css
git commit -m "feat(web): play computer turns in the UI"
```

---

### Task 12: Menu, Rules, Language, Player Peek and New-Game Confirmation

**Files:**
- Modify: `web/index.html`
- Modify: `web/styles.css`
- Modify: `web/js/app.js`
- Modify: `web/js/i18n.js`
- Modify: `web/tests/i18n.test.js` (only if new keys are added)

**Interfaces:**
- Consumes: Tasks 9–11.
- Produces: overlay open/close functions and `renderPeek(playerIndex)`.

- [ ] **Step 1: Add overlay markup**

Add modal sheets:

- `#menu-sheet`: Regeln, Sprache, Highscores, Neues Spiel,
- `#rules-sheet`: ported rules text, close button,
- `#language-sheet`: six language buttons, current one marked,
- `#peek-sheet`: read-only scorecard for a selected player,
- `#confirm-sheet`: "Laufendes Spiel verwerfen?" with confirm/cancel.

Each sheet has a backdrop, a visible close button and `role="dialog"`/`aria-modal="true"`.

- [ ] **Step 2: Implement overlay behavior**

- Only one overlay at a time; set `state.overlay` and pause the AI.
- Escape closes the top overlay.
- Clicking the backdrop closes it; clicks inside do not.
- Make the underlying screen `inert` while an overlay is open.
- Player chips open `#peek-sheet` for non-active players; render their card read-only.
- The language sheet changes `state.lang`, saves settings, renames untouched default names in setup and game players, updates `<html lang>` and re-renders.
- "Neues Spiel" opens the confirmation sheet during a running game; confirming returns to setup and discards the game state.

- [ ] **Step 3: Port the rules text**

Use the existing keys `rules_title`, `rules_flow1`–`4`, `rules_upper1`–`5`, `rules_lower1`–`7`, `rules_joker`. If a mobile-specific line is needed, add a key in all six languages and extend the parity test.

- [ ] **Step 4: Manual verification**

Run: `python3 -m http.server -d web 8080` and verify:

- menu opens/closes and pauses AI,
- rules text is readable and localized,
- language switch updates setup, game, rules, buttons and default names,
- player peek shows the correct card,
- new-game confirmation discards only after confirmation,
- Escape and backdrop close every sheet,
- underlying controls cannot be clicked while an overlay is open.

- [ ] **Step 5: Commit**

```bash
git add web/index.html web/styles.css web/js/app.js web/js/i18n.js web/tests/i18n.test.js
git commit -m "feat(web): add menu, rules, language and player overlays"
```

---

### Task 13: Game Over, Highscores and Confetti

**Files:**
- Modify: `web/js/game.js`
- Modify: `web/tests/game.test.js`
- Create: `web/js/confetti.js`
- Modify: `web/index.html`
- Modify: `web/styles.css`
- Modify: `web/js/app.js`

**Interfaces:**
- Consumes: Task 7–12.
- Produces:
  - `shouldCelebrate(players): boolean` in `KIniffelGame`
  - `KIniffelConfetti.create(canvas): { trigger(), stop(), resize() }`
  - game-over screen and highscores sheet.

- [ ] **Step 1: Write the failing celebration tests**

Append to `web/tests/game.test.js`:

```js
test('confetti only when a human shares the top score', () => {
  const card = (score) => {
    const c = Rules.createCard();
    Rules.set(c, Rules.CAT.CHANCE, score);
    return c;
  };
  assert.equal(Game.shouldCelebrate([
    { name: 'H', kind: 'human', card: card(10) },
    { name: 'C', kind: 'computer', card: card(5) },
  ]), true);
  assert.equal(Game.shouldCelebrate([
    { name: 'H', kind: 'human', card: card(5) },
    { name: 'C', kind: 'computer', card: card(10) },
  ]), false);
  assert.equal(Game.shouldCelebrate([
    { name: 'H', kind: 'human', card: card(10) },
    { name: 'C', kind: 'computer', card: card(10) },
  ]), true);
  assert.equal(Game.shouldCelebrate([
    { name: 'C1', kind: 'computer', card: card(10) },
    { name: 'C2', kind: 'computer', card: card(5) },
  ]), false);
});
```

- [ ] **Step 2: Run the test to verify it fails**

Run: `node --test web/tests/game.test.js`
Expected: FAIL because `Game.shouldCelebrate` is not a function.

- [ ] **Step 3: Implement `shouldCelebrate`**

Compute the maximum `Rules.grandTotal(card)` and return `true` when at least one human player has that total. Return `false` for an empty list or a computer-only top.

- [ ] **Step 4: Build the game-over screen**

- Ranking of all players by total, with winner/tie text.
- Buttons: "Nochmal spielen" (same players, fresh cards), "Neue Auswahl", "Spielblock ansehen", "Highscores".
- On first entry to game over, record one highscore per player via `Storage.recordGame(localStorage, results, Storage.localDateString())`; never record twice. Guard with `state.highscoresRecorded` and reset it to `false` when a new game starts.
- Trigger confetti only when `Game.shouldCelebrate(players)` and reduced motion is off.

- [ ] **Step 5: Build the highscores sheet**

- Three tabs: Menschen, Computer, Gesamt.
- Top 10 rows with rank, name, points, date.
- Empty state uses `hs_empty`.
- Close via button or Escape.

- [ ] **Step 6: Implement `confetti.js`**

A canvas particle burst using `requestAnimationFrame`. Cap active pieces, stop after ~10 seconds, and make `trigger()` a no-op when `matchMedia('(prefers-reduced-motion: reduce)').matches`. Keep it behind the game-over card, never blocking taps.

- [ ] **Step 7: Run tests and manual verification**

Run: `node --test web/tests`
Expected: PASS.

Manual:

- finish a 1-player game: score appears in highscores exactly once,
- replay uses the same players and empty cards,
- "Neue Auswahl" returns to setup,
- inspect board and highscores from game over,
- human top score shows confetti; computer-only top does not,
- reduced motion shows no confetti.

- [ ] **Step 8: Commit**

```bash
git add web/js/game.js web/tests/game.test.js web/js/confetti.js web/index.html web/styles.css web/js/app.js
git commit -m "feat(web): add game over, highscores and confetti"
```

---

### Task 14: PWA, Icons, GitHub Pages and Documentation

**Files:**
- Create: `web/manifest.webmanifest`
- Create: `web/sw.js`
- Create: `web/icon-180.png`
- Create: `web/icon-512.png`
- Create: `web/.nojekyll`
- Create: `web/README.md`
- Create: `.github/workflows/pages.yml`
- Modify: `web/index.html`
- Modify: `web/js/app.js`
- Modify: `README.md`

**Interfaces:**
- Consumes: the finished static site.
- Produces: installable home-screen app, offline cache, automated deploy.

- [ ] **Step 1: Add the manifest and icons**

`web/manifest.webmanifest`:

```json
{
  "name": "KIniffel",
  "short_name": "KIniffel",
  "start_url": "./",
  "display": "standalone",
  "background_color": "#10261c",
  "theme_color": "#10261c",
  "icons": [
    { "src": "icon-180.png", "sizes": "180x180", "type": "image/png" },
    { "src": "icon-512.png", "sizes": "512x512", "type": "image/png" }
  ]
}
```

Generate icons from the existing SVG:

```bash
rsvg-convert -w 180 -h 180 assets/icons/kniffel.svg -o web/icon-180.png
rsvg-convert -w 512 -h 512 assets/icons/kniffel.svg -o web/icon-512.png
file web/icon-180.png web/icon-512.png
```

Add to `index.html`: `manifest` link, `apple-touch-icon`, `apple-mobile-web-app-capable`, `apple-mobile-web-app-status-bar-style`, `theme-color`.

- [ ] **Step 2: Add the service worker**

`sw.js` caches the app shell (`index.html`, `styles.css`, all JS, manifest, icons) under a version constant. Use cache-first for the shell with a network update, or stale-while-revalidate; a version bump must delete the old cache. Register it from `app.js` only when `location.protocol` is `http:` or `https:`.

- [ ] **Step 3: Add the Pages workflow**

`.github/workflows/pages.yml`:

- triggers on push to `main`, pull request to `main`, and `workflow_dispatch`
- job `test`: checkout, setup Node 20, `node --test web/tests`
- job `deploy` on `main`: depends on test, permissions `contents: read`, `pages: write`, `id-token: write`, upload `web` with `actions/upload-pages-artifact`, deploy with `actions/deploy-pages`
- concurrency group `pages`, cancel in progress

- [ ] **Step 4: Write documentation**

`web/README.md`:

- local play: `python3 -m http.server -d web 8080`
- deploy: push to `main`, set GitHub Pages source to "GitHub Actions"
- iPhone: open `https://bmilcke.github.io/kiniffel/` in Safari, Share → Add to Home Screen
- regenerate AI fixtures: `cargo run --bin probe -- --fixtures web/tests/fixtures/ai.json`
- run tests: `node --test web/tests`

Root `README.md`: add a short "Im Browser spielen" / "Play in the browser" section with the Pages URL and the home-screen steps.

- [ ] **Step 5: Verify**

Run:

```bash
node --test web/tests
node --check web/sw.js
node -e "const fs=require('fs');const html=fs.readFileSync('web/index.html','utf8');for(const m of html.matchAll(/<script src=\"([^\"]+)\"/g)){if(!fs.existsSync('web/'+m[1]))throw new Error('missing '+m[1])};console.log('scripts ok')"
node -e "JSON.parse(require('fs').readFileSync('web/manifest.webmanifest','utf8')); console.log('manifest ok')"
```

Expected: all tests pass, `scripts ok`, `manifest ok`, no syntax errors.

Manual: serve locally, verify the service worker registers, reload offline after the first load, and check the manifest/icon in Safari's Add to Home Screen.

- [ ] **Step 6: Commit**

```bash
git add web/manifest.webmanifest web/sw.js web/icon-180.png web/icon-512.png web/.nojekyll web/README.md .github/workflows/pages.yml web/index.html web/js/app.js README.md
git commit -m "feat(web): add PWA assets, Pages deploy and docs"
```

---

### Task 15: Final Verification

**Files:**
- Modify only if verification finds a defect.

- [ ] **Step 1: Run the full automated suite**

```bash
node --test web/tests
cargo test
cargo build --release --bin kiniffel
```

Expected: Node tests pass, Rust tests pass, desktop release binary builds. The desktop app's behaviour must be unchanged; `probe` gains only the optional fixture mode.

- [ ] **Step 2: Check repository hygiene**

```bash
git diff --check
git status --short
```

Expected: no whitespace errors, no unintended files.

- [ ] **Step 3: Desktop-browser smoke test**

Serve `web/` and play one full human-only game at 375 × 812 and at 1280 × 800. Verify no horizontal scroll, all 13 rows reachable, totals correct.

- [ ] **Step 4: iPhone 12 mini checklist (performed by the person)**

- open the Pages URL in Safari,
- add to home screen and launch standalone,
- full game with 2 players (human + computer),
- 4-player game and player peek,
- language switch and reload,
- highscores after a completed game,
- offline reload,
- reduced motion,
- no clipped safe areas, no accidental double-tap zoom.

- [ ] **Step 5: Fix findings and commit**

Commit each fix with a focused message. Do not weaken the AI or skip rules to make a layout test pass.

---

## Self-Review Notes

- Spec coverage: layout A, 1–4 players, 2D dice, DE/EN/FR/NL/ES/PT, exact AI, highscores, persistence, PWA/Pages, mobile safety, rules fidelity, overlay pause and early scoring all have tasks.
- Type consistency: category indices are numeric 0–12; cards are `{scores: Array(13)}`; AI decisions are `{type:'reroll',hold}` or `{type:'score',category}`; storage results are `{name,kind,score}`.
- The five Review Focus items map to Tasks 5, 2/7, 8, 6 and 7/10 respectively.
