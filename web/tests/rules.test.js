const assert = require('node:assert/strict');
const test = require('node:test');
const Rules = require('../js/rules.js');

const C = Rules.CAT;

function cardWith(parts) {
  const card = Rules.createCard();
  for (const [cat, value] of Object.entries(parts)) Rules.set(card, Number(cat), value);
  return card;
}

test('upper categories score matching dice', () => {
  assert.equal(Rules.scoreCategory([1,1,1,1,1], C.EINSER), 5);
  assert.equal(Rules.scoreCategory([2,2,3,4,5], C.ZWEIER), 4);
});

test('lower categories use the standard Kniffel values', () => {
  assert.equal(Rules.scoreCategory([3,3,3,2,2], C.DREIERPASCH), 13);
  assert.equal(Rules.scoreCategory([4,4,4,4,2], C.VIERERPASCH), 18);
  assert.equal(Rules.scoreCategory([2,2,3,3,3], C.FULL_HOUSE), 25);
  assert.equal(Rules.scoreCategory([6,6,6,6,6], C.FULL_HOUSE), 0);
  assert.equal(Rules.scoreCategory([1,2,3,4,6], C.KLEINE_STRASSE), 30);
  assert.equal(Rules.scoreCategory([2,3,4,5,6], C.GROSSE_STRASSE), 40);
  assert.equal(Rules.scoreCategory([5,5,5,5,5], C.KNIFFEL), 50);
  assert.equal(Rules.scoreCategory([3,5,2,5,4], C.CHANCE), 19);
});

test('a joker applies lower-category values after Kniffel is scored', () => {
  assert.equal(Rules.scoreCategory([6,6,6,6,6], C.FULL_HOUSE, true), 25);
  assert.equal(Rules.scoreCategory([6,6,6,6,6], C.KLEINE_STRASSE, true), 30);
  assert.equal(Rules.scoreCategory([6,6,6,6,6], C.GROSSE_STRASSE, true), 40);
});

test('extra Kniffel adds 100 to the Kniffel row', () => {
  const kniffelCard = cardWith({ 11: 50 });
  assert.equal(Rules.kniffelExtraBonus([6,6,6,6,6], kniffelCard), 100);
  assert.equal(Rules.addExtraKniffel(kniffelCard), 150);
  assert.equal(Rules.kniffelExtraBonus([6,6,6,6,5], kniffelCard), 0);
});

test('scorecard totals and upper bonus reconcile', () => {
  const full = cardWith({ 0:3,1:6,2:9,3:12,4:15,5:18,6:20,7:0,8:25,9:30,10:40,11:50,12:19 });
  assert.equal(Rules.upperSum(full), 63);
  assert.equal(Rules.upperBonus(full), 35);
  assert.equal(Rules.upperTotalWithBonus(full), 98);
  assert.equal(Rules.lowerSum(full), 184);
  assert.equal(Rules.grandTotal(full), 282);
  assert.equal(Rules.bonusStatus(full), 0);

  const negative = cardWith({ 3:16, 4:10 });
  assert.equal(Rules.bonusStatus(negative), -1);
});

test('completion and par preview use the desktop formulas', () => {
  const card = Rules.createCard();
  assert.equal(Rules.isComplete(card), false);
  for (const cat of Rules.ALL) Rules.set(card, cat, 0);
  assert.equal(Rules.isComplete(card), true);
  assert.equal(Rules.previewParDelta(C.VIERER, 16), 4);
  assert.equal(Rules.previewParDelta(C.VIERER, 10), -2);
  assert.equal(Rules.previewParDelta(C.CHANCE, 10), null);
});

test('bestCategories applies rules A-D', () => {
  const empty = Rules.createCard();
  assert.deepEqual(Rules.bestCategories(empty, [3,5,2,5,4]), [C.KLEINE_STRASSE]);
  assert.deepEqual(Rules.bestCategories(empty, [4,4,4,2,3]), [C.VIERER]);
  assert.deepEqual(Rules.bestCategories(empty, [4,4,4,2,2]), [C.FULL_HOUSE]);
  assert.deepEqual(Rules.bestCategories(empty, [5,5,5,5,5]), [C.KNIFFEL]);
  assert.deepEqual(Rules.bestCategories(empty, [1,1,2,2,3]), [C.CHANCE]);
  assert.deepEqual(Rules.bestCategories(empty, [1,2,3,4,5]), [C.GROSSE_STRASSE]);
});

test('three identicals prefer the matching open upper field', () => {
  const card = Rules.createCard();
  assert.deepEqual(Rules.bestCategories(card, [4,4,4,2,3]), [C.VIERER]);
});

test('a filled matching upper field falls back to points order', () => {
  const card = Rules.createCard();
  Rules.set(card, C.VIERER, 0);
  assert.deepEqual(Rules.bestCategories(card, [4,4,4,2,3]), [C.DREIERPASCH]);
});

test('four identicals prefer Viererpasch over Dreierpasch on a tie', () => {
  const card = Rules.createCard();
  Rules.set(card, C.SECHSER, 0);
  assert.deepEqual(Rules.bestCategories(card, [6,6,6,6,2]), [C.VIERERPASCH]);
});

test('Kniffel joker prefers the matching open upper field', () => {
  const card = Rules.createCard();
  Rules.set(card, C.KNIFFEL, 50);
  assert.deepEqual(Rules.bestCategories(card, [3,3,3,3,3]), [C.DREIER]);
});
