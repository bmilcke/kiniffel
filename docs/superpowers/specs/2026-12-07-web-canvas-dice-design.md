# Web: Würfel im Rust-Look mit Canvas 2D

Datum: 2026-12-07
Status: freigegeben (2026-12-07)

## Absicht und Warum

Die Web-Version zeigt ihre Würfel heute als CSS-3D-Cubes mit flachen,
quadratischen Flächen. Die Rust-App zeichnet dagegen abgerundete Würfel mit
Perspektive, Licht, versenkten Pips, Wurf-Bounce und einem goldenen Rand für
behaltene Würfel. Die Web-Würfel sollen diese Optik bekommen, ohne WebGL,
3D-Engine, Build-Schritt oder neue Abhängigkeit.

Der Rust-Renderer (`src/dice3d.rs`) zeichnet bereits Dreiecke in Software. Ein
Canvas-2D-Port kann deshalb denselben Mesh-, Beleuchtungs- und Pip-Code
übernehmen und sieht praktisch identisch aus.

## Ziele

- Die Web-Würfel sehen aus wie in der Rust-App: abgerundeter Würfel
  (Eckenradius 0.24), perspektivische Kamera, Diffuse-/Fill-/Specular-Licht,
  Randabdunklung, versenkte Pips, weicher Bodenschatten, goldener Rand samt
  Halo für behaltene Würfel und sanftes Aufhellen bei Hover.
- Canvas 2D ist der primäre Renderer; WebGL, Three.js, WASM, Bundler und
  Laufzeit-Abhängigkeiten bleiben außen vor.
- Klickbarkeit, Tastaturfokus, `aria-label`, „Behalten“-Label und
  Disabled-Verhalten bleiben wie heute. Das Canvas liegt hinter den
  vorhandenen Buttons und fängt keine Eingaben ab.
- Der Wurf bleibt 800 ms lang und nutzt die vorhandene Euler-Winkel-Logik;
  zusätzlich kommt der Bounce aus der Rust-App.
- Fallback-Hierarchie: Canvas 2D → CSS 3D (heute) → flach (heute).
- `prefers-reduced-motion` zeigt sofort das Endbild.
- Offline-fähig: das neue Modul landet im Service-Worker-Cache.

## Nicht-Ziele

- Kein WebGL, kein Three.js, kein WASM, kein Build-Schritt.
- Keine Änderung an Regeln, KI, Punkten, Highscores, Layoutgrößen oder der
  Rust-App.
- Keine physikalisch korrekte Simulation und keine neuen sichtbaren Texte.

## Anti-Ziele

- Unscharfe oder pixelige Würfel auf Retina-Displays.
- Sichtbare Haarlinien zwischen den Dreiecken.
- Leere oder unsichtbare Würfel, wenn Canvas nicht verfügbar ist.
- Dauerhaftes `requestAnimationFrame` im Ruhezustand (Akku).
- Ein Würfel, der bei gleichem Ergebnis nicht sichtbar neu tumbled.
- Verlorene Hover-, Held-, Fokus- oder Disabled-Zustände.

## Ansätze

### A. Canvas-2D-Port des Rust-Renderers (gewählt)

Der vorhandene Rust-Code wird nahezu 1:1 übernommen: derselbe Rounded-Cube-
Mesh, dieselben Kamera- und Lichtkonstanten, dieselbe Projektion, dieselben
Pips. Canvas 2D füllt die projizierten Dreiecke direkt. Keine Abhängigkeit,
kein Build-Schritt, universell verfügbar, und die Optik ist per Konstruktion
die der Rust-App.

### B. Rohes WebGL

Auch ohne Engine machbar und schneller bei vielen Dreiecken, aber ein eigener
Shader, Buffer-Aufbau und Kontextverwaltung. Für fünf kleine Würfel ist der
Gewinn gering; der Port wäre weiter vom vorhandenen Rust-Code entfernt.

### C. Three.js

Weniger Geometrie-Code, aber rund 600 KB Bibliothek im Offline-Cache,
zusätzliche Build-Stamp-Pflege, und die Rust-Anmutung müsste trotzdem
nachgebaut werden.

Entscheidung: A. Der Rust-Renderer zeichnet ohnehin Dreiecke; Canvas 2D kann
diesem Pfad exakt folgen, ohne Engine und ohne Abhängigkeit.

## Design

### 1. Renderer-Modul `web/js/dicecanvas.js`

Neues UMD-Modul im Stil von `dice.js`/`confetti.js`. Es exportiert:

- `supports(win)`: prüft, ob ein 2D-Kontext erzeugt werden kann.
- `create(canvas)`: Renderer-Instanz mit `layout(...)`, `draw(...)`,
  `animate(...)`, `isAnimating()`, `dispose()`.
- Reine Helfer für Tests: `buildRoundedCubeMesh`, `pipOffsets`,
  `roundedCubeMeshSize`.

Der Renderer portiert aus `src/dice3d.rs`:

- Mesh: gleichwinklige Bevel-Stützstellen
  `[-1, -t2, -t1, -s, 0, s, t1, t2, 1]` pro Achse, `r = 0.24`,
  `project_to_rounded_cube`; sechs Flächen mit derselben Normalen-/UV-Zuordnung.
- Kamera: `cam_dist = 5.4`, `proj_scale = half_px * 4.45 * boost`,
  Zeichenzentrum `y - lift * 22`, Schattenellipse mit denselben Offsets,
  Skalierung und Alpha.
- Licht: dieselben Richtungen, `0.68 + 0.30 * diffuse + fill`, Specular mit
  Exponent 18/22 und Stärke 0.05/0.22, Grundfarbe `(0.98, 0.96, 0.90)`,
  Randabdunklung, goldener Held-Rim `(0.88, 0.65, 0.14)` und
  Dim-Faktor `(0.84, 0.86, 0.84)`.
- Pips: Radius 0.155, Farbe `(0.11, 0.12, 0.16)`, 16-Eck-Scheiben minimal über
  der Fläche, mit dezenter unterer Rim-Highlight-Scheibe.
- Halo: goldener Kreis (Alpha 0.22) für behaltene, weißer Kreis (Alpha 0.14)
  für gehoverte Würfel.
- Sichtbarkeit: Front-Face-Culling über die projizierte Windungsrichtung,
  Sortierung nach Welttiefe (Painter's Algorithm) wie in Rust.

Canvas-spezifische Anpassungen:

- Das Canvas wird mit `devicePixelRatio` (max. 2) dimensioniert und per
  `ctx.setTransform` skaliert, damit die Kanten scharf bleiben.
- Jedes sichtbare Dreieck wird mit derselben Farbe gefüllt und mit einer
  dünnen gleichfarbigen Kontur (ca. 0.7 px) gezeichnet, damit keine
  Haarlinien zwischen den Dreiecken entstehen.
- Die Würfel werden nur bei Bedarf gezeichnet: einmal nach jedem Render, und
  während eines Wurfs bzw. einer Held-Bewegung per `requestAnimationFrame`.
  Kein Dauer-Loop.

### 2. Einbindung in `web/index.html` und `web/styles.css`

- `#dice-row` wird `position: relative`; ein `<canvas class="dice-canvas">`
  liegt absolut über der Row, `pointer-events: none`, `aria-hidden="true"`,
  `z-index: 0`.
- Die Würfel-Buttons bleiben als Flex-Kinder und Klickziele erhalten
  (`z-index: 1`). Im Canvas-Modus sind sie transparent, ohne Border/Shadow und
  ohne die sechs CSS-Flächen; Fokusring und „Behalten“-Label bleiben.
- Das Canvas wird beim ersten Spielrender erzeugt (nicht im statischen HTML),
  damit Setup- und Gameover-Screens unberührt bleiben.
- `ResizeObserver` auf der Row zeichnet bei Größenänderung, Rotation und
  DPR-Wechsel neu.
- Die bestehenden CSS-3D- und Flat-Styles bleiben unverändert als Fallback.

### 3. App-Verdrahtung in `web/js/app.js`

- Beim Start: `DICE_MODE = 'canvas' | 'css3d' | 'flat'` anhand von
  `DiceCanvas.supports()` und `Dice.supports3d()`.
- `renderDice()` erzeugt im Canvas-Modus leere Buttons (keine Cube-Flächen),
  misst danach Row und Buttons und ruft `draw(...)` mit Werten, Held-, Hover-
  und Disabled-Zustand auf.
- `animateRoll()` bleibt Quelle der Wahrheit für die Euler-Winkel. Im
  Canvas-Modus interpoliert der Renderer pro Frame von `from` nach `to` mit
  derselben Easing-Kurve wie die CSS-Animation und addiert den Bounce-Lift aus
  der Rust-Kurve. Nach 800 ms wird wie heute das Endbild gesetzt.
- Hover (`pointerenter`/`pointerleave`) und Held-Änderungen lösen ein
  Neuzeichnen aus, damit Halo und goldener Rim sofort stimmen.
- Bei reduzierter Bewegung wird nicht animiert; das Endbild wird direkt
  gezeichnet.
- Schlägt die Canvas-Erzeugung zur Laufzeit fehl, wechselt der nächste Render
  auf CSS 3D.

### 4. Asset-Liste und Tests

- `web/sw.js`: `./js/dicecanvas.js` in `ASSETS` aufnehmen.
- `web/index.html`: Script-Tag nach `js/dice.js`, vor `js/confetti.js`.
- `web/tests/shell.test.js`: erwartete Script-Reihenfolge, Modul-
  Initialisierung und Canvas-Modus-Assertions ergänzen; die bestehenden
  CSS-3D-/Flat-Assertions bleiben gültig.
- `web/tests/dicecanvas.test.js`: Mesh-Größe und -Grenzen, Pip-Offsets für
  1–6, Projektion eines Punktes, Fallback-Erkennung ohne DOM.

## Verifikation

- `node --test web/tests/*.test.js` läuft grün.
- Manuell auf Desktop-Chrome/Firefox und iPhone-Safari: fünf Würfel sichtbar,
  Wurf tumbled und landet auf dem richtigen Gesicht, behaltene Würfel gold,
  deaktivierte Würfel gedimmt, Hover und Fokus sichtbar, Rotation/Resize
  scharf, reduzierte Bewegung ohne Animation, Offline-Neuladen nach
  Service-Worker-Update.
