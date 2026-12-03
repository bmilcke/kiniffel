//! Computer-player AI for Kniffel.
//!
//! The AI is **parameterised** (`AiParams`): every number that shapes how the
//! computer plays is a tunable weight, plus on/off switches for the individual
//! KI.md / "hold" rules. The hand-written defaults reproduce the original
//! behaviour, but a separate optimiser program (`kniffel-ai`) can search this
//! space empirically in self-play and save a better `ai_optimized.json`.
//!
//! `serde` is used so parameter sets can be read/written as JSON.

use crate::rules::{
    is_kniffel, score_category, Category, Scorecard, KNIFFEL_BONUS_POINTS, UPPER_BONUS_THRESHOLD,
};
use serde::{Deserialize, Serialize};
use std::sync::OnceLock;

/// Upper-section bonus points (+35). Kept as a float for weighting.
pub const UPPER_BONUS_POINTS_F: f32 = 35.0;

/// Tunable weights and switches for the computer player.
///
/// `Default` is the current tuned built-in policy. With `ev_hold_search = false`
/// the legacy KI.md rule cascade is used instead.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct AiParams {
    // ---- scoring-choice weights (category_utility) ----
    /// Weight on the extra-Kniffel +100 bonus when a Kniffel roll can add it.
    pub kniffel_extra_weight: f32,
    /// Bonus added when scoring an upper category secures the +35 upper bonus.
    pub upper_bonus_weight: f32,
    /// Weight per par-point of progress toward the +35 upper bonus (while reachable).
    pub upper_par_weight: f32,
    /// Extra nudge for an upper category at/above par-3 while the bonus is reachable.
    pub upper_three_weight: f32,
    /// Per-category penalty when forced to cross out an upper category with 0
    /// (order Einser..Sechser).
    pub zero_sacrifice_upper: [f32; 6],
    /// Bonus for scoring Kniffel with 50.
    pub kniffel_scored_bonus: f32,
    /// Penalty for crossing out Kniffel with 0: base + per-remaining-category.
    pub kniffel_protect_base: f32,
    pub kniffel_protect_per_remaining: f32,
    /// Große Straße scored bonus / cross-out penalty.
    pub grosse_strasse_bonus: f32,
    pub grosse_strasse_protect: f32,
    /// Kleine Straße scored bonus / cross-out penalty.
    pub kleine_strasse_bonus: f32,
    pub kleine_strasse_protect: f32,
    /// Full House scored bonus / cross-out penalty.
    pub full_house_bonus: f32,
    pub full_house_protect: f32,
    /// Viererpasch cross-out penalty / high-score bonus (>= `viererpasch_high_min`).
    pub viererpasch_zero_penalty: f32,
    pub viererpasch_high_bonus: f32,
    pub viererpasch_high_min: f32,
    /// Dreierpasch cross-out penalty / high-score bonus (>= `dreierpasch_high_min`).
    pub dreierpasch_zero_penalty: f32,
    pub dreierpasch_high_bonus: f32,
    pub dreierpasch_high_min: f32,
    /// Chance safety-net weights.
    pub chance_protect_remaining_min: f32,
    pub chance_low_threshold: f32,
    pub chance_protect: f32,
    pub chance_protect_late: f32,
    pub chance_late_threshold: f32,

    // ---- hold / roll strategy switches & thresholds ----
    /// Stop immediately and score a Kniffel when that category is open.
    pub stop_early_kniffel: bool,
    /// Stop immediately and score Große Straße when that category is open.
    pub stop_early_grosse_strasse: bool,
    /// Score an extra Kniffel immediately when Kniffel is already 50.
    pub stop_early_extra_kniffel: bool,
    /// KI.md rule 4: score an available Full House instead of rerolling it away.
    pub ki_rule4_protect_fullhouse: bool,
    /// KI.md rule 3: don't break a formed kleine Straße while a straight is needed.
    pub ki_rule3_protect_straight: bool,
    /// KI.md rule 1 exception: three ascending dice beat two identicals when a straight is needed.
    pub ki_rule1_ascending_exception: bool,
    /// KI.md rule 1: with two or more identical dice, hold ALL of them.
    pub ki_rule1_hold_identicals: bool,
    /// With no pair, hold pieces of the nearest 4+ run to chase a straight.
    pub no_pair_straight_fallback: bool,
    /// Exact one-turn expected-value search over all hold masks (vs. legacy rules).
    pub ev_hold_search: bool,

    /// Extra rollout/search hint reserved for callers (Monte-Carlo samples). 0 = disabled.
    pub rollout_samples: u32,
}

impl Default for AiParams {
    fn default() -> Self {
        Self::baseline()
    }
}

impl AiParams {
    /// Built-in, benchmark-tuned computer-player settings.
    pub fn baseline() -> Self {
        Self {
            kniffel_extra_weight: KNIFFEL_BONUS_POINTS as f32,
            upper_bonus_weight: 17.5,
            upper_par_weight: 0.0,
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
        }
    }

    /// Names of all numeric (continuous) fields the optimiser may tune.
    pub fn numeric_fields() -> &'static [&'static str] {
        &[
            "kniffel_extra_weight",
            "upper_bonus_weight",
            "upper_par_weight",
            "upper_three_weight",
            "kniffel_scored_bonus",
            "kniffel_protect_base",
            "kniffel_protect_per_remaining",
            "grosse_strasse_bonus",
            "grosse_strasse_protect",
            "kleine_strasse_bonus",
            "kleine_strasse_protect",
            "full_house_bonus",
            "full_house_protect",
            "viererpasch_zero_penalty",
            "viererpasch_high_bonus",
            "viererpasch_high_min",
            "dreierpasch_zero_penalty",
            "dreierpasch_high_bonus",
            "dreierpasch_high_min",
            "chance_protect_remaining_min",
            "chance_low_threshold",
            "chance_protect",
            "chance_protect_late",
            "chance_late_threshold",
        ]
    }

    /// Names of the six per-category zero-sacrifice weights (order Einser..Sechser).
    pub fn zero_sacrifice_fields() -> &'static [&'static str] {
        &[
            "zero_sacrifice_upper.0",
            "zero_sacrifice_upper.1",
            "zero_sacrifice_upper.2",
            "zero_sacrifice_upper.3",
            "zero_sacrifice_upper.4",
            "zero_sacrifice_upper.5",
        ]
    }

    /// Names of all boolean switches (for ablation testing).
    pub fn bool_fields() -> &'static [&'static str] {
        &[
            "stop_early_kniffel",
            "stop_early_grosse_strasse",
            "stop_early_extra_kniffel",
            "ki_rule4_protect_fullhouse",
            "ki_rule3_protect_straight",
            "ki_rule1_ascending_exception",
            "ki_rule1_hold_identicals",
            "no_pair_straight_fallback",
            "ev_hold_search",
        ]
    }

    pub fn get_field(&self, name: &str) -> f32 {
        match name {
            "kniffel_extra_weight" => self.kniffel_extra_weight,
            "upper_bonus_weight" => self.upper_bonus_weight,
            "upper_par_weight" => self.upper_par_weight,
            "upper_three_weight" => self.upper_three_weight,
            "kniffel_scored_bonus" => self.kniffel_scored_bonus,
            "kniffel_protect_base" => self.kniffel_protect_base,
            "kniffel_protect_per_remaining" => self.kniffel_protect_per_remaining,
            "grosse_strasse_bonus" => self.grosse_strasse_bonus,
            "grosse_strasse_protect" => self.grosse_strasse_protect,
            "kleine_strasse_bonus" => self.kleine_strasse_bonus,
            "kleine_strasse_protect" => self.kleine_strasse_protect,
            "full_house_bonus" => self.full_house_bonus,
            "full_house_protect" => self.full_house_protect,
            "viererpasch_zero_penalty" => self.viererpasch_zero_penalty,
            "viererpasch_high_bonus" => self.viererpasch_high_bonus,
            "viererpasch_high_min" => self.viererpasch_high_min,
            "dreierpasch_zero_penalty" => self.dreierpasch_zero_penalty,
            "dreierpasch_high_bonus" => self.dreierpasch_high_bonus,
            "dreierpasch_high_min" => self.dreierpasch_high_min,
            "chance_protect_remaining_min" => self.chance_protect_remaining_min,
            "chance_low_threshold" => self.chance_low_threshold,
            "chance_protect" => self.chance_protect,
            "chance_protect_late" => self.chance_protect_late,
            "chance_late_threshold" => self.chance_late_threshold,
            _ => {
                if let Some(rest) = name.strip_prefix("zero_sacrifice_upper.") {
                    if let Ok(i) = rest.parse::<usize>() {
                        if i < 6 {
                            return self.zero_sacrifice_upper[i];
                        }
                    }
                }
                f32::NAN
            }
        }
    }

    pub fn set_field(&mut self, name: &str, value: f32) {
        match name {
            "kniffel_extra_weight" => self.kniffel_extra_weight = value,
            "upper_bonus_weight" => self.upper_bonus_weight = value,
            "upper_par_weight" => self.upper_par_weight = value,
            "upper_three_weight" => self.upper_three_weight = value,
            "kniffel_scored_bonus" => self.kniffel_scored_bonus = value,
            "kniffel_protect_base" => self.kniffel_protect_base = value,
            "kniffel_protect_per_remaining" => self.kniffel_protect_per_remaining = value,
            "grosse_strasse_bonus" => self.grosse_strasse_bonus = value,
            "grosse_strasse_protect" => self.grosse_strasse_protect = value,
            "kleine_strasse_bonus" => self.kleine_strasse_bonus = value,
            "kleine_strasse_protect" => self.kleine_strasse_protect = value,
            "full_house_bonus" => self.full_house_bonus = value,
            "full_house_protect" => self.full_house_protect = value,
            "viererpasch_zero_penalty" => self.viererpasch_zero_penalty = value,
            "viererpasch_high_bonus" => self.viererpasch_high_bonus = value,
            "viererpasch_high_min" => self.viererpasch_high_min = value,
            "dreierpasch_zero_penalty" => self.dreierpasch_zero_penalty = value,
            "dreierpasch_high_bonus" => self.dreierpasch_high_bonus = value,
            "dreierpasch_high_min" => self.dreierpasch_high_min = value,
            "chance_protect_remaining_min" => self.chance_protect_remaining_min = value,
            "chance_low_threshold" => self.chance_low_threshold = value,
            "chance_protect" => self.chance_protect = value,
            "chance_protect_late" => self.chance_protect_late = value,
            "chance_late_threshold" => self.chance_late_threshold = value,
            _ => {
                if let Some(rest) = name.strip_prefix("zero_sacrifice_upper.") {
                    if let Ok(i) = rest.parse::<usize>() {
                        if i < 6 {
                            self.zero_sacrifice_upper[i] = value;
                        }
                    }
                }
            }
        }
    }

    pub fn get_bool(&self, name: &str) -> bool {
        match name {
            "stop_early_kniffel" => self.stop_early_kniffel,
            "stop_early_grosse_strasse" => self.stop_early_grosse_strasse,
            "stop_early_extra_kniffel" => self.stop_early_extra_kniffel,
            "ki_rule4_protect_fullhouse" => self.ki_rule4_protect_fullhouse,
            "ki_rule3_protect_straight" => self.ki_rule3_protect_straight,
            "ki_rule1_ascending_exception" => self.ki_rule1_ascending_exception,
            "ki_rule1_hold_identicals" => self.ki_rule1_hold_identicals,
            "no_pair_straight_fallback" => self.no_pair_straight_fallback,
            "ev_hold_search" => self.ev_hold_search,
            _ => false,
        }
    }

    pub fn set_bool(&mut self, name: &str, value: bool) {
        match name {
            "stop_early_kniffel" => self.stop_early_kniffel = value,
            "stop_early_grosse_strasse" => self.stop_early_grosse_strasse = value,
            "stop_early_extra_kniffel" => self.stop_early_extra_kniffel = value,
            "ki_rule4_protect_fullhouse" => self.ki_rule4_protect_fullhouse = value,
            "ki_rule3_protect_straight" => self.ki_rule3_protect_straight = value,
            "ki_rule1_ascending_exception" => self.ki_rule1_ascending_exception = value,
            "ki_rule1_hold_identicals" => self.ki_rule1_hold_identicals = value,
            "no_pair_straight_fallback" => self.no_pair_straight_fallback = value,
            "ev_hold_search" => self.ev_hold_search = value,
            _ => {}
        }
    }
}

/// Heuristic utility of scoring `cat` with `dice` on `card`.
pub fn category_utility(dice: [u8; 5], cat: Category, card: &Scorecard) -> f32 {
    category_utility_p(dice, cat, card, &AiParams::baseline())
}

/// Parameterised version of [`category_utility`].
pub fn category_utility_p(dice: [u8; 5], cat: Category, card: &Scorecard, p: &AiParams) -> f32 {
    let pts = score_category(dice, cat, card.kniffel_scored_50());
    let kniffel_extra = if is_kniffel(dice) && card.kniffel_scored_50() {
        p.kniffel_extra_weight
    } else {
        0.0
    };
    let mut val = pts as f32 + kniffel_extra;

    if let Some(par) = cat.upper_par() {
        let par_delta = pts as i32 - par;
        let bonus_open = card.upper_sum() < UPPER_BONUS_THRESHOLD && card.bonus_reachable();
        if bonus_open {
            if card.upper_sum() + pts >= UPPER_BONUS_THRESHOLD {
                val += p.upper_bonus_weight;
            } else {
                val += (par_delta as f32) * p.upper_par_weight;
                if par_delta >= 0 {
                    val += p.upper_three_weight;
                }
            }
        }
        if pts == 0 {
            let idx = cat.index();
            if idx < 6 {
                val -= p.zero_sacrifice_upper[idx];
            }
        }
    } else {
        match cat {
            Category::Kniffel => {
                if pts == 50 {
                    val += p.kniffel_scored_bonus;
                } else {
                    let remaining = 13 - card.filled_count();
                    val -= p.kniffel_protect_base
                        + (remaining as f32) * p.kniffel_protect_per_remaining;
                }
            }
            Category::GrosseStrasse => {
                if pts == 40 {
                    val += p.grosse_strasse_bonus;
                } else {
                    val -= p.grosse_strasse_protect;
                }
            }
            Category::KleineStrasse => {
                if pts == 30 {
                    val += p.kleine_strasse_bonus;
                } else {
                    val -= p.kleine_strasse_protect;
                }
            }
            Category::FullHouse => {
                if pts == 25 {
                    val += p.full_house_bonus;
                } else {
                    val -= p.full_house_protect;
                }
            }
            Category::Viererpasch => {
                if pts == 0 {
                    val -= p.viererpasch_zero_penalty;
                } else if (pts as f32) >= p.viererpasch_high_min {
                    val += p.viererpasch_high_bonus;
                }
            }
            Category::Dreierpasch => {
                if pts == 0 {
                    val -= p.dreierpasch_zero_penalty;
                } else if (pts as f32) >= p.dreierpasch_high_min {
                    val += p.dreierpasch_high_bonus;
                }
            }
            Category::Chance => {
                let remaining = 13 - card.filled_count();
                if (remaining as f32) > p.chance_protect_remaining_min
                    && (pts as f32) < p.chance_low_threshold
                {
                    val -= p.chance_protect;
                } else if (pts as f32) < p.chance_late_threshold {
                    val -= p.chance_protect_late;
                }
            }
            _ => {}
        }
    }

    val
}

/// Choose the best open category to score for the final dice of a turn (baseline params).
pub fn choose_best_category(dice: [u8; 5], card: &Scorecard) -> Category {
    choose_best_category_p(dice, card, &AiParams::baseline())
}

/// Choose the best open category with explicit params.
pub fn choose_best_category_p(dice: [u8; 5], card: &Scorecard, p: &AiParams) -> Category {
    let mut best_cat = Category::Chance;
    let mut best_val = f32::NEG_INFINITY;
    for &cat in &Category::ALL {
        if card.is_filled(cat) {
            continue;
        }
        let u = category_utility_p(dice, cat, card, p);
        if u > best_val {
            best_val = u;
            best_cat = cat;
        }
    }
    best_cat
}

/// Highest utility among open categories (baseline params).
pub fn best_open_utility(dice: [u8; 5], card: &Scorecard) -> f32 {
    best_open_utility_p(dice, card, &AiParams::baseline())
}

pub fn best_open_utility_p(dice: [u8; 5], card: &Scorecard, p: &AiParams) -> f32 {
    let mut best = f32::NEG_INFINITY;
    for &cat in &Category::ALL {
        if card.is_filled(cat) {
            continue;
        }
        let u = category_utility_p(dice, cat, card, p);
        if u > best {
            best = u;
        }
    }
    best
}

/// Exact expected best utility after one reroll of dice NOT in `hold_mask` (baseline params).
pub fn expected_utility_after_reroll(dice: [u8; 5], hold_mask: u8, card: &Scorecard) -> f32 {
    expected_utility_after_reroll_p(dice, hold_mask, card, &AiParams::baseline())
}

pub fn expected_utility_after_reroll_p(
    dice: [u8; 5],
    hold_mask: u8,
    card: &Scorecard,
    p: &AiParams,
) -> f32 {
    let mut unheld_indices = [0usize; 5];
    let mut unheld_count = 0usize;
    for i in 0..5 {
        if (hold_mask & (1 << i)) == 0 {
            unheld_indices[unheld_count] = i;
            unheld_count += 1;
        }
    }
    if unheld_count == 0 {
        return best_open_utility_p(dice, card, p);
    }
    let mut total_outcomes = 1u32;
    for _ in 0..unheld_count {
        total_outcomes *= 6;
    }
    let mut cur = dice;
    let mut sum = 0.0f32;
    for mut code in 0..total_outcomes {
        for slot in 0..unheld_count {
            cur[unheld_indices[slot]] = ((code % 6) as u8) + 1;
            code /= 6;
        }
        sum += best_open_utility_p(cur, card, p);
    }
    sum / (total_outcomes as f32)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AiRollDecision {
    /// Hold these dice and roll the rest.
    Reroll([bool; 5]),
    /// Hand is already optimal — stop rolling and score this category.
    ScoreNow(Category),
}

fn build_v0(card: &Scorecard, p: &AiParams) -> [f32; HAND_COUNT] {
    let t = hand_tables();
    std::array::from_fn(|i| best_open_utility_p(t.hands[i], card, p))
}

fn build_v1(v0: &[f32; HAND_COUNT]) -> [f32; HAND_COUNT] {
    let t = hand_tables();
    std::array::from_fn(|h| t.best_mask(h, v0).1)
}

fn choose_hold_ev(dice: [u8; 5], rolls_used: u8, card: &Scorecard, p: &AiParams) -> AiRollDecision {
    let t = hand_tables();
    let mut sorted = dice;
    sorted.sort_unstable();
    let hand = t.index(sorted);
    let v0 = build_v0(card, p);
    let values = if rolls_used <= 1 { build_v1(&v0) } else { v0 };
    let (mask, _) = t.best_mask(hand, &values);
    if mask == 0b11111 {
        AiRollDecision::ScoreNow(choose_best_category_p(dice, card, p))
    } else {
        AiRollDecision::Reroll(mask_to_original_flags(mask, sorted, dice))
    }
}

/// Decide which dice to hold (or whether to stop early and score), baseline params.
pub fn choose_hold_or_score(dice: [u8; 5], rolls_used: u8, card: &Scorecard) -> AiRollDecision {
    choose_hold_or_score_p(dice, rolls_used, card, &AiParams::baseline())
}

/// Parameterised version of [`choose_hold_or_score`].
pub fn choose_hold_or_score_p(
    dice: [u8; 5],
    rolls_used: u8,
    card: &Scorecard,
    p: &AiParams,
) -> AiRollDecision {
    if rolls_used >= 3 {
        return AiRollDecision::ScoreNow(choose_best_category_p(dice, card, p));
    }

    if p.ev_hold_search {
        return choose_hold_ev(dice, rolls_used, card, p);
    }

    let kniffel = is_kniffel(dice);

    // Immediate stop for Kniffel (if open).
    if p.stop_early_kniffel
        && !card.is_filled(Category::Kniffel)
        && score_category(dice, Category::Kniffel, false) == 50
    {
        return AiRollDecision::ScoreNow(Category::Kniffel);
    }
    // Extra Kniffel with Kniffel already scored 50: stop rolling, +100 on any open cell.
    if p.stop_early_extra_kniffel && kniffel && card.kniffel_scored_50() {
        return AiRollDecision::ScoreNow(choose_best_category_p(dice, card, p));
    }
    // Immediate stop for Große Straße (if open).
    if p.stop_early_grosse_strasse
        && !card.is_filled(Category::GrosseStrasse)
        && score_category(dice, Category::GrosseStrasse, card.kniffel_scored_50()) == 40
    {
        return AiRollDecision::ScoreNow(Category::GrosseStrasse);
    }

    // KI.md rule 4: don't destroy an available Full House.
    if p.ki_rule4_protect_fullhouse && is_full_house(dice) && !card.is_filled(Category::FullHouse) {
        return AiRollDecision::ScoreNow(Category::FullHouse);
    }

    let mut counts = [0u8; 7];
    for &d in &dice {
        if (1..=6).contains(&d) {
            counts[d as usize] += 1;
        }
    }

    let kleine_open = !card.is_filled(Category::KleineStrasse);
    let grosse_open = !card.is_filled(Category::GrosseStrasse);
    let straights_needed = kleine_open || grosse_open;

    // KI.md rule 3: don't break an already-complete small straight while a straight is needed.
    if p.ki_rule3_protect_straight && straights_needed {
        if let Some(kmask) = kleine_straight_mask(dice) {
            return AiRollDecision::Reroll(mask_to_flags(kmask));
        }
    }

    // KI.md rule 1 exception: three ascending dice beat two identicals when a straight is needed.
    let max_dup = counts[1..=6].iter().copied().max().unwrap_or(0);
    if p.ki_rule1_ascending_exception && straights_needed && max_dup <= 2 {
        if let Some(run_mask) = best_ascending_run(dice, 3) {
            return AiRollDecision::Reroll(mask_to_flags(run_mask));
        }
    }

    // KI.md rule 1: with two or more identical dice, hold (lay out) *all* of them.
    if p.ki_rule1_hold_identicals {
        let dup_mask = duplicate_mask(dice);
        if dup_mask != 0 {
            return AiRollDecision::Reroll(mask_to_flags(dup_mask));
        }
    }

    // No pairs at all: hold pieces of the nearest straight, drop junk.
    if p.no_pair_straight_fallback {
        if let Some(smask) = best_straight_hold(dice) {
            return AiRollDecision::Reroll(mask_to_flags(smask));
        }
    }

    AiRollDecision::Reroll([false; 5])
}

/// Is the hand a Full House (3 of one face + 2 of another distinct face)? A Kniffel is not.
pub fn is_full_house(dice: [u8; 5]) -> bool {
    let mut counts = [0u8; 7];
    for &d in &dice {
        if (1..=6).contains(&d) {
            counts[d as usize] += 1;
        }
    }
    let mut has3 = false;
    let mut has2 = false;
    for face in 1..=6usize {
        if counts[face] == 3 {
            has3 = true;
        }
        if counts[face] == 2 {
            has2 = true;
        }
    }
    has3 && has2
}

fn mask_to_flags(mask: u8) -> [bool; 5] {
    let mut flags = [false; 5];
    for i in 0..5 {
        flags[i] = mask & (1 << i) != 0;
    }
    flags
}

/// The search table indexes sorted dice; translate its hold mask back to the
/// original dice positions. Duplicate faces are interchangeable, so matching
/// by face value is enough.
fn mask_to_original_flags(mask: u8, sorted: [u8; 5], original: [u8; 5]) -> [bool; 5] {
    let mut held_counts = [0u8; 7];
    for i in 0..5 {
        if mask & (1 << i) != 0 {
            held_counts[sorted[i] as usize] += 1;
        }
    }
    let mut flags = [false; 5];
    for i in 0..5 {
        let face = original[i] as usize;
        if held_counts[face] > 0 {
            flags[i] = true;
            held_counts[face] -= 1;
        }
    }
    flags
}

/// Mask of dice that have at least one identical partner (KI.md rule 1).
pub fn duplicate_mask(dice: [u8; 5]) -> u8 {
    let mut counts = [0u8; 7];
    for &d in &dice {
        if (1..=6).contains(&d) {
            counts[d as usize] += 1;
        }
    }
    let mut mask = 0u8;
    for i in 0..5 {
        if (1..=6).contains(&dice[i]) && counts[dice[i] as usize] >= 2 {
            mask |= 1 << i;
        }
    }
    mask
}

/// Hold mask for an already-complete kleine Straße (4 consecutive distinct faces).
pub fn kleine_straight_mask(dice: [u8; 5]) -> Option<u8> {
    best_ascending_run(dice, 4)
}

/// Longest run of consecutive distinct faces with length >= `min_len`.
pub fn best_ascending_run(dice: [u8; 5], min_len: usize) -> Option<u8> {
    let mut has = [false; 8];
    for &d in &dice {
        if (1..=6).contains(&d) {
            has[d as usize] = true;
        }
    }
    let mut best_len = 0usize;
    let mut best_start = 1usize;
    let mut run_len = 0usize;
    let mut run_start = 1usize;
    for face in 1..=7usize {
        if face <= 6 && has[face] {
            if run_len == 0 {
                run_start = face;
            }
            run_len += 1;
            if run_len > best_len {
                best_len = run_len;
                best_start = run_start;
            }
        } else {
            run_len = 0;
        }
    }
    if best_len < min_len {
        return None;
    }
    let run_end = best_start + best_len;
    let mut mask = 0u8;
    let mut taken = [false; 8];
    for i in 0..5 {
        let d = dice[i] as usize;
        if d >= best_start && d < run_end && !taken[d] {
            taken[d] = true;
            mask |= 1 << i;
        }
    }
    Some(mask)
}

fn best_straight_hold(dice: [u8; 5]) -> Option<u8> {
    let mut has = [false; 8];
    for &d in &dice {
        if (1..=6).contains(&d) {
            has[d as usize] = true;
        }
    }
    let mut best_len = 0usize;
    let mut best_start = 1usize;
    let mut run_len = 0usize;
    let mut run_start = 1usize;
    for face in 1..=6usize {
        if has[face] {
            if run_len == 0 {
                run_start = face;
            }
            run_len += 1;
            if run_len > best_len {
                best_len = run_len;
                best_start = run_start;
            }
        } else {
            run_len = 0;
        }
    }
    if best_len < 4 {
        return None;
    }
    let mut mask = 0u8;
    for i in 0..5 {
        let d = dice[i] as usize;
        if d >= best_start && d < best_start + best_len {
            mask |= 1 << i;
        }
    }
    Some(mask)
}

// =========================================================================
// Exact one-turn hold search: 252 dice multisets and reroll transitions.
// =========================================================================

/// Number of distinct unordered five-dice hands (combinations with repetition).
pub const HAND_COUNT: usize = 252;
const COUNT_KEY_COUNT: usize = 46_656;

struct HandTables {
    hands: [[u8; 5]; HAND_COUNT],
    index_by_counts: [u16; COUNT_KEY_COUNT],
    offsets: [[u32; 33]; HAND_COUNT],
    outcomes: Vec<(u16, f32)>,
}

impl HandTables {
    fn index(&self, mut dice: [u8; 5]) -> usize {
        dice.sort_unstable();
        self.index_by_counts[counts_key(&dice_counts6(&dice))] as usize
    }

    fn expected(&self, hand: usize, mask: u8, values: &[f32; HAND_COUNT]) -> f32 {
        let start = self.offsets[hand][mask as usize] as usize;
        let end = self.offsets[hand][mask as usize + 1] as usize;
        self.outcomes[start..end]
            .iter()
            .map(|&(idx, prob)| values[idx as usize] * prob)
            .sum()
    }

    fn best_mask(&self, hand: usize, values: &[f32; HAND_COUNT]) -> (u8, f32) {
        let mut best_mask = 0b11111u8;
        let mut best_value = f32::NEG_INFINITY;
        for mask in 0..32u8 {
            let value = self.expected(hand, mask, values);
            let more_held = mask.count_ones() > best_mask.count_ones();
            if value > best_value + 1e-6 || ((value - best_value).abs() <= 1e-6 && more_held) {
                best_mask = mask;
                best_value = value;
            }
        }
        (best_mask, best_value)
    }
}

fn dice_counts6(dice: &[u8; 5]) -> [u8; 6] {
    let mut c = [0u8; 6];
    for &d in dice {
        if (1..=6).contains(&d) {
            c[(d - 1) as usize] += 1;
        }
    }
    c
}

fn counts_key(counts: &[u8; 6]) -> usize {
    counts
        .iter()
        .enumerate()
        .map(|(i, &c)| (c as usize) * 6usize.pow(i as u32))
        .sum()
}

fn reroll_outcomes() -> &'static [Vec<([u8; 6], f32)>; 6] {
    static DIST: OnceLock<[Vec<([u8; 6], f32)>; 6]> = OnceLock::new();
    DIST.get_or_init(|| {
        std::array::from_fn(|k| {
            let mut out = Vec::new();
            let mut counts = [0u8; 6];
            gen_reroll_outcomes(0, k as u8, 1.0, &mut counts, &mut out);
            out
        })
    })
}

fn gen_reroll_outcomes(
    face: usize,
    remaining: u8,
    prob: f32,
    counts: &mut [u8; 6],
    out: &mut Vec<([u8; 6], f32)>,
) {
    if face == 6 {
        if remaining == 0 {
            out.push((*counts, prob));
        }
        return;
    }
    for c in 0..=remaining {
        counts[face] = c;
        let p = prob * binomial(remaining as usize, c as usize) as f32 / 6f32.powi(c as i32);
        gen_reroll_outcomes(face + 1, remaining - c, p, counts, out);
    }
}

fn binomial(n: usize, k: usize) -> usize {
    if k == 0 || k == n {
        return 1;
    }
    (1..=k).fold(1, |acc, i| acc * (n + 1 - i) / i)
}

fn hand_tables() -> &'static HandTables {
    static TABLES: OnceLock<HandTables> = OnceLock::new();
    TABLES.get_or_init(|| {
        let mut hands = Vec::with_capacity(HAND_COUNT);
        gen_hands(1, 0, &mut [0u8; 5], &mut hands);
        assert_eq!(hands.len(), HAND_COUNT);
        let hands: [[u8; 5]; HAND_COUNT] = hands.try_into().expect("252 hands");

        let mut index_by_counts = [u16::MAX; COUNT_KEY_COUNT];
        for (i, h) in hands.iter().enumerate() {
            index_by_counts[counts_key(&dice_counts6(h))] = i as u16;
        }

        let dist = reroll_outcomes();
        let mut offsets = [[0u32; 33]; HAND_COUNT];
        let mut outcomes = Vec::with_capacity(500_000);
        for (h, hand) in hands.iter().enumerate() {
            for mask in 0..32u8 {
                offsets[h][mask as usize] = outcomes.len() as u32;
                let mut held = [0u8; 6];
                for i in 0..5 {
                    if mask & (1 << i) != 0 {
                        held[(hand[i] - 1) as usize] += 1;
                    }
                }
                let k = 5 - held.iter().sum::<u8>() as usize;
                for (reroll, prob) in &dist[k] {
                    let mut counts = [0u8; 6];
                    for f in 0..6 {
                        counts[f] = held[f] + reroll[f];
                    }
                    let idx = index_by_counts[counts_key(&counts)];
                    outcomes.push((idx, *prob));
                }
            }
            offsets[h][32] = outcomes.len() as u32;
        }

        HandTables {
            hands,
            index_by_counts,
            offsets,
            outcomes,
        }
    })
}

fn gen_hands(face: u8, pos: usize, dice: &mut [u8; 5], out: &mut Vec<[u8; 5]>) {
    if pos == 5 {
        out.push(*dice);
        return;
    }
    for v in face..=6 {
        dice[pos] = v;
        gen_hands(v, pos + 1, dice, out);
    }
}

// =========================================================================
// Headless simulation (no rendering) — used by the `kniffel-ai` optimiser.
// =========================================================================

/// Deterministic PRNG (xorshift64*) for reproducible self-play; no external deps.
#[derive(Debug, Clone)]
pub struct SimRng {
    state: u64,
}

impl SimRng {
    pub fn seeded(seed: u64) -> Self {
        Self { state: seed.max(1) }
    }

    pub fn next_u64(&mut self) -> u64 {
        let mut x = self.state;
        x ^= x >> 12;
        x ^= x << 25;
        x ^= x >> 27;
        self.state = x;
        x.wrapping_mul(0x2545_F491_4F6C_DD1D)
    }

    pub fn die(&mut self) -> u8 {
        ((self.next_u64() % 6) as u8) + 1
    }
}

fn roll_all(rng: &mut SimRng) -> [u8; 5] {
    let mut d = [0u8; 5];
    for x in d.iter_mut() {
        *x = rng.die();
    }
    d
}

fn reroll_unheld(dice: &mut [u8; 5], hold: [bool; 5], rng: &mut SimRng) {
    for i in 0..5 {
        if !hold[i] {
            dice[i] = rng.die();
        }
    }
}

/// Commit `cat` on `card` for `dice`, including Kniffel-Joker and the extra-Kniffel
/// +100 that is recorded in the Kniffel row.
pub fn commit_score_headless(card: &mut Scorecard, dice: [u8; 5], cat: Category) {
    let kniffel50 = card.kniffel_scored_50();
    let pts = score_category(dice, cat, kniffel50);
    let extra = crate::rules::kniffel_extra_bonus(dice, card);
    card.set(cat, pts);
    if extra > 0 {
        card.add_extra_kniffel();
    }
}

/// Play one full computer turn on `card` (up to 3 rolls, then score one open category).
pub fn play_turn_headless(card: &mut Scorecard, p: &AiParams, rng: &mut SimRng) {
    let mut dice = roll_all(rng);
    let mut rolls_used: u8 = 1;
    loop {
        match choose_hold_or_score_p(dice, rolls_used, card, p) {
            AiRollDecision::ScoreNow(cat) => {
                commit_score_headless(card, dice, cat);
                return;
            }
            AiRollDecision::Reroll(hold) => {
                if rolls_used >= 3 {
                    let cat = choose_best_category_p(dice, card, p);
                    commit_score_headless(card, dice, cat);
                    return;
                }
                let any_unheld = hold.iter().any(|&h| !h);
                if any_unheld {
                    reroll_unheld(&mut dice, hold, rng);
                    rolls_used += 1;
                } else {
                    let cat = choose_best_category_p(dice, card, p);
                    commit_score_headless(card, dice, cat);
                    return;
                }
            }
        }
    }
}

/// Play a full solo Kniffel game (13 rounds) and return the grand total.
pub fn simulate_game(p: &AiParams, rng: &mut SimRng) -> u32 {
    let mut card = Scorecard::default();
    for _ in 0..13 {
        play_turn_headless(&mut card, p, rng);
    }
    card.grand_total()
}

/// Seeds used for reproducible, comparable evaluation (common random numbers).
pub fn eval_seeds(base_seed: u64, games: usize) -> Vec<u64> {
    (0..games as u64)
        .map(|i| {
            base_seed
                .wrapping_add(i.wrapping_mul(0x9E37_79B9_7F4A_7C15))
                .max(1)
        })
        .collect()
}

/// Mean solo total score over `games` reproducible games.
pub fn evaluate_score(p: &AiParams, games: usize, base_seed: u64) -> f64 {
    let seeds = eval_seeds(base_seed, games);
    let mut total = 0u64;
    for s in seeds {
        let mut rng = SimRng::seeded(s);
        total += simulate_game(p, &mut rng) as u64;
    }
    total as f64 / games.max(1) as f64
}

/// Paired winrate of `candidate` vs `opponent` over `games` reproducible games.
/// Returns (winrate in 0..1 counting ties as 0.5, mean score margin).
pub fn evaluate_versus(
    candidate: &AiParams,
    opponent: &AiParams,
    games: usize,
    base_seed: u64,
) -> (f64, f64) {
    let seeds = eval_seeds(base_seed, games);
    let mut wins = 0.0f64;
    let mut margin = 0.0f64;
    for s in seeds {
        let a = simulate_game(candidate, &mut SimRng::seeded(s));
        let b = simulate_game(opponent, &mut SimRng::seeded(s));
        margin += (a as f64) - (b as f64);
        if a > b {
            wins += 1.0;
        } else if a == b {
            wins += 0.5;
        }
    }
    let g = games.max(1) as f64;
    (wins / g, margin / g)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn legacy_params() -> AiParams {
        let mut p = AiParams::baseline();
        p.ev_hold_search = false;
        p
    }

    #[test]
    fn test_ai_keeps_kniffel() {
        let card = Scorecard::default();
        let dec = choose_hold_or_score([6, 6, 6, 6, 6], 1, &card);
        assert_eq!(dec, AiRollDecision::ScoreNow(Category::Kniffel));
    }

    #[test]
    fn test_ai_does_not_keep_superfluous_dice_6_6_5_3_1() {
        let card = Scorecard::default();
        let dice = [6u8, 6, 5, 3, 1];
        for rolls_used in [1u8, 2] {
            match choose_hold_or_score_p(dice, rolls_used, &card, &legacy_params()) {
                AiRollDecision::Reroll(held) => {
                    assert!(held[0] && held[1], "keep both 6s (rolls_used={rolls_used})");
                    let kept_total = held.iter().filter(|&&h| h).count();
                    assert!(
                        kept_total <= 3,
                        "no superfluous dice kept (rolls_used={rolls_used}), got {held:?}"
                    );
                }
                AiRollDecision::ScoreNow(_) => {
                    panic!("AI should reroll the 3,1 (rolls_used={rolls_used})")
                }
            }
        }
    }

    #[test]
    fn test_ai_keeps_pair_for_pasch_not_extra_dice() {
        let card = Scorecard::default();
        match choose_hold_or_score_p([4, 4, 1, 2, 6], 1, &card, &legacy_params()) {
            AiRollDecision::Reroll(held) => assert_eq!(held, [true, true, false, false, false]),
            AiRollDecision::ScoreNow(_) => panic!("expected reroll"),
        }
    }

    #[test]
    fn ki_rule1_holds_all_identical_dice() {
        let card = Scorecard::default();
        match choose_hold_or_score_p([2, 2, 5, 5, 3], 1, &card, &legacy_params()) {
            AiRollDecision::Reroll(held) => assert_eq!(held, [true, true, true, true, false]),
            AiRollDecision::ScoreNow(_) => panic!("expected reroll"),
        }
    }

    #[test]
    fn ki_rule1_exception_three_ascending_beats_two_identicals_when_straights_needed() {
        let card = Scorecard::default();
        match choose_hold_or_score_p([1, 1, 3, 4, 5], 1, &card, &legacy_params()) {
            AiRollDecision::Reroll(held) => {
                assert!(held[2] && held[3] && held[4], "hold 3-4-5, got {held:?}");
                assert!(!held[0] && !held[1], "drop pair when straight needed");
            }
            AiRollDecision::ScoreNow(_) => panic!("expected reroll"),
        }
        match choose_hold_or_score_p([3, 3, 3, 4, 5], 1, &card, &legacy_params()) {
            AiRollDecision::Reroll(held) => {
                assert!(held[0] && held[1] && held[2], "keep three identicals");
            }
            AiRollDecision::ScoreNow(_) => {}
        }
    }

    #[test]
    fn ki_rule3_dont_break_small_straight_when_needed() {
        let card = Scorecard::default();
        match choose_hold_or_score_p([1, 2, 3, 4, 4], 1, &card, &legacy_params()) {
            AiRollDecision::Reroll(held) => {
                let kept: Vec<u8> = (0..5)
                    .filter(|&i| held[i])
                    .map(|i| [1, 2, 3, 4, 4][i])
                    .collect();
                assert_eq!(
                    kept.len(),
                    4,
                    "hold exactly the 4 straight dice, got {held:?}"
                );
                assert!(
                    kept.contains(&1)
                        && kept.contains(&2)
                        && kept.contains(&3)
                        && kept.contains(&4)
                );
            }
            AiRollDecision::ScoreNow(_) => panic!("expected reroll, not break kleine"),
        }
    }

    #[test]
    fn ki_rule4_dont_destroy_full_house_when_available() {
        let card = Scorecard::default();
        match choose_hold_or_score_p([2, 2, 5, 5, 5], 1, &card, &legacy_params()) {
            AiRollDecision::ScoreNow(cat) => assert_eq!(cat, Category::FullHouse),
            AiRollDecision::Reroll(held) => panic!("must not reroll away full house, got {held:?}"),
        }
    }

    #[test]
    fn test_ai_keeps_three_of_kind_only() {
        let card = Scorecard::default();
        match choose_hold_or_score_p([3, 3, 3, 2, 1], 1, &card, &legacy_params()) {
            AiRollDecision::Reroll(held) => {
                let kept = held.iter().filter(|&&h| h).count();
                assert!(kept >= 3, "keep the three 3s");
                assert!(held[0] && held[1] && held[2]);
                assert!(
                    !held[3] || kept == 4,
                    "junk 2 should not be kept for a Pasch chase"
                );
            }
            AiRollDecision::ScoreNow(_) => {}
        }
    }

    #[test]
    fn test_ai_keeps_four_sixes_to_chase_kniffel() {
        let card = Scorecard::default();
        let dec = choose_hold_or_score([6, 6, 6, 6, 2], 1, &card);
        match dec {
            AiRollDecision::Reroll(held) => assert_eq!(held, [true, true, true, true, false]),
            AiRollDecision::ScoreNow(_) => panic!("Expected AI to reroll the single 2"),
        }
    }

    #[test]
    fn test_param_serialization_roundtrip() {
        let p = AiParams::baseline();
        let s = serde_json::to_string(&p).unwrap();
        let back: AiParams = serde_json::from_str(&s).unwrap();
        assert_eq!(p, back);
    }

    #[test]
    fn test_param_toggle_off_changes_behavior() {
        let dice = [1, 1, 3, 4, 5];
        let card = Scorecard::default();
        let on = legacy_params();
        let mut off = legacy_params();
        off.ki_rule1_ascending_exception = false;
        let on = choose_hold_or_score_p(dice, 1, &card, &on);
        let off = choose_hold_or_score_p(dice, 1, &card, &off);
        assert_ne!(
            on, off,
            "disabling the ascending exception should change hold choice"
        );
    }

    #[test]
    fn test_simulate_game_is_reproducible_and_plausible() {
        let p = AiParams::baseline();
        let a = simulate_game(&p, &mut SimRng::seeded(123));
        let b = simulate_game(&p, &mut SimRng::seeded(123));
        assert_eq!(a, b, "same seed -> same score");
        assert!(a > 0 && a < 1000, "plausible total {a}");
    }

    #[test]
    fn test_evaluate_versus_self_is_even() {
        let p = AiParams::baseline();
        let (win, margin) = evaluate_versus(&p, &p, 16, 999);
        assert!((win - 0.5).abs() < 1e-9, "self vs self ties, got {win}");
        assert!(margin.abs() < 1e-9, "self vs self margin 0, got {margin}");
    }

    #[test]
    fn test_get_set_field() {
        let mut p = AiParams::baseline();
        p.set_field("upper_par_weight", 2.0);
        assert_eq!(p.get_field("upper_par_weight"), 2.0);
        p.set_field("zero_sacrifice_upper.3", 9.9);
        assert_eq!(p.zero_sacrifice_upper[3], 9.9);
        assert!(p.get_field("nonexistent").is_nan());
        p.set_bool("ki_rule1_hold_identicals", false);
        assert!(!p.ki_rule1_hold_identicals);
    }

    #[test]
    fn hand_table_contains_all_252_sorted_hands() {
        let t = hand_tables();
        assert_eq!(t.hands.len(), HAND_COUNT);
        for h in &t.hands {
            assert!(h.windows(2).all(|w| w[0] <= w[1]), "hand not sorted: {h:?}");
        }
    }

    #[test]
    fn hand_index_roundtrips_for_every_hand() {
        let t = hand_tables();
        for (i, h) in t.hands.iter().enumerate() {
            assert_eq!(t.index(*h), i, "wrong index for {h:?}");
        }
    }

    #[test]
    fn reroll_outcome_probabilities_sum_to_one() {
        let dist = reroll_outcomes();
        let expected_counts = [1usize, 6, 21, 56, 126, 252];
        for k in 0..=5 {
            assert_eq!(
                dist[k].len(),
                expected_counts[k],
                "wrong multiset count for k={k}"
            );
            let sum: f32 = dist[k].iter().map(|(_, p)| *p).sum();
            assert!(
                (sum - 1.0).abs() < 1e-4,
                "probabilities for k={k} sum to {sum}"
            );
        }
    }

    #[test]
    fn holding_all_dice_returns_the_hand_value() {
        let t = hand_tables();
        let values = [1.25f32; HAND_COUNT];
        for h in 0..HAND_COUNT {
            assert!((t.expected(h, 0b11111, &values) - 1.25).abs() < 1e-6);
        }
    }

    #[test]
    fn ev_hold_search_is_on_by_default_and_survives_old_json() {
        assert!(AiParams::baseline().ev_hold_search);
        let old: AiParams = serde_json::from_str(r#"{"upper_par_weight":1.0}"#).unwrap();
        assert!(old.ev_hold_search);
    }

    #[test]
    fn ev_does_not_hold_dead_pair() {
        let mut card = Scorecard::default();
        for c in Category::ALL {
            if c != Category::Einser {
                card.set(c, 0);
            }
        }
        let p = AiParams::baseline();
        match choose_hold_or_score_p([6, 6, 5, 3, 1], 1, &card, &p) {
            AiRollDecision::Reroll(held) => {
                assert!(
                    !held[0] && !held[1],
                    "dead 6-pair must not be held: {held:?}"
                );
            }
            AiRollDecision::ScoreNow(cat) => panic!("expected a reroll, scored {cat:?}"),
        }
    }

    #[test]
    fn legacy_rules_still_hold_the_dead_pair_when_ev_is_off() {
        let mut card = Scorecard::default();
        for c in Category::ALL {
            if c != Category::Einser {
                card.set(c, 0);
            }
        }
        let mut p = AiParams::baseline();
        p.ev_hold_search = false;
        match choose_hold_or_score_p([6, 6, 5, 3, 1], 1, &card, &p) {
            AiRollDecision::Reroll(held) => {
                assert!(held[0] && held[1], "legacy pair hold expected")
            }
            AiRollDecision::ScoreNow(cat) => panic!("legacy path unexpectedly scored {cat:?}"),
        }
    }

    #[test]
    fn ev_scores_a_kniffel_immediately() {
        let p = AiParams::baseline();
        assert_eq!(
            choose_hold_or_score_p([6, 6, 6, 6, 6], 1, &Scorecard::default(), &p),
            AiRollDecision::ScoreNow(Category::Kniffel)
        );
    }

    #[test]
    fn ev_is_deterministic() {
        let card = Scorecard::default();
        let p = AiParams::baseline();
        let a = choose_hold_or_score_p([2, 2, 5, 5, 3], 1, &card, &p);
        let b = choose_hold_or_score_p([2, 2, 5, 5, 3], 1, &card, &p);
        assert_eq!(a, b);
    }

    #[test]
    fn ev_handles_a_full_scorecard_without_panicking() {
        let mut card = Scorecard::default();
        for c in Category::ALL {
            card.set(c, 0);
        }
        let _ = choose_hold_or_score_p([1, 2, 3, 4, 5], 1, &card, &AiParams::baseline());
    }

    #[test]
    fn ev_scores_completed_small_straight_instead_of_rerolling() {
        let mut card = Scorecard::default();
        for c in Category::ALL {
            if c != Category::KleineStrasse {
                card.set(c, 0);
            }
        }
        assert_eq!(
            choose_hold_or_score_p([1, 2, 3, 4, 6], 1, &card, &AiParams::baseline()),
            AiRollDecision::ScoreNow(Category::KleineStrasse),
            "a completed small straight must win the tie against a pointless reroll"
        );
    }

    #[test]
    fn ev_chases_an_incomplete_small_straight() {
        let mut card = Scorecard::default();
        for c in Category::ALL {
            if c != Category::KleineStrasse {
                card.set(c, 0);
            }
        }
        match choose_hold_or_score_p([1, 2, 3, 5, 5], 1, &card, &AiParams::baseline()) {
            AiRollDecision::Reroll(held) => {
                let kept: Vec<u8> = (0..5)
                    .filter(|&i| held[i])
                    .map(|i| [1, 2, 3, 5, 5][i])
                    .collect();
                assert!(
                    kept.contains(&1) && kept.contains(&2) && kept.contains(&3),
                    "must keep the 1-2-3 straight pieces, got {kept:?}"
                );
                assert!(
                    kept.len() <= 4,
                    "must reroll at least one die, got {kept:?}"
                );
            }
            AiRollDecision::ScoreNow(cat) => panic!("expected a straight chase, scored {cat:?}"),
        }
    }

    fn brute_force_expected(sorted: [u8; 5], mask: u8, values: &[f32; HAND_COUNT]) -> f32 {
        let t = hand_tables();
        let mut unheld = Vec::new();
        let mut total = 1u32;
        for i in 0..5 {
            if mask & (1 << i) == 0 {
                unheld.push(i);
                total *= 6;
            }
        }
        if unheld.is_empty() {
            return values[t.index(sorted)];
        }
        let mut sum = 0.0f32;
        for code in 0..total {
            let mut dice = sorted;
            let mut rest = code;
            for &i in &unheld {
                dice[i] = ((rest % 6) as u8) + 1;
                rest /= 6;
            }
            let idx = t.index(dice);
            sum += values[idx];
        }
        sum / total as f32
    }

    #[test]
    fn duplicate_hand_partial_masks_match_bruteforce() {
        let t = hand_tables();
        let values: [f32; HAND_COUNT] = std::array::from_fn(|i| i as f32);
        for dice in [
            [2, 2, 5, 5, 3],
            [3, 3, 3, 4, 5],
            [6, 6, 6, 6, 6],
            [1, 1, 1, 1, 2],
            [1, 2, 3, 4, 5],
        ] {
            let mut sorted = dice;
            sorted.sort_unstable();
            let hand = t.index(sorted);
            for mask in 0..32u8 {
                let got = t.expected(hand, mask, &values);
                let want = brute_force_expected(sorted, mask, &values);
                assert!(
                    (got - want).abs() < 0.05,
                    "mask {mask:05b} for {sorted:?}: {got} != {want}"
                );
            }
        }
    }
}
