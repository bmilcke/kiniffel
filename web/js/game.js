(function (root, factory) {
  if (typeof module === 'object' && module.exports) module.exports = factory();
  else root.KIniffelGame = factory();
})(typeof globalThis !== 'undefined' ? globalThis : this, function () {
  const Rules = (typeof module === 'object' && module.exports)
    ? require('./rules.js')
    : globalThis.KIniffelRules;
  const AI = (typeof module === 'object' && module.exports)
    ? require('./ai.js')
    : globalThis.KIniffelAI;

  const AI_TIMINGS = Object.freeze({
    cup: 0.7,
    think: 0.9,
    hold: 0.7,
    highlight: 1.1,
    end: 1.2,
  });

  function createGame({ players, rng, ai }) {
    const state = {
      screen: 'playing',
      players: players.map((player) => ({
        name: player.name,
        kind: player.kind === 'computer' ? 'computer' : 'human',
        card: Rules.createCard(),
      })),
      active: 0,
      lastActive: null,
      round: 1,
      rollsUsed: 0,
      dice: [1, 4, 4, 5, 6],
      held: [false, false, false, false, false],
      selected: null,
      lastScored: null,
      phase: 'human',
      aiTimer: 0,
      paused: false,
      ai: ai || AI,
      rng: rng || (() => Math.floor(Math.random() * 6) + 1),
    };
    beginTurn(state);
    return state;
  }

  function beginTurn(state) {
    state.rollsUsed = 0;
    state.held = [false, false, false, false, false];
    state.selected = null;
    state.lastScored = null;
    if (state.players[state.active].kind === 'computer') {
      state.phase = 'ai-wait-roll';
      state.aiTimer = AI_TIMINGS.cup;
    } else {
      state.phase = 'human';
      state.aiTimer = 0;
    }
    return state;
  }

  function advanceTurn(state) {
    state.lastActive = state.active;
    state.active = (state.active + 1) % state.players.length;
    if (state.active === 0) state.round += 1;
    beginTurn(state);
  }

  function rollUnheld(state) {
    if (state.screen !== 'playing' || state.rollsUsed >= 3) return false;
    const unheld = [];
    for (let i = 0; i < 5; i += 1) {
      if (!state.held[i]) unheld.push(i);
    }
    if (unheld.length === 0) return false;

    for (const index of unheld) state.dice[index] = state.rng();
    state.rollsUsed += 1;
    state.selected = null;
    return true;
  }

  function toggleHold(state, index) {
    if (state.screen !== 'playing') return false;
    if (index < 0 || index >= 5) return false;
    if (state.rollsUsed === 0 || state.rollsUsed >= 3) return false;
    state.held[index] = !state.held[index];
    return true;
  }

  function selectCategory(state, cat) {
    if (state.screen !== 'playing' || state.rollsUsed === 0) return false;
    if (!Rules.ALL.includes(cat) || Rules.isFilled(state.players[state.active].card, cat)) {
      return false;
    }
    state.selected = cat;
    return true;
  }

  function previewSelection(state) {
    if (state.selected === null || state.rollsUsed === 0) return null;
    const card = state.players[state.active].card;
    if (Rules.isFilled(card, state.selected)) return null;
    const points = Rules.scoreCategory(state.dice, state.selected, Rules.kniffelScored50(card));
    return {
      category: state.selected,
      points,
      parDelta: Rules.previewParDelta(state.selected, points),
      extraKniffel: Rules.kniffelExtraBonus(state.dice, card),
    };
  }

  function commitSelected(state, options) {
    const result = {
      committed: false,
      category: null,
      points: 0,
      extraKniffel: 0,
      gameOver: false,
    };
    if (state.screen !== 'playing' || state.rollsUsed === 0 || state.selected === null) {
      return result;
    }

    const player = state.players[state.active];
    const category = state.selected;
    if (Rules.isFilled(player.card, category)) return result;

    const joker = Rules.kniffelScored50(player.card);
    const points = Rules.scoreCategory(state.dice, category, joker);
    const extraKniffel = Rules.kniffelExtraBonus(state.dice, player.card);

    Rules.set(player.card, category, points);
    if (extraKniffel > 0) Rules.addExtraKniffel(player.card);

    state.lastScored = { player: state.active, category, points };
    result.committed = true;
    result.category = category;
    result.points = points;
    result.extraKniffel = extraKniffel;

    if (state.players.every((entry) => Rules.isComplete(entry.card))) {
      state.screen = 'gameover';
      result.gameOver = true;
      return result;
    }

    if (options && options.holdTurn) {
      state.phase = 'ai-end';
      state.aiTimer = AI_TIMINGS.end;
      return result;
    }

    advanceTurn(state);
    return result;
  }

  function allHeld(state) {
    return state.held.every(Boolean);
  }

  function canRoll(state) {
    return state.screen === 'playing' && state.rollsUsed < 3 && !allHeld(state);
  }

  function playerTotal(state, index) {
    return Rules.grandTotal(state.players[index].card);
  }

  function shouldCelebrate(players) {
    if (!players || players.length === 0) return false;
    const top = Math.max(...players.map((player) => Rules.grandTotal(player.card)));
    return players.some(
      (player) => player.kind === 'human' && Rules.grandTotal(player.card) === top,
    );
  }

  function setPaused(state, paused) {
    state.paused = Boolean(paused);
    return state;
  }

  function secondaryPlayerIndex(state) {
    const count = state.players.length;
    if (count < 2) return null;
    if (count === 2) return (state.active + 1) % 2;
    if (state.lastActive !== null && state.lastActive !== state.active) {
      return state.lastActive;
    }
    return (state.active + 1) % count;
  }

  function autoScrollCategory(state) {
    if (!state || state.screen !== 'playing' || state.rollsUsed < 1) return null;
    const card = state.players[state.active].card;
    const best = Rules.bestCategories(card, state.dice);
    const preferred = best.find((cat) => cat !== Rules.CAT.CHANCE);
    if (preferred !== undefined) return preferred;
    return state.rollsUsed >= 3 && best.includes(Rules.CAT.CHANCE)
      ? Rules.CAT.CHANCE
      : null;
  }

  function suggestedCategory(state) {
    if (!state || state.screen !== 'playing' || state.rollsUsed === 0) return null;
    const card = state.players[state.active].card;
    const best = Rules.bestCategories(card, state.dice);
    return best.length > 0 ? best[0] : null;
  }

  function tickAI(state, dt) {
    if (state.screen !== 'playing' || state.paused || dt <= 0) return null;
    const player = state.players[state.active];
    if (!player || player.kind !== 'computer') return null;

    state.aiTimer -= dt;
    if (state.aiTimer > 0) return null;

    switch (state.phase) {
      case 'ai-wait-roll':
        rollUnheld(state);
        state.phase = 'ai-thinking';
        state.aiTimer = AI_TIMINGS.think;
        return { type: 'rolled', dice: state.dice.slice() };

      case 'ai-thinking': {
        const decision = state.ai.chooseHoldOrScore(state.dice, state.rollsUsed, player.card);
        if (decision.type === 'reroll') {
          const anyUnheld = decision.hold.some((held) => !held);
          if (anyUnheld && state.rollsUsed < 3) {
            state.held = decision.hold.slice();
            state.phase = 'ai-wait-hold';
            state.aiTimer = AI_TIMINGS.hold;
            return { type: 'held', hold: state.held.slice() };
          }
        }
        const category =
          decision.type === 'score'
            ? decision.category
            : state.ai.chooseBestCategory(state.dice, player.card);
        state.selected = category;
        state.phase = 'ai-highlight';
        state.aiTimer = AI_TIMINGS.highlight;
        return { type: 'highlight', category };
      }

      case 'ai-wait-hold':
        rollUnheld(state);
        state.phase = 'ai-thinking';
        state.aiTimer = AI_TIMINGS.think;
        return { type: 'rolled', dice: state.dice.slice() };

      case 'ai-highlight': {
        const result = commitSelected(state, { holdTurn: true });
        return { type: 'committed', ...result };
      }

      case 'ai-end':
        advanceTurn(state);
        return { type: 'turn-start' };

      default:
        return null;
    }
  }

  return {
    AI_TIMINGS,
    createGame,
    beginTurn,
    rollUnheld,
    toggleHold,
    selectCategory,
    previewSelection,
    commitSelected,
    allHeld,
    canRoll,
    playerTotal,
    secondaryPlayerIndex,
    autoScrollCategory,
    suggestedCategory,
    tickAI,
    setPaused,
    shouldCelebrate,
  };
});
