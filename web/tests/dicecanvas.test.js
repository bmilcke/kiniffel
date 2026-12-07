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
