#[path = "../ai.rs"]
mod ai;
#[path = "../i18n.rs"]
mod i18n;
#[path = "../rules.rs"]
mod rules;

use rules::Scorecard;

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

fn main() {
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
