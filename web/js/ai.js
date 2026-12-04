(function (root, factory) {
  if (typeof module === 'object' && module.exports) module.exports = factory();
  else root.KIniffelAI = factory();
})(typeof globalThis !== 'undefined' ? globalThis : this, function () {
  const Rules = (typeof module === 'object' && module.exports)
    ? require('./rules.js')
    : globalThis.KIniffelRules;

  const BASELINE = {
    kniffel_extra_weight: 100,
    upper_bonus_weight: 17.5,
    upper_par_weight: 0,
    upper_three_weight: 11.484375,
    zero_sacrifice_upper: [4.0, 9.0, 15.0, 21.0, 13.0, 15.5],
    kniffel_scored_bonus: 28.0,
    kniffel_protect_base: 0.0,
    kniffel_protect_per_remaining: 1.8,
    grosse_strasse_bonus: 14.0,
    grosse_strasse_protect: 15.0,
    kleine_strasse_bonus: 0.0,
    kleine_strasse_protect: 12.0,
    full_house_bonus: 0.0,
    full_house_protect: 11.0,
    viererpasch_zero_penalty: 10.0,
    viererpasch_high_bonus: 4.0,
    viererpasch_high_min: 0.0,
    dreierpasch_zero_penalty: 9.5,
    dreierpasch_high_bonus: 0.0,
    dreierpasch_high_min: 22.0,
    chance_protect_remaining_min: 2.25,
    chance_low_threshold: 44.0,
    chance_protect: 11.953125,
    chance_protect_late: 5.0,
    chance_late_threshold: 16.0,
    stop_early_kniffel: true,
    stop_early_grosse_strasse: true,
    stop_early_extra_kniffel: true,
    ki_rule4_protect_fullhouse: true,
    ki_rule3_protect_straight: true,
    ki_rule1_ascending_exception: true,
    ki_rule1_hold_identicals: true,
    no_pair_straight_fallback: true,
    ev_hold_search: true,
    rollout_samples: 0,
  };

  function categoryUtility(dice, cat, card, params = BASELINE) {
    const pts = Rules.scoreCategory(dice, cat, Rules.kniffelScored50(card));
    const kniffelExtra =
      Rules.isKniffel(dice) && Rules.kniffelScored50(card)
        ? params.kniffel_extra_weight
        : 0;
    let value = pts + kniffelExtra;

    const info = Rules.meta(cat);
    if (info.upper) {
      const parDelta = pts - info.par;
      const bonusOpen =
        Rules.upperSum(card) < Rules.UPPER_BONUS_THRESHOLD && Rules.bonusReachable(card);
      if (bonusOpen) {
        if (Rules.upperSum(card) + pts >= Rules.UPPER_BONUS_THRESHOLD) {
          value += params.upper_bonus_weight;
        } else {
          value += parDelta * params.upper_par_weight;
          if (parDelta >= 0) value += params.upper_three_weight;
        }
      }
      if (pts === 0) value -= params.zero_sacrifice_upper[cat];
    } else {
      switch (cat) {
        case Rules.CAT.KNIFFEL:
          if (pts === 50) {
            value += params.kniffel_scored_bonus;
          } else {
            const remaining = 13 - Rules.filledCount(card);
            value -= params.kniffel_protect_base + remaining * params.kniffel_protect_per_remaining;
          }
          break;
        case Rules.CAT.GROSSE_STRASSE:
          value += pts === 40 ? params.grosse_strasse_bonus : -params.grosse_strasse_protect;
          break;
        case Rules.CAT.KLEINE_STRASSE:
          value += pts === 30 ? params.kleine_strasse_bonus : -params.kleine_strasse_protect;
          break;
        case Rules.CAT.FULL_HOUSE:
          value += pts === 25 ? params.full_house_bonus : -params.full_house_protect;
          break;
        case Rules.CAT.VIERERPASCH:
          if (pts === 0) value -= params.viererpasch_zero_penalty;
          else if (pts >= params.viererpasch_high_min) value += params.viererpasch_high_bonus;
          break;
        case Rules.CAT.DREIERPASCH:
          if (pts === 0) value -= params.dreierpasch_zero_penalty;
          else if (pts >= params.dreierpasch_high_min) value += params.dreierpasch_high_bonus;
          break;
        case Rules.CAT.CHANCE: {
          const remaining = 13 - Rules.filledCount(card);
          if (remaining > params.chance_protect_remaining_min && pts < params.chance_low_threshold) {
            value -= params.chance_protect;
          } else if (pts < params.chance_late_threshold) {
            value -= params.chance_protect_late;
          }
          break;
        }
        default:
          break;
      }
    }

    return value;
  }

  function chooseBestCategory(dice, card, params = BASELINE) {
    let bestCat = Rules.CAT.CHANCE;
    let bestValue = -Infinity;
    for (const cat of Rules.ALL) {
      if (Rules.isFilled(card, cat)) continue;
      const utility = categoryUtility(dice, cat, card, params);
      if (utility > bestValue) {
        bestValue = utility;
        bestCat = cat;
      }
    }
    return bestCat;
  }

  function bestOpenUtility(dice, card, params = BASELINE) {
    let best = -Infinity;
    for (const cat of Rules.ALL) {
      if (Rules.isFilled(card, cat)) continue;
      const utility = categoryUtility(dice, cat, card, params);
      if (utility > best) best = utility;
    }
    return best;
  }

  const HAND_COUNT = 252;
  const COUNT_KEY_COUNT = 46656;
  let tablesCache = null;

  function diceCounts6(dice) {
    const counts = [0, 0, 0, 0, 0, 0];
    for (const die of dice) {
      if (Number.isInteger(die) && die >= 1 && die <= 6) counts[die - 1] += 1;
    }
    return counts;
  }

  function countsKey(counts) {
    let key = 0;
    let base = 1;
    for (let i = 0; i < 6; i += 1) {
      key += counts[i] * base;
      base *= 6;
    }
    return key;
  }

  function binomial(n, k) {
    if (k === 0 || k === n) return 1;
    let result = 1;
    for (let i = 1; i <= k; i += 1) result = (result * (n + 1 - i)) / i;
    return result;
  }

  function generateRerollOutcomes() {
    const all = [];
    for (let k = 0; k <= 5; k += 1) {
      const out = [];
      const counts = [0, 0, 0, 0, 0, 0];
      const walk = (face, remaining, probability) => {
        if (face === 6) {
          if (remaining === 0) out.push({ counts: counts.slice(), probability });
          return;
        }
        for (let c = 0; c <= remaining; c += 1) {
          counts[face] = c;
          const p = Math.fround(Math.fround(probability * binomial(remaining, c)) / (6 ** c));
          walk(face + 1, remaining - c, p);
        }
      };
      walk(0, k, 1);
      all.push(out);
    }
    return all;
  }

  function generateHands() {
    const hands = [];
    const dice = [0, 0, 0, 0, 0];
    const walk = (face, pos) => {
      if (pos === 5) {
        hands.push(dice.slice());
        return;
      }
      for (let value = face; value <= 6; value += 1) {
        dice[pos] = value;
        walk(value, pos + 1);
      }
    };
    walk(1, 0);
    return hands;
  }

  function popcount(mask) {
    let count = 0;
    let value = mask;
    while (value) {
      count += value & 1;
      value >>= 1;
    }
    return count;
  }

  function buildTables() {
    const hands = generateHands();
    const indexByCounts = new Int32Array(COUNT_KEY_COUNT).fill(-1);
    for (let i = 0; i < hands.length; i += 1) {
      indexByCounts[countsKey(diceCounts6(hands[i]))] = i;
    }

    const distributions = generateRerollOutcomes();
    const offsets = new Int32Array(HAND_COUNT * 33);
    const outcomeIndices = new Uint16Array(600000);
    const outcomeProbs = new Float32Array(600000);
    let outcomeLength = 0;

    for (let h = 0; h < hands.length; h += 1) {
      const hand = hands[h];
      for (let mask = 0; mask < 32; mask += 1) {
        offsets[h * 33 + mask] = outcomeLength;
        const held = [0, 0, 0, 0, 0, 0];
        for (let i = 0; i < 5; i += 1) {
          if (mask & (1 << i)) held[hand[i] - 1] += 1;
        }
        const k = 5 - held.reduce((sum, value) => sum + value, 0);
        for (const outcome of distributions[k]) {
          const counts = [0, 0, 0, 0, 0, 0];
          for (let face = 0; face < 6; face += 1) {
            counts[face] = held[face] + outcome.counts[face];
          }
          const idx = indexByCounts[countsKey(counts)];
          if (outcomeLength >= outcomeIndices.length) {
            throw new Error('AI outcome table overflow');
          }
          outcomeIndices[outcomeLength] = idx;
          outcomeProbs[outcomeLength] = outcome.probability;
          outcomeLength += 1;
        }
      }
      offsets[h * 33 + 32] = outcomeLength;
    }

    return {
      hands,
      offsets,
      outcomeIndices: outcomeIndices.slice(0, outcomeLength),
      outcomeProbs: outcomeProbs.slice(0, outcomeLength),
    };
  }

  function handTables() {
    if (!tablesCache) tablesCache = buildTables();
    return tablesCache;
  }

  function handIndex(dice) {
    const sorted = dice.slice().sort((a, b) => a - b);
    const table = handTables();
    return table.hands.findIndex((hand) => hand.every((value, i) => value === sorted[i]));
  }

  function expected(tables, hand, mask, values) {
    const start = tables.offsets[hand * 33 + mask];
    const end = tables.offsets[hand * 33 + mask + 1];
    let sum = 0;
    for (let i = start; i < end; i += 1) {
      sum = Math.fround(sum + Math.fround(values[tables.outcomeIndices[i]] * tables.outcomeProbs[i]));
    }
    return sum;
  }

  function bestMask(tables, hand, values) {
    let mask = 0b11111;
    let bestValue = -Infinity;
    for (let candidate = 0; candidate < 32; candidate += 1) {
      const value = expected(tables, hand, candidate, values);
      const moreHeld = popcount(candidate) > popcount(mask);
      if (value > bestValue + 1e-6 || (Math.abs(value - bestValue) <= 1e-6 && moreHeld)) {
        mask = candidate;
        bestValue = value;
      }
    }
    return { mask, value: bestValue };
  }

  function buildV0(card, params) {
    const tables = handTables();
    const values = new Float32Array(HAND_COUNT);
    for (let h = 0; h < HAND_COUNT; h += 1) {
      values[h] = bestOpenUtility(tables.hands[h], card, params);
    }
    return values;
  }

  function buildV1(v0) {
    const tables = handTables();
    const values = new Float32Array(HAND_COUNT);
    for (let h = 0; h < HAND_COUNT; h += 1) {
      values[h] = bestMask(tables, h, v0).value;
    }
    return values;
  }

  function maskToOriginalFlags(mask, sorted, original) {
    const heldCounts = [0, 0, 0, 0, 0, 0, 0];
    for (let i = 0; i < 5; i += 1) {
      if (mask & (1 << i)) heldCounts[sorted[i]] += 1;
    }
    const flags = [false, false, false, false, false];
    for (let i = 0; i < 5; i += 1) {
      const face = original[i];
      if (heldCounts[face] > 0) {
        flags[i] = true;
        heldCounts[face] -= 1;
      }
    }
    return flags;
  }

  function chooseHoldOrScore(dice, rollsUsed, card, params = BASELINE) {
    if (rollsUsed >= 3) {
      return { type: 'score', category: chooseBestCategory(dice, card, params) };
    }

    const sorted = dice.slice().sort((a, b) => a - b);
    const tables = handTables();
    const hand = handIndex(sorted);
    const v0 = buildV0(card, params);
    const values = rollsUsed <= 1 ? buildV1(v0) : v0;
    const { mask } = bestMask(tables, hand, values);
    if (mask === 0b11111) {
      return { type: 'score', category: chooseBestCategory(dice, card, params) };
    }
    return { type: 'reroll', hold: maskToOriginalFlags(mask, sorted, dice) };
  }

  function expectedUtilityAfterReroll(dice, holdMask, card, params = BASELINE) {
    const unheld = [];
    for (let i = 0; i < 5; i += 1) {
      if ((holdMask & (1 << i)) === 0) unheld.push(i);
    }
    if (unheld.length === 0) return bestOpenUtility(dice, card, params);

    const current = dice.slice();
    let total = 0;
    let count = 0;
    const walk = (slot) => {
      if (slot === unheld.length) {
        total += bestOpenUtility(current, card, params);
        count += 1;
        return;
      }
      for (let face = 1; face <= 6; face += 1) {
        current[unheld[slot]] = face;
        walk(slot + 1);
      }
    };
    walk(0);
    return total / count;
  }

  return {
    BASELINE,
    categoryUtility,
    chooseBestCategory,
    bestOpenUtility,
    chooseHoldOrScore,
    expectedUtilityAfterReroll,
  };
});
