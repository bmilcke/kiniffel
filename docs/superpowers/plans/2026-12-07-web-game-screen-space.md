# Web: Mehr Platz auf der Spielseite und „Streichen“ Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Die Spielseite gewinnt vertikale Höhe durch einen kompakten Spielerkopf mit Burger-Menü, eine einzeilige Summenleiste und eine flachere Würfelbox; 0-Punkte-Auswahlen heißen „Streichen“.

**Architecture:** Die separate Spiel-Titelzeile entfällt; ein `.player-bar` enthält die scrollbare Spielerleiste und einen 36-px-Burger-Knopf. Die untere Summenleiste nutzt kurze i18n-Labels, die Würfelbox wird flacher und das untere Extra-Padding sinkt auf 4 px. Der Bestätigungsknopf zeigt bei 0 Punkten den neuen `strike`-Text.

**Tech Stack:** Vanilla JavaScript (UMD), CSS, statisches HTML, `node:test`, keine Build- oder Laufzeitabhängigkeiten.

**Spec:** `docs/superpowers/specs/2026-12-07-web-game-screen-space-design.md`

## Global Constraints

- Jede neue sichtbare Zeichenkette existiert in allen sieben Sprachen (`de`, `en`, `fr`, `nl`, `es`, `pt`, `it`).
- `height: 100dvh` und `viewport-fit=cover` bleiben unverändert; die Safe-Area bleibt reserviert.
- Keine Inhalte unter dem Home-Indicator.
- Keine Änderungen an Regeln, KI, Punkten, Highscores oder der Rust-App.
- Der Kompaktmodus, die Vorschlagslogik und das Zwei-Sheet-Layout bleiben unverändert.
- Kein Dokument-Scroll-Modus und kein Umbau des Safari-URL-Balkens.
- Tests laufen mit `node --test web/tests/*.test.js`; zusätzlich `cargo test --quiet`.
- Browser-Prüfung bei 375×812 und im Standalone-/App-Modus.

## Review Focus

- **Burger-Menü:** Bei 1–4 Spielern bleibt der Menü-Knopf neben der scrollbaren Spielerleiste sichtbar und öffnet das Menü; die Setup-Seite behält ihre Titelzeile.
- **Einzeilige Summenleiste:** Sie bleibt in allen Sprachen eine Zeile, wird nicht abgeschnitten und behält die Bonus-Grün-/Rot-Färbung.
- **Würfel:** Die Würfelbox wird flacher, die fünf Würfel bleiben gleich groß, antippbar und im 3D-/Flat-Modus unverändert.
- **Safe-Area:** Das untere Extra-Padding sinkt auf 4 px, aber die Home-Indicator-Zone bleibt frei; die Standalone-Höhe wird gemessen.
- **„Streichen“:** Nur 0-Punkte-Auswahlen zeigen „Streichen“; der Klick trägt die gewählte Kategorie mit 0 ein, >0 zeigt weiter „Eintragen: N“.
- **Bestehendes Verhalten:** Kompaktmodus, Vorschlags-Ausblenden, Knopfhöhen und Header-Umbruch funktionieren weiter.

---

### Task 1: Neue Übersetzungen

**Files:**
- Modify: `web/js/i18n.js` – `strike` und `summary_*` in allen Sprachblöcken
- Test: `web/tests/i18n.test.js`

**Interfaces:**
- Produces: `strike`, `summary_upper`, `summary_bonus`, `summary_total`
- Consumes: bestehende Sprachblöcke

- [ ] **Step 1: Test schreiben**

An `web/tests/i18n.test.js` anfügen:

```js
test('game screen labels are localized', () => {
  assert.equal(I18n.t('de', 'strike'), 'Streichen');
  assert.equal(I18n.t('en', 'strike'), 'Cross out');
  assert.equal(I18n.t('de', 'summary_upper'), 'Oben');
  assert.equal(I18n.t('de', 'summary_bonus'), 'Bonus');
  assert.equal(I18n.t('de', 'summary_total'), 'Gesamt');
});
```

- [ ] **Step 2: Test rot sehen**

Run: `node --test web/tests/i18n.test.js`
Expected: FAIL – `strike` und `summary_*` fehlen.

- [ ] **Step 3: Übersetzungen einfügen**

In `web/js/i18n.js` in jedem Sprachblock nach der `enter_score`-Zeile `strike` einfügen:

| Sprache | `strike` |
| --- | --- |
| de | `"Streichen"` |
| en | `"Cross out"` |
| fr | `"Barrer"` |
| nl | `"Doorstrepen"` |
| es | `"Tachar"` |
| pt | `"Riscar"` |
| it | `"Barrare"` |

Nach der jeweiligen `total`-Zeile die drei Summen-Schlüssel einfügen:

| Sprache | `summary_upper` | `summary_bonus` | `summary_total` |
| --- | --- | --- | --- |
| de | `"Oben"` | `"Bonus"` | `"Gesamt"` |
| en | `"Top"` | `"Bonus"` | `"Total"` |
| fr | `"Haut"` | `"Bonus"` | `"Total"` |
| nl | `"Boven"` | `"Bonus"` | `"Totaal"` |
| es | `"Arriba"` | `"Bonus"` | `"Total"` |
| pt | `"Topo"` | `"Bónus"` | `"Total"` |
| it | `"Alto"` | `"Bonus"` | `"Totale"` |

- [ ] **Step 4: Tests grün sehen**

Run: `node --test web/tests/i18n.test.js`
Expected: PASS

- [ ] **Step 5: Commit**

```bash
git add web/js/i18n.js web/tests/i18n.test.js
git commit -m "feat(web): add game screen and strike translations"
```

---

### Task 2: Spielerkopf mit Burger-Menü

**Files:**
- Modify: `web/index.html` – Spielseiten-Kopf
- Modify: `web/js/app.js` – `applyStaticTranslations`
- Modify: `web/styles.css` – `.player-bar`, `.menu-button`, Wide-Grid
- Test: `web/tests/shell.test.js`

**Interfaces:**
- Consumes: `menu`-Schlüssel, `#menu-button`-Listener
- Produces: `.player-bar`, `.menu-button`, `[data-i18n-label]`-Unterstützung

- [ ] **Step 1: Test schreiben**

An `web/tests/shell.test.js` anfügen:

```js
test('game screen uses a player bar and a burger menu', () => {
  assert.match(html, /class=["'][^"']*player-bar/);
  assert.match(html, /id=["']menu-button["']/);
  assert.match(html, /data-i18n-label=["']menu["']/);
  assert.match(html, /☰/);
  assert.doesNotMatch(html, /id=["']game-title["']/);
  const app = fs.readFileSync(path.join(webRoot, 'js', 'app.js'), 'utf8');
  const css = fs.readFileSync(path.join(webRoot, 'styles.css'), 'utf8');
  assert.match(app, /data-i18n-label/);
  assert.match(css, /\.player-bar/);
  assert.doesNotMatch(css, /"topbar topbar"/);
  assert.match(css, /\.player-bar\s*\{[^}]*grid-area:\s*strip/s);
});
```

- [ ] **Step 2: Test rot sehen**

Run: `node --test web/tests/shell.test.js`
Expected: FAIL – `.player-bar` und `data-i18n-label` fehlen.

- [ ] **Step 3: Markup ersetzen**

In `web/index.html` in `#game-screen` die bisherige Topbar und die separate `#player-strip`-Zeile durch Folgendes ersetzen:

```html
<div class="player-bar">
  <div id="player-strip" class="player-strip"></div>
  <button id="menu-button" class="icon-button menu-button" type="button" data-i18n-label="menu" aria-label="Menü">☰</button>
</div>
```

Die Setup-Seite behält ihre Topbar.

- [ ] **Step 4: Aria-Label-Übersetzung ergänzen**

In `applyStaticTranslations` in `web/js/app.js` nach der bestehenden `data-i18n`-Schleife:

```js
for (const element of root.querySelectorAll('[data-i18n-label]')) {
  element.setAttribute('aria-label', t(element.dataset.i18nLabel));
}
```

- [ ] **Step 5: CSS ergänzen**

In `web/styles.css`:

```css
.player-bar {
  display: flex;
  align-items: center;
  gap: 8px;
  min-width: 0;
}

.player-bar .player-strip {
  flex: 1 1 auto;
  min-width: 0;
}

.menu-button {
  flex: 0 0 auto;
  width: 36px;
  min-width: 36px;
  height: 36px;
  min-height: 36px;
  padding: 0;
  font-size: 1.1rem;
  line-height: 1;
}
```

Im `@media (min-width: 760px)`-Block die Grid-Bereiche anpassen:

```css
#game-screen {
  grid-template-rows: auto minmax(0, 1fr) auto;
  grid-template-areas:
    "strip strip"
    "table sheets"
    "summary sheets";
}

.player-bar {
  grid-area: strip;
}
```

Die Regeln `#game-screen > .topbar` und `#player-strip { grid-area: strip; }` entfernen.

- [ ] **Step 6: Tests grün sehen**

Run: `node --test web/tests/shell.test.js`
Expected: PASS

- [ ] **Step 7: Browser-Check**

Bei 375×812: keine „KIniffel“-Titelzeile auf der Spielseite, Burger-Knopf `☰` neben den Spielernamen, Klick öffnet das Menü. Mit vier Spielern scrollt die Spielerleiste, der Burger-Knopf bleibt sichtbar.

- [ ] **Step 8: Commit**

```bash
git add web/index.html web/js/app.js web/styles.css web/tests/shell.test.js
git commit -m "feat(web): replace game title bar with burger player bar"
```

---

### Task 3: Einzeilige Summenleiste

**Files:**
- Modify: `web/js/app.js` – `renderSummary`
- Modify: `web/styles.css` – `.game-summary`
- Test: `web/tests/shell.test.js`

**Interfaces:**
- Consumes: `summary_upper`, `summary_bonus`, `summary_total` aus Task 1
- Produces: einzeilige `.game-summary`

- [ ] **Step 1: Test schreiben**

An `web/tests/shell.test.js` anfügen:

```js
test('bottom summary is a single compact line', () => {
  const app = fs.readFileSync(path.join(webRoot, 'js', 'app.js'), 'utf8');
  const css = fs.readFileSync(path.join(webRoot, 'styles.css'), 'utf8');
  assert.match(app, /summary_upper/);
  assert.match(app, /summary_bonus/);
  assert.match(app, /summary_total/);
  assert.match(css, /\.game-summary\s*\{[^}]*font-size:\s*0\.7rem/s);
  assert.match(css, /\.game-summary\s*\{[^}]*white-space:\s*nowrap/s);
});
```

- [ ] **Step 2: Test rot sehen**

Run: `node --test web/tests/shell.test.js`
Expected: FAIL – `summary_*` fehlt in `renderSummary`.

- [ ] **Step 3: Rendering ändern**

In `renderSummary` in `web/js/app.js` die Labels ersetzen:

```js
upper.textContent = `${t('summary_upper')} ${Rules.upperSum(card)}/63`;
bonus.textContent = `${t('summary_bonus')} ${signed(status)}`;
total.textContent = `${t('summary_total')} ${Rules.grandTotal(card)}`;
```

- [ ] **Step 4: CSS anpassen**

In `.game-summary`:

```css
.game-summary {
  font-size: 0.7rem;
  padding: 6px 8px;
  gap: 6px;
  white-space: nowrap;
}
```

Die bestehenden `display: flex`, `justify-content`, Farbe und `position: sticky` bleiben.

- [ ] **Step 5: Tests grün sehen**

Run: `node --test web/tests/shell.test.js`
Expected: PASS

- [ ] **Step 6: Browser-Check**

Bei 375×812 ist die untere Leiste eine Zeile (Höhe etwa 28–32 px), zeigt „Oben …/63 · Bonus … · Gesamt …“ und schneidet nichts ab. Der Bonusstatus bleibt grün/rot.

- [ ] **Step 7: Commit**

```bash
git add web/js/app.js web/styles.css web/tests/shell.test.js
git commit -m "feat(web): make the bottom summary a single line"
```

---

### Task 4: Flachere Würfelbox und unteres Padding

**Files:**
- Modify: `web/styles.css` – `.dice-row`, `.app-frame`
- Test: `web/tests/shell.test.js`

- [ ] **Step 1: Test schreiben**

An `web/tests/shell.test.js` anfügen:

```js
test('dice box and app bottom padding are compact', () => {
  const css = fs.readFileSync(path.join(webRoot, 'styles.css'), 'utf8');
  assert.match(css, /\.dice-row\s*\{[^}]*padding:\s*8px 4px/s);
  assert.match(css, /\.dice-row\s*\{[^}]*min-height:\s*76px/s);
  assert.match(css, /\.app-frame\s*\{[^}]*calc\(4px \+ var\(--safe-bottom\)\)/s);
});
```

- [ ] **Step 2: Test rot sehen**

Run: `node --test web/tests/shell.test.js`
Expected: FAIL – die Würfelbox und das untere Padding sind noch groß.

- [ ] **Step 3: CSS ändern**

In `.dice-row`:

```css
padding: 8px 4px;
min-height: 76px;
```

In `.app-frame` das untere Padding:

```css
padding: calc(12px + var(--safe-top)) 12px calc(4px + var(--safe-bottom));
```

- [ ] **Step 4: Tests grün sehen**

Run: `node --test web/tests/shell.test.js`
Expected: PASS

- [ ] **Step 5: Browser-Check**

Die Würfelbox ist etwa 76 px hoch, alle fünf Würfel bleiben sichtbar und antippbar. Der Abstand unter der Summenleiste ist um 8 px kleiner; auf dem iPhone bleibt die Safe-Area-Zone frei.

- [ ] **Step 6: Commit**

```bash
git add web/styles.css web/tests/shell.test.js
git commit -m "feat(web): tighten the dice rail and bottom padding"
```

---

### Task 5: „Streichen“ bei 0 Punkten

**Files:**
- Modify: `web/js/app.js` – `renderConfirmBar`
- Test: `web/tests/shell.test.js`

**Interfaces:**
- Consumes: `strike` aus Task 1
- Produces: Bestätigungstext „Streichen“ bei `preview.points === 0`

- [ ] **Step 1: Test schreiben**

An `web/tests/shell.test.js` anfügen:

```js
test('zero-point selections use the strike label', () => {
  const app = fs.readFileSync(path.join(webRoot, 'js', 'app.js'), 'utf8');
  assert.match(app, /preview\.points === 0/);
  assert.match(app, /t\('strike'\)/);
});
```

- [ ] **Step 2: Test rot sehen**

Run: `node --test web/tests/shell.test.js`
Expected: FAIL – `strike` wird noch nicht verwendet.

- [ ] **Step 3: Beschriftung ändern**

In `renderConfirmBar` in `web/js/app.js`:

```js
if (preview) {
  const confirm = document.getElementById('confirm-score');
  confirm.textContent = preview.points === 0
    ? t('strike')
    : t('enter_score', [preview.points]);
  confirm.disabled = false;
}
```

- [ ] **Step 4: Tests grün sehen**

Run: `node --test web/tests/shell.test.js web/tests/i18n.test.js`
Expected: PASS

- [ ] **Step 5: Browser-Check**

Bei 375×812 mit allen Sechsen die Fünfer-Zeile auswählen: Der Knopf heißt „Streichen“. Ein Klick trägt die Fünfer-Zeile mit 0 ein. Bei einer Auswahl mit Punkten bleibt „Eintragen: N“.

- [ ] **Step 6: Commit**

```bash
git add web/js/app.js web/tests/shell.test.js
git commit -m "feat(web): label zero-point entries as strike"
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

- [ ] **Step 2: Browser-Prüfung bei 375×812**

- Spielseite ohne „KIniffel“-Titelzeile, Burger-Menü neben den Spielernamen, Menü öffnet;
- vier Spieler: Spielerleiste scrollt, Burger bleibt sichtbar;
- Summenleiste einzeilig, nichts abgeschnitten;
- Würfelbox flacher, fünf Würfel antippbar;
- Scorecard gewinnt sichtbare Höhe (mehr als zuvor, mindestens ~400 px im Kompaktmodus);
- 0-Punkte-Auswahl zeigt „Streichen“ und trägt die Kategorie ein;
- Kompaktmodus und Vorschlags-Ausblenden funktionieren weiter.

- [ ] **Step 3: Standalone-Höhe prüfen**

Im Chrome-App-Modus (`--app`, entspricht `display-mode: standalone`) messen:

- `window.innerHeight` und `document.documentElement.clientHeight` sind gleich der App-Höhe;
- `.app-frame` füllt die Höhe;
- der Abstand unter der Summenleiste ist 4 px zuzüglich der Safe-Area (im Headless-Chrome 0, auf dem iPhone 34 px).

- [ ] **Step 4: Abschluss-Commit nur bei Änderungen**

```bash
git status --short
```

Expected: keine unbeabsichtigten Änderungen.
