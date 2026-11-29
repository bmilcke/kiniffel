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

    // --- Rules from `KI.md` (computer-player guidance) ---

    // KI.md rule 4: don't destroy a Full House while it is still available. A full house can
    // only stay or improve to Kniffel by rerolling; since it already scores 25, secure it now.
    if is_full_house(dice) && !card.is_filled(Category::FullHouse) {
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
    let straights_needed = kleine_open || grosse_open; // "wenn noch Straßen benötigt werden"

    // KI.md rule 3: don't break an already-complete small straight (kleine Straße) while it is
    // still needed — kleine itself still open, or große Straße still open. Hold exactly the four
    // straight dice; reroll the extra die (keeps kleine safe, can still upgrade to große).
    if straights_needed {
        if let Some(kmask) = kleine_straight_mask(dice) {
            return AiRollDecision::Reroll(mask_to_flags(kmask));
        }
    }

    // KI.md rule 1 exception: three ascending dice (e.g. 3,4,5) are better than two identicals
    // when a straight is still needed. Requires no triple+ (three identicals are not two).
    let max_dup = counts[1..=6].iter().copied().max().unwrap_or(0);
    if straights_needed && max_dup <= 2 {
        if let Some(run_mask) = best_ascending_run(dice, 3) {
            return AiRollDecision::Reroll(mask_to_flags(run_mask));
        }
    }

    // KI.md rule 1: with two or more identical dice, hold (lay out) *all* of them.
    let dup_mask = duplicate_mask(dice);
    if dup_mask != 0 {
        return AiRollDecision::Reroll(mask_to_flags(dup_mask));
    }

    // No pairs at all: hold pieces of the nearest straight, drop junk.
    if let Some(smask) = best_straight_hold(dice) {
        return AiRollDecision::Reroll(mask_to_flags(smask));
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

/// Mask of dice that have at least one identical partner (KI.md rule 1: hold two or more equals).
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

/// Hold mask for an already-complete kleine Straße (4 consecutive distinct faces): exactly the
/// four straight dice (one die per face), extras excluded. `None` if no 4-run. Große Straße is
/// handled earlier as an immediate score.
pub fn kleine_straight_mask(dice: [u8; 5]) -> Option<u8> {
    best_ascending_run(dice, 4)
}

/// Longest run of consecutive distinct faces with length >= `min_len`. Returns a mask holding
/// one die per face in the chosen run (preferring the longest run; ties -> higher start face
/// dropped… lowest start kept; never holds duplicate pieces inside the run). `None` if too short.
pub fn best_ascending_run(dice: [u8; 5], min_len: usize) -> Option<u8> {
    let mut has = [false; 8];
    for &d in &dice {
        if (1..=6).contains(&d) {
            has[d as usize] = true;
        }
    }
    // Longest consecutive run of distinct faces.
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
    let run_end = best_start + best_len; // exclusive
    // hold one die per face in [best_start, run_end); keep holding to `min_len` pieces for
    // straight purposes — holding extra duplicate pieces inside the run isn't needed.
    let mut mask = 0u8;
    let mut taken = [false; 8];
    for i in 0..5 {
        let d = dice[i] as usize;
        if d >= best_start && d < run_end && !taken[d] {
            // prefer to keep a die that is NOT a duplicate piece... simply first occurrence
            taken[d] = true;
            mask |= 1 << i;
        }
    }
    Some(mask)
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
        // 4s pair + junk (no straight, no full house): keep exactly the two 4s, reroll the rest.
        match choose_hold_or_score([4, 4, 1, 2, 6], 1, &card) {
            AiRollDecision::Reroll(held) => assert_eq!(held, [true, true, false, false, false]),
            AiRollDecision::ScoreNow(_) => panic!("expected reroll"),
        }
    }

    // ---- KI.md computer-player rules ----

    #[test]
    fn ki_rule1_holds_all_identical_dice() {
        let card = Scorecard::default();
        // Two pairs: hold every identical die, not just one pair.
        match choose_hold_or_score([2, 2, 5, 5, 3], 1, &card) {
            AiRollDecision::Reroll(held) => assert_eq!(held, [true, true, true, true, false]),
            AiRollDecision::ScoreNow(_) => panic!("expected reroll"),
        }
    }

    #[test]
    fn ki_rule1_exception_three_ascending_beats_two_identicals_when_straights_needed() {
        let card = Scorecard::default(); // straights open
        // three ascending (3,4,5) + a pair (1,1): when a straight is still needed, 3-4-5 wins
        // over holding two identicals. (Hand has no kleine Straße / full house itself.)
        match choose_hold_or_score([1, 1, 3, 4, 5], 1, &card) {
            AiRollDecision::Reroll(held) => {
                // hold 3,4,5; drop the pair
                assert!(held[2] && held[3] && held[4], "hold 3-4-5, got {held:?}");
                assert!(!held[0] && !held[1], "drop pair when straight needed");
            }
            AiRollDecision::ScoreNow(_) => panic!("expected reroll"),
        }
        // ... but a triple is not "two identicals": three identicals are kept over a 3-run.
        match choose_hold_or_score([3, 3, 3, 4, 5], 1, &card) {
            AiRollDecision::Reroll(held) => {
                assert!(held[0] && held[1] && held[2], "keep three identicals");
            }
            AiRollDecision::ScoreNow(_) => {}
        }
    }

    #[test]
    fn ki_rule3_dont_break_small_straight_when_needed() {
        let card = Scorecard::default(); // kleine + grosse open
        // kleine Straße already formed + extra: keep the four straight dice, reroll the extra.
        match choose_hold_or_score([1, 2, 3, 4, 4], 1, &card) {
            AiRollDecision::Reroll(held) => {
                let kept: Vec<u8> = (0..5).filter(|&i| held[i]).map(|i| [1, 2, 3, 4, 4][i]).collect();
                assert_eq!(kept.len(), 4, "hold exactly the 4 straight dice, got {held:?}");
                assert!(kept.contains(&1) && kept.contains(&2) && kept.contains(&3) && kept.contains(&4));
            }
            AiRollDecision::ScoreNow(_) => panic!("expected reroll, not break kleine"),
        }
    }

    #[test]
    fn ki_rule4_dont_destroy_full_house_when_available() {
        let card = Scorecard::default(); // Full House open
        match choose_hold_or_score([2, 2, 5, 5, 5], 1, &card) {
            AiRollDecision::ScoreNow(cat) => assert_eq!(cat, Category::FullHouse),
            AiRollDecision::Reroll(held) => panic!("must not reroll away full house, got {held:?}"),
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
