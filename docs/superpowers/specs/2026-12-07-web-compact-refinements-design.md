# Web: Kompakt-Feinschliff und Homescreen-Hinweis

Datum: 2026-12-07
Status: freigegeben (2026-12-07)

## Absicht und Warum

Vier kleine Verbesserungen am Kompaktmodus der Web-Version:

1. Sobald manuell eine Zeile ausgewählt ist, soll der Vorschlagsknopf
   verschwinden. Die Leiste zeigt dann nur noch „Eintragen“ und „Abbrechen“.
2. Der Schalter heißt nicht mehr „Nur offene“, sondern „Kompakt“.
3. Der Bonusstatus in der kompakten Summenzeile wird wie in der normalen
   Ansicht grün bzw. rot eingefärbt.
4. Ein kurzer Hinweis im Menü erklärt, wie man KIniffel über „Zum
   Home-Bildschirm“ ohne Browserleiste startet.

Der Dokument-Scroll-Modus für einen schrumpfenden Safari-URL-Balken wird
bewusst nicht umgesetzt; das bleibt ein separates, größeres Experiment.

## Ziele

- Bei vorhandener manueller Auswahl ist `#suggest-score` ausgeblendet.
- Wird die Auswahl abgebrochen, erscheint der Vorschlagsknopf wieder, sofern
  es einen Vorschlag gibt.
- Der sichtbare Schaltertext ist „Kompakt“ (lokalisiert).
- Der Bonusstatus in `.compact-summary` nutzt dieselben Grün-/Rot-Farben wie
  die normale Bonusstatus-Zeile.
- Das Menü enthält einen kurzen, lokalisierten Homescreen-Hinweis. In der
  installierten PWA (Standalone) wird er nicht angezeigt.

## Nicht-Ziele

- Kein Dokument-Scroll-Modus und keine Änderung am Safari-URL-Balken.
- Keine Änderung an Regeln, KI, Punkten, Highscores oder der Rust-App.
- Keine Änderung am restlichen Kompaktverhalten (gefüllte Zeilen, Summenzeile,
  Knopfhöhen, Header-Umbruch).

## Anti-Ziele

- Der Vorschlag darf nicht verschwinden, wenn keine manuelle Auswahl besteht.
- „Abbrechen“ muss den Vorschlag wieder zugänglich machen.
- Die ganze kompakte Summenzeile darf nicht grün/rot werden, nur der
  Bonusstatus.
- Der Homescreen-Hinweis darf die installierte App nicht belasten.
- Keine neuen sichtbaren Texte ohne Übersetzung in allen sieben Sprachen.

## Ansätze

### Vorschlagsknopf

- **A. Bei Auswahl ausblenden.** Gewählt: spart Höhe und macht die Leiste
  eindeutig; der Vorschlag ist über „Abbrechen“ sofort wieder erreichbar.
- **B. Nur deaktivieren.** Verworfen: nimmt weiterhin Platz weg.
- **C. Weiter parallel anzeigen.** Verworfen: zwei konkurrierende Eintrage-
  Aktionen in einer bereits engen Leiste.

### URL-Balken

- **A. Homescreen-Hinweis.** Gewählt: klein, zuverlässig, auf dem iPhone der
  einzige Weg ohne Browserleiste.
- **B. Dokument-Scroll-Modus.** Für später vertagt; eigenes Layout-Projekt mit
  echten iPhone-Tests.

## Design

### 1. Vorschlagsknopf nur ohne Auswahl

In `renderConfirmBar`:

- `showSuggestion = suggestion !== null && preview === null`
- `#suggest-score` bekommt `hidden`, wenn `showSuggestion` falsch ist.
- Ist der Knopf sichtbar, wird seine Beschriftung wie bisher aus der
  Vorschlagskategorie gebaut und er bleibt aktiv.
- Die Bestätigungsleiste erscheint weiterhin, sobald eine Auswahl **oder** ein
  Vorschlag vorhanden ist.
- Der bisherige Schlüssel `enter_suggestion_none` wird nicht mehr benötigt und
  entfällt in allen Sprachen; der Vorschlagsknopf zeigt immer eine Kategorie.

### 2. Label „Kompakt“

- Der i18n-Schlüssel wird von `compact_only` zu `compact_label` umbenannt.
- Werte: de „Kompakt“, en „Compact“, fr „Compact“, nl „Compact“,
  es „Compacto“, pt „Compacto“, it „Compatto“.
- `web/index.html`, `web/js/i18n.js` und die Tests werden angepasst.

### 3. Bonusstatus farbig

- Die kompakte Summenzeile bleibt eine Zeile mit Gesamtsumme, oberem Stand und
  Bonusstatus.
- Der Bonusstatus wird als eigener Span mit
  `class="bonus-status positive|negative"` in den Hinweis eingesetzt.
- CSS färbt nur diesen Span:
  - negativ: `var(--danger)`
  - positiv (inkl. 0): `var(--ok)`
- Die normale Ansicht und die untere Summenleiste bleiben unverändert.

### 4. Homescreen-Hinweis

- Im Menü-Sheet unter den Aktionen steht ein kleiner Hinweis:
  „Mehr Platz: In Safari auf Teilen → Zum Home-Bildschirm → Hinzufügen.“
- Neuer i18n-Schlüssel `homescreen_tip` in allen sieben Sprachen.
- Der Hinweis nutzt die bestehende `.muted`-Darstellung.
- Per CSS `@media (display-mode: standalone)` wird der Hinweis in der
  installierten PWA ausgeblendet.
- Kein Installations-Button, kein automatischer Prompt.

## Tests und Prüfung

- `web/tests/i18n.test.js`: `compact_label` in allen Sprachen;
  `enter_suggestion_none` ist entfernt; `homescreen_tip` vorhanden.
- `web/tests/shell.test.js`: HTML enthält den neuen Label-Schlüssel und den
  Homescreen-Hinweis; App blendet den Vorschlag bei Auswahl aus; CSS enthält
  die Bonusstatus-Farben und die Standalone-Regel.
- Browser-Prüfung bei 375×812:
  - nach manueller Auswahl ist nur „Eintragen“ + „Abbrechen“ sichtbar;
  - nach „Abbrechen“ erscheint der Vorschlag wieder;
  - der Schalter heißt „Kompakt“;
  - der Bonusstatus ist bei negativem Status rot und bei positivem grün;
  - der Homescreen-Hinweis ist im Menü sichtbar;
  - mit emuliertem `display-mode: standalone` ist der Hinweis ausgeblendet.
- `node --test web/tests/*.test.js`.

## Offene Entscheidungen für die Umsetzung

- Genaue Formulierung und Länge des Homescreen-Hinweises je Sprache.
- Ob der Hinweis im Menü zusätzlich als kleiner Info-Absatz oder als eigener
  Menüpunkt erscheint; geplant ist ein Absatz ohne eigenen Knopf.
