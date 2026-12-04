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

test('EV search holds the pair and maps duplicates to original positions', () => {
  const empty = Rules.createCard();
  assert.deepEqual(
    AI.chooseHoldOrScore([6,6,5,3,1], 1, empty),
    { type: 'reroll', hold: [true, true, false, false, false] }
  );
  assert.deepEqual(
    AI.chooseHoldOrScore([5,6,3,6,1], 1, empty),
    { type: 'reroll', hold: [false, true, false, true, false] }
  );
  assert.deepEqual(
    AI.chooseHoldOrScore([4,4,2,3,1], 1, empty),
    { type: 'reroll', hold: [true, false, true, true, true] }
  );
});

test('EV search scores immediately on an open Kniffel or after three rolls', () => {
  const empty = Rules.createCard();
  assert.deepEqual(
    AI.chooseHoldOrScore([6,6,6,6,6], 1, empty),
    { type: 'score', category: Rules.CAT.KNIFFEL }
  );
  assert.deepEqual(
    AI.chooseHoldOrScore([3,5,2,5,4], 3, empty),
    { type: 'score', category: Rules.CAT.KLEINE_STRASSE }
  );
});

test('AI decisions match the Rust fixtures', () => {
  for (const file of ['./fixtures/ai.json', './fixtures/ai-random.json']) {
    const fixtures = require(file);
    for (const item of fixtures.cases) {
      const card = Rules.createCard();
      item.scores.forEach((value, index) => {
        if (value !== null) Rules.set(card, index, value);
      });
      const actual = AI.chooseHoldOrScore(item.dice, item.rollsUsed, card);
      const expected = item.hold
        ? { type: 'reroll', hold: item.hold }
        : { type: 'score', category: item.category };
      assert.deepEqual(actual, expected, `${file} ${JSON.stringify(item)}`);
    }
  }
});

test('f32 parity keeps the Rust tie-break on an equal-value hold', () => {
  const card = Rules.createCard();
  for (const cat of Rules.ALL) {
    if (cat !== Rules.CAT.KNIFFEL) Rules.set(card, cat, 0);
  }
  assert.deepEqual(
    AI.chooseHoldOrScore([6, 3, 1, 2, 4], 2, card),
    { type: 'reroll', hold: [false, false, false, false, false] },
  );
});
