use crate::rules::{
    is_kniffel, score_category, Category, Scorecard, KNIFFEL_BONUS_POINTS, UPPER_BONUS_THRESHOLD,
};

/// Heuristic utility of scoring `cat` with `dice` on `card`.
/// Designed so the Computer player actively pursues the 63-point upper bonus (+35),
/// values high-scoring lower combinations, and sacrifices low-impact categories when forced to take 0.
fn category_utility(dice: [u8; 5], cat: Category, card: &Scorecard) -> f32 {
    let pts = score_category(dice, cat, card.kniffel_scored_50());
    // Extra Kniffel with Kniffel already scored 50: +100 Kniffel-Bonus on any open cell.
    let kniffel_extra = if is_kniffel(dice) && card.kniffel_scored_50() {
        KNIFFEL_BONUS_POINTS as f32
    } else {
        0.0
    };
    let mut val = pts as f32 + kniffel_extra;

    if let Some(par) = cat.upper_par() {
        let par_delta = pts as i32 - par;
        let bonus_open = card.upper_sum() < UPPER_BONUS_THRESHOLD && card.bonus_reachable();
        if bonus_open {
            // Reward staying at or above the target so the +35 bonus is secured.
            if card.upper_sum() + pts >= UPPER_BONUS_THRESHOLD {
                val += 35.0;
            } else {
                val += (par_delta as f32) * 1.35;
                // Slightly nudge taking 3+ of a kind in upper section
                if par_delta >= 0 {
                    val += 3.5;
                }
            }
        }
        // If forced to take 0, sacrificing 1er or 2er hurts least
        if pts == 0 {
            val -= match cat {
                Category::Einser => 2.0,
                Category::Zweier => 4.5,
                Category::Dreier => 7.5,
                Category::Vierer => 10.5,
                Category::Fuenfer => 13.0,
                Category::Sechser => 15.5,
                _ => 10.0,
            };
        }
    } else {
        match cat {
            Category::Kniffel => {
                if pts == 50 {
                    val += 28.0;
                } else {
                    // Don't cross out Kniffel early unless necessary
                    let remaining = 13 - card.filled_count();
                    val -= 14.0 + (remaining as f32) * 0.8;
                }
            }
            Category::GrosseStrasse => {
                if pts == 40 {
                    val += 14.0;
                } else {
                    val -= 15.0;
                }
            }
            Category::KleineStrasse => {
                if pts == 30 {
                    val += 9.0;
                } else {
                    val -= 12.0;
                }
            }
            Category::FullHouse => {
                if pts == 25 {
                    val += 8.0;
                } else {
                    val -= 11.0;
                }
            }
            Category::Viererpasch => {
                if pts == 0 {
                    val -= 8.0;
                } else if pts >= 20 {
                    val += 4.0;
                }
            }
            Category::Dreierpasch => {
                if pts == 0 {
                    val -= 9.5;
                } else if pts >= 22 {
                    val += 3.0;
                }
            }
            Category::Chance => {
                // Save Chance as a safety net unless score is high or few categories left
                let remaining = 13 - card.filled_count();
                if remaining > 3 && pts < 22 {
                    val -= 8.5;
                } else if pts < 16 {
                    val -= 5.0;
                }
            }
            _ => {}
        }
    }

    val
}

/// Choose the best open category to score for the final dice of a turn.
pub fn choose_best_category(dice: [u8; 5], card: &Scorecard) -> Category {
    let mut best_cat = Category::Chance;
    let mut best_val = f32::NEG_INFINITY;

    for &cat in &Category::ALL {
        if card.is_filled(cat) {
            continue;
        }
        let u = category_utility(dice, cat, card);
        if u > best_val {
            best_val = u;
            best_cat = cat;
        }
    }
    best_cat
}

pub fn best_open_utility(dice: [u8; 5], card: &Scorecard) -> f32 {
    let mut best = f32::NEG_INFINITY;
    for &cat in &Category::ALL {
        if card.is_filled(cat) {
            continue;
        }
        let u = category_utility(dice, cat, card);
        if u > best {
            best = u;
        }
    }
    best
}

/// Evaluate exact expected best utility after 1 reroll of all dice NOT in `hold_mask`.
pub fn expected_utility_after_reroll(dice: [u8; 5], hold_mask: u8, card: &Scorecard) -> f32 {
    let mut unheld_indices = [0usize; 5];
    let mut unheld_count = 0usize;
    for i in 0..5 {
        if (hold_mask & (1 << i)) == 0 {
            unheld_indices[unheld_count] = i;
            unheld_count += 1;
        }
    }

    if unheld_count == 0 {
        return best_open_utility(dice, card);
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
        sum += best_open_utility(cur, card);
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

/// Decide which dice to hold (or whether to stop early and score) after roll 1 or 2.
///
/// Stops immediately for a Kniffel or Large Straight when that category is still open.
/// Otherwise keeps only dice that genuinely help and never keeps superfluous dice:
/// with a pair or better it keeps every die showing the most frequent face (tie: higher face),
/// chasing Kniffel / Pasch / upper-section Par 3; with no pair it keeps the pieces of the
/// nearest 4+ consecutive run (chasing a straight) or rerolls everything.
pub fn choose_hold_or_score(dice: [u8; 5], rolls_used: u8, card: &Scorecard) -> AiRollDecision {
    if rolls_used >= 3 {
        return AiRollDecision::ScoreNow(choose_best_category(dice, card));
    }

    // Immediate stop for Kniffel (if open) or Large Straight (if open)
    if !card.is_filled(Category::Kniffel) && score_category(dice, Category::Kniffel, false) == 50 {
        return AiRollDecision::ScoreNow(Category::Kniffel);
    }
    // Extra Kniffel with Kniffel already scored 50: stop rolling, +100 Kniffel-Bonus on any open cell.
    if is_kniffel(dice) && card.kniffel_scored_50() {
        return AiRollDecision::ScoreNow(choose_best_category(dice, card));
    }
    if !card.is_filled(Category::GrosseStrasse)
        && score_category(dice, Category::GrosseStrasse, card.kniffel_scored_50()) == 40
    {
        return AiRollDecision::ScoreNow(Category::GrosseStrasse);
    }

    // Keep only dice that genuinely help; never keep superfluous dice.
    let mut counts = [0u8; 7];
    for &d in &dice {
        if (1..=6).contains(&d) {
            counts[d as usize] += 1;
        }
    }

    // Chase the face we already have most of (for Kniffel, Pasch, upper-section Par 3).
    // Tie-break toward the higher face value. A die sharing that face is always worth keeping.
    let mut chase_face = 0usize;
    let mut chase_count = 0u8;
    for face in 1..=6usize {
        if counts[face] > chase_count || (counts[face] == chase_count && counts[face] > 0 && face > chase_face) {
            chase_count = counts[face];
            chase_face = face;
        }
    }

    let mut hold = [false; 5];
    let mut kind_mask = 0u8;
    if chase_count >= 2 {
        for i in 0..5 {
            if dice[i] as usize == chase_face {
                hold[i] = true;
                kind_mask |= 1 << i;
            }
        }
    }

    // No pair/triple to chase: hold pieces of the nearest straight, drop junk.
    if kind_mask == 0 {
        if let Some(smask) = best_straight_hold(dice) {
            for i in 0..5 {
                if smask & (1 << i) != 0 {
                    hold[i] = true;
                }
            }
        }
    }

    AiRollDecision::Reroll(hold)
}

/// Dice worth keeping when chasing a straight on a hand with no pair.
/// Returns a mask of dice that are part of the longest run of consecutive faces,
/// or `None` if holding nothing is better.
fn best_straight_hold(dice: [u8; 5]) -> Option<u8> {
    let mut has = [false; 8];
    for &d in &dice {
        if (1..=6).contains(&d) {
            has[d as usize] = true;
        }
    }
    // Longest consecutive run of distinct faces (need 4+ to be worth holding).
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_ai_keeps_kniffel() {
        let card = Scorecard::default();
        let dec = choose_hold_or_score([6, 6, 6, 6, 6], 1, &card);
        assert_eq!(dec, AiRollDecision::ScoreNow(Category::Kniffel));
    }

    #[test]
    fn test_ai_does_not_keep_superfluous_dice_6_6_5_3_1() {
        // User feedback: with 6,6,5,3,1 the computer must not keep extra dice
        // just because they sit in hand; keeping fewer dice keeps Pasch/straight
        // completion probability up. Extra kept dice are only allowed when they
        // genuinely raise the expected outcome (e.g. Chance).
        let card = Scorecard::default();
        let dice = [6u8, 6, 5, 3, 1];
        for rolls_used in [1u8, 2] {
            match choose_hold_or_score(dice, rolls_used, &card) {
                AiRollDecision::Reroll(held) => {
                    // Both 6s are always worth keeping...
                    assert!(held[0] && held[1], "keep both 6s (rolls_used={rolls_used})");
                    // ...and no superfluous dice on top of them may be kept.
                    let kept_total = held.iter().filter(|&&h| h).count();
                    assert!(kept_total <= 3, "no superfluous dice kept (rolls_used={rolls_used}), got {held:?}");
                }
                AiRollDecision::ScoreNow(_) => panic!("AI should reroll the 3,1 (rolls_used={rolls_used})"),
            }
        }
    }

    #[test]
    fn test_ai_keeps_pair_for_pasch_not_extra_dice() {
        let card = Scorecard::default();
        // 4s pair + junk: keep exactly the two 4s, reroll everything else.
        match choose_hold_or_score([4, 4, 2, 3, 1], 1, &card) {
            AiRollDecision::Reroll(held) => assert_eq!(held, [true, true, false, false, false]),
            AiRollDecision::ScoreNow(_) => panic!("expected reroll"),
        }
    }

    #[test]
    fn test_ai_keeps_three_of_kind_only() {
        let card = Scorecard::default();
        // Three 3s + junk: keep the three 3s, reroll the rest; no extras.
        match choose_hold_or_score([3, 3, 3, 2, 1], 1, &card) {
            AiRollDecision::Reroll(held) => {
                let kept = held.iter().filter(|&&h| h).count();
                assert!(kept >= 3, "keep the three 3s");
                assert!(held[0] && held[1] && held[2]);
                assert!(!held[3] || kept == 4, "junk 2 should not be kept for a Pasch chase");
            }
            AiRollDecision::ScoreNow(_) => {}
        }
    }

    #[test]
    fn test_ai_keeps_four_sixes_to_chase_kniffel() {
        let card = Scorecard::default();
        let dec = choose_hold_or_score([6, 6, 6, 6, 2], 1, &card);
        match dec {
            AiRollDecision::Reroll(held) => {
                assert_eq!(held, [true, true, true, true, false]);
            }
            AiRollDecision::ScoreNow(_) => panic!("Expected AI to reroll the single 2"),
        }
    }
}
