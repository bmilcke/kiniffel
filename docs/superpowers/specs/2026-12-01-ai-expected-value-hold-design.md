# Computer-KI: Erwartungswert-basierte Halte-Entscheidung

## Absicht

Der Computer-Spieler soll deutlich stärker und nachvollziehbarer spielen, ohne
die Regeln zu beugen. Der aktuelle Ist-Stand ist gemessen:

| Variante | Ø Solo-Punkte (5.000 Spiele, Seed 424242) |
|---|---:|
| eingebaute Heuristik (`AiParams::baseline`) | 199,28 |
| `ai_optimized.json` (alte Gewichte) | 205,18 |

Die Hauptschwäche ist die feste Wenn-dann-Kette in
`choose_hold_or_score_p`: Sie hält z. B. Paare, obwohl die passenden
Kategorien bereits vergeben sind. Die vorhandene Erwartungswert-Funktion
`expected_utility_after_reroll_p` wird dafür nicht genutzt.

## Ziele

- Die Halte-Entscheidung würfelt nicht mehr nach festen Regeln, sondern
  bewertet alle sinnvollen Halte-Möglichkeiten über die verbleibenden Würfe.
- Die bestehende Kategoriebewertung (`category_utility_p`) bleibt die
  Grundlage; ihre Gewichte werden nach der Umstellung erneut gemessen und
  bei Bedarf nachgezogen.
- Das Spiel bleibt fair: nur die eigenen fünf Würfel, nur offene Kategorien,
  gleiche Würfelwahrscheinlichkeiten, keine Kenntnis verborgener Würfel.
- Die Entscheidung bleibt schnell genug für die vorhandenen KI-Pausen
  (Ziel: deutlich unter 100 ms pro Zug im Release-Build).
- Die alte regelbasierte Entscheidung bleibt als abschaltbare Variante für
  Vergleiche/Ablation erhalten.

## Nicht-Ziele

- Keine neue Schwierigkeitsstufe in der Oberfläche.
- Keine Gegner-Modellierung (z. B. „ich muss den Führenden überholen“).
- Keine absichtlichen Fehler oder menschliche Unvollkommenheit.
- Keine neuen Abhängigkeiten.
- Kein vollständiger Optimal-Solver für alle 13 Runden; der Suchbaum deckt
  den aktuellen Zug exakt ab, die Kategoriebewertung bleibt heuristisch.

## Ansätze

1. **Exakter Wurf-Suchbaum (gewählt).** Alle 32 Halte-Masken und beide
   Folgewürfe werden als Erwartungswert ausgewertet; Endknoten ist die beste
   offene Kategorie. Danach Gewichte neu trainieren. Fair, schnell, gut
   testbar.
2. **Monte-Carlo-Vorschau.** Zusätzliche zufällige Restspiele bewerten auch
   die langfristige Kategorie-Wahl. Vermutlich stärker, aber teurer und mit
   mehr Varianz; wird jetzt nicht gebaut.
3. **Nur Gewichte nachziehen.** Kleiner Eingriff, lässt die strukturellen
   Fehler der Halte-Regeln bestehen; verworfen.

## Design

### Entscheidungslogik

- Neue Option `ev_hold_search: bool` in `AiParams`, standardmäßig **an**.
- Ist sie an, ersetzt `choose_hold_or_score_p` die Wenn-dann-Kette durch:
  1. `V0(hand)` = beste `category_utility_p` aller offenen Kategorien.
  2. `V1(hand)` = Maximum aus „jetzt werten“ und dem Erwartungswert nach
     einem weiteren Wurf, wobei danach `V0` gilt.
  3. `V2(hand)` = analog mit `V1` als Folgewert; das ist die Entscheidung
     nach dem ersten Wurf.
  4. Die beste Maske wird zurückgegeben. Hält sie alle fünf Würfel, wird
     `ScoreNow` mit der besten Kategorie geliefert; sonst `Reroll`.
- Nach dem zweiten Wurf (`rolls_used == 2`) wird nur `V1` benötigt, nach dem
  dritten Wurf direkt `V0`.
- Ist `ev_hold_search` aus, läuft exakt die bisherige Regelkette. Die
  bisherigen `ki_rule*`, `stop_early_*` und `no_pair_straight_fallback`-
  Schalter bleiben damit für Ablation und Rückwärtsvergleich nutzbar.

### Effizienz

- Würfe werden als sortierte Multimengen (252 mögliche Hände) behandelt.
- Für jede Maske werden nur die tatsächlich möglichen Neu-Würfe als
  Multimengen mit Wahrscheinlichkeit erzeugt, nicht alle 6^k geordneten
  Folgen. Das reduziert den Aufwand pro Entscheidung deutlich.
- `V0`, `V1`, `V2` werden pro Entscheidung in festen Arrays memoisiert.
- Es gibt keine Rekursion ohne Memo und keine Zufallsstichprobe im
  Spielbetrieb; die KI bleibt deterministisch.

### Kategorie- und Gewichts-Tuning

- `kniffel-ai` nutzt automatisch dieselbe neue Entscheidungsfunktion, weil
  es `ai.rs` direkt einbindet.
- Trainingslauf mit reduzierter Spielezahl starten, um Laufzeit im Rahmen zu
  halten; abschließend mit großen, unabhängigen Seed-Mengen prüfen.
- `ai_optimized.json` wird nur übernommen, wenn es auf den unabhängigen
  Prüf-Seeds klar besser ist als der bisherige Stand.

### Messlatte

- Dieselben 5.000 reproduzierbaren Spiele wie oben.
- Erfolg: klarer Anstieg gegenüber 205,18; Zielkorridor **≥ 215**, idealerweise
  ≥ 220 Ø-Punkte.
- Zusätzlich: Paarvergleich gegen die alte optimierte Variante (Winrate und
  Punktemarge), damit der Fortschritt nicht nur vom Seed abhängt.
- Regressionstest: Das Spiel läuft weiter, alle bisherigen Regel- und
  Scoring-Tests bleiben grün.

### Betroffene Dateien

- `src/ai.rs`: Suchbaum, neue Option, Tests.
- `src/bin/kniffel_ai.rs`: ggf. Standardwerte/ Hilfe anpassen.
- `ai_optimized.json`: neu trainierte Gewichte, falls sie die Messlatte
  schlagen.
- `MECHANICS.md`: KI-Abschnitt aktualisieren.

## Offene Punkte für die Umsetzung

- Genaue Tie-Break-Regel bei identischem Erwartungswert: mehr gehaltene
  Würfel bevorzugen (weniger Varianz, kürzere Züge).
- Falls der exakte Zwei-Wurf-Suchbaum im Trainingslauf zu teuer ist, wird
  die Trainingsspielezahl reduziert, nicht die Spielstärke der App.
