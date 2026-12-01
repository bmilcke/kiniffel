//! `kniffel-ai` — optimiser for the Kniffel computer-player AI.
//!
//! The game's computer player is parameterised by `kniffel::AiParams`
//! (see `src/ai.rs`). This separate program tunes those parameters
//! empirically in fast, reproducible, headless self-play and saves the best
//! parameter set as JSON, which the game then loads for its computer player.
//!
//! Usage:
//!   kniffel-ai defaults
//!   kniffel-ai train [--iterations N] [--games M] [--seed S]
//!                    [--objective score|winrate] [--step X] [--output FILE]
//!                    [--baseline FILE]
//!   kniffel-ai ablate [--games M] [--seed S] [--baseline FILE]
//!   kniffel-ai benchmark [FILE] [--games M] [--seed S] [--baseline FILE]
//!   kniffel-ai eval [FILE] [--games M] [--seed S]

#[path = "../ai.rs"]
mod ai;
#[path = "../i18n.rs"]
mod i18n;
#[path = "../rules.rs"]
mod rules;

use ai::{evaluate_score, evaluate_versus, AiParams};
use std::env;
use std::process::ExitCode;

fn arg_value(args: &[String], name: &str) -> Option<String> {
    let mut i = 0;
    while i < args.len() {
        if args[i] == name {
            return args.get(i + 1).cloned();
        }
        if let Some(rest) = args[i].strip_prefix(&format!("{name}=")) {
            return Some(rest.to_string());
        }
        i += 1;
    }
    None
}

fn arg_flag(args: &[String], name: &str) -> bool {
    args.iter().any(|a| a == name)
}

fn arg_usize(args: &[String], name: &str, default: usize) -> usize {
    arg_value(args, name)
        .and_then(|s| s.parse().ok())
        .unwrap_or(default)
}

fn arg_u64(args: &[String], name: &str, default: u64) -> u64 {
    arg_value(args, name)
        .and_then(|s| s.parse().ok())
        .unwrap_or(default)
}

fn arg_f32(args: &[String], name: &str, default: f32) -> f32 {
    arg_value(args, name)
        .and_then(|s| s.parse().ok())
        .unwrap_or(default)
}

fn arg_string(args: &[String], name: &str, default: &str) -> String {
    arg_value(args, name).unwrap_or_else(|| default.to_string())
}

fn load_params(path: &str) -> Option<AiParams> {
    let text = std::fs::read_to_string(path).ok()?;
    serde_json::from_str(&text).ok()
}

fn save_params(params: &AiParams, path: &str) -> std::io::Result<()> {
    if let Some(parent) = std::path::Path::new(path).parent() {
        if !parent.as_os_str().is_empty() {
            std::fs::create_dir_all(parent)?;
        }
    }
    let json = serde_json::to_string_pretty(params).unwrap();
    std::fs::write(path, json)
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Objective {
    Score,
    Winrate,
}

/// Fitness for a candidate: higher is better. Uses common random numbers
/// (fixed `seeds`) so candidates are compared fairly.
fn fitness(
    candidate: &AiParams,
    opponent: &AiParams,
    games: usize,
    seed: u64,
    obj: Objective,
) -> f64 {
    match obj {
        Objective::Score => evaluate_score(candidate, games, seed),
        Objective::Winrate => {
            let (win, margin) = evaluate_versus(candidate, opponent, games, seed);
            // winrate dominates; margin breaks ties smoothly.
            win + 0.001 * margin
        }
    }
}

fn cmd_defaults() -> ExitCode {
    println!(
        "{}",
        serde_json::to_string_pretty(&AiParams::baseline()).unwrap()
    );
    ExitCode::SUCCESS
}

fn cmd_train(args: &[String]) -> ExitCode {
    let iterations = arg_usize(args, "--iterations", 40);
    let games = arg_usize(args, "--games", 120).max(1);
    let seed = arg_u64(args, "--seed", 0xC0FFEE);
    let mut step = arg_f32(args, "--step", 1.0).max(1e-4);
    let min_step = arg_f32(args, "--min-step", 0.02).max(1e-6);
    let output = arg_string(args, "--output", "ai_optimized.json");
    let objective = match arg_string(args, "--objective", "score").as_str() {
        "winrate" | "win" | "versus" => Objective::Winrate,
        _ => Objective::Score,
    };
    let opponent = arg_value(args, "--baseline")
        .and_then(|p| load_params(&p))
        .unwrap_or_else(AiParams::baseline);
    let start = arg_value(args, "--start")
        .and_then(|p| load_params(&p))
        .unwrap_or_else(|| opponent.clone());

    // Tunable numeric fields (continuous coordinate descent).
    let mut tunables: Vec<String> = AiParams::numeric_fields()
        .iter()
        .map(|s| s.to_string())
        .collect();
    tunables.extend(
        AiParams::zero_sacrifice_fields()
            .iter()
            .map(|s| s.to_string()),
    );

    let mut best = start.clone();
    let mut best_fit = fitness(&best, &opponent, games, seed, objective);
    let start_fit = best_fit;
    let baseline_fit = fitness(&opponent, &opponent, games, seed, objective);

    let obj_name = match objective {
        Objective::Score => "average solo score",
        Objective::Winrate => "winrate vs baseline",
    };
    println!("kniffel-ai train");
    println!("  objective      : {obj_name}");
    println!("  games/eval     : {games}");
    println!("  iterations     : {iterations}");
    println!("  seed           : {seed}");
    println!("  tunables       : {}", tunables.len());
    println!("  baseline fit   : {baseline_fit:.4}");
    println!("  start fit      : {start_fit:.4}");

    // Coordinate descent with shrinking step.
    for iter in 0..iterations {
        let mut improved = false;
        for field in &tunables {
            let orig = best.get_field(field);
            if !orig.is_finite() {
                continue;
            }
            // step scale: bigger for big-magnitude fields.
            let scale = (orig.abs().max(1.0)) * step;
            for dir in [1.0f32, -1.0f32] {
                let mut cand = best.clone();
                cand.set_field(field, orig + dir * scale);
                // keep non-negative for penalties/thresholds where sensible
                let fit = fitness(&cand, &opponent, games, seed, objective);
                if fit > best_fit + 1e-6 {
                    best_fit = fit;
                    best = cand;
                    improved = true;
                }
            }
        }
        // checkpoint
        let _ = save_params(&best, &output);
        if iter % 1 == 0 {
            println!("  iter {iter:3}  best_fit={best_fit:.4}  step={step:.4}");
        }
        if !improved {
            step *= 0.5;
            if step < min_step {
                println!("  converged (step < {min_step})");
                break;
            }
        }
    }

    match save_params(&best, &output) {
        Ok(()) => println!("saved optimized params -> {output}"),
        Err(e) => eprintln!("could not save {output}: {e}"),
    }

    let (win, margin) = evaluate_versus(&best, &opponent, games.max(200), seed ^ 0xABCD);
    let score_best = evaluate_score(&best, games.max(200), seed ^ 0x1234);
    let score_base = evaluate_score(&opponent, games.max(200), seed ^ 0x1234);
    println!();
    println!("RESULT");
    println!("  baseline avg solo score : {score_base:.2}");
    println!("  optimized avg solo score: {score_best:.2}");
    println!(
        "  optimized vs baseline   : winrate {:.3}, avg margin {margin:+.2}",
        win
    );
    ExitCode::SUCCESS
}

fn legacy_ablation_base(base: &AiParams) -> AiParams {
    let mut legacy = base.clone();
    legacy.ev_hold_search = false;
    legacy
}

fn ablated_variant(base: &AiParams, field: &str) -> AiParams {
    let mut variant = base.clone();
    variant.set_bool(field, !variant.get_bool(field));
    variant
}

fn cmd_ablate(args: &[String]) -> ExitCode {
    let games = arg_usize(args, "--games", 200).max(1);
    let seed = arg_u64(args, "--seed", 0xC0FFEE);
    let baseline = arg_value(args, "--baseline")
        .and_then(|p| load_params(&p))
        .unwrap_or_else(AiParams::baseline);

    let ev_base_score = evaluate_score(&baseline, games, seed);
    let legacy_base = legacy_ablation_base(&baseline);
    let legacy_base_score = evaluate_score(&legacy_base, games, seed);

    println!("kniffel-ai ablate  (games={games}, seed={seed})");
    println!("EV baseline avg solo score = {ev_base_score:.2}");
    println!("legacy-rule baseline avg solo score = {legacy_base_score:.2}\n");

    println!("Policy switch (toggled OFF, delta vs EV baseline):");
    println!(
        "{:<32} {:>12} {:>10}",
        "switch disabled", "avg score", "delta"
    );
    println!("{}", "-".repeat(56));
    let ev_off = ablated_variant(&baseline, "ev_hold_search");
    let ev_off_score = evaluate_score(&ev_off, games, seed);
    println!(
        "{:<32} {:>12.2} {:>+10.2}",
        "ev_hold_search",
        ev_off_score,
        ev_off_score - ev_base_score
    );

    println!("\nLegacy KI.md / hold rules (toggled OFF, rest = legacy cascade; delta vs legacy baseline):");
    println!(
        "{:<32} {:>12} {:>10}",
        "rule disabled", "avg score", "delta"
    );
    println!("{}", "-".repeat(56));

    let mut rows: Vec<(String, f64, f64)> = Vec::new();
    for field in AiParams::bool_fields()
        .iter()
        .filter(|field| **field != "ev_hold_search")
    {
        let variant = ablated_variant(&legacy_base, field);
        let score = evaluate_score(&variant, games, seed);
        rows.push((field.to_string(), score, score - legacy_base_score));
    }
    rows.sort_by(|a, b| a.2.partial_cmp(&b.2).unwrap());
    for (name, score, delta) in &rows {
        println!("{:<32} {:>12.2} {:>+10.2}", name, score, delta);
    }
    println!("\nnegative delta = rule HELPS (disabling it lowers the score).");
    ExitCode::SUCCESS
}

/// First positional argument (a file), skipping flags and their values.
fn first_positional(args: &[String]) -> Option<String> {
    const VALUE_FLAGS: &[&str] = &[
        "--games",
        "--seed",
        "--baseline",
        "--objective",
        "--iterations",
        "--step",
        "--output",
        "--start",
        "--min-step",
    ];
    let mut i = 0;
    while i < args.len() {
        let a = &args[i];
        if a.starts_with('-') {
            if VALUE_FLAGS.contains(&a.as_str()) {
                i += 2;
            } else {
                i += 1;
            }
            continue;
        }
        return Some(a.clone());
    }
    None
}

fn print_metrics(label: &str, p: &AiParams, opponent: &AiParams, games: usize, seed: u64) {
    let score = evaluate_score(p, games, seed);
    let (win, margin) = evaluate_versus(p, opponent, games, seed ^ 0xABCD);
    println!("{label}");
    println!("  avg solo score : {score:.2}");
    println!("  vs baseline    : winrate {win:.3}, avg margin {margin:+.2}");
}

fn cmd_benchmark(args: &[String]) -> ExitCode {
    let games = arg_usize(args, "--games", 200).max(1);
    let seed = arg_u64(args, "--seed", 0xC0FFEE);
    let opponent = arg_value(args, "--baseline")
        .and_then(|p| load_params(&p))
        .unwrap_or_else(AiParams::baseline);
    let file = first_positional(args);

    match file {
        Some(f) => match load_params(&f) {
            Some(p) => {
                print_metrics(&format!("params from {f}"), &p, &opponent, games, seed);
            }
            None => {
                eprintln!("could not read params from {f}");
                return ExitCode::FAILURE;
            }
        },
        None => print_metrics("baseline", &opponent, &opponent, games, seed),
    }
    ExitCode::SUCCESS
}

fn cmd_eval(args: &[String]) -> ExitCode {
    let games = arg_usize(args, "--games", 200).max(1);
    let seed = arg_u64(args, "--seed", 0xC0FFEE);
    let opponent = arg_value(args, "--baseline")
        .and_then(|p| load_params(&p))
        .unwrap_or_else(AiParams::baseline);
    let file = first_positional(args);

    let p = match file {
        Some(f) => match load_params(&f) {
            Some(p) => p,
            None => {
                eprintln!("could not read params from {f}");
                return ExitCode::FAILURE;
            }
        },
        None => opponent.clone(),
    };
    print_metrics("eval", &p, &opponent, games, seed);
    ExitCode::SUCCESS
}

fn print_help() {
    eprintln!(
        "kniffel-ai — Kniffel computer-player AI optimiser\n\n\
         Commands:\n\
         \x20 defaults                              print baseline AiParams JSON\n\
         \x20 train [--iterations N] [--games M] [--seed S]\n\
         \x20       [--objective score|winrate] [--step X] [--output FILE]\n\
         \x20       [--baseline FILE] [--start FILE]\n\
         \x20 ablate [--games M] [--seed S] [--baseline FILE]\n\
         \x20 benchmark [FILE] [--games M] [--seed S] [--baseline FILE]\n\
         \x20 eval [FILE] [--games M] [--seed S]\n"
    );
}

fn main() -> ExitCode {
    let args: Vec<String> = env::args().collect();
    let rest: Vec<String> = args.iter().skip(2).cloned().collect();
    match args.get(1).map(|s| s.as_str()) {
        Some("defaults") => cmd_defaults(),
        Some("train") => cmd_train(&rest),
        Some("ablate") => cmd_ablate(&rest),
        Some("benchmark") => cmd_benchmark(&rest),
        Some("eval") => cmd_eval(&rest),
        Some("--help") | Some("-h") | Some("help") => {
            print_help();
            ExitCode::SUCCESS
        }
        _ => {
            print_help();
            ExitCode::FAILURE
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn legacy_rule_ablation_keeps_the_rule_cascade_enabled() {
        let legacy = legacy_ablation_base(&AiParams::baseline());
        let variant = ablated_variant(&legacy, "ki_rule1_hold_identicals");
        assert!(
            !variant.ev_hold_search,
            "legacy rule ablation must disable EV"
        );
        assert!(
            !variant.ki_rule1_hold_identicals,
            "the selected legacy rule must be toggled off"
        );
    }

    #[test]
    fn policy_ablation_can_toggle_the_ev_switch() {
        let variant = ablated_variant(&AiParams::baseline(), "ev_hold_search");
        assert!(!variant.ev_hold_search);
    }
}
