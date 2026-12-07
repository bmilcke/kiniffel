# Web: Kompakte Scorecard Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Auf kleinen iPhones lassen sich eingetragene Zeilen per Schalter ausblenden; die Scorecard zeigt dann nur offene Felder und eine kompakte Summenzeile, und die Eingabe-Knöpfe werden niedriger.

**Architecture:** Eine neue, persistierte Einstellung `compact` steuert die Darstellung des aktiven Sheets. `renderScorecard` überspringt im Kompaktmodus gefüllte Zeilen, hält aber die gerade vom Computer eingetragene Zeile sichtbar. Die sechs Summenzeilen werden durch eine kompakte Zeile ersetzt; die feste Summenleiste bleibt. Die Bestätigungsleiste bekommt niedrigere Knöpfe.

**Tech Stack:** Vanilla JavaScript (UMD), CSS, statisches HTML, `node:test`, keine Build- oder Laufzeitabhängigkeiten.

**Spec:** `docs/superpowers/specs/2026-12-07-web-compact-scorecard-design.md`

## Global Constraints

- Zielgröße ist das iPhone 12 mini im Hochformat (375×812); der Zwei-Sheet-Breakpoint bleibt bei `min-width: 760px`.
- Der Kompaktmodus gilt nur für das aktive Sheet. Sekundäres Sheet und Peek-Ansicht bleiben vollständig.
- Die Einstellung wird in den bestehenden Web-Settings gespeichert, Standard `false`, und übersteht Reload und neues Spiel.
- Jede neue sichtbare Zeichenkette existiert in allen sieben Sprachen (`de`, `en`, `fr`, `nl`, `es`, `pt`, `it`).
- Die Knöpfe in `.confirm-bar` bekommen `min-height: 36px` und `font-size: 0.82rem`; „Würfeln“ bleibt bei 44 px.
- Keine Änderungen an Regeln, KI, Punkten, Highscores oder der Rust-App.
- Kein Build-Schritt und keine Laufzeitabhängigkeit.
- Tests laufen mit `node --test web/tests/*.test.js`.
- Der Auto-Scroll zur besten offenen Zeile und der Computer-Scroll bleiben funktionsfähig.

## Review Focus

- **Auswahl beim Umschalten:** Eine bereits gewählte offene Zeile bleibt sichtbar und wird nicht versehentlich eingetragen.
- **Persistenz:** Nach Reload und nach einem neuen Spiel ist der Schalterzustand erhalten.
- **Computer-Eintrag im Kompaktmodus:** Die gerade eingetragene Zeile ist während `ai-end` sichtbar und wird scrolled, obwohl gefüllte Zeilen sonst ausgeblendet sind.
- **Auto-Scroll mit Ones:** Kategorie-ID 0 bleibt ein gültiges Scrollziel, auch im Kompaktmodus.
- **Kompakte Summenzeile:** Sie zeigt oberen Stand, Bonusstatus und Gesamtsumme korrekt; die untere Summenleiste bleibt sichtbar.
- **Knopfgröße:** Die drei Knöpfe der Bestätigungsleiste sind 36 px hoch, ihre Beschriftungen werden nicht abgeschnitten.

---

### Task 1: Kompakt-Einstellung speichern

**Files:**
- Modify: `web/js/storage.js` – `defaultSettings` und `normalizeSettings`
- Test: `web/tests/storage.test.js`

**Interfaces:**
- Produces: `Storage.defaultSettings().compact === false`; `Storage.loadSettings(store).compact` ist ein Boolean.

- [ ] **Step 1: Tests schreiben**

In `web/tests/storage.test.js` den Default-Test ergänzen:

```js
  assert.equal(settings.compact, false);
```

Im Round-Trip-Test `compact: true` in das Settings-Objekt aufnehmen. Zusätzlich anfügen:

```js
test('compact settings default to false and ignore non-booleans', () => {
  assert.equal(Storage.defaultSettings().compact, false);

  const off = memoryStore({
    [Storage.SETTINGS_KEY]: JSON.stringify({ compact: 'yes' }),
  });
  assert.equal(Storage.loadSettings(off).compact, false);

  const on = memoryStore({
    [Storage.SETTINGS_KEY]: JSON.stringify({ compact: true }),
  });
  assert.equal(Storage.loadSettings(on).compact, true);
});
```

- [ ] **Step 2: Tests rot sehen**

Run: `node --test web/tests/storage.test.js`
Expected: FAIL – `compact` ist `undefined` statt `false`.

- [ ] **Step 3: Implementieren**

In `web/js/storage.js`:

```js
function defaultSettings() {
  return {
    lang: null,
    compact: false,
    playerCount: 2,
    players: [defaultSlot(0), defaultSlot(1)],
  };
}
```

In `normalizeSettings` vor dem Rückgabewert:

```js
const compact = raw.compact === true;
return { lang, playerCount, players, compact };
```

- [ ] **Step 4: Tests grün sehen**

Run: `node --test web/tests/storage.test.js`
Expected: PASS

- [ ] **Step 5: Commit**

```bash
git add web/js/storage.js web/tests/storage.test.js
git commit -m "feat(web): persist compact scorecard setting"
```

---

### Task 2: Übersetzung für den Schalter

**Files:**
- Modify: `web/js/i18n.js` – nach dem `active`-Eintrag in jedem Sprachblock
- Test: `web/tests/i18n.test.js`

**Interfaces:**
- Produces: Schlüssel `compact_only`
- Consumes: bestehende Sprachblöcke

- [ ] **Step 1: Test schreiben**

An `web/tests/i18n.test.js` anfügen:

```js
test('compact toggle label exists in all languages', () => {
  assert.equal(I18n.t('de', 'compact_only'), 'Nur offene');
  assert.equal(I18n.t('en', 'compact_only'), 'Open only');
});
```

- [ ] **Step 2: Test rot sehen**

Run: `node --test web/tests/i18n.test.js`
Expected: FAIL – `compact_only` wird als Schlüssel zurückgegeben; der Paritätstest schlägt ebenfalls an.

- [ ] **Step 3: Übersetzungen einfügen**

In `web/js/i18n.js` in jedem Sprachblock direkt nach `"active": ...` einfügen:

| Sprache | `compact_only` |
| --- | --- |
| de | `"Nur offene"` |
| en | `"Open only"` |
| fr | `"Ouverts seuls"` |
| nl | `"Alleen open"` |
| es | `"Solo abiertos"` |
| pt | `"Só abertos"` |
| it | `"Solo aperti"` |

- [ ] **Step 4: Tests grün sehen**

Run: `node --test web/tests/i18n.test.js`
Expected: PASS

- [ ] **Step 5: Commit**

```bash
git add web/js/i18n.js web/tests/i18n.test.js
git commit -m "feat(web): add compact scorecard label"
```

---

### Task 3: Schalter und Ausblenden gefüllter Zeilen

**Files:**
- Modify: `web/index.html` – `#active-sheet`-Kopf
- Modify: `web/js/app.js` – State, `persistSetup`, `renderSheetHeaders`, `renderScorecard`, aktiver Aufruf, Event-Handler
- Modify: `web/styles.css` – `.compact-toggle`
- Test: `web/tests/shell.test.js`

**Interfaces:**
- Consumes: `state.compact` aus Task 1, `compact_only` aus Task 2
- Produces: DOM `#compact-toggle`; `renderScorecard(..., { compact, highlightCategory })`; `state.compact`

- [ ] **Step 1: Test schreiben**

An `web/tests/shell.test.js` anfügen:

```js
test('compact toggle hides filled rows and is persisted', () => {
  assert.match(html, /id=["']compact-toggle["']/);
  assert.match(html, /data-i18n=["']compact_only["']/);
  const app = fs.readFileSync(path.join(webRoot, 'js', 'app.js'), 'utf8');
  const css = fs.readFileSync(path.join(webRoot, 'styles.css'), 'utf8');
  assert.match(app, /compact:\s*Boolean\(saved\.compact\)/);
  assert.match(app, /compact:\s*state\.compact/);
  assert.match(app, /compact && filled && cat !== highlightCategory/);
  assert.match(app, /compact:\s*false/);
  assert.match(css, /\.compact-toggle/);
});
```

- [ ] **Step 2: Test rot sehen**

Run: `node --test web/tests/shell.test.js`
Expected: FAIL – `compact-toggle` fehlt im HTML.

- [ ] **Step 3: Markup ergänzen**

In `web/index.html` im Kopf des aktiven Sheets nach dem Total einfügen:

```html
<label class="compact-toggle">
  <input id="compact-toggle" type="checkbox">
  <span data-i18n="compact_only">Nur offene</span>
</label>
```

- [ ] **Step 4: State und Persistenz ergänzen**

In `web/js/app.js` im `state`-Objekt nach `settings: saved,`:

```js
compact: Boolean(saved.compact),
```

In `persistSetup` in das gespeicherte Objekt aufnehmen:

```js
compact: state.compact,
```

- [ ] **Step 5: Rendering erweitern**

In `renderScorecard` nach `const selected = options.selected;`:

```js
const compact = Boolean(options.compact);
const highlightCategory = options.highlightCategory === undefined
  ? null
  : options.highlightCategory;
```

In der Kategorie-Schleife nach `const filled = Rules.isFilled(card, cat);`:

```js
if (compact && filled && cat !== highlightCategory) continue;
```

In `renderSheetHeaders` nach dem Setzen des aktiven Totals:

```js
document.getElementById('compact-toggle').checked = state.compact;
```

Beim aktiven Scorecard-Aufruf in `renderGame` ergänzen:

```js
const computerEntry = player.kind === 'computer'
  && game.phase === 'ai-end'
  && game.lastScored
  ? game.lastScored.category
  : null;
```

und in den Options:

```js
compact: state.compact,
highlightCategory: computerEntry,
```

Bei `renderSecondarySheet` und `renderPeek` jeweils `compact: false,` ergänzen.

- [ ] **Step 6: Event-Handler ergänzen**

Bei den bestehenden Event-Listenern in `web/js/app.js`:

```js
document.getElementById('compact-toggle').addEventListener('change', (event) => {
  state.compact = event.target.checked;
  persistSetup();
  renderGame();
  document.getElementById('scorecard').scrollTop = 0;
});
```

- [ ] **Step 7: CSS ergänzen**

In `web/styles.css` nach `.sheet-badge`:

```css
.compact-toggle {
  display: inline-flex;
  align-items: center;
  gap: 4px;
  font-size: 0.62rem;
  font-weight: 700;
  color: var(--gold-light);
  white-space: nowrap;
  cursor: pointer;
}

.compact-toggle input {
  width: 16px;
  height: 16px;
  margin: 0;
  accent-color: var(--gold);
}
```

- [ ] **Step 8: Tests grün sehen**

Run: `node --test web/tests/shell.test.js web/tests/storage.test.js web/tests/i18n.test.js`
Expected: PASS

- [ ] **Step 9: Browser-Check**

Bei 375×812 mit zwei menschlichen Spielern einige Zeilen füllen und den Schalter aktivieren:

- gefüllte Kategoriezeilen sind im aktiven Sheet nicht mehr sichtbar;
- offene Zeilen und die ▸-Markierung bleiben;
- nach Reload ist der Schalter weiterhin aktiv;
- im Spiel mit Computer ist dessen gerade eingetragene Zeile während `ai-end` sichtbar.

- [ ] **Step 10: Commit**

```bash
git add web/index.html web/styles.css web/js/app.js web/tests/shell.test.js
git commit -m "feat(web): add compact scorecard toggle"
```

---

### Task 4: Kompakte Summenzeile

**Files:**
- Modify: `web/js/app.js` – Summenblock in `renderScorecard`
- Modify: `web/styles.css` – `.compact-summary`
- Test: `web/tests/shell.test.js`

**Interfaces:**
- Consumes: `compact` aus Task 3, `Rules.upperSum`, `Rules.bonusStatus`, `Rules.grandTotal`, `signed`
- Produces: CSS-Klasse `.compact-summary`

- [ ] **Step 1: Test schreiben**

An `web/tests/shell.test.js` anfügen:

```js
test('compact scorecard collapses the summary rows', () => {
  const app = fs.readFileSync(path.join(webRoot, 'js', 'app.js'), 'utf8');
  const css = fs.readFileSync(path.join(webRoot, 'styles.css'), 'utf8');
  assert.match(app, /compact-summary/);
  assert.match(app, /if \(compact\)/);
  assert.match(css, /\.compact-summary/);
});
```

- [ ] **Step 2: Test rot sehen**

Run: `node --test web/tests/shell.test.js`
Expected: FAIL – `compact-summary` fehlt.

- [ ] **Step 3: Summenblock ersetzen**

In `renderScorecard` den bestehenden Block mit den sechs Summen-`appendRow`-Aufrufen in ein `if (compact) { ... } else { ... }` setzen. Der kompakte Zweig:

```js
if (compact) {
  appendRow(container, {
    label: t('total'),
    hint: `${t('upper_total')} ${Rules.upperSum(card)}/63 · ${t('bonus_status')} ${signed(Rules.bonusStatus(card))}`,
    value: String(Rules.grandTotal(card)),
    className: 'summary-row total-row compact-summary',
    disabled: true,
  });
} else {
  // bestehende sechs Summenzeilen unverändert
}
```

- [ ] **Step 4: CSS ergänzen**

Nach `.score-row.total-row small`:

```css
.score-row.compact-summary {
  min-height: 30px;
  font-size: 0.82rem;
}

.score-row.compact-summary small {
  font-size: 0.6rem;
}
```

- [ ] **Step 5: Tests grün sehen**

Run: `node --test web/tests/shell.test.js`
Expected: PASS

- [ ] **Step 6: Browser-Check**

Im Kompaktmodus ist genau eine Summenzeile sichtbar; sie zeigt oberen Stand, Bonusstatus und Gesamtsumme. Nach dem Ausschalten erscheinen die sechs gewohnten Summenzeilen wieder. Die untere Summenleiste bleibt in beiden Fällen sichtbar.

- [ ] **Step 7: Commit**

```bash
git add web/js/app.js web/styles.css web/tests/shell.test.js
git commit -m "feat(web): collapse summary rows in compact mode"
```

---

### Task 5: Niedrigere Eingabe-Knöpfe

**Files:**
- Modify: `web/styles.css` – `.confirm-bar`
- Test: `web/tests/shell.test.js`

**Interfaces:**
- Produces: `min-height: 36px` und `font-size: 0.82rem` für Knöpfe in `.confirm-bar`

- [ ] **Step 1: Test schreiben**

An `web/tests/shell.test.js` anfügen:

```js
test('confirm bar buttons are compact but usable', () => {
  const css = fs.readFileSync(path.join(webRoot, 'styles.css'), 'utf8');
  assert.match(css, /\.confirm-bar\s*\{[^}]*gap:\s*6px/s);
  assert.match(css, /\.confirm-bar \.primary-button,[\s\S]*?min-height:\s*36px/);
  assert.match(css, /\.confirm-bar \.primary-button,[\s\S]*?font-size:\s*0\.82rem/);
});
```

- [ ] **Step 2: Test rot sehen**

Run: `node --test web/tests/shell.test.js`
Expected: FAIL – die Regel fehlt.

- [ ] **Step 3: CSS anpassen**

In `.confirm-bar` `gap` und `padding` auf `6px` setzen. Nach den `.confirm-actions`-Regeln ergänzen:

```css
.confirm-bar .primary-button,
.confirm-bar .secondary-button {
  min-height: 36px;
  font-size: 0.82rem;
  padding: 0 12px;
}
```

- [ ] **Step 4: Tests grün sehen**

Run: `node --test web/tests/shell.test.js`
Expected: PASS

- [ ] **Step 5: Browser-Check**

Nach einem Wurf sind `#confirm-score`, `#suggest-score` und `#cancel-score` 36 px hoch; die Beschriftungen werden nicht abgeschnitten. Der „Würfeln“-Knopf bleibt 44 px hoch.

- [ ] **Step 6: Commit**

```bash
git add web/styles.css web/tests/shell.test.js
git commit -m "feat(web): compact the score entry buttons"
```

---

### Task 6: Gesamtprüfung

**Files:**
- Keine Änderungen; nur Verifikation.

- [ ] **Step 1: Alle Tests laufen lassen**

Run: `node --test web/tests/*.test.js`
Expected: PASS, 0 failing.

Run: `cargo test --quiet`
Expected: PASS, 0 failing.

- [ ] **Step 2: Browser-Prüfung**

Bei 375×812 (iPhone-12-mini-Hochformat) und 1024×768:

- Kompaktmodus blendet gefüllte Zeilen aus, offene bleiben sichtbar;
- eine offene Zeile lässt sich auswählen und eintragen;
- der Schalterzustand übersteht Reload und ein neues Spiel;
- die untere Summenleiste bleibt sichtbar;
- die kompakte Summenzeile zeigt die richtigen Werte;
- der Computer-Eintrag ist während `ai-end` sichtbar;
- der Auto-Scroll zur besten offenen Zeile funktioniert, auch für Ones;
- die drei Knöpfe der Bestätigungsleiste sind 36 px hoch, „Würfeln“ 44 px.

- [ ] **Step 3: Abschluss-Commit nur bei Änderungen**

```bash
git status --short
```

Expected: keine unbeabsichtigten Änderungen.
