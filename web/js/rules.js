(function (root, factory) {
  if (typeof module === 'object' && module.exports) module.exports = factory();
  else root.KIniffelRules = factory();
})(typeof globalThis !== 'undefined' ? globalThis : this, function () {
  const CAT = {
    EINSER: 0,
    ZWEIER: 1,
    DREIER: 2,
    VIERER: 3,
    FUENFER: 4,
    SECHSER: 5,
    DREIERPASCH: 6,
    VIERERPASCH: 7,
    FULL_HOUSE: 8,
    KLEINE_STRASSE: 9,
    GROSSE_STRASSE: 10,
    KNIFFEL: 11,
    CHANCE: 12,
  };

  const ALL = [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12];
  const UPPER = [0, 1, 2, 3, 4, 5];
  const LOWER = [6, 7, 8, 9, 10, 11, 12];
  const KNIFFEL_BONUS_POINTS = 100;
  const UPPER_BONUS_THRESHOLD = 63;
  const UPPER_BONUS_POINTS = 35;

  const META = [
    { key: 'einser', labelKey: 'cat_einser', hintKey: '', upper: true, face: 1, par: 3 },
    { key: 'zweier', labelKey: 'cat_zweier', hintKey: '', upper: true, face: 2, par: 6 },
    { key: 'dreier', labelKey: 'cat_dreier', hintKey: '', upper: true, face: 3, par: 9 },
    { key: 'vierer', labelKey: 'cat_vierer', hintKey: '', upper: true, face: 4, par: 12 },
    { key: 'fuenfer', labelKey: 'cat_fuenfer', hintKey: '', upper: true, face: 5, par: 15 },
    { key: 'sechser', labelKey: 'cat_sechser', hintKey: '', upper: true, face: 6, par: 18 },
    { key: 'dreierpasch', labelKey: 'cat_dreierpasch', hintKey: 'hint_all_dice', upper: false, face: null, par: null },
    { key: 'viererpasch', labelKey: 'cat_viererpasch', hintKey: 'hint_all_dice', upper: false, face: null, par: null },
    { key: 'full_house', labelKey: 'cat_full_house', hintKey: 'hint_25', upper: false, face: null, par: null },
    { key: 'kleine_strasse', labelKey: 'cat_kleine_strasse', hintKey: 'hint_30', upper: false, face: null, par: null },
    { key: 'grosse_strasse', labelKey: 'cat_grosse_strasse', hintKey: 'hint_40', upper: false, face: null, par: null },
    { key: 'kniffel', labelKey: 'cat_kniffel', hintKey: 'hint_50', upper: false, face: null, par: null },
    { key: 'chance', labelKey: 'cat_chance', hintKey: 'hint_all_dice', upper: false, face: null, par: null },
  ];

  function meta(cat) {
    return META[cat];
  }

  function createCard() {
    return { scores: Array(13).fill(null) };
  }

  function diceCounts(dice) {
    const counts = [0, 0, 0, 0, 0, 0];
    for (const die of dice) {
      if (Number.isInteger(die) && die >= 1 && die <= 6) counts[die - 1] += 1;
    }
    return counts;
  }

  function isKniffel(dice) {
    return dice.length === 5 && dice.every((die) => die === dice[0]);
  }

  function isFullHouse(dice) {
    const counts = diceCounts(dice);
    return counts.includes(3) && counts.includes(2);
  }

  function scoreCategory(dice, cat, kniffelAlreadyScored50 = false) {
    const counts = diceCounts(dice);
    const maxCount = Math.max(...counts);
    const sum = dice.reduce((acc, die) => acc + (die >= 1 && die <= 6 ? die : 0), 0);
    const kniffel = maxCount === 5;
    const joker = kniffel && kniffelAlreadyScored50;

    switch (cat) {
      case CAT.EINSER:
        return counts[0];
      case CAT.ZWEIER:
        return counts[1] * 2;
      case CAT.DREIER:
        return counts[2] * 3;
      case CAT.VIERER:
        return counts[3] * 4;
      case CAT.FUENFER:
        return counts[4] * 5;
      case CAT.SECHSER:
        return counts[5] * 6;
      case CAT.DREIERPASCH:
        return maxCount >= 3 ? sum : 0;
      case CAT.VIERERPASCH:
        return maxCount >= 4 ? sum : 0;
      case CAT.FULL_HOUSE:
        return (counts.includes(3) && counts.includes(2)) || joker ? 25 : 0;
      case CAT.KLEINE_STRASSE: {
        const has = (face) => counts[face - 1] > 0;
        const straight =
          (has(1) && has(2) && has(3) && has(4)) ||
          (has(2) && has(3) && has(4) && has(5)) ||
          (has(3) && has(4) && has(5) && has(6));
        return straight || joker ? 30 : 0;
      }
      case CAT.GROSSE_STRASSE: {
        const has = (face) => counts[face - 1] > 0;
        const straight =
          (has(1) && has(2) && has(3) && has(4) && has(5)) ||
          (has(2) && has(3) && has(4) && has(5) && has(6));
        return straight || joker ? 40 : 0;
      }
      case CAT.KNIFFEL:
        return kniffel ? 50 : 0;
      case CAT.CHANCE:
        return sum;
      default:
        return 0;
    }
  }

  function get(card, cat) {
    return card.scores[cat];
  }

  function isFilled(card, cat) {
    return card.scores[cat] !== null && card.scores[cat] !== undefined;
  }

  function set(card, cat, points) {
    card.scores[cat] = points;
  }

  function kniffelScored50(card) {
    const value = get(card, CAT.KNIFFEL);
    return value !== null && value !== undefined && value >= 50;
  }

  function addExtraKniffel(card) {
    const value = (get(card, CAT.KNIFFEL) || 0) + KNIFFEL_BONUS_POINTS;
    set(card, CAT.KNIFFEL, value);
    return value;
  }

  function kniffelExtraBonus(dice, card) {
    return isKniffel(dice) && kniffelScored50(card) ? KNIFFEL_BONUS_POINTS : 0;
  }

  function upperSum(card) {
    return UPPER.reduce((sum, cat) => sum + (get(card, cat) || 0), 0);
  }

  function upperBonus(card) {
    return upperSum(card) >= UPPER_BONUS_THRESHOLD ? UPPER_BONUS_POINTS : 0;
  }

  function upperTotalWithBonus(card) {
    return upperSum(card) + upperBonus(card);
  }

  function lowerSum(card) {
    return LOWER.reduce((sum, cat) => sum + (get(card, cat) || 0), 0);
  }

  function grandTotal(card) {
    return upperTotalWithBonus(card) + lowerSum(card);
  }

  function upperCategoryParDelta(card, cat) {
    const info = meta(cat);
    if (!info.upper || !isFilled(card, cat)) return null;
    return get(card, cat) - info.par;
  }

  function bonusStatus(card) {
    return UPPER.reduce((sum, cat) => {
      const delta = upperCategoryParDelta(card, cat);
      return sum + (delta === null ? 0 : delta);
    }, 0);
  }

  function previewParDelta(cat, points) {
    const info = meta(cat);
    return info.upper ? points - info.par : null;
  }

  function maxPossibleUpperSum(card) {
    let total = upperSum(card);
    for (const cat of UPPER) {
      if (!isFilled(card, cat)) total += 5 * meta(cat).face;
    }
    return total;
  }

  function bonusReachable(card) {
    return maxPossibleUpperSum(card) >= UPPER_BONUS_THRESHOLD;
  }

  function filledCount(card) {
    return card.scores.filter((value) => value !== null && value !== undefined).length;
  }

  function isComplete(card) {
    return filledCount(card) === 13;
  }

  function enterableValues(card, dice) {
    const joker = kniffelScored50(card);
    return ALL.filter((cat) => !isFilled(card, cat)).map((cat) => ({
      category: cat,
      value: scoreCategory(dice, cat, joker),
    }));
  }

  function maxEnterableValue(card, dice) {
    return enterableValues(card, dice).reduce((max, entry) => Math.max(max, entry.value), 0);
  }

  function bestCategories(card, dice) {
    const enterable = enterableValues(card, dice);
    const max = enterable.reduce((best, entry) => Math.max(best, entry.value), 0);
    if (max === 0) return [];

    const counts = diceCounts(dice);
    const maxCount = Math.max(...counts);
    const kniffel = maxCount === 5;
    const fullHouse = !kniffel && counts.includes(3) && counts.includes(2);
    const kniffelJoker = kniffel && kniffelScored50(card);

    let matchingOpenUpper = null;
    for (let face = 1; face <= 6; face += 1) {
      if (counts[face - 1] >= 3) {
        const upper = face - 1;
        if (!isFilled(card, upper)) {
          matchingOpenUpper = upper;
          break;
        }
      }
    }

    const threeOrFourIdentical = !kniffel && (maxCount === 3 || maxCount === 4);
    if (!fullHouse && (threeOrFourIdentical || kniffelJoker) && matchingOpenUpper !== null) {
      return [matchingOpenUpper];
    }

    let candidates = enterable
      .filter((entry) => entry.value === max)
      .map((entry) => entry.category);

    if (maxCount === 4 && candidates.includes(CAT.VIERERPASCH)) {
      candidates = candidates.filter((cat) => cat !== CAT.DREIERPASCH);
    }

    if (candidates.includes(CAT.CHANCE)) {
      const nothingElseInLower = enterable
        .filter((entry) => !meta(entry.category).upper && entry.category !== CAT.CHANCE)
        .every((entry) => entry.value === 0);
      const upperOnlyBelowPar = enterable
        .filter((entry) => meta(entry.category).upper)
        .every((entry) => previewParDelta(entry.category, entry.value) < 0);
      if (!(nothingElseInLower && upperOnlyBelowPar)) {
        candidates = candidates.filter((cat) => cat !== CAT.CHANCE);
      }
    }

    return candidates;
  }

  return {
    CAT,
    ALL,
    UPPER,
    LOWER,
    KNIFFEL_BONUS_POINTS,
    UPPER_BONUS_THRESHOLD,
    UPPER_BONUS_POINTS,
    meta,
    createCard,
    scoreCategory,
    diceCounts,
    isKniffel,
    isFullHouse,
    kniffelExtraBonus,
    get,
    isFilled,
    set,
    kniffelScored50,
    addExtraKniffel,
    upperSum,
    upperBonus,
    upperTotalWithBonus,
    lowerSum,
    grandTotal,
    upperCategoryParDelta,
    bonusStatus,
    previewParDelta,
    maxPossibleUpperSum,
    bonusReachable,
    filledCount,
    isComplete,
    enterableValues,
    maxEnterableValue,
    bestCategories,
  };
});
