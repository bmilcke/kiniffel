#[path = "../ai.rs"]
mod ai;
#[path = "../i18n.rs"]
mod i18n;
#[path = "../rules.rs"]
mod rules;

use rules::{Category, Scorecard};
use serde_json::json;
use std::fs;
use std::path::Path;

fn mask_name(dice: [u8; 5], mask: u8) -> String {
    let mut kept = Vec::new();
    for i in 0..5 {
        if mask & (1 << i) != 0 {
            kept.push(dice[i].to_string());
        }
    }
    if kept.is_empty() {
        "(nothing)".into()
    } else {
        kept.join(",")
    }
}

/// Write parity fixtures from the Rust AI for the browser test suite.
fn write_fixtures(path: &Path) {
    const HANDS: [[u8; 5]; 12] = [
        [1, 1, 1, 1, 1],
        [6, 6, 6, 6, 6],
        [3, 5, 2, 5, 4],
        [6, 6, 5, 3, 1],
        [4, 4, 2, 3, 1],
        [1, 2, 3, 4, 5],
        [2, 3, 4, 5, 6],
        [1, 2, 3, 4, 6],
        [2, 2, 3, 3, 3],
        [6, 6, 6, 6, 2],
        [1, 1, 2, 2, 3],
        [5, 5, 5, 2, 2],
    ];

    let empty = Scorecard::default();

    let mut kniffel = Scorecard::default();
    kniffel.set(Category::Kniffel, 50);

    let mut upper = Scorecard::default();
    for cat in Category::UPPER {
        upper.set(cat, cat.upper_par().unwrap() as u32);
    }

    let mut lower = Scorecard::default();
    let lower_values = [20, 0, 25, 30, 40, 50, 19];
    for (cat, value) in Category::ALL[6..].iter().zip(lower_values) {
        lower.set(*cat, value);
    }

    let cards = [empty, kniffel, upper, lower];
    let mut cases = Vec::new();
    for dice in HANDS {
        for card in &cards {
            for rolls_used in 1u8..=3 {
                let (hold, category) = match ai::choose_hold_or_score(dice, rolls_used, card) {
                    ai::AiRollDecision::Reroll(flags) => (Some(flags), None),
                    ai::AiRollDecision::ScoreNow(cat) => (None, Some(cat as usize)),
                };
                cases.push(json!({
                    "dice": dice,
                    "rollsUsed": rolls_used,
                    "scores": card.scores,
                    "hold": hold,
                    "category": category,
                }));
            }
        }
    }

    let document = json!({ "version": 1, "cases": cases });
    if let Some(parent) = path.parent() {
        let _ = fs::create_dir_all(parent);
    }
    let text = serde_json::to_string_pretty(&document).expect("serialize fixtures");
    fs::write(path, text).expect("write fixtures");
    println!("wrote {} cases to {}", cases.len(), path.display());
}

/// Write deterministic self-play states, biased toward late-game cards and Kniffels.
fn write_random(path: &Path, count: usize) {
    let mut seed: u64 = 0x1234_5678_9abc_def0;
    let mut next = || {
        seed ^= seed << 13;
        seed ^= seed >> 7;
        seed ^= seed << 17;
        seed
    };
    let mut cases = Vec::new();
    while cases.len() < count {
        let mut card = Scorecard::default();
        let fill = (next() % 13) as usize;
        for _ in 0..fill {
            let mut dice = [0u8; 5];
            for die in dice.iter_mut() {
                *die = (next() % 6) as u8 + 1;
            }
            let mut rolls = 1u8;
            loop {
                match ai::choose_hold_or_score(dice, rolls, &card) {
                    ai::AiRollDecision::Reroll(hold) => {
                        for i in 0..5 {
                            if !hold[i] {
                                dice[i] = (next() % 6) as u8 + 1;
                            }
                        }
                        rolls += 1;
                    }
                    ai::AiRollDecision::ScoreNow(cat) => {
                        ai::commit_score_headless(&mut card, dice, cat);
                        break;
                    }
                }
            }
        }
        let mut dice = [0u8; 5];
        for die in dice.iter_mut() {
            *die = (next() % 6) as u8 + 1;
        }
        if next() % 10 == 0 {
            let value = dice[0];
            dice = [value; 5];
        }
        let rolls_used = (next() % 3) as u8 + 1;
        let (hold, category) = match ai::choose_hold_or_score(dice, rolls_used, &card) {
            ai::AiRollDecision::Reroll(flags) => (Some(flags), None),
            ai::AiRollDecision::ScoreNow(cat) => (None, Some(cat as usize)),
        };
        cases.push(json!({
            "dice": dice,
            "rollsUsed": rolls_used,
            "scores": card.scores,
            "hold": hold,
            "category": category,
        }));
    }
    if let Some(parent) = path.parent() {
        let _ = fs::create_dir_all(parent);
    }
    let text = serde_json::to_string(&json!({ "version": 1, "cases": cases })).expect("serialize");
    fs::write(path, text).expect("write random fixtures");
    println!("wrote {} random cases to {}", cases.len(), path.display());
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    if args.len() > 2 && args[1] == "--random" {
        let count = args[3].parse().expect("random fixture count");
        write_random(Path::new(&args[2]), count);
        return;
    }
    if let Some(pos) = args.iter().position(|arg| arg == "--fixtures") {
        let path = args
            .get(pos + 1)
            .expect("--fixtures requires an output path");
        write_fixtures(Path::new(path));
        return;
    }

    let card = Scorecard::default();
    let cases: [([u8; 5], &str); 2] = [
        ([6, 6, 5, 3, 1], "6,6,5,3,1"),
        ([4, 4, 2, 3, 1], "4,4,2,3,1"),
    ];
    for (dice, name) in cases {
        println!("=== dice {name}, empty card, rolls_used=1 ===");
        let stand = ai::best_open_utility(dice, &card);
        println!("score now: {stand:.3}");
        let mut rows: Vec<(f32, u8)> = Vec::new();
        for mask in 0u8..31 {
            let ev = ai::expected_utility_after_reroll(dice, mask, &card);
            rows.push((ev + 1.4, mask));
        }
        rows.sort_by(|a, b| b.0.partial_cmp(&a.0).unwrap());
        for (ev, mask) in rows.iter().take(10) {
            println!(
                "  EV {ev:7.3}  hold [{}] ({} kept)",
                mask_name(dice, *mask),
                mask.count_ones()
            );
        }
    }
}
