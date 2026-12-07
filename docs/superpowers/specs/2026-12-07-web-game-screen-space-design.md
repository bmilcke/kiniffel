# Web: Mehr Platz auf der Spielseite und „Streichen“

Datum: 2026-12-07
Status: freigegeben (2026-12-07)

## Absicht und Warum

Auf dem iPhone bleibt der Scorecard im Spiel zu wenig Höhe, obwohl die
Homescreen-App keine Browserleiste mehr hat. Der Screenshot zeigt, dass vor
allem die separate Titelzeile, die zweizeilige Summenleiste und die großzügige
Würfelbox Platz kosten. Außerdem soll ein 0-Punkte-Eintrag klarer als
„Streichen“ statt „Eintragen: 0“ beschriftet werden.

## Ziele

- Die separate „KIniffel“-Titelzeile der Spielseite entfällt. Der Menü-Knopf
  wird zu einem kompakten Burger-Icon neben den Spielernamen.
- Die untere Summenleiste wird einzeilig (kurze Labels, kleinere Schrift).
- Die Würfelbox wird etwas flacher; die Würfel bleiben gleich groß und gut
  antippbar.
- Das zusätzliche untere App-Padding wird von 12 px auf 4 px reduziert; die
  Safe-Area für den Home-Indicator bleibt reserviert.
- Bei einer manuellen Auswahl mit 0 Punkten heißt der Bestätigungsknopf
  „Streichen“; die Aktion bleibt „Kategorie mit 0 eintragen“.

## Nicht-Ziele

- Keine Änderung an Regeln, KI, Punkten, Highscores oder der Rust-App.
- Keine Änderung am Kompaktmodus, an der Vorschlagslogik oder am
  Zwei-Sheet-Layout.
- Kein Dokument-Scroll-Modus und kein Umbau des Safari-URL-Balkens.
- Keine Inhalte unter dem Home-Indicator.

## Anti-Ziele

- Der Menü-Knopf darf nicht verschwinden oder nur über Umwege erreichbar sein.
- Die Spielernamen und die aktive Markierung müssen sichtbar bleiben.
- Die Würfel dürfen nicht kleiner oder schlechter antippbar werden.
- Die Summen müssen weiterhin auf einen Blick lesbar sein.
- „Streichen“ darf nicht versehentlich eine andere Kategorie eintragen.

## Ansätze

### Mehr Platz

- **A. Titelzeile raus, Menü als Icon, Summenleiste einzeilig, Würfelbox
  flacher.** Gewählt: spart etwa 80–100 px, ohne die eigentliche Bedienung
  umzubauen.
- **B. Zusätzlich Status/Meta zusammenführen und die beiden Aktionsknöpfe
  nebeneinander setzen.** Würde noch mehr sparen, ist aber ein sichtbarerer
  Eingriff und wird für diese Runde nicht gewählt.
- **C. Dynamisches Einklappen beim Scrollen.** Für später vertagt; eigenes
  Experiment mit echten iPhone-Tests.

### Schwarzer Streifen unten

In der Homescreen-App liefert `100dvh` bereits die volle Bildschirmhöhe; die
App nutzt diese Höhe. Der schwarze Streifen ist die reservierte
Home-Indicator-/Safe-Area-Zone plus das bisherige 12-px-Padding. Die Safe-Area
bleibt reserviert; das zusätzliche Padding wird auf 4 px reduziert. Mehr echte
Zeilen gewinnt A über die Titelzeile, die Summenleiste und die Würfelbox.

### „Streichen“

Nur ein sinnvoller Weg: Bei `preview.points === 0` wird der vorhandene
Bestätigungsknopf mit einem neuen lokalisierten Text „Streichen“ beschriftet.
Die Auswahl- und Commit-Logik bleibt unverändert.

## Design

### 1. Spielerkopf statt Titelzeile

- Der `header.topbar` der Spielseite entfällt. Die Setup-Seite behält ihre
  Titelzeile.
- Neuer `.player-bar` enthält `#player-strip` (flex: 1, horizontal scrollbar)
  und den Menü-Knopf (flex: 0 0 auto).
- Der Menü-Knopf wird ein 36×36-px-Icon-Knopf mit Burger-Symbol `☰` und
  `aria-label` aus `t('menu')`. Der sichtbare Text „Menü“ entfällt.
- `applyStaticTranslations` aktualisiert zusätzlich Elemente mit
  `data-i18n-label` über `aria-label`, damit die Sprachumschaltung weiter
  funktioniert.
- Im breiten Layout übernimmt `.player-bar` die Grid-Area der bisherigen
  Player-Strip-Zeile; die Topbar-Zeile entfällt aus dem Grid.

### 2. Einzeilige Summenleiste

- Neue kurze i18n-Schlüssel: `summary_upper`, `summary_bonus`,
  `summary_total` (z. B. „Oben“, „Bonus“, „Gesamt“).
- `renderSummary` nutzt diese kurzen Labels.
- `.game-summary`: `font-size` etwa `0.7rem`, `padding: 6px 8px`,
  `white-space: nowrap`; die drei Werte bleiben in einer Zeile.
- Die Grün-/Rot-Färbung des Bonusstatus bleibt.

### 3. Flachere Würfelbox

- `.dice-row`: Padding von `14px 4px` auf `8px 4px`, `min-height` von 92 px
  auf 76 px.
- Die Würfelgröße `clamp(50px, 14vw, 64px)` bleibt unverändert.

### 4. Unteres Padding und Standalone-Höhe

- `.app-frame`: unteres Padding von `12px + safe-bottom` auf
  `4px + safe-bottom`.
- Keine Änderung an `height: 100dvh` oder `viewport-fit=cover`.
- Bei der Prüfung wird in der installierten PWA `window.innerHeight` gegen
  `document.documentElement.clientHeight` und die Position der Summenleiste
  gemessen. Der Safe-Area-Abstand bleibt erhalten.

### 5. „Streichen“

- Neuer i18n-Schlüssel `strike` in allen sieben Sprachen.
- In `renderConfirmBar`:
  - `preview.points === 0` → `t('strike')`
  - sonst weiterhin `t('enter_score', [preview.points])`
- Der Vorschlagsknopf bleibt bei manueller Auswahl ausgeblendet.

## Tests und Prüfung

- `web/tests/i18n.test.js`: `strike` und die drei `summary_*`-Schlüssel in allen
  Sprachen; Parität.
- `web/tests/shell.test.js`: Spielseite ohne Topbar mit `.player-bar`,
  `data-i18n-label`-Unterstützung, einzeilige Summen-Klassen, flachere
  Würfelbox, `strike`-Zweig.
- Browser-Prüfung bei 375×812:
  - Titelzeile weg, Menü-Icon neben den Spielernamen und erreichbar;
  - Summenleiste einzeilig;
  - Würfelbox flacher, Würfel weiterhin antippbar;
  - Scorecard gewinnt sichtbare Höhe;
  - 0-Punkte-Auswahl zeigt „Streichen“ und trägt die gewählte Kategorie ein;
  - installierte PWA: `100dvh`-Höhe und unterer Abstand messen.
- `node --test web/tests/*.test.js`, `cargo test --quiet`.

## Offene Entscheidungen für die Umsetzung

- Exakte Schriftgröße und Abstände der einzeiligen Summenleiste.
- Ob das untere Padding auf 4 px oder 0 px zusätzlich zur Safe-Area geht.
