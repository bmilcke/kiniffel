const assert = require('node:assert/strict');
const test = require('node:test');
const Rules = require('../js/rules.js');
const AI = require('../js/ai.js');

test('baseline matches the tuned desktop weights', () => {
  assert.equal(AI.BASELINE.upper_bonus_weight, 17.5);
  assert.equal(AI.BASELINE.upper_three_weight, 11.484375);
  assert.deepEqual(AI.BASELINE.zero_sacrifice_upper, [4.0, 9.0, 15.0, 21.0, 13.0, 15.5]);
  assert.equal(AI.BASELINE.stop_early_kniffel, true);
  assert.equal(AI.BASELINE.ev_hold_search, true);
});

test('category utility includes par and bonus weights', () => {
  const card = Rules.createCard();
  assert.equal(AI.categoryUtility([4,4,4,4,4], Rules.CAT.VIERER, card), 31.484375);
  assert.equal(AI.categoryUtility([4,4,4,4,4], Rules.CAT.KNIFFEL, card), 78);
  assert.equal(AI.categoryUtility([3,5,2,5,4], Rules.CAT.KLEINE_STRASSE, card), 30);
  assert.equal(AI.categoryUtility([2,3,4,5,6], Rules.CAT.EINSER, card), -4);
});

test('sealing the upper bonus is worth +35 weight', () => {
  const card = Rules.createCard();
  Rules.set(card, Rules.CAT.ZWEIER, 6);
  Rules.set(card, Rules.CAT.DREIER, 9);
  Rules.set(card, Rules.CAT.VIERER, 12);
  Rules.set(card, Rules.CAT.FUENFER, 15);
  Rules.set(card, Rules.CAT.SECHSER, 18);
  assert.equal(AI.categoryUtility([1,1,1,1,1], Rules.CAT.EINSER, card), 22.5);
});

test('chooseBestCategory picks the strongest open category', () => {
  const empty = Rules.createCard();
  assert.equal(AI.chooseBestCategory([6,6,6,6,6], empty), Rules.CAT.KNIFFEL);
  assert.equal(AI.chooseBestCategory([3,5,2,5,4], empty), Rules.CAT.KLEINE_STRASSE);

  const joker = Rules.createCard();
  Rules.set(joker, Rules.CAT.KNIFFEL, 50);
  assert.equal(AI.chooseBestCategory([6,6,6,6,6], joker), Rules.CAT.GROSSE_STRASSE);
});
