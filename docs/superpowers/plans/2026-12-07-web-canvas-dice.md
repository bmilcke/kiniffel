# Web Canvas Dice Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Replace the web dice rendering with a Canvas-2D port of the Rust rounded-cube renderer, keeping the HTML buttons and falling back to CSS 3D or flat dice.

**Architecture:** A new dependency-free UMD module `web/js/dicecanvas.js` ports `src/dice3d.rs`: rounded-cube mesh, projection, lighting, pips, shadow, held rim and bounce math. `app.js` renders one shared canvas behind the existing transparent die buttons, draws static frames on demand and drives the 800 ms roll with `requestAnimationFrame`.

**Tech Stack:** Vanilla JavaScript, Canvas 2D, Node's built-in test runner, existing static PWA setup.

**Spec:** `docs/superpowers/specs/2026-12-07-web-canvas-dice-design.md`

## Global Constraints

- No WebGL, Three.js, WASM, bundler, build step or runtime dependency.
- Keep `web/index.html` script order and the `?v=__BUILD__` stamp; assets stay relative.
- Keep dice buttons as the only click, focus and ARIA targets; the canvas is `pointer-events: none`.
- Keep the 800 ms CSS roll duration for CSS-3D and Canvas modes; flat mode keeps 300 ms.
- `prefers-reduced-motion: reduce` never animates and always shows the final face.
- Keep the existing CSS-3D and flat renderers intact as fallbacks.
- Add `./js/dicecanvas.js` to the service-worker asset list.
- No new visible strings in any language.
- Run tests with `node --test web/tests/*.test.js`.

## Review Focus

- A browser or device where `getContext('2d')` returns null must fall back to CSS 3D or flat dice, never a blank row.
- A held die must stay lifted, show the golden rim and halo, and remain clickable through the transparent button.
- Retina and orientation changes must redraw the canvas at the new size and DPR without blur or offset.
- A reroll onto the same value must still visibly tumble and land exactly on the resting rotation.
- Reduced-motion and disabled states must show the correct final face and dimming without starting a frame loop.

---

## File Structure

- Create: `web/js/dicecanvas.js` — pure geometry/math helpers plus the Canvas 2D renderer.
- Create: `web/tests/dicecanvas.test.js` — mesh, math, projection and draw-pipeline tests with a fake context.
- Modify: `web/js/app.js` — mode detection, canvas layer, static drawing, hover/held/disabled, roll animation, resize.
- Modify: `web/styles.css` — canvas layer and transparent buttons in canvas mode.
- Modify: `web/index.html` — load `js/dicecanvas.js` after `js/dice.js`.
- Modify: `web/sw.js` — precache `js/dicecanvas.js`.
- Modify: `web/tests/shell.test.js` — script order, module boot, canvas-mode wiring.

---

### Task 1: Geometry and roll math

**Files:**
- Create: `web/js/dicecanvas.js`
- Test: `web/tests/dicecanvas.test.js`

**Interfaces:**
- Produces `window.KIniffelDiceCanvas` / CommonJS object with:
  - `DIE_CORNER_RADIUS: number` = `0.24`
  - `buildRoundedCubeMesh(radius?: number): Quad[]`
  - `pipOffsets(value: number): Array<[number, number]>`
  - `rotateEuler(point: [number, number, number], angle: { x: number, y: number, z: number }): [number, number, number]`
  - `projectPoint(point: [number, number, number], view: { centerX: number, centerY: number, halfPx: number, lift: number }): [number, number]`
  - `rollEase(t: number): number`
  - `interpolateAngles(from: Angle, to: Angle, t: number): Angle`
  - `bounceHeight(t: number): number`
  - `supports(win?: object): boolean`
- `Angle` is `{ x: number, y: number, z: number }` in degrees.
- `Quad` is `{ verts: [Vec3, Vec3, Vec3, Vec3], center: Vec3, normal: Vec3, isFlat: boolean }`, with `Vec3 = [number, number, number]`.

- [ ] **Step 1: Write the failing tests**

Create `web/tests/dicecanvas.test.js`:

```js
const assert = require('node:assert/strict');
const test = require('node:test');
const DiceCanvas = require('../js/dicecanvas.js');

function close(actual, expected, epsilon = 1e-6) {
  assert.ok(Math.abs(actual - expected) < epsilon, `${actual} != ${expected}`);
}

test('rounded cube mesh has 384 quads inside the unit cube', () => {
  const mesh = DiceCanvas.buildRoundedCubeMesh();
  assert.equal(mesh.length, 384);
  assert.equal(mesh.filter((quad) => quad.isFlat).length, 24);
  for (const quad of mesh) {
    assert.equal(quad.verts.length, 4);
    for (const [x, y, z] of quad.verts) {
      assert.ok(Math.abs(x) <= 1.0001 && Math.abs(y) <= 1.0001 && Math.abs(z) <= 1.0001);
    }
    close(Math.hypot(...quad.normal), 1);
  }
});

test('pip layouts match the six die faces', () => {
  const layouts = [1, 2, 3, 4, 5, 6].map((value) => DiceCanvas.pipOffsets(value));
  assert.deepEqual(layouts.map((pips) => pips.length), [1, 2, 3, 4, 5, 6]);
  assert.deepEqual(layouts[0], [[0, 0]]);
  assert.deepEqual(layouts[5], [[-0.45, -0.45], [0.45, -0.45], [-0.45, 0], [0.45, 0], [-0.45, 0.45], [0.45, 0.45]]);
});

test('rotateEuler applies Z, then Y, then X like the CSS transform', () => {
  const z = DiceCanvas.rotateEuler([1, 0, 0], { x: 0, y: 0, z: 90 });
  close(z[0], 0, 1e-6);
  close(z[1], 1, 1e-6);
  const y = DiceCanvas.rotateEuler([1, 0, 0], { x: 0, y: 90, z: 0 });
  close(y[2], -1, 1e-6);
  const x = DiceCanvas.rotateEuler([0, 1, 0], { x: 90, y: 0, z: 0 });
  close(x[2], 1, 1e-6);
});

test('projection places the origin at the centre and flips Y for the screen', () => {
  const view = { centerX: 50, centerY: 60, halfPx: 20, lift: 0 };
  const origin = DiceCanvas.projectPoint([0, 0, 0], view);
  close(origin[0], 50);
  close(origin[1], 60);
  assert.ok(DiceCanvas.projectPoint([1, 0, 0], view)[0] > 50);
  assert.ok(DiceCanvas.projectPoint([0, 1, 0], view)[1] < 60);
  const lifted = DiceCanvas.projectPoint([0, 0, 0], { ...view, lift: 1 });
  assert.ok(lifted[1] < 60);
});

test('roll easing and interpolation start and end exactly on the target angles', () => {
  assert.equal(DiceCanvas.rollEase(0), 0);
  assert.equal(DiceCanvas.rollEase(1), 1);
  assert.ok(DiceCanvas.rollEase(0.5) > 0.5);

  const from = { x: 0, y: 0, z: 0 };
  const to = { x: 720, y: 720, z: 360 };
  assert.deepEqual(DiceCanvas.interpolateAngles(from, to, 0), from);
  assert.deepEqual(DiceCanvas.interpolateAngles(from, to, 1), to);
  const mid = DiceCanvas.interpolateAngles(from, to, 0.5);
  assert.ok(mid.x > 0 && mid.x < 720);
});

test('bounce height is zero at both ends and peaks near 2.15', () => {
  close(DiceCanvas.bounceHeight(0), 0);
  close(DiceCanvas.bounceHeight(1), 0);
  assert.ok(DiceCanvas.bounceHeight(0.29) > 2.1);
  assert.ok(DiceCanvas.bounceHeight(0.7) > 0.5);
});

test('canvas support is detected defensively', () => {
  const win = { document: { createElement: () => ({ getContext: () => ({}) }) } };
  assert.equal(DiceCanvas.supports(win), true);
  const broken = { document: { createElement: () => ({ getContext: () => null }) } };
  assert.equal(DiceCanvas.supports(broken), false);
  assert.equal(DiceCanvas.supports({}), false);
});
```

- [ ] **Step 2: Run the test and verify it fails**

Run: `node --test web/tests/dicecanvas.test.js`
Expected: FAIL because `web/js/dicecanvas.js` does not exist.

- [ ] **Step 3: Implement the module with the Rust math**

Create `web/js/dicecanvas.js` as a UMD module in the style of `web/js/dice.js`.

Use these algorithms:

- `buildRoundedCubeMesh`: port `build_rounded_cube_mesh` from `src/dice3d.rs` with `r = 0.24`. The bevel grid per axis is `[-1, -t2, -t1, -s, 0, s, t1, t2, 1]` with `s = 1 - r`, `t1 = s + r * tan(PI / 12)` and `t2 = s + r * tan(PI / 6)`. Project each grid point with `project_to_rounded_cube`, compute the quad centre, averaged normal and `isFlat` flag exactly as Rust does. Use the six `CUBE_FACES` normal/uv tuples from `src/dice3d.rs` (1:+Z, 6:-Z, 2:+Y, 5:-Y, 3:+X, 4:-X).
- `pipOffsets`: port `pip_offsets` with `D = 0.45`.
- `rotateEuler`: apply Z, then Y, then X so the result matches CSS `rotateX(a) rotateY(b) rotateZ(c)`.
- `projectPoint`: `camDist = 5.4`, `boost = 1 + lift * 0.13`, `scale = halfPx * 4.45 * boost`, `z = max(camDist - point[2], 1.2)`, return `[centerX + x * scale / z, centerY - lift * 22 - y * scale / z]`.
- `rollEase`: cubic-bezier `(0.2, 0.75, 0.25, 1)` with a binary search on the x component (20 iterations).
- `interpolateAngles`: ease `t`, then lerp `x`, `y`, `z`.
- `bounceHeight`: port `bounce_height` with the three arcs `0..0.58` peak `2.15`, `0.58..0.84` peak `0.72`, `0.84..1` peak `0.16`.
- `supports`: return `false` without a usable `document.createElement`; otherwise create a canvas, call `getContext('2d')` in a `try`, and return whether a context truthy is returned.

- [ ] **Step 4: Run the tests and verify they pass**

Run: `node --test web/tests/dicecanvas.test.js`
Expected: PASS for all eight tests.

- [ ] **Step 5: Commit**

```bash
git add web/js/dicecanvas.js web/tests/dicecanvas.test.js
git commit -m "feat(web): add canvas dice geometry and roll math"
```

---

### Task 2: Canvas draw pipeline

**Files:**
- Modify: `web/js/dicecanvas.js`
- Test: `web/tests/dicecanvas.test.js`

**Interfaces:**
- Consumes: all Task 1 helpers.
- Produces: `create(canvas: object): Renderer | null` and `Renderer` with:
  - `resize(width: number, height: number, dpr?: number): void`
  - `setRects(rects: Array<{ x: number, y: number, width: number, height: number }>): void`
  - `draw(model: { values: number[], held: boolean[], hovered: boolean[], dimmed: boolean[], angles: Angle[], lifts: number[] }): void`

- [ ] **Step 1: Write the failing draw tests**

Append to `web/tests/dicecanvas.test.js`:

```js
function fakeContext() {
  const calls = [];
  const record = (method) => (...args) => calls.push({ method, args });
  const ctx = {
    calls,
    fillStyles: [],
    set fillStyle(value) { ctx.fillStyles.push(value); },
    set strokeStyle(value) {},
    set lineWidth(value) {},
    set lineJoin(value) {},
    setTransform: record('setTransform'),
    clearRect: record('clearRect'),
    beginPath: record('beginPath'),
    closePath: record('closePath'),
    moveTo: record('moveTo'),
    lineTo: record('lineTo'),
    arc: record('arc'),
    ellipse: record('ellipse'),
    fill: record('fill'),
    stroke: record('stroke'),
  };
  return ctx;
}

function fakeCanvas(ctx) {
  return {
    width: 0,
    height: 0,
    getContext(type) {
      assert.equal(type, '2d');
      return ctx;
    },
  };
}

function baseModel(overrides = {}) {
  return {
    values: [1, 2, 3, 4, 5],
    held: [false, false, false, false, false],
    hovered: [false, false, false, false, false],
    dimmed: [false, false, false, false, false],
    angles: [
      { x: 0, y: 0, z: 0 },
      { x: 0, y: 0, z: 0 },
      { x: 0, y: 0, z: 0 },
      { x: 0, y: 0, z: 0 },
      { x: 0, y: 0, z: 0 },
    ],
    lifts: [0, 0, 0, 0, 0],
    ...overrides,
  };
}

test('renderer resizes the backing store for the device pixel ratio', () => {
  const ctx = fakeContext();
  const canvas = fakeCanvas(ctx);
  const renderer = DiceCanvas.create(canvas);
  renderer.resize(100, 60, 2);
  assert.equal(canvas.width, 200);
  assert.equal(canvas.height, 120);
  assert.deepEqual(ctx.calls.find((call) => call.method === 'setTransform').args, [2, 0, 0, 2, 0, 0]);
});

test('renderer draws a full die: shadow, cube faces and pips', () => {
  const ctx = fakeContext();
  const canvas = fakeCanvas(ctx);
  const renderer = DiceCanvas.create(canvas);
  renderer.resize(100, 60, 1);
  renderer.setRects([{ x: 10, y: 5, width: 40, height: 40 }]);
  renderer.draw(baseModel({ values: [6], held: [false], hovered: [false], dimmed: [false], angles: [{ x: 0, y: 0, z: 0 }], lifts: [0] }));
  const fills = ctx.calls.filter((call) => call.method === 'fill').length;
  assert.ok(fills > 100, `expected many filled triangles, got ${fills}`);
  assert.equal(ctx.calls.filter((call) => call.method === 'ellipse').length, 1);
  assert.equal(ctx.calls.filter((call) => call.method === 'arc').length, 0);
});

function drawSingle(overrides) {
  const ctx = fakeContext();
  const canvas = fakeCanvas(ctx);
  const renderer = DiceCanvas.create(canvas);
  renderer.resize(100, 60, 1);
  renderer.setRects([{ x: 10, y: 5, width: 40, height: 40 }]);
  renderer.draw(baseModel({
    values: [1],
    held: [false],
    hovered: [false],
    dimmed: [false],
    angles: [{ x: 0, y: 0, z: 0 }],
    lifts: [0],
    ...overrides,
  }));
  return ctx;
}

function brightness(styles) {
  const values = styles
    .map((style) => style.match(/rgba?\((\d+), (\d+), (\d+)/))
    .filter(Boolean)
    .map((match) => Number(match[1]) + Number(match[2]) + Number(match[3]));
  return values.reduce((sum, value) => sum + value, 0) / values.length;
}

test('held dice add a halo and dimmed dice draw darker faces', () => {
  const normalCtx = drawSingle({});
  const heldCtx = drawSingle({ held: [true] });
  const dimmedCtx = drawSingle({ dimmed: [true] });
  assert.equal(heldCtx.calls.filter((call) => call.method === 'arc').length, 1);
  assert.ok(brightness(normalCtx.fillStyles) > brightness(dimmedCtx.fillStyles));
});

test('create returns null when there is no 2D context', () => {
  assert.equal(DiceCanvas.create(fakeCanvas(null)), null);
  assert.equal(DiceCanvas.create(null), null);
});
```

- [ ] **Step 2: Run the tests and verify they fail**

Run: `node --test web/tests/dicecanvas.test.js`
Expected: FAIL with `DiceCanvas.create is not a function`.

- [ ] **Step 3: Implement `create` and the draw pipeline**

Port the rest of `src/dice3d.rs` into the module:

- `create(canvas)` returns `null` when the canvas or its 2D context is missing. Otherwise it keeps `canvas`, `ctx`, a lazily built mesh, `width`, `height` and `rects`.
- `resize(width, height, dpr = 1)`: store the CSS size, set `canvas.width = Math.ceil(width * dpr)`, `canvas.height = Math.ceil(height * dpr)`, call `ctx.setTransform(dpr, 0, 0, dpr, 0, 0)` and clear.
- `setRects(rects)`: store a shallow copy.
- `draw(model)`: clear the full CSS size, then for each index with a matching rect call `drawDie`.
- `drawDie` order and constants, copied from Rust `draw_die_3d`:
  1. Ground shadow ellipse: offset `(6 + lift * 10, 10 + lift * 14)`, radii `half * 1.10 * (1 + lift * 0.14)` and `half * 0.86 * (1 + lift * 0.14)`, colour `rgba(5, 20, 13, clamp(0.34 - lift * 0.09, 0.10, 0.34))`.
  2. Held halo `half * 1.36` in `rgba(245, 199, 61, 0.22)`; hover halo `half * 1.30` in `rgba(255, 255, 255, 0.14)`.
  3. Transform every mesh vertex with `rotateEuler`, project it, cull quads whose two projected triangles have non-negative signed area, rotate quad centre and normal, compute lighting:
     `diffuse = max(0, dot(n, light))` with `light = normalize([-0.38, 0.54, 0.75])`,
     `fill = max(0, dot(n, fillDir)) * 0.12` with `fillDir = normalize([0.42, -0.28, 0.52])`,
     `halfVec = normalize(light + toCam)`,
     `spec = max(0, dot(n, halfVec)) ** (isFlat ? 18 : 22) * (isFlat ? 0.05 : 0.22)`,
     `shade = 0.68 + 0.30 * diffuse + fill`,
     base colour `(0.98 * shade + spec, 0.96 * shade + spec, 0.90 * shade + spec * 0.92)`, clamped to 1.
     Held: blend a rim `(1 - dot(n, toCam)) ** 1.65 * 0.62` toward `(0.88, 0.65, 0.14)`. Normal: edge shadow `1 - (1 - dot(n, toCam)) ** 2.6 * 0.28`. Hover adds `(0.04, 0.04, 0.03)`. Dimmed multiplies `(0.84, 0.86, 0.84)`.
  4. Sort visible quads by rotated centre `z` ascending (painter's algorithm) and fill each as two triangles with a same-colour stroke of `lineWidth = 0.7` to hide seams.
  5. Pips: for each `CUBE_FACES` entry whose rotated normal has `dot(n, toCam) > 0.05`, project each pip centre at `n * 1.001 + u * px + v * py`. Draw a rim disc at `+u * 0.022 - v * 0.026` with radius `0.155 * 1.04` in `rgba(255, 252, 245, 0.36 * diffuse)`, then the pip disc with radius `0.155` in `rgba(28, 31, 41, 1)`. Discs are 16-gon paths using projected points around the centre.
- Colour helper: convert floats `0..1` to `rgba(round(r*255), round(g*255), round(b*255), alpha)`.

- [ ] **Step 4: Run the tests and verify they pass**

Run: `node --test web/tests/dicecanvas.test.js`
Expected: PASS for all twelve tests.

- [ ] **Step 5: Commit**

```bash
git add web/js/dicecanvas.js web/tests/dicecanvas.test.js
git commit -m "feat(web): render rounded dice on canvas"
```

---

### Task 3: Shell wiring, canvas layer and static dice

**Files:**
- Modify: `web/index.html`
- Modify: `web/sw.js`
- Modify: `web/styles.css`
- Modify: `web/js/app.js`
- Test: `web/tests/shell.test.js`

**Interfaces:**
- Consumes: `KIniffelDiceCanvas.supports`, `.create`, and the `Renderer` methods from Task 2.
- Produces in `app.js`: `state.diceMode` (`'canvas' | 'css3d' | 'flat'`), `state.diceView`, `state.diceHover`, `state.diceLifts`, `createDieCanvas(index)`, `layoutDiceCanvas(canvas, buttons)`, `paintDice(angles?, lifts?)`, `diceDisabled(game, index)`.

- [ ] **Step 1: Write the failing shell tests**

In `web/tests/shell.test.js`:

1. Add `'js/dicecanvas.js'` after `'js/dice.js'` in the expected script list.
2. Add `'dicecanvas.js'` to the UMD module list and assert `typeof context.KIniffelDiceCanvas === 'object'`.
3. Add this test:

```js
test('canvas dice sit behind the accessible buttons with CSS fallbacks', () => {
  const app = fs.readFileSync(path.join(webRoot, 'js', 'app.js'), 'utf8');
  const css = fs.readFileSync(path.join(webRoot, 'styles.css'), 'utf8');
  const sw = fs.readFileSync(path.join(webRoot, 'sw.js'), 'utf8');
  assert.match(app, /KIniffelDiceCanvas/);
  assert.match(app, /state\.diceMode/);
  assert.match(app, /DiceCanvas\.create/);
  assert.match(app, /dice-canvas-mode/);
  assert.match(app, /aria-pressed/);
  assert.match(app, /state\.diceMode = SUPPORTS_3D \? 'css3d' : 'flat'/);
  assert.match(app, /ResizeObserver/);
  assert.match(app, /devicePixelRatio/);
  assert.match(app, /Math\.min\(2/);
  assert.match(css, /\.dice-canvas\s*\{[^}]*pointer-events:\s*none/s);
  assert.match(css, /\.dice-canvas-mode \.die\s*\{[^}]*z-index:\s*1/s);
  assert.match(css, /\.dice-canvas-mode \.die:disabled\s*\{[^}]*opacity:\s*1/s);
  assert.match(sw, /\.\/js\/dicecanvas\.js/);
});
```

- [ ] **Step 2: Run the shell tests and verify they fail**

Run: `node --test web/tests/shell.test.js`
Expected: FAIL on the script order and the new canvas test.

- [ ] **Step 3: Add the script and service-worker asset**

- `web/index.html`: add `<script src="js/dicecanvas.js?v=__BUILD__"></script>` between `js/dice.js` and `js/confetti.js`.
- `web/sw.js`: add `'./js/dicecanvas.js'` after `'./js/game.js'`.

- [ ] **Step 4: Add the canvas CSS layer**

In `web/styles.css`:

```css
.dice-row {
  position: relative;
}

.dice-canvas {
  position: absolute;
  inset: 0;
  width: 100%;
  height: 100%;
  z-index: 0;
  pointer-events: none;
}

.dice-canvas-mode .die {
  position: relative;
  z-index: 1;
}

.dice-canvas-mode .die:disabled {
  opacity: 1;
}
```

Keep the existing `.die-flat`, `.die-3d`, `.die-cube`, face and keyframe rules unchanged.

- [ ] **Step 5: Wire canvas mode into `app.js`**

At the top, read `const DiceCanvas = window.KIniffelDiceCanvas;`. Keep `SUPPORTS_3D` and set:

```js
state.diceMode = DiceCanvas && DiceCanvas.supports(window)
  ? 'canvas'
  : SUPPORTS_3D
    ? 'css3d'
    : 'flat';
```

Add `diceMode: 'flat'`, `diceView: null`, `diceHover: [false, false, false, false, false]` and `diceLifts: [0, 0, 0, 0, 0]` to `state`.

Add `diceDisabled(game, index)` returning exactly the current disabled expression:
`!humanTurn || state.animating || game.rollsUsed === 0 || game.rollsUsed >= 3 || game.screen !== 'playing'`.

Add `createDieCanvas(index)`: a `button` with classes `die die-canvas`, no cube faces, no inline content. It still receives `aria-pressed`, `aria-label`, `held-label`, disabled state and the click handler in `renderDice`.

Add `layoutDiceCanvas(canvas, buttons)`:

- `const canvasRect = canvas.getBoundingClientRect();`
- `const dpr = Math.min(2, window.devicePixelRatio || 1);`
- `state.diceView.resize(canvasRect.width, canvasRect.height, dpr);`
- `state.diceView.setRects(buttons.map(...))` where each rect is the button `getBoundingClientRect()` minus `canvasRect.left/top`, keeping `width` and `height`.

Add `paintDice(angles = state.dieAngles, lifts = state.diceLifts)`:

- Return if `state.diceView` or `state.game` is missing.
- Call `state.diceView.draw({ values: game.dice, held: game.held, hovered: state.diceHover, dimmed: game.dice.map((_, i) => diceDisabled(game, i)), angles, lifts })`.

Rewrite `renderDice()`:

- Keep `ensureDieAngles()` and the existing early return for a CSS animation in progress.
- Clear the row, set `row.classList.toggle('dice-canvas-mode', state.diceMode === 'canvas')` and reset `state.diceHover` to five `false` values.
- In canvas mode, create the canvas (`<canvas class="dice-canvas" aria-hidden="true">`) first, then create five `createDieCanvas` buttons, append everything, create `state.diceView = DiceCanvas.create(canvas)`, and if it returns `null` run `state.diceMode = SUPPORTS_3D ? 'css3d' : 'flat';` and call `renderDice()` again.
- Otherwise keep the existing CSS-3D / flat branch and `createDie3d` / `createDieFlat`.
- Use `diceDisabled(game, i)` for `die.disabled`, and add `pointerenter` / `pointerleave` listeners that set `state.diceHover[i]` and call `paintDice()`.
- After the loop in canvas mode, call `layoutDiceCanvas(canvas, buttons)` and `paintDice()`.

Add a resize path:

- `function relayoutDice()` finds `.dice-canvas` and the five buttons inside `#dice-row`; if both exist and `state.diceView` is set, call `layoutDiceCanvas(canvas, buttons)` and `paintDice()`.
- Create one `ResizeObserver` when available, observe `#dice-row`, and add `window.addEventListener('resize', relayoutDice)`.
- Call `relayoutDice()` once after boot if the row already has a canvas.

- [ ] **Step 6: Run the tests and verify they pass**

Run: `node --test web/tests/shell.test.js`
Expected: PASS for all tests, including the existing CSS-3D fallback test.

- [ ] **Step 7: Commit**

```bash
git add web/index.html web/sw.js web/styles.css web/js/app.js web/tests/shell.test.js
git commit -m "feat(web): draw dice on a canvas layer with fallbacks"
```

---

### Task 4: Canvas roll animation

**Files:**
- Modify: `web/js/app.js`
- Test: `web/tests/shell.test.js`

**Interfaces:**
- Consumes: `state.diceMode`, `state.diceView`, `paintDice`, `DiceCanvas.interpolateAngles`, `DiceCanvas.bounceHeight`, and the existing `state.dieAngles`/`state.dieTargets` state.
- Produces: `finishRoll(token, autoScroll)` and the canvas branch of `animateRoll`.

- [ ] **Step 1: Write the failing animation tests**

Append to `web/tests/shell.test.js`:

```js
test('canvas rolls tumble with CSS easing and the Rust bounce', () => {
  const app = fs.readFileSync(path.join(webRoot, 'js', 'app.js'), 'utf8');
  assert.match(app, /state\.diceMode === 'canvas'/);
  assert.match(app, /DiceCanvas\.interpolateAngles/);
  assert.match(app, /DiceCanvas\.bounceHeight/);
  assert.match(app, /window\.requestAnimationFrame\(step\)/);
  assert.match(app, /state\.dieAngles = from\.map/);
});

test('reduced motion draws the final dice without a frame loop', () => {
  const app = fs.readFileSync(path.join(webRoot, 'js', 'app.js'), 'utf8');
  assert.match(app, /if \(reduced\)[\s\S]{0,240}state\.dieAngles = targets\.map/);
  assert.match(app, /state\.diceLifts = \[0, 0, 0, 0, 0\]/);
});
```

- [ ] **Step 2: Run the tests and verify they fail**

Run: `node --test web/tests/shell.test.js`
Expected: FAIL because `animateRoll` has no canvas branch.

- [ ] **Step 3: Implement the canvas animation**

Refactor `animateRoll` so the target computation runs for every non-flat mode:

- Build `from`, `rolling` and `targets` clones as today.
- When `state.diceMode !== 'flat'`, run the existing `Dice.rollTo` loop, store `state.dieRollFrom` and `state.dieTargets`.
- In the reduced-motion path, set `state.dieAngles = targets.map(...)`, reset `state.diceLifts`, set `state.animating = false`, update `state.scrollToCategory` and call `renderGame()`.
- For `state.diceMode === 'canvas'` (and not reduced):
  - set `state.dieAngles = from.map(...)` and `state.diceLifts = [0, 0, 0, 0, 0]`;
  - set `state.animating = true`;
  - call `renderGame()` to mount the canvas and draw the start pose;
  - store `const started = performance.now()`;
  - run `const step = (now) => { ... }`:
    - stop if `token !== state.rollToken`;
    - `const t = Math.min(1, (now - started) / 800)`;
    - `angles = from.map((angle, i) => game.held[i] ? angle : DiceCanvas.interpolateAngles(angle, rolling[i], t))`;
    - `lifts = game.held.map((held, i) => held ? 0 : DiceCanvas.bounceHeight(t))`;
    - call `paintDice(angles, lifts)`;
    - schedule the next frame with `window.requestAnimationFrame(step)` while `t < 1`, otherwise call `finishRoll(token, autoScroll)`.
  - start with `window.requestAnimationFrame(step)` and return.
- For `'css3d'`: set `state.dieAngles = rolling.map(...)`, set `state.animating = true`, `renderGame()`, and `window.setTimeout(() => finishRoll(token, autoScroll), 800)`.
- For `'flat'`: keep the 300 ms timeout path.

Add `finishRoll(token, autoScroll)` containing the previous timeout body: token guard, `state.animating = false`, reset `state.diceLifts`, set `state.dieAngles = state.dieTargets.map(...)` when the mode is not flat, update `state.scrollToCategory`, `renderGame()`, then drain `state.pendingAiEvent` through `handleAiEvent`.

- [ ] **Step 4: Run the tests and verify they pass**

Run: `node --test web/tests/shell.test.js`
Expected: PASS for all tests, including the existing same-value tumble test in `web/tests/dice.test.js`.

- [ ] **Step 5: Commit**

```bash
git add web/js/app.js web/tests/shell.test.js
git commit -m "feat(web): animate canvas dice with a Rust-style bounce"
```

---

### Task 5: End-to-end verification

**Files:**
- Verify only; fix files from earlier tasks if a check fails.

- [ ] **Step 1: Run the full web test suite**

Run: `node --test web/tests/*.test.js`
Expected: PASS, no failures.

- [ ] **Step 2: Serve the static app**

Run: `python3 -m http.server 8000 --directory web`
Expected: `Serving HTTP on ...` and the app at `http://localhost:8000/`.

- [ ] **Step 3: Check the canvas dice visually**

In desktop Chrome and Firefox:

- Five rounded dice are visible with perspective, side faces and pips.
- Rolling tumbles through several faces, bounces, and lands on the value shown in the scorecard.
- Holding a die lifts it, gives it a golden rim/halo, and clicking it again releases it.
- Hovering a die shows a soft white halo; disabled dice are dimmed.
- Clicking, keyboard focus and the held label still work.

- [ ] **Step 4: Check fallback, resize and motion settings**

- Force `state.diceMode = 'css3d'` in the console and re-render: the CSS-3D cubes appear and tumble.
- Force `state.diceMode = 'flat'`: flat pips appear.
- Resize the window and rotate a phone: dice stay sharp and inside their boxes.
- Enable `prefers-reduced-motion: reduce`: no tumble, the final face appears immediately.
- Reload offline after the first load: the app still boots (the service worker cached `dicecanvas.js`).

- [ ] **Step 5: Commit any verification fixes**

```bash
git add web
git commit -m "fix(web): polish canvas dice after verification"
```

Only commit when a check actually required a change.
