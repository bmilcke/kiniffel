# Web: Sheet-Tausch, früherer Scroll und Vorschlagsknopf

Datum: 2026-12-07
Status: freigegeben (2026-12-07)

## Absicht und Warum

Vier kleinere UX-Korrekturen an der Web-Version:

1. Auf breiten Screens soll der Spielerwechsel als sichtbarer Tausch der beiden
   Spielblöcke erscheinen, nicht als harter Sprung.
2. Der Auto-Scroll zur besten Kategorie soll schon ab dem ersten Wurf greifen,
   nicht erst nach dem dritten. Chance bleibt bei Wurf 1 und 2 ausgenommen, nach
   dem letzten Wurf wird aber auch zu Chance gescrollt.
3. Wenn der Computer einträgt, soll sein Spielblock zur eingetragenen Zeile
   scrollen.
4. Unter „Eintragen“ soll ein zweiter Knopf den Vorschlag direkt eintragen.
   Seine Beschriftung nennt dynamisch die vorgeschlagene Kategorie, z. B.
   „Kleine Straße eintragen“. Er ist nur aktiv, wenn es einen Vorschlag gibt.

## Ziele

- Der Tausch ist nur auf der breiten Zwei-Sheet-Ansicht sichtbar; Telefon und
  Ein-Sheet-Ansicht bleiben unverändert.
- Die Scroll-Regeln gelten für menschliche Würfe; Computerwürfe scrollen weiter
  nicht automatisch zur besten Zeile.
- Der Computer-Scroll zeigt die Zeile, in die gerade eingetragen wurde.
- Der Vorschlagsknopf trägt mit einem Klick dieselbe Kategorie ein, die man
  sonst erst antippen und dann mit „Eintragen“ bestätigen müsste.
- Bestehende Regeln, KI-Entscheidungen, Punkte, Highscores und die
  Rust-Desktop-App bleiben unberührt.

## Nicht-Ziele

- Keine Änderung am Spielablauf, an der KI oder an den Punktregeln.
- Keine neue Sheet-Ansicht für drei oder vier Spieler nebeneinander.
- Kein Umbau der Bestätigungsleiste über die genannten Knöpfe hinaus.

## Anti-Ziele

- Der Tausch darf die Karten nicht unlesbar machen oder die aktive Karte auf
  dem Telefon animieren.
- Der Auto-Scroll darf nicht bei jedem Wurf unnötig springen, wenn die Zeile
  ohnehin vollständig sichtbar ist.
- Der Vorschlagsknopf darf nie eine andere als die angezeigte Kategorie
  eintragen.
- Animationen müssen bei `prefers-reduced-motion: reduce` entfallen.

## Ansätze

### Sheet-Tausch

- **A. Panels gleiten aneinander vorbei.** Das neue aktive Sheet kommt von
  rechts nach links, das bisherige aktive Sheet wandert nach rechts. Gewählt:
  zeigt den Spielerwechsel am klarsten und nutzt die vorhandene
  Links-rechts-Anordnung.
- **B. Crossfade/Slide an Ort und Stelle.** Weniger Bewegung, aber der Tausch
  der Plätze ist nicht erkennbar.
- **C. Zuklappen/Aufklappen.** Wirkt wie ein Neuladen und trennt die beiden
  Blöcke optisch.

### Scroll und Vorschlag

Für beide gibt es nur einen sinnvollen Weg: die bestehende
`Game.autoScrollCategory`/`scrollBestIntoView`-Logik erweitern und den
Vorschlag aus derselben `Rules.bestCategories`-Berechnung ableiten. Damit
bleiben Vorschlagsmarkierung (▸), Scrollziel und Knopfbeschriftung konsistent.

## Design

### 1. Sheet-Tausch-Animation

- Die App merkt sich den zuletzt gerenderten aktiven Spieler
  (`state.lastRenderedActive`).
- Ändert sich der aktive Spieler und ist die breite Ansicht aktiv
  (`min-width: 760px`) und ein zweites Sheet sichtbar, bekommt `.game-sheets`
  für die Dauer der Animation die Klasse `swapping`.
- CSS: `.active-sheet` gleitet von `translateX(calc(100% + gap))` nach `0`,
  `#secondary-sheet` von `translateX(calc(-100% - gap))` nach `0`. Dauer etwa
  320 ms, Ease-out; `.game-sheets` schneidet die Bewegung mit `overflow:
  hidden` ab.
- Der Inhalt ist beim Start der Animation bereits der neue Spieler; die
  Bewegung liest sich dadurch als Tausch der beiden Blöcke.
- Kein Tausch bei Erstrendering, bei unverändertem Spieler, auf schmalen
  Screens oder wenn kein zweites Sheet sichtbar ist.
- Die Klasse wird nach `animationend` bzw. per Timeout wieder entfernt, damit
  der nächste Wechsel sie erneut auslösen kann.
- Bei reduzierter Bewegung entfällt die Animation vollständig.

### 2. Auto-Scroll ab dem ersten Wurf

`Game.autoScrollCategory(state)` wird:

- `null` bei `rollsUsed === 0` oder außerhalb des Spiels;
- sonst die erste beste Kategorie, die nicht Chance ist;
- gibt es keine solche, dann Chance nur bei `rollsUsed === 3`, sonst `null`.

Damit scrollt der Mensch nach Wurf 1 und 2 zur besten Nicht-Chance-Zeile und
nach Wurf 3 auch dann zu Chance, wenn Chance die einzige beste Zeile ist. Die
bestehende Sichtbarkeitsprüfung (nicht scrollen, wenn die Zeile schon komplett
sichtbar ist) und das Smooth-Scroll-Verhalten bleiben. Computerwürfe übergeben
weiterhin `autoScroll: false`.

### 3. Scroll beim Computer-Eintrag

- Beim `committed`-Event des Computers setzt die App ein einmaliges Scrollziel
  auf `event.category`.
- Nach dem Rendern scrollt sie die Zeile mit diesem `data-category` im aktiven
  `#scorecard` in die Mitte – mit derselben Sichtbarkeitsprüfung und demselben
  Reduced-Motion-Verhalten wie beim besten Zug.
- Das Ziel wird danach verworfen. Bei Spielende entfällt der Scroll.
- Der bestehende Highlight-Schritt bleibt unverändert; gescrollt wird beim
  tatsächlichen Eintragen.

### 4. Vorschlagsknopf

- Neue Spielhilfe `Game.suggestedCategory(state)`: erste Kategorie aus
  `Rules.bestCategories` für die aktive Karte und die aktuellen Würfel, oder
  `null`, wenn es keinen Vorschlag mit Punkten gibt.
- Die Bestätigungsleiste erscheint, sobald ein Mensch nach mindestens einem
  Wurf eine Auswahl **oder** einen Vorschlag hat.
- Aufbau:
  - erste Zeile: bestehender „Eintragen: N“-Knopf und „Abbrechen“, wenn eine
    Zeile ausgewählt ist;
  - darunter, volle Breite: `#suggest-score` mit dynamischer Beschriftung
    „<Kategorie des Vorschlags> eintragen“, z. B. „Kleine Straße eintragen“.
    Es wird nie eine feste Kategorie eingeblendet. Die Kategorie kommt aus
    `t(Rules.meta(suggestion).labelKey)` und ist damit in allen sieben
    Sprachen bereits übersetzt; übersetzt werden muss nur das Verb.
- `#suggest-score` ist deaktiviert, wenn es keinen Vorschlag gibt. Er trägt
  beim Klick genau die angezeigte Kategorie ein: Auswahl setzen, direkt
  committen, Spielende wie beim normalen Eintragen behandeln.
- Eine bereits manuell ausgewählte Kategorie bleibt unangetastet. Der Knopf
  zeigt weiterhin den Vorschlag, nicht die manuelle Auswahl; nur „Eintragen“
  trägt die Auswahl ein. Damit sind beide Knöpfe eindeutig.
- Neue Übersetzungsschlüssel in allen sieben Sprachen:
  - `enter_suggestion` mit einem Platzhalter für die Kategorie
    („{} eintragen“, „Enter {}“, „Inscrire {}“, …);
  - `enter_suggestion_none` für den deaktivierten Zustand
    („Vorschlag eintragen“, „Enter suggestion“, …).
- Eine Punktzahl-Variante („30 Punkte eintragen“) ist nicht nötig: Die
  Kategorienamen sind bereits in allen Sprachen vorhanden.

## Tests und Prüfung

- `web/tests/game.test.js`:
  - Auto-Scroll liefert bei Wurf 1 und 2 die beste Nicht-Chance-Zeile;
  - Chance-only liefert bei Wurf 1 und 2 `null`, bei Wurf 3 Chance;
  - `suggestedCategory` liefert die erste beste Zeile bzw. `null` ohne
    punktebringenden Vorschlag.
- `web/tests/shell.test.js`: neuer Knopf im HTML, Swap-Klasse/Keyframes im CSS,
  Vorschlagslogik im App-Code.
- `web/tests/i18n.test.js`: Parität der neuen Schlüssel und Platzhalter.
- `node --test web/tests/*.test.js`.
- Manuell im Browser bei Telefonbreite und ≥ 760 px mit zwei und drei Spielern:
  Spielerwechsel, Computer-Eintrag, Vorschlag mit und ohne Auswahl,
  reduzierte Bewegung.

## Offene Entscheidungen für die Umsetzung

- Exakte Dauer, Easing und Überlappung der beiden gleitenden Panels.
- Ob das ausgehende Panel während des Tauschs leicht abgedunkelt wird.
- Exakte Formulierung der neuen Übersetzungen je Sprache.
