# Web Sheet-Tausch, Scroll-Timing und Vorschlagsknopf – Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Auf breiten Screens den Spielerwechsel animieren, den Auto-Scroll ab Wurf 1 mit Chance-Ausnahme umsetzen, beim Computer-Eintrag zur Zeile scrollen und einen dynamisch beschrifteten Vorschlagsknopf ergänzen.

**Architecture:** Die Regeln für Scrollziel und Vorschlag wandern als testbare Helfer in `game.js`. `app.js` animiert den Tausch über eine kurzlebige CSS-Klasse auf `.game-sheets` und erweitert die bestehende Bestätigungsleiste um einen zweiten Knopf. Neue sichtbare Texte kommen aus `i18n.js`; Kategorienamen sind dort bereits übersetzt.

**Tech Stack:** Vanilla JavaScript (UMD), CSS, statisches HTML, `node:test`, keine Build- oder Laufzeitabhängigkeiten.

**Spec:** `docs/superpowers/specs/2026-12-07-web-sheet-swap-scroll-suggestion-design.md`

## Global Constraints

- Zwei-Sheet-Breakpoint ist `min-width: 760px`.
- Jede neue sichtbare Zeichenkette existiert in allen sieben Sprachen (`de`, `en`, `fr`, `nl`, `es`, `pt`, `it`); `i18n.test.js` prüft Schlüssel- und Platzhalterparität.
- Keine Änderungen an Spielregeln, KI-Entscheidungen, Punkten, Highscores oder der Rust-App.
- Kein Build-Schritt und keine Laufzeitabhängigkeit; Skripte bleiben UMD und werden in `index.html` in bestehender Reihenfolge geladen.
- Tests laufen mit `node --test web/tests/*.test.js`.
- `prefers-reduced-motion: reduce` schaltet Sheet-Animation und Dice-Animation ab; Vorschlagsknopf und Scrolling funktionieren weiter.
- Auto-Scroll prüft weiterhin, ob die Zielzeile schon vollständig sichtbar ist, und scrollt dann nicht.
- Computerwürfe scrollen nicht zur besten Zeile; nur der Computer-Eintrag scrollt zur eingetragenen Zeile.
- Der Vorschlagsknopf zeigt immer den Vorschlag, nie eine manuell gewählte Kategorie.

## Review Focus

- **Telefon und Ein-Sheet-Ansicht:** Beim Spielerwechsel darf keine Sheet-Animation laufen.
- **Chance-only bei Wurf 1/2:** Kein Auto-Scroll; bei Wurf 3 muss zu Chance gescrollt werden.
- **Manuelle Auswahl plus Vorschlag:** „Eintragen“ trägt die Auswahl ein, der Vorschlagsknopf die angezeigte Vorschlagskategorie – auch wenn beide verschieden sind.
- **Nur Vorschlag, keine Auswahl:** Die Bestätigungsleiste ist sichtbar und der Vorschlagsknopf funktioniert ohne vorherigen Klick auf eine Zeile.
- **Computer-Eintrag:** Der Scroll geht zur gerade eingetragenen Zeile im aktiven Sheet, nicht zur besten Zeile und nicht ins sekundäre Sheet.
- **Reduzierte Bewegung:** Kein Sheet-Slide, aber Vorschlagsknopf und Scrollziel bleiben benutzbar.

---

## Vorbereitung: Design committen

- [ ] **Design-Dokument committen**

```bash
git add docs/superpowers/specs/2026-12-07-web-sheet-swap-scroll-suggestion-design.md
git commit -m "docs(web): add design for sheet swap, scroll timing and suggestion"
```

---

### Task 1: Auto-Scroll ab dem ersten Wurf

**Files:**
- Modify: `web/js/game.js` – Funktion `autoScrollCategory`
- Test: `web/tests/game.test.js` – bestehenden Test ab Zeile 173 ersetzen

**Interfaces:**
- Consumes: `Rules.bestCategories(card, dice)`, `Rules.CAT.CHANCE`
- Produces: `Game.autoScrollCategory(state) -> string | null`

- [ ] **Step 1: Test schreiben**

Ersetze in `web/tests/game.test.js` den Test `auto-scroll waits for the third throw and skips Chance-only results` durch:

```js
test('auto-scroll starts with the first throw and defers Chance to the last throw', () => {
  const state = newGame();
  state.dice = [6, 6, 6, 6, 6];
  state.rollsUsed = 0;
  assert.equal(Game.autoScrollCategory(state), null);

  state.rollsUsed = 1;
  assert.equal(Game.autoScrollCategory(state), Rules.CAT.KNIFFEL);
  state.rollsUsed = 2;
  assert.equal(Game.autoScrollCategory(state), Rules.CAT.KNIFFEL);

  state.dice = [1, 1, 2, 2, 6];
  assert.equal(Game.autoScrollCategory(state), null, 'Chance waits for the last throw');
  state.rollsUsed = 3;
  assert.equal(Game.autoScrollCategory(state), Rules.CAT.CHANCE);

  for (const cat of Rules.ALL) Rules.set(state.players[0].card, cat, 0);
  assert.equal(Game.autoScrollCategory(state), null, 'no best row when all values are zero');
});
```

- [ ] **Step 2: Test rot sehen**

Run: `node --test web/tests/game.test.js`
Expected: FAIL – bei `rollsUsed = 1` kommt `null` statt `11` (Kniffel).

- [ ] **Step 3: Implementieren**

In `web/js/game.js` `autoScrollCategory` so ersetzen:

```js
function autoScrollCategory(state) {
  if (!state || state.screen !== 'playing' || state.rollsUsed < 1) return null;
  const card = state.players[state.active].card;
  const best = Rules.bestCategories(card, state.dice);
  const preferred = best.find((cat) => cat !== Rules.CAT.CHANCE);
  if (preferred !== undefined) return preferred;
  return state.rollsUsed >= 3 && best.includes(Rules.CAT.CHANCE)
    ? Rules.CAT.CHANCE
    : null;
}
```

- [ ] **Step 4: Test grün sehen**

Run: `node --test web/tests/game.test.js`
Expected: PASS

- [ ] **Step 5: Commit**

```bash
git add web/js/game.js web/tests/game.test.js
git commit -m "fix(web): auto-scroll from the first throw except early Chance"
```

---

### Task 2: Vorschlagskategorie als Spielhilfe

**Files:**
- Modify: `web/js/game.js` – neue Funktion und Export
- Test: `web/tests/game.test.js` – neuer Test

**Interfaces:**
- Consumes: `Rules.bestCategories(card, dice)`
- Produces: `Game.suggestedCategory(state) -> string | null` (erste beste Kategorie, `null` ohne punktebringenden Vorschlag)

- [ ] **Step 1: Test schreiben**

Hänge an `web/tests/game.test.js` an:

```js
test('suggestedCategory returns the first best open category', () => {
  const state = newGame();
  assert.equal(Game.suggestedCategory(state), null);

  state.dice = [6, 6, 6, 6, 6];
  state.rollsUsed = 1;
  assert.equal(Game.suggestedCategory(state), Rules.CAT.KNIFFEL);

  state.dice = [1, 1, 2, 2, 6];
  assert.equal(Game.suggestedCategory(state), Rules.CAT.CHANCE);

  for (const cat of Rules.ALL) Rules.set(state.players[0].card, cat, 0);
  assert.equal(Game.suggestedCategory(state), null);
});
```

- [ ] **Step 2: Test rot sehen**

Run: `node --test web/tests/game.test.js`
Expected: FAIL – `Game.suggestedCategory is not a function`.

- [ ] **Step 3: Implementieren**

In `web/js/game.js` neben `autoScrollCategory` einfügen:

```js
function suggestedCategory(state) {
  if (!state || state.screen !== 'playing' || state.rollsUsed === 0) return null;
  const card = state.players[state.active].card;
  const best = Rules.bestCategories(card, state.dice);
  return best.length > 0 ? best[0] : null;
}
```

Im Rückgabeobjekt von `game.js` `suggestedCategory` neben `autoScrollCategory` exportieren.

- [ ] **Step 4: Test grün sehen**

Run: `node --test web/tests/game.test.js`
Expected: PASS

- [ ] **Step 5: Commit**

```bash
git add web/js/game.js web/tests/game.test.js
git commit -m "feat(web): expose the suggested category"
```

---

### Task 3: Übersetzungen für den Vorschlagsknopf

**Files:**
- Modify: `web/js/i18n.js` – in jedem Sprachblock direkt nach dem `enter_score`-Eintrag
- Test: `web/tests/i18n.test.js` – neuer Test

**Interfaces:**
- Produces: `enter_suggestion` mit einem `{}`-Platzhalter, `enter_suggestion_none`
- Consumes: bestehende Kategorie-Schlüssel wie `cat_kleine_strasse`

- [ ] **Step 1: Test schreiben**

Hänge an `web/tests/i18n.test.js` an:

```js
test('suggestion labels take the category name', () => {
  assert.equal(
    I18n.t('de', 'enter_suggestion', ['Kleine Straße']),
    'Kleine Straße eintragen',
  );
  assert.equal(
    I18n.t('en', 'enter_suggestion', ['Small straight']),
    'Enter Small straight',
  );
  assert.equal(I18n.t('de', 'enter_suggestion_none'), 'Vorschlag eintragen');
});
```

- [ ] **Step 2: Test rot sehen**

Run: `node --test web/tests/i18n.test.js`
Expected: FAIL – `enter_suggestion` fehlt in mindestens einer Sprache; der Paritätstest schlägt ebenfalls an.

- [ ] **Step 3: Übersetzungen einfügen**

In `web/js/i18n.js` in jedem der sieben Sprachblöcke direkt nach der jeweiligen `enter_score`-Zeile einfügen:

| Sprache | `enter_suggestion` | `enter_suggestion_none` |
| --- | --- | --- |
| de | `"{} eintragen"` | `"Vorschlag eintragen"` |
| en | `"Enter {}"` | `"Enter suggestion"` |
| fr | `"Inscrire {}"` | `"Inscrire la suggestion"` |
| nl | `"{} invoeren"` | `"Suggestie invoeren"` |
| es | `"Anotar {}"` | `"Anotar sugerencia"` |
| pt | `"Registar {}"` | `"Registar sugestão"` |
| it | `"Inserisci {}"` | `"Inserisci suggerimento"` |

- [ ] **Step 4: Tests grün sehen**

Run: `node --test web/tests/i18n.test.js`
Expected: PASS – alle drei Tests, inklusive Schlüssel- und Platzhalterparität.

- [ ] **Step 5: Commit**

```bash
git add web/js/i18n.js web/tests/i18n.test.js
git commit -m "feat(web): add suggestion button translations"
```

---

### Task 4: Vorschlagsknopf in der Bestätigungsleiste

**Files:**
- Modify: `web/index.html` – `#confirm-bar`
- Modify: `web/styles.css` – `.confirm-bar` und neue `.confirm-actions`
- Modify: `web/js/app.js` – `renderConfirmBar` und neuer Click-Handler
- Test: `web/tests/shell.test.js` – neuer statischer Test

**Interfaces:**
- Consumes: `Game.suggestedCategory(state)`, `Game.selectCategory(state, cat)`, `Game.commitSelected(state)`, `Rules.meta(cat).labelKey`, `t('enter_suggestion', [categoryLabel])`
- Produces: DOM `#confirm-actions`, `#suggest-score`; Bestätigungsleiste sichtbar bei Auswahl oder Vorschlag

- [ ] **Step 1: Test schreiben**

Hänge an `web/tests/shell.test.js` an:

```js
test('confirm bar offers a dynamically labelled suggestion shortcut', () => {
  assert.match(html, /id=["']confirm-actions["']/);
  assert.match(html, /id=["']suggest-score["']/);
  const app = fs.readFileSync(path.join(webRoot, 'js', 'app.js'), 'utf8');
  const css = fs.readFileSync(path.join(webRoot, 'styles.css'), 'utf8');
  assert.match(app, /Game\.suggestedCategory/);
  assert.match(app, /enter_suggestion_none/);
  assert.match(app, /suggest-score/);
  assert.match(css, /\.confirm-actions/);
});
```

- [ ] **Step 2: Test rot sehen**

Run: `node --test web/tests/shell.test.js`
Expected: FAIL – `confirm-actions` und `suggest-score` fehlen im HTML.

- [ ] **Step 3: Markup ersetzen**

In `web/index.html` den Inhalt von `#confirm-bar` durch Folgendes ersetzen:

```html
<div id="confirm-actions" class="confirm-actions">
  <button id="confirm-score" class="primary-button" type="button"></button>
  <button id="cancel-score" class="secondary-button" type="button" data-i18n="cancel">Abbrechen</button>
</div>
<button id="suggest-score" class="primary-button" type="button"></button>
```

- [ ] **Step 4: CSS anpassen**

In `web/styles.css` die bestehenden Regeln `.confirm-bar .primary-button` und `.confirm-bar .secondary-button` durch Folgendes ersetzen und `.confirm-bar` auf eine Spalte stellen:

```css
.confirm-bar {
  display: flex;
  flex-direction: column;
  gap: 8px;
  align-items: stretch;
  padding: 8px;
  background: rgba(224, 165, 43, 0.12);
  border: 1px solid rgba(224, 165, 43, 0.4);
  border-radius: var(--radius);
}

.confirm-actions {
  display: flex;
  gap: 8px;
  align-items: center;
}

.confirm-actions .primary-button {
  flex: 1;
}

.confirm-actions .secondary-button {
  flex: 0 0 auto;
}

#suggest-score {
  width: 100%;
}
```

- [ ] **Step 5: Rendering implementieren**

`renderConfirmBar` in `web/js/app.js` so ersetzen:

```js
function renderConfirmBar() {
  const bar = document.getElementById('confirm-bar');
  const game = state.game;
  const human = game.players[game.active].kind === 'human';
  const preview = !state.animating && human ? Game.previewSelection(game) : null;
  const suggestion = !state.animating && human
    ? Game.suggestedCategory(game)
    : null;

  if (!preview && suggestion === null) {
    bar.classList.add('hidden');
    return;
  }

  bar.classList.remove('hidden');
  document.getElementById('confirm-actions').classList.toggle('hidden', !preview);

  if (preview) {
    const confirm = document.getElementById('confirm-score');
    confirm.textContent = t('enter_score', [preview.points]);
    confirm.disabled = false;
  }

  const suggestionButton = document.getElementById('suggest-score');
  suggestionButton.disabled = suggestion === null;
  suggestionButton.textContent = suggestion === null
    ? t('enter_suggestion_none')
    : t('enter_suggestion', [t(Rules.meta(suggestion).labelKey)]);
}
```

- [ ] **Step 6: Click-Handler ergänzen**

Neben dem bestehenden `confirm-score`-Handler in `web/js/app.js` einfügen:

```js
document.getElementById('suggest-score').addEventListener('click', () => {
  if (!state.game) return;
  const suggestion = Game.suggestedCategory(state.game);
  if (suggestion === null) return;
  if (!Game.selectCategory(state.game, suggestion)) return;
  const result = Game.commitSelected(state.game);
  if (result.gameOver) {
    renderGameOver();
    return;
  }
  renderGame();
});
```

- [ ] **Step 7: Tests grün sehen**

Run: `node --test web/tests/shell.test.js web/tests/i18n.test.js`
Expected: PASS

- [ ] **Step 8: Manuell prüfen**

Lokalserver starten (`python3 -m http.server -d web 8080`), würfeln und prüfen:

- Button heißt z. B. „Kleine Straße eintragen“ und trägt genau diese Kategorie ein.
- Nach manueller Auswahl einer anderen Zeile bleibt der Vorschlagsknopf beim Vorschlag; „Eintragen“ trägt die Auswahl ein.
- Ohne Vorschlag (nur Null-Zeilen offen) ist der Knopf deaktiviert.

- [ ] **Step 9: Commit**

```bash
git add web/index.html web/styles.css web/js/app.js web/tests/shell.test.js
git commit -m "feat(web): add one-click suggestion entry"
```

---

### Task 5: Sheet-Tausch-Animation auf breiten Screens

**Files:**
- Modify: `web/js/app.js` – State, Helfer, `renderGame`, `startGame`, `play-again`
- Modify: `web/styles.css` – Keyframes, breite Ansicht, reduzierte Bewegung
- Test: `web/tests/shell.test.js` – neuer statischer Test

**Interfaces:**
- Consumes: `Game.secondaryPlayerIndex(game)`, `prefersReducedMotion()`
- Produces: State `lastRenderedActive`, `sheetSwapTimer`; Helfer `updateSheetSwap()` und `triggerSheetSwap()`; CSS-Klasse `.swapping`

- [ ] **Step 1: Test schreiben**

Hänge an `web/tests/shell.test.js` an:

```js
test('wide layouts animate the two sheets exchanging places', () => {
  const app = fs.readFileSync(path.join(webRoot, 'js', 'app.js'), 'utf8');
  const css = fs.readFileSync(path.join(webRoot, 'styles.css'), 'utf8');
  assert.match(app, /lastRenderedActive/);
  assert.match(app, /classList\.add\('swapping'\)/);
  assert.match(app, /min-width:\s*760px/);
  assert.match(css, /@keyframes\s+sheet-swap-from-right/);
  assert.match(css, /@keyframes\s+sheet-swap-from-left/);
  assert.match(css, /\.game-sheets\.swapping\s+\.active-sheet/);
  assert.match(css, /\.game-sheets\.swapping\s+#secondary-sheet/);
});
```

- [ ] **Step 2: Test rot sehen**

Run: `node --test web/tests/shell.test.js`
Expected: FAIL – `lastRenderedActive` und die Keyframes fehlen.

- [ ] **Step 3: State ergänzen**

Im `state`-Objekt in `web/js/app.js` ergänzen:

```js
lastRenderedActive: null,
sheetSwapTimer: 0,
```

- [ ] **Step 4: Helfer implementieren**

In `web/js/app.js` vor `renderGame` einfügen:

```js
function updateSheetSwap() {
  const game = state.game;
  const previous = state.lastRenderedActive;
  state.lastRenderedActive = game.active;
  if (previous === null || previous === game.active) return false;
  if (!window.matchMedia || !window.matchMedia('(min-width: 760px)').matches) return false;
  if (Game.secondaryPlayerIndex(game) === null) return false;
  return !prefersReducedMotion();
}

function triggerSheetSwap() {
  const sheets = document.querySelector('.game-sheets');
  if (!sheets) return;
  sheets.classList.remove('swapping');
  void sheets.offsetWidth;
  sheets.classList.add('swapping');
  window.clearTimeout(state.sheetSwapTimer);
  state.sheetSwapTimer = window.setTimeout(() => {
    sheets.classList.remove('swapping');
  }, 360);
}
```

- [ ] **Step 5: In `renderGame` verdrahten**

Am Anfang von `renderGame`, nach dem `if (!game) return;`, einfügen:

```js
const swapping = updateSheetSwap();
```

Am Ende von `renderGame`, nach `scrollBestIntoView();`, einfügen:

```js
if (swapping) triggerSheetSwap();
```

- [ ] **Step 6: Bei neuen Spielen zurücksetzen**

In `startGame` und im `play-again`-Handler jeweils neben `state.scrollToBest = false;` ergänzen:

```js
state.lastRenderedActive = null;
```

- [ ] **Step 7: CSS ergänzen**

Vor dem bestehenden `@media (min-width: 760px)`-Block in `web/styles.css` einfügen:

```css
@keyframes sheet-swap-from-right {
  from {
    transform: translateX(calc(100% + 12px));
    opacity: 0.55;
  }
  to {
    transform: translateX(0);
    opacity: 1;
  }
}

@keyframes sheet-swap-from-left {
  from {
    transform: translateX(calc(-100% - 12px));
    opacity: 0.55;
  }
  to {
    transform: translateX(0);
    opacity: 1;
  }
}
```

Im bestehenden `@media (min-width: 760px)`-Block nach den `.game-sheets`-Regeln einfügen:

```css
.game-sheets.swapping .active-sheet {
  position: relative;
  z-index: 2;
  animation: sheet-swap-from-right 320ms ease-out both;
}

.game-sheets.swapping #secondary-sheet {
  animation: sheet-swap-from-left 320ms ease-out both;
}
```

Im bestehenden `@media (prefers-reduced-motion: reduce)`-Block ergänzen:

```css
.game-sheets.swapping .active-sheet,
.game-sheets.swapping #secondary-sheet {
  animation: none;
}
```

- [ ] **Step 8: Tests grün sehen**

Run: `node --test web/tests/shell.test.js`
Expected: PASS

- [ ] **Step 9: Manuell prüfen**

Bei ≥ 760 px mit zwei Spielern: Nach dem Eintragen tauschen die Sheets sichtbar die Plätze. Auf Telefonbreite und im Ein-Spieler-Spiel bewegt sich nichts. Mit reduzierter Bewegung bleibt der Wechsel ohne Slide.

- [ ] **Step 10: Commit**

```bash
git add web/js/app.js web/styles.css web/tests/shell.test.js
git commit -m "feat(web): animate sheet exchange on wide screens"
```

---

### Task 6: Scroll zum Computer-Eintrag

**Files:**
- Modify: `web/js/app.js` – State, `scrollRowIntoView`, `scrollBestIntoView`, `handleAiEvent`, `renderGame`, `startGame`, `play-again`
- Test: `web/tests/shell.test.js` – neuer statischer Test

**Interfaces:**
- Consumes: `event.category` aus dem `committed`-Event, DOM `#scorecard`, `data-category`
- Produces: State `scrollToCategory`; Helfer `scrollRowIntoView(category)`, `scrollCategoryIntoView()`

- [ ] **Step 1: Test schreiben**

Hänge an `web/tests/shell.test.js` an:

```js
test('the app scrolls the active sheet to a computer entry', () => {
  const app = fs.readFileSync(path.join(webRoot, 'js', 'app.js'), 'utf8');
  assert.match(app, /scrollToCategory/);
  assert.match(app, /scrollRowIntoView/);
  assert.match(app, /state\.scrollToCategory = event\.category/);
});
```

- [ ] **Step 2: Test rot sehen**

Run: `node --test web/tests/shell.test.js`
Expected: FAIL – `scrollToCategory` fehlt.

- [ ] **Step 3: State ergänzen**

Im `state`-Objekt in `web/js/app.js` neben `scrollToBest` ergänzen:

```js
scrollToCategory: null,
```

- [ ] **Step 4: Scroll-Helfer extrahieren**

`scrollBestIntoView` in `web/js/app.js` durch diese drei Funktionen ersetzen:

```js
function scrollRowIntoView(category) {
  if (category === null || category === undefined) return;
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

  const reduced = prefersReducedMotion();
  row.scrollIntoView({ block: 'center', behavior: reduced ? 'auto' : 'smooth' });
}

function scrollBestIntoView() {
  if (!state.scrollToBest) return;
  state.scrollToBest = false;
  scrollRowIntoView(Game.autoScrollCategory(state.game));
}

function scrollCategoryIntoView() {
  if (state.scrollToCategory === null) return;
  const category = state.scrollToCategory;
  state.scrollToCategory = null;
  scrollRowIntoView(category);
}
```

- [ ] **Step 5: In `renderGame` verdrahten**

Am Ende von `renderGame` nach `scrollBestIntoView();` ergänzen:

```js
scrollCategoryIntoView();
```

- [ ] **Step 6: AI-Commit setzt das Ziel**

In `handleAiEvent` den `committed`-Zweig so ändern:

```js
if (event.type === 'committed') {
  if (event.gameOver) {
    renderGameOver();
    return;
  }
  state.scrollToCategory = event.category;
}
```

- [ ] **Step 7: Bei neuen Spielen zurücksetzen**

In `startGame` und im `play-again`-Handler jeweils neben `state.scrollToBest = false;` ergänzen:

```js
state.scrollToCategory = null;
```

- [ ] **Step 8: Tests grün sehen**

Run: `node --test web/tests/shell.test.js`
Expected: PASS

- [ ] **Step 9: Manuell prüfen**

Computer spielt, trägt ein und der aktive Block scrollt zur eingetragenen Zeile. Ist die Zeile schon vollständig sichtbar, springt nichts. Das sekundäre Sheet scrollt nicht.

- [ ] **Step 10: Commit**

```bash
git add web/js/app.js web/tests/shell.test.js
git commit -m "feat(web): scroll to computer entries"
```

---

### Task 7: Gesamtprüfung

**Files:**
- Keine Änderungen; nur Verifikation.

- [ ] **Step 1: Alle Tests laufen lassen**

Run: `node --test web/tests/*.test.js`
Expected: PASS, 0 failing.

- [ ] **Step 2: Manuelle Browser-Prüfung**

`python3 -m http.server -d web 8080` starten und bei Telefonbreite sowie ≥ 760 px prüfen:

- Zwei- und Drei-Spieler-Spiel, Spielerwechsel in beide Richtungen;
- Wurf 1/2 scrollt zur besten Nicht-Chance-Zeile, Chance-only erst bei Wurf 3;
- Computer-Eintrag scrollt zur Zeile;
- Vorschlagsknopf dynamisch beschriftet, ein Klick trägt ein;
- manuelle Auswahl und Vorschlag parallel;
- reduzierte Bewegung: kein Sheet-Slide, Dice ohne Animation.

- [ ] **Step 3: Abschluss-Commit nur falls durch die Prüfung Dateien geändert wurden**

```bash
git status --short
```

Expected: keine unbeabsichtigten Änderungen. Falls doch, betroffene Datei prüfen und den Fix separat committen.

---

## Self-Review-Notiz

- Spec-Abschnitte 1–4 sind auf Tasks 1–6 abgebildet; Task 7 prüft das Ganze.
- `autoScrollCategory` behält seine Signatur, `suggestedCategory` ist neu und wird nur von der Bestätigungsleiste genutzt.
- Die Chance-Ausnahme ist in Task 1 durch den Null-Wert bei Wurf 1/2 und Chance bei Wurf 3 abgedeckt.
- Der Vorschlagsknopf nutzt die vorhandenen Kategorieübersetzungen; nur das Verb ist neu.
- Die Sheet-Animation hängt an `lastRenderedActive`, damit Erstrendering, unveränderte Spieler und schmale Layouts nicht animieren.
