# Web: Kompakte Scorecard auf kleinen iPhones

Datum: 2026-12-07
Status: freigegeben (2026-12-07)

## Absicht und Warum

Auf dem iPhone 12 mini im Hochformat bleibt nach Würfeln, Eingabeleiste und
Kopfzeile nur wenig Höhe für die Scorecard. Sind schon viele Felder
eingetragen, liegen die offenen Felder weit auseinander und man muss viel
scrollen. Der zweite Eintrage-Knopf (Vorschlag) hat die Eingabeleiste zusätzlich
höher gemacht.

Ziel: Ein optionaler Kompaktmodus blendet eingetragene Zeilen aus, damit die
offenen Felder auf einen Blick sichtbar sind. Die Eingabe-Knöpfe werden etwas
niedriger, damit auch sie weniger Höhe kosten.

## Ziele

- Schalter „Nur offene“ im Kopf des aktiven Sheets, standardmäßig aus,
  Einstellung wird gespeichert.
- Im Kompaktmodus: eingetragene Kategoriezeilen ausblenden, offene Zeilen und
  die bestehende ▸-Markierung bleiben.
- Statt der sechs Summenzeilen eine einzige kompakte Summenzeile zeigen. Die
  feste Summenleiste am unteren Rand bleibt unverändert.
- Der Kompaktmodus gilt nur für das aktive Sheet. Das zweite Sheet und die
  Peek-Ansicht bleiben vollständig.
- Beim Computer-Eintrag bleibt die gerade eingetragene Zeile während der
  `ai-end`-Phase sichtbar, damit der bisherige Scroll- und Beobachtungseffekt
  erhalten bleibt.
- Die Knöpfe „Eintragen“, „Vorschlag“ und „Abbrechen“ in der
  Bestätigungsleiste werden niedriger und kleiner beschriftet. „Würfeln“ bleibt
  unverändert.

## Nicht-Ziele

- Kein Umbau des Querformat-Layouts; das iPhone 12 mini wird im Hochformat
  genutzt.
- Keine Änderung an Regeln, Punkten, KI, Highscores oder am Würfelverhalten.
- Keine automatische Aktivierung des Kompaktmodus.
- Keine Änderung am sekundären Sheet, an der Peek-Ansicht oder an der unteren
  Summenleiste.

## Anti-Ziele

- Offene Felder oder die Auswahl dürfen nicht verschwinden.
- Der Auto-Scroll zur besten offenen Zeile muss weiter funktionieren.
- Der Kompaktmodus darf nicht die einzige Möglichkeit sein, die vollen Summen
  zu sehen.
- Die Knöpfe dürfen nicht so klein werden, dass sie schwer zu treffen sind.
- Die Einstellung darf nicht bei jedem Spielstart verloren gehen.

## Ansätze

- **A. Schalter im Sheet-Kopf plus kompakte Darstellung.** Gewählt: braucht
  keine zusätzliche Höhe, funktioniert im Hochformat und auf dem Tablet, und
  der Schalter sitzt direkt bei der Liste, die er verändert.
- **B. Schalter unter den Würfeln.** Verworfen: Im Querformat ist die linke
  Spalte zu eng, und im Hochformat kostet der Schalter zusätzliche Höhe.
- **C. Automatisch bei kurzer Höhe.** Verworfen: überraschend und schwer
  vorherzusagen; der Nutzer soll selbst entscheiden.

## Design

### 1. Schalter und Einstellung

- Im Kopf des aktiven Sheets kommt rechts ein kleines Label mit Checkbox
  („Nur offene“) hinzu. Auf schmalen Screens darf der Spielername dafür
  ellipsiert werden.
- Neue Einstellung `compact` in den bestehenden Web-Settings:
  - Standard `false`;
  - wird beim Umschalten sofort gespeichert;
  - wird beim Spielstart und nach einem Reload wieder geladen.
- Der Schalter ist auch sichtbar, wenn noch keine Zeile eingetragen ist.
  Beim Umschalten wird die aktive Scorecard neu gerendert. Eine ausgewählte
  Zeile oder der gerade eingetragene Computer-Eintrag bleibt dabei sichtbar;
  nur ohne solches Ziel wird nach oben gescrollt.
- Im schmalen Zwei-Sheet-Bereich (760–900 px) darf der Kopf umbrechen: Der
  Schalter rutscht in eine eigene Zeile, damit Spielername, Total und
  Beschriftung nicht überlaufen.

### 2. Kompakte Scorecard

- `renderScorecard` bekommt die Optionen `compact` und `highlightCategory`.
- Bei `compact: true`:
  - werden gefüllte Kategoriezeilen übersprungen;
  - wird die Zeile `highlightCategory` auch dann gezeigt, wenn sie gefüllt ist
    (für den Computer-Eintrag während `ai-end`);
  - werden die sechs Summenzeilen durch eine einzige kompakte Zeile ersetzt:
    oberer Stand inkl. `/63`, Bonusstatus und Gesamtsumme. Die Zeile darf
    umbrechen und nutzt eine kleinere Schrift.
- Offene Zeilen behalten ihre `enterable`/`best`/`selected`-Darstellung und
  bleiben klickbar. Der Auto-Scroll findet die offene Zielzeile unverändert.
- Das aktive Sheet übergibt `compact: state.compact` und, wenn der Computer
  gerade eingetragen hat, `highlightCategory: game.lastScored.category`.
- Das sekundäre Sheet und die Peek-Ansicht übergeben `compact: false`.

### 3. Kompaktere Bestätigungsleiste

- `.confirm-bar`: Innenabstand und Abstand zwischen den Zeilen auf etwa 6 px
  reduzieren.
- Die Knöpfe in der Leiste („Eintragen: N“, Vorschlag, „Abbrechen“) bekommen
  `min-height: 36px`, `font-size: 0.82rem` und etwas weniger horizontales
  Padding.
- Der „Würfeln“-Knopf und die übrigen Primärknöpfe bleiben bei 44 px.

### 4. Übersetzungen

- Neuer Schlüssel `compact_only` in allen sieben Sprachen, z. B. „Nur offene“,
  „Open only“, „Ouverts seuls“, „Alleen open“, „Solo abiertos“, „Só abertos“,
  „Solo aperti“.
- Die kompakte Summenzeile nutzt die vorhandenen Schlüssel `upper_total`,
  `bonus_status` und `total`.

## Tests und Prüfung

- `web/tests/storage.test.js`: Standardwert `compact: false`, Round-Trip mit
  `compact: true`, ungültiger Wert fällt auf `false` zurück.
- `web/tests/i18n.test.js`: neuer Schlüssel in allen Sprachen.
- `web/tests/shell.test.js`: Toggle im HTML, Kompakt-Option im App-Code,
  kompakte CSS-Regeln für Summenzeile und Bestätigungsleiste.
- Browser-Prüfung bei 375×812 und 1024×768:
  - Toggle blendet gefüllte Zeilen aus und bleibt nach Reload erhalten;
  - offene Zeilen und die Summenzeile sind sichtbar;
  - die Bestätigungsleiste ist niedriger;
  - ein Computer-Eintrag ist während `ai-end` sichtbar;
  - Auto-Scroll zur besten offenen Zeile funktioniert weiter.
- `node --test web/tests/*.test.js`.

## Offene Entscheidungen für die Umsetzung

- Genaue Gestaltung des Schalters (Checkbox vs. kleiner Switch) und ob die
  Beschriftung auf sehr schmalen Screens verkürzt wird.
- Exakte Schriftgröße und Umbruch der kompakten Summenzeile.
- Ob beim Umschalten immer nach oben gescrollt wird oder die Position erhalten
  bleibt.
