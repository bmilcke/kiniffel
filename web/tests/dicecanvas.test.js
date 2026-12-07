const assert = require('node:assert/strict');
const test = require('node:test');
const Dice = require('../js/dice.js');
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

test('rotateEuler applies CSS Z, then Y, then X in world space', () => {
  const z = DiceCanvas.rotateEuler([1, 0, 0], { x: 0, y: 0, z: 90 });
  close(z[0], 0, 1e-6);
  close(z[1], -1, 1e-6);
  const y = DiceCanvas.rotateEuler([1, 0, 0], { x: 0, y: 90, z: 0 });
  close(y[2], -1, 1e-6);
  const x = DiceCanvas.rotateEuler([0, 1, 0], { x: 90, y: 0, z: 0 });
  close(x[2], -1, 1e-6);
});

test('every resting rotation turns its face toward the camera', () => {
  const normalFor = {
    1: [0, 0, 1],
    6: [0, 0, -1],
    2: [0, 1, 0],
    5: [0, -1, 0],
    3: [1, 0, 0],
    4: [-1, 0, 0],
  };
  for (const value of [1, 2, 3, 4, 5, 6]) {
    for (let index = 0; index < 5; index += 1) {
      const angle = Dice.restRotation(value, index);
      const normal = DiceCanvas.rotateEuler(normalFor[value], angle);
      assert.ok(normal[2] > 0.9, `value ${value} index ${index} normal ${normal}`);
    }
  }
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

test('disabled dice do not show a hover halo or hover tint', () => {
  const dimmedCtx = drawSingle({ dimmed: [true] });
  const disabledHoverCtx = drawSingle({ dimmed: [true], hovered: [true] });
  assert.equal(disabledHoverCtx.calls.filter((call) => call.method === 'arc').length, 0);
  assert.ok(
    Math.abs(brightness(dimmedCtx.fillStyles) - brightness(disabledHoverCtx.fillStyles)) < 1e-9,
    'hover must not brighten a dimmed die',
  );
});

test('create returns null when there is no 2D context', () => {
  assert.equal(DiceCanvas.create(fakeCanvas(null)), null);
  assert.equal(DiceCanvas.create(null), null);
});
