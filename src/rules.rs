#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Category {
    Einser = 0,
    Zweier = 1,
    Dreier = 2,
    Vierer = 3,
    Fuenfer = 4,
    Sechser = 5,
    Dreierpasch = 6,
    Viererpasch = 7,
    FullHouse = 8,
    KleineStrasse = 9,
    GrosseStrasse = 10,
    Kniffel = 11,
    Chance = 12,
}

impl Category {
    pub const ALL: [Category; 13] = [
        Category::Einser,
        Category::Zweier,
        Category::Dreier,
        Category::Vierer,
        Category::Fuenfer,
        Category::Sechser,
        Category::Dreierpasch,
        Category::Viererpasch,
        Category::FullHouse,
        Category::KleineStrasse,
        Category::GrosseStrasse,
        Category::Kniffel,
        Category::Chance,
    ];

    pub const UPPER: [Category; 6] = [
        Category::Einser,
        Category::Zweier,
        Category::Dreier,
        Category::Vierer,
        Category::Fuenfer,
        Category::Sechser,
    ];

    pub fn index(self) -> usize {
        self as usize
    }

    pub fn is_upper(self) -> bool {
        (self as usize) < 6
    }

    /// Upper category for a die face value `1..=6`.
    pub fn upper_for_face(face: u8) -> Category {
        match face {
            1 => Category::Einser,
            2 => Category::Zweier,
            3 => Category::Dreier,
            4 => Category::Vierer,
            5 => Category::Fuenfer,
            6 => Category::Sechser,
            _ => Category::Chance,
        }
    }

    /// Face value 1..=6 for upper categories.
    pub fn upper_face(self) -> Option<u8> {
        if self.is_upper() {
            Some((self as u8) + 1)
        } else {
            None
        }
    }

    /// Golf Par-3 target for upper categories: 3 * face (3, 6, 9, 12, 15, 18).
    pub fn upper_par(self) -> Option<i32> {
        self.upper_face().map(|f| 3 * (f as i32))
    }

    pub fn label(self, lang: crate::i18n::Lang) -> &'static str {
        crate::i18n::t(lang, self.label_key())
    }

    /// i18n key for this category's name.
    pub fn label_key(self) -> &'static str {
        match self {
            Category::Einser => "cat_einser",
            Category::Zweier => "cat_zweier",
            Category::Dreier => "cat_dreier",
            Category::Vierer => "cat_vierer",
            Category::Fuenfer => "cat_fuenfer",
            Category::Sechser => "cat_sechser",
            Category::Dreierpasch => "cat_dreierpasch",
            Category::Viererpasch => "cat_viererpasch",
            Category::FullHouse => "cat_full_house",
            Category::KleineStrasse => "cat_kleine_strasse",
            Category::GrosseStrasse => "cat_grosse_strasse",
            Category::Kniffel => "cat_kniffel",
            Category::Chance => "cat_chance",
        }
    }

    pub fn short_hint(self, lang: crate::i18n::Lang) -> &'static str {
        match self {
            Category::Einser
            | Category::Zweier
            | Category::Dreier
            | Category::Vierer
            | Category::Fuenfer
            | Category::Sechser => "",
            Category::Dreierpasch | Category::Viererpasch | Category::Chance => {
                crate::i18n::t(lang, "hint_all_dice")
            }
            Category::FullHouse => crate::i18n::t(lang, "hint_25"),
            Category::KleineStrasse => crate::i18n::t(lang, "hint_30"),
            Category::GrosseStrasse => crate::i18n::t(lang, "hint_40"),
            Category::Kniffel => crate::i18n::t(lang, "hint_50"),
        }
    }
}

pub const UPPER_BONUS_THRESHOLD: u32 = 63;
pub const UPPER_BONUS_POINTS: u32 = 35;
/// Official Kniffel rule: once Kniffel is already scored with 50, every further
/// Kniffel rolled adds this many bonus points on top of the cell value.
pub const KNIFFEL_BONUS_POINTS: u32 = 100;

/// True if all five dice show the same face (a "Kniffel").
pub fn is_kniffel(dice: [u8; 5]) -> bool {
    dice[0] >= 1 && dice.iter().all(|&d| d == dice[0])
}

/// All still-free categories for `card` with the value that would be entered for `dice`,
/// in canonical category order. Used both for scoring and for the enterable-row highlighting.
pub fn enterable_values(card: &Scorecard, dice: [u8; 5]) -> Vec<(Category, u32)> {
    let kniffel50 = card.kniffel_scored_50();
    Category::ALL
        .iter()
        .copied()
        .filter(|&c| !card.is_filled(c))
        .map(|c| (c, score_category(dice, c, kniffel50)))
        .collect()
}

/// Which open categories should be marked as "best" (intense green) for the current `dice`.
///
/// Base rule ("Ansonsten nach Punkten"): every open row where a value != 0 can be entered is a
/// candidate; the row(s) with the highest enterable value are marked best. On top of that, the
/// user-requested rules from `Auswahl.md` (applied in this order):
///
/// **A. Oberer Bereich bevorzugt bei drei oder vier gleichen Würfeln**: with three or four
///    identical dice the matching open upper category (`Einser`..`Sechser` for that face) is
///    preferred over any other pick — e.g. 3 Vierer -> `Vierer`, 4 Fünfer -> `Fünfer`.
///    *Ausnahmen:* nothing is forced when the current hand is a **Full House** or a **Kniffel**,
///    and nothing is forced when the matching upper field is already filled; then the normal
///    points order applies. The matching upper contribution is always >= 0 here
///    (`count * face - 3 * face`, count is 3 or 4).
/// **B. Chance only when nothing else is possible**: `Chance` is only kept in the best set if
///    - nothing else in the lower section can score any points (> 0) with the current dice
///      (`nichts anderes im unteren Bereich möglich ist`), and
///    - in the upper section only areas with fewer than three identicals are still possible,
///      i.e. no open upper category can reach its par (`count * face >= 3 * face`; Bonusstatus
///      cannot rise from any open upper field; `oben nur Bereiche mit weniger als drei Gleichen
///      möglich sind`, `also Bonusstatus negativ`).
/// **C. Viererpasch vor Dreierpasch**: with four identical dice, if `Viererpasch` and
///    `Dreierpasch` tie for best, `Dreierpasch` is dropped (`Bei vier gleichen Würfeln geht
///    Vierer Pasch vor Dreier Pasch`).
/// **D. Kniffel-Joker matching upper**: with a fresh Kniffel while Kniffel is already scored 50
///    and the matching upper field is open, that upper field is preferred (official Joker order).
pub fn best_categories(card: &Scorecard, dice: [u8; 5]) -> Vec<Category> {
    let enterable = enterable_values(card, dice);
    let max = enterable.iter().map(|&(_, v)| v).max().unwrap_or(0);
    if max == 0 {
        return Vec::new();
    }
    let counts = dice_counts(dice);
    let max_count = counts.iter().copied().max().unwrap_or(0);
    let is_kniffel = max_count == 5;
    let is_full_house = !is_kniffel && counts.contains(&3) && counts.contains(&2);
    let kniffel_joker = is_kniffel && card.kniffel_scored_50();

    // Matching open upper category for a face with >= 3 dice, if any.
    let matching_open_upper = (1u8..=6).find_map(|face| {
        let idx = (face - 1) as usize;
        if counts[idx] >= 3 {
            let upper = Category::upper_for_face(face);
            if !card.is_filled(upper) {
                return Some(upper);
            }
        }
        None
    });

    // Rule A + D: prefer matching open upper when 3 or 4 identical dice (not Full House,
    // not plain Kniffel — "Ausnahme: Full House und Kniffel"), or a Kniffel-Joker.
    let three_or_four_identical = !is_kniffel && (max_count == 3 || max_count == 4);
    if !is_full_house && (three_or_four_identical || kniffel_joker) {
        if let Some(upper) = matching_open_upper {
            // contribution = count * face - 3 * face >= 0 by construction
            return vec![upper];
        }
    }

    let mut cands: Vec<Category> = enterable
        .iter()
        .filter(|&&(_, v)| v == max)
        .map(|&(c, _)| c)
        .collect();
    // Rule C: with four identical dice, Viererpasch beats Dreierpasch on a tie.
    if max_count == 4 && cands.contains(&Category::Viererpasch) {
        cands.retain(|c| *c != Category::Dreierpasch);
    }

    // Rule B: Chance only when nothing else is possible.
    if cands.contains(&Category::Chance) {
        let nothing_else_in_lower = enterable
            .iter()
            .filter(|&&(c, _)| !c.is_upper() && c != Category::Chance)
            .all(|&(_, v)| v == 0);
        let upper_only_below_par =
            enterable
                .iter()
                .filter(|&&(c, _)| c.is_upper())
                .all(|&(c, v)| {
                    Scorecard::preview_par_delta(c, v)
                        .map(|d| d < 0)
                        .unwrap_or(true)
                });
        if !(nothing_else_in_lower && upper_only_below_par) {
            cands.retain(|c| *c != Category::Chance);
        }
    }

    cands
}

/// Counts of each face `1..=6` among `dice` (index `face - 1`).
pub fn dice_counts(dice: [u8; 5]) -> [u8; 6] {
    let mut counts = [0u8; 6];
    for &d in &dice {
        if (1..=6).contains(&d) {
            counts[(d - 1) as usize] += 1;
        }
    }
    counts
}

/// Highest value that can currently be entered for `dice` on `card` (0 if nothing positive).
pub fn max_enterable_value(card: &Scorecard, dice: [u8; 5]) -> u32 {
    enterable_values(card, dice)
        .iter()
        .map(|&(_, v)| v)
        .max()
        .unwrap_or(0)
}

/// Extra Kniffel-Bonus (+100) when rolling a Kniffel while Kniffel is already scored 50.
pub fn kniffel_extra_bonus(dice: [u8; 5], card: &Scorecard) -> u32 {
    if is_kniffel(dice) && card.kniffel_scored_50() {
        KNIFFEL_BONUS_POINTS
    } else {
        0
    }
}

/// Score a 5-dice roll for a given category.
/// `kniffel_already_scored_50` allows a second Kniffel to act as a Joker for Full House / Straights.
pub fn score_category(dice: [u8; 5], category: Category, kniffel_already_scored_50: bool) -> u32 {
    let mut counts = [0u8; 7];
    let mut sum = 0u32;
    for &d in &dice {
        if (1..=6).contains(&d) {
            counts[d as usize] += 1;
            sum += d as u32;
        }
    }

    let max_count = *counts[1..=6].iter().max().unwrap_or(&0);
    let is_kniffel = max_count == 5;
    let is_joker = is_kniffel && kniffel_already_scored_50;

    match category {
        Category::Einser => (counts[1] as u32) * 1,
        Category::Zweier => (counts[2] as u32) * 2,
        Category::Dreier => (counts[3] as u32) * 3,
        Category::Vierer => (counts[4] as u32) * 4,
        Category::Fuenfer => (counts[5] as u32) * 5,
        Category::Sechser => (counts[6] as u32) * 6,
        Category::Dreierpasch => {
            if max_count >= 3 {
                sum
            } else {
                0
            }
        }
        Category::Viererpasch => {
            if max_count >= 4 {
                sum
            } else {
                0
            }
        }
        Category::FullHouse => {
            let has_three = counts[1..=6].contains(&3);
            let has_two = counts[1..=6].contains(&2);
            if (has_three && has_two) || is_joker {
                25
            } else {
                0
            }
        }
        Category::KleineStrasse => {
            let has = |v: usize| counts[v] > 0;
            let straight = (has(1) && has(2) && has(3) && has(4))
                || (has(2) && has(3) && has(4) && has(5))
                || (has(3) && has(4) && has(5) && has(6));
            if straight || is_joker {
                30
            } else {
                0
            }
        }
        Category::GrosseStrasse => {
            let has = |v: usize| counts[v] > 0;
            let straight = (has(1) && has(2) && has(3) && has(4) && has(5))
                || (has(2) && has(3) && has(4) && has(5) && has(6));
            if straight || is_joker {
                40
            } else {
                0
            }
        }
        Category::Kniffel => {
            if is_kniffel {
                50
            } else {
                0
            }
        }
        Category::Chance => sum,
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PlayerKind {
    Human,
    Computer,
}

#[derive(Debug, Clone)]
pub struct Scorecard {
    pub scores: [Option<u32>; 13],
    /// Number of extra Kniffels scored after Kniffel was already scored 50 (+100 each).
    pub kniffel_bonus_count: u32,
}

impl Default for Scorecard {
    fn default() -> Self {
        Self {
            scores: [None; 13],
            kniffel_bonus_count: 0,
        }
    }
}

impl Scorecard {
    pub fn get(&self, cat: Category) -> Option<u32> {
        self.scores[cat.index()]
    }

    pub fn is_filled(&self, cat: Category) -> bool {
        self.scores[cat.index()].is_some()
    }

    pub fn set(&mut self, cat: Category, points: u32) {
        self.scores[cat.index()] = Some(points);
    }

    pub fn kniffel_scored_50(&self) -> bool {
        self.scores[Category::Kniffel.index()] == Some(50)
    }

    /// Total Kniffel-Bonus points: +100 per extra Kniffel rolled after Kniffel was scored 50.
    pub fn kniffel_bonus_points(&self) -> u32 {
        self.kniffel_bonus_count * KNIFFEL_BONUS_POINTS
    }

    pub fn filled_count(&self) -> usize {
        self.scores.iter().filter(|s| s.is_some()).count()
    }

    pub fn is_complete(&self) -> bool {
        self.filled_count() == 13
    }

    pub fn upper_filled_count(&self) -> usize {
        Category::UPPER
            .iter()
            .filter(|&&c| self.is_filled(c))
            .count()
    }

    pub fn upper_sum(&self) -> u32 {
        Category::UPPER.iter().filter_map(|&c| self.get(c)).sum()
    }

    /// Deviation from the 3 × face target for a single filled upper category: score - 3 * face.
    pub fn upper_category_par_delta(&self, cat: Category) -> Option<i32> {
        let par = cat.upper_par()?;
        let score = self.get(cat)? as i32;
        Some(score - par)
    }

    /// Hypothetical deviation if `points` were scored in upper category `cat`.
    pub fn preview_par_delta(cat: Category, points: u32) -> Option<i32> {
        let par = cat.upper_par()?;
        Some(points as i32 - par)
    }

    /// Total Bonusstatus across all filled upper categories: sum of (score - 3 × face).
    /// Example: 4 Vierer (16, target 12 => +4) + 2 Fuenfer (10, target 15 => -5) => -1.
    pub fn bonus_status(&self) -> i32 {
        Category::UPPER
            .iter()
            .filter_map(|&c| self.upper_category_par_delta(c))
            .sum()
    }

    /// Maximum still-achievable upper sum if every remaining open upper category scores 5 of a kind.
    pub fn max_possible_upper_sum(&self) -> u32 {
        let mut total = self.upper_sum();
        for &cat in &Category::UPPER {
            if !self.is_filled(cat) {
                if let Some(face) = cat.upper_face() {
                    total += 5 * (face as u32);
                }
            }
        }
        total
    }

    pub fn bonus_reachable(&self) -> bool {
        self.max_possible_upper_sum() >= UPPER_BONUS_THRESHOLD
    }

    pub fn upper_bonus(&self) -> u32 {
        if self.upper_sum() >= UPPER_BONUS_THRESHOLD {
            UPPER_BONUS_POINTS
        } else {
            0
        }
    }

    pub fn upper_total_with_bonus(&self) -> u32 {
        self.upper_sum() + self.upper_bonus()
    }

    pub fn lower_sum(&self) -> u32 {
        Category::ALL[6..].iter().filter_map(|&c| self.get(c)).sum()
    }

    pub fn grand_total(&self) -> u32 {
        self.upper_total_with_bonus() + self.lower_sum() + self.kniffel_bonus_points()
    }
}

pub fn format_par_delta(delta: i32) -> String {
    if delta > 0 {
        format!("+{}", delta)
    } else if delta < 0 {
        format!("{}", delta)
    } else {
        "±0".to_string()
    }
}

#[derive(Debug, Clone)]
pub struct Player {
    pub name: String,
    pub kind: PlayerKind,
    pub color_index: usize,
    pub card: Scorecard,
}

impl Player {
    pub fn new(name: String, kind: PlayerKind, color_index: usize) -> Self {
        Self {
            name,
            kind,
            color_index,
            card: Scorecard::default(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_bonusstatus_user_example() {
        let mut card = Scorecard::default();
        // 4 Vieren = 16, Par = 12 => +4
        card.set(
            Category::Vierer,
            score_category([4, 4, 4, 4, 2], Category::Vierer, false),
        );
        assert_eq!(card.get(Category::Vierer), Some(16));
        assert_eq!(card.upper_category_par_delta(Category::Vierer), Some(4));
        assert_eq!(card.bonus_status(), 4);

        // 2 Fuenfen = 10, Par = 15 => -5
        card.set(
            Category::Fuenfer,
            score_category([5, 5, 1, 2, 3], Category::Fuenfer, false),
        );
        assert_eq!(card.get(Category::Fuenfer), Some(10));
        assert_eq!(card.upper_category_par_delta(Category::Fuenfer), Some(-5));

        // Combined Bonusstatus = 4 - 5 = -1
        assert_eq!(card.bonus_status(), -1);
    }

    #[test]
    fn test_upper_bonus_threshold_matches_par_zero() {
        let mut card = Scorecard::default();
        // Exactly 3 of each face => 63 points, Bonusstatus 0, Bonus +35
        card.set(Category::Einser, 3);
        card.set(Category::Zweier, 6);
        card.set(Category::Dreier, 9);
        card.set(Category::Vierer, 12);
        card.set(Category::Fuenfer, 15);
        card.set(Category::Sechser, 18);
        assert_eq!(card.upper_sum(), 63);
        assert_eq!(card.bonus_status(), 0);
        assert_eq!(card.upper_bonus(), 35);
        assert_eq!(card.upper_total_with_bonus(), 98);
    }

    #[test]
    fn test_enterable_values_user_example() {
        // User example: dice 3,5,2,5,4 -> Kleine Straße (30) highest; Fünfer 10, Vierer 4, Dreier 3, Chance 19.
        let card = Scorecard::default();
        let dice = [3u8, 5, 2, 5, 4];
        let ev = enterable_values(&card, dice);
        let get = |c: Category| ev.iter().find(|&&(k, _)| k == c).map(|&(_, v)| v).unwrap();
        assert_eq!(get(Category::KleineStrasse), 30);
        assert_eq!(get(Category::Fuenfer), 10);
        assert_eq!(get(Category::Vierer), 4);
        assert_eq!(get(Category::Dreier), 3);
        assert_eq!(get(Category::Chance), 19);
        assert_eq!(get(Category::Einser), 0);
        assert_eq!(get(Category::Kniffel), 0);
        assert_eq!(max_enterable_value(&card, dice), 30);
        // only enterable nonzero rows count for highlighting; highest = Kleine Straße
        let nonzero: Vec<Category> = ev
            .iter()
            .filter(|&&(_, v)| v != 0)
            .map(|&(c, _)| c)
            .collect();
        assert!(nonzero.contains(&Category::KleineStrasse));
        assert!(nonzero.contains(&Category::Chance));
        assert!(!nonzero.contains(&Category::Einser));
        // already-filled rows are not enterable
        let mut card2 = card.clone();
        card2.set(Category::KleineStrasse, 30);
        let ev2 = enterable_values(&card2, dice);
        assert!(!ev2.iter().any(|&(c, _)| c == Category::KleineStrasse));
        assert_eq!(max_enterable_value(&card2, dice), 19);
    }

    #[test]
    fn test_kniffel_bonus_extra_kniffel() {
        let mut card = Scorecard::default();
        assert_eq!(kniffel_extra_bonus([4, 4, 4, 4, 4], &card), 0); // Kniffel not scored yet
        card.set(Category::Kniffel, 50);
        assert_eq!(
            kniffel_extra_bonus([4, 4, 4, 4, 4], &card),
            KNIFFEL_BONUS_POINTS
        );
        assert_eq!(kniffel_extra_bonus([4, 4, 4, 4, 3], &card), 0);
        // +100 per extra Kniffel accumulates in the total
        card.kniffel_bonus_count = 2;
        assert_eq!(card.kniffel_bonus_points(), 200);
    }

    #[test]
    fn test_best_chance_only_when_nothing_else_possible() {
        // Scenario where Chance would be highest, but another field can still score.
        let card = Scorecard::default();
        // total = 23, Dreierpasch total 23 ties Chance; matching upper is open.
        let dice = [4, 4, 4, 5, 6];
        let best = best_categories(&card, dice);
        assert!(
            !best.contains(&Category::Chance),
            "Chance not best when something else scores"
        );

        // Nothing else scores: every other open category would be 0, only Chance scores.
        // Fill every non-Chance field; leave only Chance open.
        let mut full = Scorecard::default();
        for &c in Category::ALL.iter().filter(|&&c| c != Category::Chance) {
            full.set(c, 0);
        }
        let best = best_categories(&full, [1, 2, 3, 4, 5]);
        assert_eq!(
            best,
            vec![Category::Chance],
            "Chance best when nothing else is possible"
        );
    }

    #[test]
    fn test_best_prefer_upper_over_pasch_when_bonus_nonnegative() {
        let card = Scorecard::default();
        // 4 Vierer + nothing: upper Vierer=16, Viererpasch=16, Chance=16. Prefer Vierer over pasch.
        let dice = [4, 4, 4, 4, 1];
        let best = best_categories(&card, dice);
        assert!(best.contains(&Category::Vierer), "upper Vierer preferred");
        assert!(
            !best.contains(&Category::Viererpasch),
            "Viererpasch not marked"
        );
        assert!(!best.contains(&Category::Chance), "Chance not marked");

        // 3 Dreier + kickers: matching upper contribution = 0; prefer Dreier over Dreierpasch.
        let dice = [3, 3, 3, 6, 6]; // full house also possible; check pasch replaced by upper if pasch marked
        let best = best_categories(&card, dice);
        assert!(
            !best.contains(&Category::Dreierpasch),
            "Dreierpasch replaced"
        );

        // Matching upper already filled => cannot prefer it; pasch stays.
        let mut card2 = Scorecard::default();
        card2.set(Category::Vierer, 12); // already scored Vierer
        let dice = [4, 4, 4, 4, 1];
        let best = best_categories(&card2, dice);
        assert!(
            best.contains(&Category::Viererpasch),
            "Viererpasch when upper taken"
        );
        assert!(!best.contains(&Category::Vierer));
    }

    #[test]
    fn test_lower_categories() {
        assert_eq!(
            score_category([3, 3, 3, 2, 5], Category::Dreierpasch, false),
            16
        );
        assert_eq!(
            score_category([3, 3, 2, 2, 5], Category::Dreierpasch, false),
            0
        );
        assert_eq!(
            score_category([6, 6, 6, 6, 1], Category::Viererpasch, false),
            25
        );
        assert_eq!(
            score_category([2, 2, 5, 5, 5], Category::FullHouse, false),
            25
        );
        assert_eq!(
            score_category([5, 5, 5, 5, 5], Category::FullHouse, false),
            0
        );
        assert_eq!(
            score_category([5, 5, 5, 5, 5], Category::FullHouse, true),
            25
        );
        assert_eq!(
            score_category([1, 2, 3, 4, 6], Category::KleineStrasse, false),
            30
        );
        assert_eq!(
            score_category([2, 3, 4, 5, 5], Category::KleineStrasse, false),
            30
        );
        assert_eq!(
            score_category([2, 3, 4, 5, 6], Category::GrosseStrasse, false),
            40
        );
        assert_eq!(
            score_category([4, 4, 4, 4, 4], Category::Kniffel, false),
            50
        );
        assert_eq!(score_category([1, 2, 3, 4, 5], Category::Chance, false), 15);
    }

    #[test]
    fn test_second_kniffel_totals_consistent() {
        // Reproduce user report: roll Kniffel twice.
        // First Kniffel scored 50 in Kniffel cell; second Kniffel (already 50) ...
        let mut card = Scorecard::default();
        card.set(Category::Kniffel, 50);
        // ... counts +100 Kniffel-Bonus ...
        assert!(is_kniffel([4, 4, 4, 4, 4]));
        assert!(card.kniffel_scored_50());
        assert_eq!(
            kniffel_extra_bonus([4, 4, 4, 4, 4], &card),
            KNIFFEL_BONUS_POINTS
        );
        // ... AND is recorded in a still-free cell (Joker); Kniffel cell stays 50.
        let joker_pts = score_category([4, 4, 4, 4, 4], Category::Vierer, card.kniffel_scored_50());
        card.set(Category::Vierer, joker_pts);
        card.kniffel_bonus_count += 1;
        assert_eq!(card.get(Category::Kniffel), Some(50));
        assert_eq!(card.get(Category::Vierer), Some(20)); // 4x four in the matching upper cell
                                                          // Kniffel cell itself is NOT re-scored; only ONE extra +100 is added.
        assert_eq!(card.kniffel_bonus_points(), 100);

        // Grand total == Oben mit Bonus + Unten gesamt + Kniffel-Bonus
        //            == sum of all 13 cells + upper bonus + Kniffel-Bonus.
        let cells: u32 = Category::ALL.iter().filter_map(|&c| card.get(c)).sum();
        let shown = card.upper_total_with_bonus() + card.lower_sum() + card.kniffel_bonus_points();
        assert_eq!(card.grand_total(), shown);
        assert_eq!(
            card.grand_total(),
            cells + card.upper_bonus() + card.kniffel_bonus_points()
        );
        // Without showing Kniffel-Bonus, top+bottom would be exactly 100 less than ENDSUMME.
        assert_eq!(
            card.grand_total() - card.kniffel_bonus_points(),
            card.upper_total_with_bonus() + card.lower_sum()
        );
    }
}
