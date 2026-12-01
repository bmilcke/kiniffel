# Computer-KI: Erwartungswert-basierte Halte-Entscheidung – Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Der Computer-Spieler bewertet alle 32 Halte-Masken über die verbleibenden Würfe und wählt den Zug mit dem höchsten erwarteten Nutzen.

**Architecture:** `src/ai.rs` bekommt eine einmalig aufgebaute Tabelle aller 252 möglichen Würfel-Multimengen plus Übergängen für jeden Neu-Wurf. Darauf berechnet die KI pro Entscheidung `V0` (beste Kategorie), `V1` (ein Wurf übrig) und für den ersten Wurf `V2` (zwei Würfe übrig). Die alte Regelkette bleibt hinter `ev_hold_search = false` erhalten.

**Tech Stack:** Rust 2021, `serde`/`serde_json`, vorhandener `kniffel-ai`-Optimizer; keine neuen Abhängigkeiten.

**Spec:** `docs/superpowers/specs/2026-12-01-ai-expected-value-hold-design.md`

## Global Constraints

- Nur die eigenen fünf Würfel und offene Kategorien verwenden; keine versteckten Informationen, keine manipulierten Wahrscheinlichkeiten.
- Keine neuen Cargo-Abhängigkeiten.
- Entscheidungen müssen deterministisch sein; kein Zufall im Spielbetrieb.
- Release-Build: eine KI-Entscheidung soll deutlich unter 100 ms bleiben.
- `ev_hold_search = false` muss das bisherige Verhalten exakt wiederherstellen.
- `ai_optimized.json` ohne das neue Feld muss weiterhin ladbar sein (`serde(default)`).
- Öffentliche Signaturen von `category_utility_p`, `choose_best_category_p` und `AiRollDecision` bleiben kompatibel.

## Review Focus

- **Alte JSON-Datei ohne `ev_hold_search`:** muss laden und den neuen Standard verwenden, nicht fehlschlagen. Test in Task 2.
- **Alle Kategorien belegt / kein endlicher Nutzen:** darf nicht panicken. Test in Task 2.
- **Doppelte Würfelwerte:** Hand-Index und Übergänge müssen auch bei Paaren, Drillingen und Kniffel korrekt sein. Tests in Task 1.
- **Kein unnötiger Re-Roll bei Gleichstand:** mehr gehaltene Würfel gewinnen den Tie-Break. Test in Task 2.
- **Performance:** Tabellen statt 6^k-Enumeration pro Entscheidung; Messschritt in Task 3.

---

### Task 1: Tabellen für Hände und Neu-Würfe

**Files:**
- Modify: `src/ai.rs`
- Test: `src/ai.rs` (Modul `tests`)

**Interfaces:**
- Consumes: nichts aus früheren Tasks.
- Produces:
  - `const HAND_COUNT: usize = 252`
  - `struct HandTables` mit `fn index(&self, dice: [u8; 5]) -> usize`, `fn expected(&self, hand: usize, mask: u8, values: &[f32; HAND_COUNT]) -> f32`, `fn best_mask(&self, hand: usize, values: &[f32; HAND_COUNT]) -> (u8, f32)`
  - `fn hand_tables() -> &'static HandTables`

- [ ] **Step 1: Schreibe die fehlschlagenden Tabellen-Tests**

```rust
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
        assert_eq!(dist[k].len(), expected_counts[k], "wrong multiset count for k={k}");
        let sum: f32 = dist[k].iter().map(|(_, p)| *p).sum();
        assert!((sum - 1.0).abs() < 1e-4, "probabilities for k={k} sum to {sum}");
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
```

- [ ] **Step 2: Tests laufen lassen und Fehlschlag bestätigen**

Run: `cargo test --release hand_ && cargo test --release reroll_outcome && cargo test --release holding_all`
Expected: FAIL, weil `HandTables`, `hand_tables` und `reroll_outcomes` noch fehlen.

- [ ] **Step 3: Tabellen implementieren**

In `src/ai.rs` `use std::sync::OnceLock;` ergänzen und vor der Simulationssektion einfügen:

```rust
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
```

Dazu die Hilfsfunktionen:

```rust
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
    counts.iter().enumerate().map(|(i, &c)| (c as usize) * 6usize.pow(i as u32)).sum()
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

fn gen_reroll_outcomes(face: usize, remaining: u8, prob: f32, counts: &mut [u8; 6], out: &mut Vec<([u8; 6], f32)>) {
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
    if k == 0 || k == n { return 1; }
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

        HandTables { hands, index_by_counts, offsets, outcomes }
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
```

- [ ] **Step 4: Tests laufen lassen**

Run: `cargo test --release hand_ && cargo test --release reroll_outcome && cargo test --release holding_all`
Expected: PASS.

- [ ] **Step 5: Commit**

```bash
git add src/ai.rs
git commit -m "feat: add dice hand and reroll transition tables"
```

---

### Task 2: Erwartungswert-Policy und Umschalter

**Files:**
- Modify: `src/ai.rs`
- Test: `src/ai.rs` (Modul `tests`)

**Interfaces:**
- Consumes: `HandTables`, `hand_tables`, `HAND_COUNT` aus Task 1.
- Produces:
  - `AiParams::ev_hold_search: bool`
  - `fn choose_hold_ev(dice: [u8; 5], rolls_used: u8, card: &Scorecard, p: &AiParams) -> AiRollDecision`

- [ ] **Step 1: Schreibe die fehlschlagenden Policy-Tests**

```rust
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
        if c != Category::KleineStrasse && c != Category::GrosseStrasse {
            card.set(c, 0);
        }
    }
    let p = AiParams::baseline();
    match choose_hold_or_score_p([6, 6, 5, 3, 1], 1, &card, &p) {
        AiRollDecision::Reroll(held) => {
            assert!(!held[0] && !held[1], "dead 6-pair must not be held: {held:?}");
        }
        AiRollDecision::ScoreNow(cat) => panic!("expected a reroll, scored {cat:?}"),
    }
}

#[test]
fn legacy_rules_still_hold_the_dead_pair_when_ev_is_off() {
    let mut card = Scorecard::default();
    for c in Category::ALL {
        if c != Category::KleineStrasse && c != Category::GrosseStrasse {
            card.set(c, 0);
        }
    }
    let mut p = AiParams::baseline();
    p.ev_hold_search = false;
    match choose_hold_or_score_p([6, 6, 5, 3, 1], 1, &card, &p) {
        AiRollDecision::Reroll(held) => assert!(held[0] && held[1], "legacy pair hold expected"),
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
```

- [ ] **Step 2: Tests laufen lassen und Fehlschlag bestätigen**

Run: `cargo test --release ev_ && cargo test --release legacy_rules`
Expected: FAIL, weil `ev_hold_search` und die neue Policy fehlen.

- [ ] **Step 3: Feld und Policy implementieren**

In `AiParams`:

```rust
/// Exact one-turn expected-value search over all hold masks (vs. legacy rules).
pub ev_hold_search: bool,
```

In `baseline()`: `ev_hold_search: true,`
In `bool_fields()`: `"ev_hold_search",`
In `get_bool`/`set_bool`: `"ev_hold_search" => self.ev_hold_search,` bzw. Zuweisung.

Vor `choose_hold_or_score_p` einfügen:

```rust
fn build_v0(card: &Scorecard, p: &AiParams) -> [f32; HAND_COUNT] {
    let t = hand_tables();
    std::array::from_fn(|i| best_open_utility_p(t.hands[i], card, p))
}

fn build_v1(v0: &[f32; HAND_COUNT]) -> [f32; HAND_COUNT] {
    let t = hand_tables();
    std::array::from_fn(|h| t.best_mask(h, v0).1)
}

fn choose_hold_ev(
    dice: [u8; 5],
    rolls_used: u8,
    card: &Scorecard,
    p: &AiParams,
) -> AiRollDecision {
    let t = hand_tables();
    let hand = t.index(dice);
    let v0 = build_v0(card, p);
    let values = if rolls_used <= 1 { build_v1(&v0) } else { v0 };
    let (mask, _) = t.best_mask(hand, &values);
    if mask == 0b11111 {
        AiRollDecision::ScoreNow(choose_best_category_p(dice, card, p))
    } else {
        AiRollDecision::Reroll(mask_to_flags(mask))
    }
}
```

In `choose_hold_or_score_p` nach der `rolls_used >= 3`-Prüfung:

```rust
if p.ev_hold_search {
    return choose_hold_ev(dice, rolls_used, card, p);
}
```

Danach bleibt die bisherige Regelkette unverändert.

- [ ] **Step 4: Tests laufen lassen**

Run: `cargo test --release`
Expected: PASS. Bestehende regelbasierte Tests ggf. mit `p.ev_hold_search = false` auf den Legacy-Pfad stellen; die neuen EV-Tests bleiben an.

- [ ] **Step 5: Commit**

```bash
git add src/ai.rs
git commit -m "feat: use expected-value hold search for computer player"
```

---

### Task 3: Messen, vergleichen, Gewichte nachziehen

**Files:**
- Modify: `src/ai.rs` (`AiParams::baseline`-Standardwerte, falls Training sie verbessert)
- Modify: `ai_optimized.json`
- Test: Benchmarkläufe, keine neuen Unit-Tests

**Interfaces:**
- Consumes: `ev_hold_search`, `choose_hold_ev` aus Task 2.
- Produces: gemessene, dokumentierte Standardwerte.

- [ ] **Step 1: Release-Build und Legacy-Referenz erzeugen**

```bash
cargo build --release --bin kniffel-ai
python3 - <<'PY'
import json
p = json.load(open('ai_optimized.json'))
p['ev_hold_search'] = False
json.dump(p, open('/tmp/ai_legacy.json', 'w'), indent=2)
PY
./target/release/kniffel-ai benchmark /tmp/ai_legacy.json --games 5000 --seed 424242
```

Expected: `avg solo score` ≈ **205,18** (Legacy-Pfad unverändert).

- [ ] **Step 2: Neue Policy messen**

```bash
./target/release/kniffel-ai benchmark ai_optimized.json --games 5000 --seed 424242
./target/release/kniffel-ai benchmark ai_optimized.json --games 5000 --seed 777777
```

Expected: beide Werte **≥ 215**; sonst Schritt 3.

- [ ] **Step 3: Nur bei Bedarf gezielt nachtrainieren**

```bash
./target/release/kniffel-ai train \
  --start ai_optimized.json \
  --iterations 5 --games 24 --seed 20261201 \
  --objective score --step 0.5 --min-step 0.05 \
  --output /tmp/ai_tuned.json
./target/release/kniffel-ai benchmark /tmp/ai_tuned.json --games 5000 --seed 424242
./target/release/kniffel-ai benchmark /tmp/ai_tuned.json --games 5000 --seed 777777
```

Nur übernehmen, wenn beide unabhängigen Messungen besser sind als der Stand aus Schritt 2.

- [ ] **Step 4: Gewinnerwerte festschreiben**

- `ai_optimized.json` mit den finalen Werten inkl. `"ev_hold_search": true` schreiben.
- Dieselben numerischen Werte in `AiParams::baseline()` übernehmen, damit auch die paketierte App ohne JSON-Datei die verbesserte KI nutzt.
- Legacy-Referenz erneut prüfen: `./target/release/kniffel-ai benchmark /tmp/ai_legacy.json --games 5000 --seed 424242` muss weiter ≈ 205,18 liefern.

- [ ] **Step 5: Commit**

```bash
git add src/ai.rs ai_optimized.json
git commit -m "perf: tune expected-value computer player weights"
```

---

### Task 4: Dokumentation und Gesamtprüfung

**Files:**
- Modify: `MECHANICS.md`
- Test: kompletter Test- und Benchmarklauf

**Interfaces:**
- Consumes: finale Policy und Messwerte aus Task 3.
- Produces: dokumentierter Stand.

- [ ] **Step 1: `MECHANICS.md` aktualisieren**

Im Abschnitt „Computer AI Strategy“ und „Computer-Player AI Optimiser“ ergänzen:

- `ev_hold_search` ist standardmäßig aktiv.
- Beschreibung des 252-Hand-Suchbaums und der drei Ebenen `V0`/`V1`/`V2`.
- Legacy-Regeln gelten nur bei `ev_hold_search = false`.
- Gemessene Werte aus Task 3 mit Seed und Spielezahl nennen.
- Hinweis, dass die eingebauten Standardwerte die getunten Werte enthalten.

- [ ] **Step 2: Formatierung und komplette Tests**

```bash
cargo fmt
cargo test --release
```

Expected: alle Tests PASS.

- [ ] **Step 3: Abschließender Benchmark**

```bash
cargo build --release
./target/release/kniffel-ai benchmark ai_optimized.json --games 10000 --seed 424242
./target/release/kniffel-ai benchmark /tmp/ai_legacy.json --games 10000 --seed 424242
```

Expected: neue KI deutlich über Legacy; Ergebnis im Abschlussbericht nennen.

- [ ] **Step 4: Commit**

```bash
git add MECHANICS.md
git commit -m "docs: document expected-value computer player"
```

---

## Self-Review

- Spec-Abdeckung: Suchbaum (Task 1+2), Umschalter/Legacy (Task 2), Effizienz (Task 1), Messlatte (Task 3), Doku (Task 4).
- Typen: `HAND_COUNT`, `HandTables`, `choose_hold_ev`, `ev_hold_search` werden in späteren Tasks konsistent verwendet.
- Review Focus: alte JSON (Task 2), volles Scorecard (Task 2), Duplikate (Task 1), Tie-Break (Task 1/2), Performance (Task 3).
- Keine neuen Abhängigkeiten; keine UI-Änderung.
