const assert = require('node:assert/strict');
const test = require('node:test');
const Dice = require('../js/dice.js');

test('base rotations put each value on the expected cube face', () => {
  assert.deepEqual(Dice.BASE_ROTATION[1], { x: 0, y: 0, z: 0 });
  assert.deepEqual(Dice.BASE_ROTATION[6], { x: 0, y: 180, z: 0 });
  assert.deepEqual(Dice.BASE_ROTATION[3], { x: 0, y: -90, z: 0 });
  assert.deepEqual(Dice.BASE_ROTATION[4], { x: 0, y: 90, z: 0 });
  assert.deepEqual(Dice.BASE_ROTATION[2], { x: -90, y: 0, z: 0 });
  assert.deepEqual(Dice.BASE_ROTATION[5], { x: 90, y: 0, z: 0 });
});

test('a repeated value still gets full spins', () => {
  const from = Dice.restRotation(3, 0);
  const roll = Dice.rollTo(from, 3, 0, () => 0);
  assert.ok(roll.to.x - from.x >= 720, 'x spins at least two turns');
  assert.ok(roll.to.y - from.y >= 720, 'y spins at least two turns');
  assert.ok(roll.to.z - from.z >= 360, 'z spins at least one turn');
});

test('the target rotation is the resting rotation for the new value', () => {
  const roll = Dice.rollTo({ x: 0, y: 0, z: 0 }, 6, 2, () => 0.5);
  assert.deepEqual(roll.target, Dice.restRotation(6, 2));
});

test('3d support is detected from CSS.supports', () => {
  assert.equal(Dice.supports3d({ CSS: { supports: () => true } }), true);
  assert.equal(Dice.supports3d({ CSS: { supports: () => false } }), false);
  assert.equal(Dice.supports3d({}), false);
});
