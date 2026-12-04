(function (root, factory) {
  if (typeof module === 'object' && module.exports) module.exports = factory();
  else root.KIniffelAI = factory();
})(typeof globalThis !== 'undefined' ? globalThis : this, function () {
  const Rules = (typeof module === 'object' && module.exports)
    ? require('./rules.js')
    : root.KIniffelRules;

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

  return { BASELINE, categoryUtility, chooseBestCategory, bestOpenUtility };
});
