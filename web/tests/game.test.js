const assert = require('node:assert/strict');
const test = require('node:test');
const Rules = require('../js/rules.js');
const Game = require('../js/game.js');

function fixedRng(values) {
  let i = 0;
  return () => values[i++ % values.length];
}

function newGame(players = [
  { name: 'A', kind: 'human' },
  { name: 'B', kind: 'human' },
], values = [1, 2, 3, 4, 5, 6]) {
  return Game.createGame({ players, rng: fixedRng(values) });
}

test('rolling affects all dice and then only unheld dice', () => {
  const state = newGame();
  assert.equal(state.rollsUsed, 0);
  assert.equal(Game.rollUnheld(state), true);
  assert.equal(state.rollsUsed, 1);
  assert.deepEqual(state.dice, [1, 2, 3, 4, 5]);

  state.held[0] = true;
  assert.equal(Game.rollUnheld(state), true);
  assert.deepEqual(state.dice, [1, 6, 1, 2, 3]);
  assert.equal(state.rollsUsed, 2);
});

test('hold toggles only after a roll and before the third roll', () => {
  const state = newGame();
  assert.equal(Game.toggleHold(state, 0), false);
  assert.equal(state.held[0], false);

  Game.rollUnheld(state);
  assert.equal(Game.toggleHold(state, 0), true);
  assert.equal(state.held[0], true);
  assert.equal(Game.toggleHold(state, 0), true);
  assert.equal(state.held[0], false);

  state.rollsUsed = 3;
  assert.equal(Game.toggleHold(state, 0), false);
});

test('all five held blocks the roll button but not scoring', () => {
  const state = newGame();
  Game.rollUnheld(state);
  state.held = [true, true, true, true, true];
  assert.equal(Game.allHeld(state), true);
  assert.equal(Game.canRoll(state), false);
  assert.equal(Game.rollUnheld(state), false);
  assert.equal(state.rollsUsed, 1);
});

test('scoring needs a roll and an open category', () => {
  const state = newGame();
  assert.equal(Game.selectCategory(state, Rules.CAT.CHANCE), false);
  Game.rollUnheld(state);
  assert.equal(Game.selectCategory(state, Rules.CAT.CHANCE), true);

  Rules.set(state.players[0].card, Rules.CAT.CHANCE, 0);
  assert.equal(Game.selectCategory(state, Rules.CAT.CHANCE), false);
});

test('preview shows points and par delta', () => {
  const state = newGame();
  Game.rollUnheld(state);
  state.dice = [3, 5, 2, 5, 4];

  Game.selectCategory(state, Rules.CAT.KLEINE_STRASSE);
  assert.deepEqual(Game.previewSelection(state), {
    category: Rules.CAT.KLEINE_STRASSE,
    points: 30,
    parDelta: null,
    extraKniffel: 0,
  });

  state.dice = [3, 5, 2, 5, 6];
  Game.selectCategory(state, Rules.CAT.VIERER);
  assert.deepEqual(Game.previewSelection(state), {
    category: Rules.CAT.VIERER,
    points: 0,
    parDelta: -12,
    extraKniffel: 0,
  });
});

test('committing advances players and rounds', () => {
  const state = newGame();
  Game.rollUnheld(state);
  Game.selectCategory(state, Rules.CAT.CHANCE);
  let result = Game.commitSelected(state);
  assert.equal(result.committed, true);
  assert.equal(state.active, 1);
  assert.equal(state.round, 1);

  Game.rollUnheld(state);
  Game.selectCategory(state, Rules.CAT.CHANCE);
  result = Game.commitSelected(state);
  assert.equal(result.committed, true);
  assert.equal(state.active, 0);
  assert.equal(state.round, 2);
});

test('extra Kniffel goes into the Kniffel row', () => {
  const state = newGame([{ name: 'A', kind: 'human' }]);
  Rules.set(state.players[0].card, Rules.CAT.KNIFFEL, 50);
  Game.rollUnheld(state);
  state.dice = [6, 6, 6, 6, 6];
  Game.selectCategory(state, Rules.CAT.CHANCE);
  const result = Game.commitSelected(state);
  assert.equal(result.points, 30);
  assert.equal(result.extraKniffel, 100);
  assert.equal(Rules.get(state.players[0].card, Rules.CAT.CHANCE), 30);
  assert.equal(Rules.get(state.players[0].card, Rules.CAT.KNIFFEL), 150);
});

test('a completed game enters the game-over screen', () => {
  const state = newGame([{ name: 'A', kind: 'human' }]);
  const card = state.players[0].card;
  for (const cat of Rules.ALL.slice(0, 12)) Rules.set(card, cat, 0);

  Game.rollUnheld(state);
  Game.selectCategory(state, Rules.CAT.CHANCE);
  const result = Game.commitSelected(state);
  assert.equal(result.gameOver, true);
  assert.equal(state.screen, 'gameover');
});

test('playerTotal and rolling clear the selection', () => {
  const state = newGame();
  assert.equal(Game.playerTotal(state, 0), Rules.grandTotal(state.players[0].card));

  Game.rollUnheld(state);
  Game.selectCategory(state, Rules.CAT.CHANCE);
  assert.notEqual(state.selected, null);
  Game.rollUnheld(state);
  assert.equal(state.selected, null);
});

test('human commits still advance immediately and record the previous player', () => {
  const state = newGame();
  assert.equal(state.lastActive, null);
  Game.rollUnheld(state);
  Game.selectCategory(state, Rules.CAT.CHANCE);
  Game.commitSelected(state);
  assert.equal(state.active, 1);
  assert.equal(state.lastActive, 0);
});

test('a held AI commit keeps the result on screen until the end delay', () => {
  const state = newGame([{ name: 'A', kind: 'human' }, { name: 'Bot', kind: 'computer' }]);
  Game.rollUnheld(state);
  Game.selectCategory(state, Rules.CAT.CHANCE);
  Game.commitSelected(state);
  for (let i = 0; i < 20 && state.phase !== 'ai-highlight'; i += 1) {
    Game.tickAI(state, 10);
  }
  const result = Game.tickAI(state, 10);
  assert.equal(result.type, 'committed');
  assert.equal(state.active, 1, 'still the computer while the result is held');
  assert.equal(state.phase, 'ai-end');
  assert.equal(state.aiTimer, Game.AI_TIMINGS.end);

  const next = Game.tickAI(state, Game.AI_TIMINGS.end + 0.01);
  assert.equal(next.type, 'turn-start');
  assert.equal(state.active, 0);
  assert.equal(state.lastActive, 1);
  assert.equal(state.phase, 'human');
});

test('auto-scroll starts with the first throw and defers Chance to the last throw', () => {
  const state = newGame();
  state.dice = [6, 6, 6, 6, 6];
  state.rollsUsed = 0;
  assert.equal(Game.autoScrollCategory(state), null);

  state.rollsUsed = 1;
  assert.equal(Game.autoScrollCategory(state), Rules.CAT.KNIFFEL);
  state.rollsUsed = 2;
  assert.equal(Game.autoScrollCategory(state), Rules.CAT.KNIFFEL);

  state.dice = [1, 1, 2, 2, 6];
  assert.equal(Game.autoScrollCategory(state), null, 'Chance waits for the last throw');
  state.rollsUsed = 3;
  assert.equal(Game.autoScrollCategory(state), Rules.CAT.CHANCE);

  for (const cat of Rules.ALL) Rules.set(state.players[0].card, cat, 0);
  assert.equal(Game.autoScrollCategory(state), null, 'no best row when all values are zero');
});

test('secondary player is hidden for solo, other player for two, last player for three or more', () => {
  const solo = newGame([{ name: 'A', kind: 'human' }]);
  assert.equal(Game.secondaryPlayerIndex(solo), null);

  const two = newGame([{ name: 'A', kind: 'human' }, { name: 'B', kind: 'human' }]);
  assert.equal(Game.secondaryPlayerIndex(two), 1);

  const three = newGame([
    { name: 'A', kind: 'human' },
    { name: 'B', kind: 'human' },
    { name: 'C', kind: 'human' },
  ]);
  assert.equal(Game.secondaryPlayerIndex(three), 1, 'next player before the first turn');
  three.lastActive = 2;
  assert.equal(Game.secondaryPlayerIndex(three), 2);
  three.lastActive = three.active;
  assert.equal(Game.secondaryPlayerIndex(three), 1);
});

test('a held commit that finishes the game goes straight to game over', () => {
  const state = newGame([{ name: 'A', kind: 'human' }]);
  const card = state.players[0].card;
  for (const cat of Rules.ALL.slice(0, 12)) Rules.set(card, cat, 0);
  Game.rollUnheld(state);
  Game.selectCategory(state, Rules.CAT.CHANCE);
  const result = Game.commitSelected(state, { holdTurn: true });
  assert.equal(result.gameOver, true);
  assert.equal(state.screen, 'gameover');
});

function stubAI(decisions) {
  let i = 0;
  return {
    chooseHoldOrScore: () => decisions[i++],
    chooseBestCategory: () => Rules.CAT.CHANCE,
  };
}

test('AI turn rolls, holds, highlights and commits', () => {
  const state = Game.createGame({
    players: [
      { name: 'A', kind: 'human' },
      { name: 'Bot', kind: 'computer' },
    ],
    rng: fixedRng([1, 2, 3, 4, 5, 6]),
    ai: stubAI([
      { type: 'reroll', hold: [true, false, false, false, false] },
      { type: 'score', category: Rules.CAT.CHANCE },
    ]),
  });

  assert.equal(state.active, 0);
  assert.equal(Game.tickAI(state, 1), null);

  Game.rollUnheld(state);
  Game.selectCategory(state, Rules.CAT.CHANCE);
  Game.commitSelected(state);

  assert.equal(state.active, 1);
  assert.equal(state.phase, 'ai-wait-roll');
  assert.equal(state.aiTimer, Game.AI_TIMINGS.cup);

  assert.equal(Game.tickAI(state, Game.AI_TIMINGS.cup + 0.01).type, 'rolled');
  assert.equal(state.phase, 'ai-thinking');
  assert.equal(state.aiTimer, Game.AI_TIMINGS.think);

  assert.equal(Game.tickAI(state, Game.AI_TIMINGS.think + 0.01).type, 'held');
  assert.deepEqual(state.held, [true, false, false, false, false]);
  assert.equal(state.phase, 'ai-wait-hold');
  assert.equal(state.aiTimer, Game.AI_TIMINGS.hold);

  assert.equal(Game.tickAI(state, Game.AI_TIMINGS.hold + 0.01).type, 'rolled');
  assert.equal(state.phase, 'ai-thinking');

  assert.equal(Game.tickAI(state, Game.AI_TIMINGS.think + 0.01).type, 'highlight');
  assert.equal(state.selected, Rules.CAT.CHANCE);
  assert.equal(state.phase, 'ai-highlight');
  assert.equal(state.aiTimer, Game.AI_TIMINGS.highlight);

  const result = Game.tickAI(state, Game.AI_TIMINGS.highlight + 0.01);
  assert.equal(result.type, 'committed');
  assert.equal(result.committed, true);
  assert.equal(state.active, 1, 'computer still active during the result hold');
  assert.equal(state.phase, 'ai-end');
  assert.equal(state.aiTimer, Game.AI_TIMINGS.end);

  const next = Game.tickAI(state, Game.AI_TIMINGS.end + 0.01);
  assert.equal(next.type, 'turn-start');
  assert.equal(state.active, 0);
  assert.equal(state.phase, 'human');
});

test('pausing freezes the AI timer and dice', () => {
  const state = Game.createGame({
    players: [{ name: 'Bot', kind: 'computer' }],
    rng: fixedRng([1, 2, 3, 4, 5]),
    ai: stubAI([{ type: 'score', category: Rules.CAT.CHANCE }]),
  });
  assert.equal(state.phase, 'ai-wait-roll');

  Game.setPaused(state, true);
  const before = state.dice.slice();
  assert.equal(Game.tickAI(state, 10), null);
  assert.deepEqual(state.dice, before);
  assert.equal(state.rollsUsed, 0);
  assert.equal(state.aiTimer, Game.AI_TIMINGS.cup);

  Game.setPaused(state, false);
  assert.equal(Game.tickAI(state, Game.AI_TIMINGS.cup + 0.01).type, 'rolled');
});

test('a human turn is never advanced by tickAI', () => {
  const state = newGame();
  const before = state.dice.slice();
  assert.equal(Game.tickAI(state, 10), null);
  assert.deepEqual(state.dice, before);
  assert.equal(state.rollsUsed, 0);
});

test('confetti only when a human shares the top score', () => {
  const card = (score) => {
    const c = Rules.createCard();
    Rules.set(c, Rules.CAT.CHANCE, score);
    return c;
  };
  assert.equal(Game.shouldCelebrate([
    { name: 'H', kind: 'human', card: card(10) },
    { name: 'C', kind: 'computer', card: card(5) },
  ]), true);
  assert.equal(Game.shouldCelebrate([
    { name: 'H', kind: 'human', card: card(5) },
    { name: 'C', kind: 'computer', card: card(10) },
  ]), false);
  assert.equal(Game.shouldCelebrate([
    { name: 'H', kind: 'human', card: card(10) },
    { name: 'C', kind: 'computer', card: card(10) },
  ]), true);
  assert.equal(Game.shouldCelebrate([
    { name: 'C1', kind: 'computer', card: card(10) },
    { name: 'C2', kind: 'computer', card: card(5) },
  ]), false);
});

test('suggestedCategory returns the first best open category', () => {
  const state = newGame();
  assert.equal(Game.suggestedCategory(state), null);

  state.dice = [6, 6, 6, 6, 6];
  state.rollsUsed = 1;
  assert.equal(Game.suggestedCategory(state), Rules.CAT.KNIFFEL);

  state.dice = [1, 1, 2, 2, 6];
  assert.equal(Game.suggestedCategory(state), Rules.CAT.CHANCE);

  for (const cat of Rules.ALL) Rules.set(state.players[0].card, cat, 0);
  assert.equal(Game.suggestedCategory(state), null);
});

test('autoScrollCategory can target Ones (category id 0)', () => {
  const state = newGame();
  Rules.set(state.players[0].card, Rules.CAT.KNIFFEL, 50);
  state.dice = [1, 1, 1, 1, 1];
  state.rollsUsed = 3;
  assert.equal(Game.autoScrollCategory(state), Rules.CAT.EINSER);
  assert.equal(Game.autoScrollCategory(state), 0);
});
