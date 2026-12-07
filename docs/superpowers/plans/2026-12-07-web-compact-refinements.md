# Web: Kompakt-Feinschliff und Homescreen-Hinweis Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Den Vorschlagsknopf bei manueller Auswahl ausblenden, den Kompakt-Schalter in „Kompakt“ umbenennen, den Bonusstatus in der Kompaktansicht grün/rot färben und einen Homescreen-Hinweis ins Menü aufnehmen.

**Architecture:** `renderConfirmBar` blendet den Vorschlagsknopf aus, sobald eine Auswahl existiert. Der i18n-Schlüssel wird umbenannt; die kompakte Summenzeile bekommt einen eigenen farbigen Bonusstatus-Span. Der Homescreen-Hinweis ist ein Menüabsatz, der per `display-mode: standalone` in der installierten PWA verschwindet.

**Tech Stack:** Vanilla JavaScript (UMD), CSS, statisches HTML, `node:test`, keine Build- oder Laufzeitabhängigkeiten.

**Spec:** `docs/superpowers/specs/2026-12-07-web-compact-refinements-design.md`

## Global Constraints

- Jede neue sichtbare Zeichenkette existiert in allen sieben Sprachen (`de`, `en`, `fr`, `nl`, `es`, `pt`, `it`); `i18n.test.js` prüft Schlüssel- und Platzhalterparität.
- Kein Dokument-Scroll-Modus und keine Änderung am Safari-URL-Balken.
- Keine Änderungen an Regeln, KI, Punkten, Highscores oder der Rust-App.
- Das bestehende Kompaktverhalten (gefüllte Zeilen, Summenzeile, 36-px-Knöpfe, Header-Umbruch) bleibt unverändert.
- Der Vorschlagsknopf erscheint nur, wenn ein Vorschlag existiert **und** keine manuelle Auswahl aktiv ist.
- Tests laufen mit `node --test web/tests/*.test.js`.
- Browser-Prüfung bei 375×812.

## Review Focus

- **Auswahl und Vorschlag:** Bei manueller Auswahl ist nur „Eintragen“ + „Abbrechen“ sichtbar; nach „Abbrechen“ kommt der Vorschlag zurück.
- **Umbenennung:** „Kompakt“ ist in allen sieben Sprachen vorhanden; weder `compact_only` noch `enter_suggestion_none` bleiben referenziert.
- **Bonusfarbe:** Nur der Bonusstatus-Span wird grün/rot; die Gesamtsumme und der obere Stand bleiben neutral, auch bei Status 0.
- **Homescreen-Hinweis:** Im Browser sichtbar, in `display-mode: standalone` ausgeblendet und in allen Sprachen verständlich.
- **Bestehendes Kompaktverhalten:** Ausblenden gefüllter Zeilen, Summenzeile, Knopfhöhen und Header-Umbruch funktionieren weiter.
- **Kein URL-Balken-Umbau:** Body/App bleiben auf der festen Viewport-Höhe; der Dokument-Scroll-Modus wird nicht eingeführt.

---

### Task 1: Label und Homescreen-Übersetzungen

**Files:**
- Modify: `web/js/i18n.js` – `compact_only` umbenennen, `homescreen_tip` ergänzen
- Modify: `web/index.html` – `data-i18n` des Schalters
- Test: `web/tests/i18n.test.js`, `web/tests/shell.test.js`

**Interfaces:**
- Produces: `compact_label`, `homescreen_tip`
- Consumes: bestehende Sprachblöcke

- [ ] **Step 1: Tests schreiben**

In `web/tests/i18n.test.js` den bestehenden Test `compact toggle label exists in all languages` ersetzen durch:

```js
test('compact and homescreen labels are localized', () => {
  assert.equal(I18n.t('de', 'compact_label'), 'Kompakt');
  assert.equal(I18n.t('en', 'compact_label'), 'Compact');
  assert.match(I18n.t('de', 'homescreen_tip'), /Home-Bildschirm/);
  assert.match(I18n.t('en', 'homescreen_tip'), /Home Screen/);
});
```

In `web/tests/shell.test.js` im Test `compact toggle hides filled rows and is persisted` den Regex `data-i18n=["']compact_only["']` durch `data-i18n=["']compact_label["']` ersetzen.

- [ ] **Step 2: Tests rot sehen**

Run: `node --test web/tests/i18n.test.js web/tests/shell.test.js`
Expected: FAIL – `compact_label` und `homescreen_tip` fehlen.

- [ ] **Step 3: Übersetzungen ändern**

In `web/js/i18n.js` in jedem Sprachblock `compact_only` zu `compact_label` umbenennen und die Werte ersetzen:

| Sprache | `compact_label` |
| --- | --- |
| de | `"Kompakt"` |
| en | `"Compact"` |
| fr | `"Compact"` |
| nl | `"Compact"` |
| es | `"Compacto"` |
| pt | `"Compacto"` |
| it | `"Compatto"` |

Direkt danach `homescreen_tip` einfügen:

| Sprache | `homescreen_tip` |
| --- | --- |
| de | `"Mehr Platz: In Safari auf Teilen → Zum Home-Bildschirm → Hinzufügen. Dann startet KIniffel ohne Browserleiste."` |
| en | `"More space: In Safari, tap Share → Add to Home Screen → Add. KIniffel then starts without the browser bar."` |
| fr | `"Plus de place : dans Safari, appuyez sur Partager → Sur l’écran d’accueil → Ajouter. KIniffel démarre alors sans barre de navigateur."` |
| nl | `"Meer ruimte: tik in Safari op Delen → Zet op beginscherm → Voeg toe. KIniffel start dan zonder browserbalk."` |
| es | `"Más espacio: en Safari, toca Compartir → Añadir a pantalla de inicio → Añadir. Así KIniffel se abre sin la barra del navegador."` |
| pt | `"Mais espaço: no Safari, toque em Partilhar → Adicionar ao ecrã principal → Adicionar. Assim o KIniffel abre sem a barra do navegador."` |
| it | `"Più spazio: in Safari, tocca Condividi → Aggiungi alla schermata Home → Aggiungi. Così KIniffel si apre senza la barra del browser."` |

In `web/index.html`:

```html
<span data-i18n="compact_label">Kompakt</span>
```

- [ ] **Step 4: Tests grün sehen**

Run: `node --test web/tests/i18n.test.js web/tests/shell.test.js`
Expected: PASS

- [ ] **Step 5: Commit**

```bash
git add web/js/i18n.js web/index.html web/tests/i18n.test.js web/tests/shell.test.js
git commit -m "feat(web): rename compact label and add home screen tip text"
```

---

### Task 2: Vorschlag bei Auswahl ausblenden

**Files:**
- Modify: `web/js/app.js` – `renderConfirmBar`
- Modify: `web/js/i18n.js` – `enter_suggestion_none` entfernen
- Test: `web/tests/i18n.test.js`, `web/tests/shell.test.js`

**Interfaces:**
- Consumes: `preview`, `suggestion` aus `renderConfirmBar`
- Produces: Sichtbarkeitsregel `showSuggestion = suggestion !== null && preview === null`

- [ ] **Step 1: Tests schreiben**

In `web/tests/i18n.test.js` die Assertion `assert.equal(I18n.t('de', 'enter_suggestion_none'), 'Vorschlag eintragen');` entfernen und anfügen:

```js
test('unused suggestion fallback label is gone', () => {
  for (const lang of I18n.LANGS) {
    assert.equal(I18n.hasKey(lang, 'enter_suggestion_none'), false);
  }
});
```

In `web/tests/shell.test.js` im Test `confirm bar offers a dynamically labelled suggestion shortcut` die Assertion `assert.match(app, /enter_suggestion_none/);` entfernen und einen neuen Test anfügen:

```js
test('suggestion button hides when a category is selected', () => {
  const app = fs.readFileSync(path.join(webRoot, 'js', 'app.js'), 'utf8');
  assert.match(app, /showSuggestion/);
  assert.match(app, /suggestionButton\.classList\.toggle\('hidden', !showSuggestion\)/);
  assert.doesNotMatch(app, /enter_suggestion_none/);
});
```

- [ ] **Step 2: Tests rot sehen**

Run: `node --test web/tests/i18n.test.js web/tests/shell.test.js`
Expected: FAIL – `showSuggestion` fehlt, `enter_suggestion_none` existiert noch.

- [ ] **Step 3: Rendering ändern**

In `renderConfirmBar` in `web/js/app.js` nach der Ermittlung von `preview` und `suggestion`:

```js
const showSuggestion = suggestion !== null && preview === null;
```

Den Suggestion-Block so ersetzen:

```js
const suggestionButton = document.getElementById('suggest-score');
suggestionButton.classList.toggle('hidden', !showSuggestion);
suggestionButton.disabled = !showSuggestion;
if (showSuggestion) {
  suggestionButton.textContent = t('enter_suggestion', [t(Rules.meta(suggestion).labelKey)]);
}
```

- [ ] **Step 4: Ungenutzten Schlüssel entfernen**

In `web/js/i18n.js` in allen sieben Sprachblöcken die Zeile mit `enter_suggestion_none` entfernen.

- [ ] **Step 5: Tests grün sehen**

Run: `node --test web/tests/i18n.test.js web/tests/shell.test.js`
Expected: PASS

- [ ] **Step 6: Browser-Check**

Bei 375×812 nach einem Wurf eine Zeile antippen: `#suggest-score` ist ausgeblendet, `#confirm-actions` sichtbar. Danach „Abbrechen“: `#suggest-score` ist wieder sichtbar.

- [ ] **Step 7: Commit**

```bash
git add web/js/app.js web/js/i18n.js web/tests/i18n.test.js web/tests/shell.test.js
git commit -m "feat(web): hide suggestion button when a category is selected"
```

---

### Task 3: Bonusstatus in der Kompaktansicht färben

**Files:**
- Modify: `web/js/app.js` – kompakter Summenzweig in `renderScorecard`
- Modify: `web/styles.css` – `.compact-summary .bonus-status`
- Test: `web/tests/shell.test.js`

**Interfaces:**
- Consumes: `Rules.bonusStatus(card)`, `signed`
- Produces: Span `.bonus-status.positive|negative` innerhalb von `.compact-summary`

- [ ] **Step 1: Test schreiben**

An `web/tests/shell.test.js` anfügen:

```js
test('compact summary colors only the bonus status', () => {
  const app = fs.readFileSync(path.join(webRoot, 'js', 'app.js'), 'utf8');
  const css = fs.readFileSync(path.join(webRoot, 'styles.css'), 'utf8');
  assert.match(app, /bonus-status/);
  assert.match(css, /\.compact-summary \.bonus-status\.negative/);
  assert.match(css, /\.compact-summary \.bonus-status\.positive/);
});
```

- [ ] **Step 2: Test rot sehen**

Run: `node --test web/tests/shell.test.js`
Expected: FAIL – `bonus-status` fehlt.

- [ ] **Step 3: Summenzeile erweitern**

Im kompakten Summenzweig von `renderScorecard` in `web/js/app.js` den `appendRow`-Aufruf an eine Variable binden und den Bonusstatus ergänzen:

```js
const compactRow = appendRow(container, {
  label: t('total'),
  hint: `${t('upper_total')} ${upper}/63 · `,
  value: String(Rules.grandTotal(card)),
  className: 'summary-row total-row compact-summary',
  disabled: true,
});
const status = Rules.bonusStatus(card);
const bonus = document.createElement('span');
bonus.className = `bonus-status ${status < 0 ? 'negative' : 'positive'}`;
bonus.textContent = `${t('bonus_status')} ${signed(status)}`;
compactRow.querySelector('.score-label small').append(bonus);
```

- [ ] **Step 4: CSS ergänzen**

Nach den `.compact-summary`-Regeln in `web/styles.css`:

```css
.score-row.compact-summary .bonus-status.negative {
  color: var(--danger);
}

.score-row.compact-summary .bonus-status.positive {
  color: var(--ok);
}
```

- [ ] **Step 5: Tests grün sehen**

Run: `node --test web/tests/shell.test.js`
Expected: PASS

- [ ] **Step 6: Browser-Check**

Mit einem negativen Bonusstatus (z. B. Fünfer mit 0 Punkten eintragen) ist der Bonusstatus rot; mit einem positiven Status (z. B. Sechser mit 30 Punkten) grün. Die Gesamtsumme bleibt neutral.

- [ ] **Step 7: Commit**

```bash
git add web/js/app.js web/styles.css web/tests/shell.test.js
git commit -m "feat(web): color the compact bonus status"
```

---

### Task 4: Homescreen-Hinweis im Menü

**Files:**
- Modify: `web/index.html` – Menü-Sheet
- Modify: `web/styles.css` – `.homescreen-tip`
- Test: `web/tests/shell.test.js`

**Interfaces:**
- Consumes: `homescreen_tip` aus Task 1
- Produces: `.homescreen-tip`; Standalone-Regel

- [ ] **Step 1: Test schreiben**

An `web/tests/shell.test.js` anfügen:

```js
test('menu shows the home screen tip and hides it in standalone mode', () => {
  assert.match(html, /homescreen-tip/);
  assert.match(html, /data-i18n=["']homescreen_tip["']/);
  const css = fs.readFileSync(path.join(webRoot, 'styles.css'), 'utf8');
  assert.match(css, /@media \(display-mode: standalone\)/);
  assert.match(css, /\.homescreen-tip/);
});
```

- [ ] **Step 2: Test rot sehen**

Run: `node --test web/tests/shell.test.js`
Expected: FAIL – `homescreen-tip` fehlt.

- [ ] **Step 3: Menü ergänzen**

In `web/index.html` im `#menu-sheet` nach dem „Neues Spiel“-Knopf und vor dem Schließen-Knopf:

```html
<p class="homescreen-tip muted" data-i18n="homescreen_tip">Mehr Platz: In Safari auf Teilen → Zum Home-Bildschirm → Hinzufügen.</p>
```

- [ ] **Step 4: CSS ergänzen**

In `web/styles.css`:

```css
.homescreen-tip {
  margin: 0;
  font-size: 0.78rem;
}

@media (display-mode: standalone) {
  .homescreen-tip {
    display: none;
  }
}
```

- [ ] **Step 5: Tests grün sehen**

Run: `node --test web/tests/shell.test.js web/tests/i18n.test.js`
Expected: PASS

- [ ] **Step 6: Browser-Check**

Das Menü zeigt den Hinweis im normalen Browser. Mit emuliertem `display-mode: standalone` ist er ausgeblendet.

- [ ] **Step 7: Commit**

```bash
git add web/index.html web/styles.css web/tests/shell.test.js
git commit -m "feat(web): add home screen install hint"
```

---

### Task 5: Gesamtprüfung

**Files:**
- Keine Änderungen; nur Verifikation.

- [ ] **Step 1: Alle Tests laufen lassen**

Run: `node --test web/tests/*.test.js`
Expected: PASS, 0 failing.

Run: `cargo test --quiet`
Expected: PASS, 0 failing.

- [ ] **Step 2: Browser-Prüfung**

Bei 375×812:

- Vorschlagsknopf verschwindet bei manueller Auswahl und kommt nach „Abbrechen“ zurück;
- Schalter heißt „Kompakt“;
- Bonusstatus ist negativ rot und positiv grün, die Gesamtsumme bleibt neutral;
- der Homescreen-Hinweis ist im Menü sichtbar und in `display-mode: standalone` ausgeblendet;
- das bestehende Kompaktverhalten (gefüllte Zeilen, Summenzeile, Knopfhöhen, Header) ist unverändert.

- [ ] **Step 3: Abschluss-Commit nur bei Änderungen**

```bash
git status --short
```

Expected: keine unbeabsichtigten Änderungen.
