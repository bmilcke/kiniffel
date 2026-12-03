#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]

mod ai;
mod confetti;
mod dice3d;
mod highscores;
mod i18n;
mod rules;
mod settings;
mod ui;

use ai::{choose_best_category_p, choose_hold_or_score_p, AiParams, AiRollDecision};
use confetti::ConfettiSystem;
use dice3d::{draw_die_3d, target_rot_for_value, DieVisual};
use highscores::HighscoreEntry;
use i18n::{fmt1, fmt2, fmt3, fmt4, t, Lang};
use macroquad::prelude::*;
use rules::{format_par_delta, score_category, Category, Player, PlayerKind};
use serde::Serialize;
use std::path::Path;
use std::time::{SystemTime, UNIX_EPOCH};
use ui::{
    draw_button, draw_game_over_backdrop, draw_game_over_overlay, draw_highscores_overlay,
    draw_lang_button, draw_language_dialog, draw_rounded_rect, draw_rounded_rect_lines,
    draw_rules_overlay, draw_scorecard, draw_setup_panel, draw_smooth_ellipse, draw_table_and_hud,
    handle_in_game_name_input, handle_setup_text_input, rect_contains, setup_dice_center, Fonts,
    GameOverAction, HighscoreAction, HighscoreTab, LangDialogAction, Layout, NameEditEvent,
    NameEditor, SetupState,
};

#[derive(Debug, Clone)]
struct CliOptions {
    screenshot_path: Option<String>,
    self_test_path: Option<String>,
    preview_playing: bool,
    preview_gameover: bool,
}

fn parse_cli() -> CliOptions {
    let args: Vec<String> = std::env::args().collect();
    let mut screenshot_path = None;
    let mut self_test_path = None;
    let mut preview_playing = false;
    let mut preview_gameover = false;
    let mut i = 1;
    while i < args.len() {
        if args[i] == "--screenshot" {
            if let Some(p) = args.get(i + 1) {
                screenshot_path = Some(p.clone());
                i += 1;
            }
        } else if let Some(rest) = args[i].strip_prefix("--screenshot=") {
            screenshot_path = Some(rest.to_string());
        } else if args[i] == "--self-test" {
            if let Some(p) = args.get(i + 1) {
                self_test_path = Some(p.clone());
                i += 1;
            }
        } else if let Some(rest) = args[i].strip_prefix("--self-test=") {
            self_test_path = Some(rest.to_string());
        } else if args[i] == "--preview-playing" {
            preview_playing = true;
        } else if args[i] == "--preview-gameover" {
            preview_gameover = true;
        }
        i += 1;
    }
    CliOptions {
        screenshot_path,
        self_test_path,
        preview_playing,
        preview_gameover,
    }
}

fn window_conf() -> Conf {
    // Application/window icon: the generated Kniffel die icon (assets/icons/kniffel.svg,
    // rasterized to raw RGBA at 16/32/64 px). Replaces miniquad's built-in default icon.
    let icon = macroquad::window::miniquad::conf::Icon {
        small: *include_bytes!("../assets/icons/kniffel-16.rgba"),
        medium: *include_bytes!("../assets/icons/kniffel-32.rgba"),
        big: *include_bytes!("../assets/icons/kniffel-64.rgba"),
    };
    Conf {
        window_title: t(settings::preferred_lang(), "app_title").to_string(),
        window_width: 1280,
        window_height: 800,
        high_dpi: true,
        window_resizable: true,
        sample_count: 4,
        icon: Some(icon),
        ..Default::default()
    }
}

struct Rng {
    state: u64,
}

impl Rng {
    fn from_time() -> Self {
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_nanos() as u64)
            .unwrap_or(0x1234_5678_9ABC_DEF0);
        Self {
            state: nanos ^ 0x9E37_79B9_7F4A_7C15,
        }
    }

    fn seeded(seed: u64) -> Self {
        Self { state: seed.max(1) }
    }

    fn next_u64(&mut self) -> u64 {
        let mut x = self.state;
        x ^= x >> 12;
        x ^= x << 25;
        x ^= x >> 27;
        self.state = x;
        x.wrapping_mul(0x2545_F491_4F6C_DD1D)
    }

    fn die(&mut self) -> u8 {
        ((self.next_u64() % 6) as u8) + 1
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum ScreenMode {
    Setup,
    Playing,
    GameOver { inspect_board: bool },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum AiPhase {
    Idle,
    WaitingToRoll,
    WaitingAfterHold,
    HighlightingCategory(Category),
}

struct GameState {
    mode: ScreenMode,
    setup: SetupState,
    in_game_name_editor: NameEditor,
    players: Vec<Player>,
    active_player: usize,
    round: usize,
    rolls_used: u8,
    dice: [DieVisual; 5],
    keyboard_cat: Option<Category>,
    last_scored: Option<(usize, Category, f32)>,
    ai_phase: AiPhase,
    ai_timer: f32,
    ai_params: AiParams,
    show_rules: bool,
    show_lang_dialog: bool,
    show_highscores: bool,
    highscore_tab: HighscoreTab,
    status_message: String,
    lang: Lang,
    rng: Rng,
    idle_time: f32,
    confetti: ConfettiSystem,
    persist_data: bool,
    saved_player_names: [String; 4],
    highscores: Vec<HighscoreEntry>,
}

/// True while a modal overlay must swallow input meant for the screen below.
fn modal_blocks_underlying_input(game: &GameState) -> bool {
    game.show_rules || game.show_lang_dialog || game.show_highscores
}

impl GameState {
    fn new(deterministic_seed: Option<u64>, persist_data: bool) -> Self {
        let rng = match deterministic_seed {
            Some(s) => Rng::seeded(s),
            None => Rng::from_time(),
        };
        let lang = settings::preferred_lang();
        let mut setup = SetupState::for_lang(lang);
        if persist_data {
            if let Some(names) = settings::load_player_names() {
                setup.apply_saved_names(&names);
            }
        }
        let saved_player_names = setup.names();
        let players = build_players_from_setup(&setup, lang);
        let highscores = if persist_data {
            highscores::load()
        } else {
            Vec::new()
        };
        let dice = [
            DieVisual::new(0, 1),
            DieVisual::new(1, 4),
            DieVisual::new(2, 4),
            DieVisual::new(3, 5),
            DieVisual::new(4, 6),
        ];
        Self {
            mode: ScreenMode::Setup,
            setup,
            in_game_name_editor: NameEditor::default(),
            players,
            active_player: 0,
            round: 1,
            rolls_used: 0,
            dice,
            keyboard_cat: None,
            last_scored: None,
            ai_phase: AiPhase::Idle,
            ai_timer: 0.0,
            ai_params: load_ai_params(),
            show_rules: false,
            show_lang_dialog: false,
            show_highscores: false,
            highscore_tab: HighscoreTab::default(),
            status_message: t(lang, "status_setup").to_string(),
            lang,
            rng,
            idle_time: 0.0,
            confetti: ConfettiSystem::new(),
            persist_data,
            saved_player_names,
            highscores,
        }
    }

    fn sync_preview_players(&mut self) {
        self.players = build_players_from_setup(&self.setup, self.lang);
        self.active_player = 0;
    }

    fn start_game(&mut self) {
        if let Some(prev) = self.setup.editor.active_slot {
            self.setup.normalize_blank_slot(prev, self.lang);
        }
        self.setup.editor.blur();
        self.in_game_name_editor.blur();
        self.confetti.clear();
        self.show_highscores = false;
        self.players = build_players_from_setup(&self.setup, self.lang);
        self.active_player = 0;
        self.round = 1;
        self.rolls_used = 0;
        self.keyboard_cat = None;
        self.last_scored = None;
        self.show_rules = false;
        self.mode = ScreenMode::Playing;
        for (i, d) in self.dice.iter_mut().enumerate() {
            d.held = false;
            d.hold_lerp = 0.0;
            d.is_rolling = false;
            d.roll_t = 1.0;
            d.value = ((i as u8) % 6) + 1;
            d.end_rot = target_rot_for_value(d.value, d.rest_yaw, d.rest_pitch);
        }
        self.begin_turn(1.0);
    }

    fn return_to_setup(&mut self) {
        self.in_game_name_editor.blur();
        self.confetti.clear();
        self.show_highscores = false;
        self.mode = ScreenMode::Setup;
        self.ai_phase = AiPhase::Idle;
        self.status_message = t(self.lang, "status_setup_new").to_string();
    }

    fn open_highscores(&mut self) {
        self.in_game_name_editor.blur();
        self.setup.editor.blur();
        self.show_rules = false;
        self.show_lang_dialog = false;
        self.show_highscores = true;
        if self.persist_data {
            self.highscores = highscores::load();
        }
    }

    fn enter_game_over(&mut self, sw: f32, sh: f32) {
        if self.persist_data && !matches!(self.mode, ScreenMode::GameOver { .. }) {
            highscores::record_game(&self.players);
            self.highscores = highscores::load();
        }
        self.in_game_name_editor.blur();
        self.mode = ScreenMode::GameOver {
            inspect_board: false,
        };
        self.status_message = t(self.lang, "status_all_rounds").to_string();
        // Konfetti am Ende nur für Menschen – nicht für Computer-Spieler.
        // Auslösen, wenn ein menschlicher Spieler (allein oder gleichauf) vorne liegt.
        if self.confetti_allowed() {
            let seed = self.rng.next_u64();
            self.confetti.trigger(sw, sh, seed);
        } else {
            self.confetti.clear();
        }
    }

    /// Whether end-of-game confetti may fire.
    /// Rule (user follow-up): confetti at the end must NOT come for computer players —
    /// it only fires when at least one human player shares the top score.
    fn confetti_allowed(&self) -> bool {
        if self.players.is_empty() {
            return false;
        }
        let top = self
            .players
            .iter()
            .map(|p| p.card.grand_total())
            .max()
            .unwrap_or(0);
        self.players
            .iter()
            .any(|p| p.kind == PlayerKind::Human && p.card.grand_total() == top)
    }

    fn begin_turn(&mut self, ai_speed_scale: f32) {
        self.rolls_used = 0;
        self.keyboard_cat = None;
        for d in &mut self.dice {
            d.held = false;
        }
        let p = &self.players[self.active_player];
        match p.kind {
            PlayerKind::Human => {
                self.ai_phase = AiPhase::Idle;
                self.status_message = fmt1(t(self.lang, "status_your_turn"), &p.name);
            }
            PlayerKind::Computer => {
                self.ai_phase = AiPhase::WaitingToRoll;
                self.ai_timer = 0.55 / ai_speed_scale;
                self.status_message = fmt1(t(self.lang, "status_ai_cup"), &p.name);
            }
        }
    }

    fn dice_values(&self) -> [u8; 5] {
        [
            self.dice[0].value,
            self.dice[1].value,
            self.dice[2].value,
            self.dice[3].value,
            self.dice[4].value,
        ]
    }

    fn any_die_rolling(&self) -> bool {
        self.dice.iter().any(|d| d.is_rolling)
    }

    fn roll_unheld_dice(&mut self) {
        if self.rolls_used >= 3 || self.any_die_rolling() {
            return;
        }
        let mut rolled_any = false;
        for i in 0..5 {
            if !self.dice[i].held {
                let v = self.rng.die();
                let seed = self.rng.next_u64();
                self.dice[i].trigger_roll(v, i, seed);
                rolled_any = true;
            }
        }
        if !rolled_any {
            return;
        }
        self.rolls_used += 1;
        let p = &self.players[self.active_player];
        if p.kind == PlayerKind::Human {
            if self.rolls_used < 3 {
                self.status_message = fmt1(t(self.lang, "status_roll_n"), self.rolls_used);
            } else {
                self.status_message = t(self.lang, "status_rolls_done").to_string();
            }
        } else {
            self.status_message = fmt2(t(self.lang, "status_ai_rolling"), &p.name, self.rolls_used);
        }
    }

    fn toggle_hold(&mut self, index: usize) {
        if index >= 5 || self.rolls_used == 0 || self.rolls_used >= 3 || self.any_die_rolling() {
            return;
        }
        self.dice[index].held = !self.dice[index].held;
    }

    fn commit_score(&mut self, cat: Category, ai_speed_scale: f32) -> bool {
        if self.rolls_used == 0 || self.any_die_rolling() {
            return false;
        }
        let pi = self.active_player;
        if self.players[pi].card.is_filled(cat) {
            return false;
        }
        let dice_vals = self.dice_values();
        let joker = self.players[pi].card.kniffel_scored_50();
        let pts = score_category(dice_vals, cat, joker);
        // Official Kniffel rule: an extra Kniffel while Kniffel is already scored
        // adds +100 to the Kniffel row itself (50 -> 150 -> 250 ...).
        let extra_kniffel = rules::kniffel_extra_bonus(dice_vals, &self.players[pi].card);
        self.players[pi].card.set(cat, pts);
        if extra_kniffel > 0 {
            let kniffel_total = self.players[pi].card.add_extra_kniffel();
            let name = self.players[pi].name.clone();
            self.status_message = fmt4(
                t(self.lang, "status_extra_kniffel"),
                name,
                kniffel_total,
                pts,
                cat.label(self.lang),
            );
        }
        self.last_scored = Some((pi, cat, 0.55));
        self.ai_phase = AiPhase::Idle;

        // Check if everyone finished all 13 rounds
        if self.players.iter().all(|p| p.card.is_complete()) {
            self.enter_game_over(screen_width().max(800.0), screen_height().max(600.0));
            return true;
        }

        // Advance to next player
        self.active_player = (self.active_player + 1) % self.players.len();
        if self.active_player == 0 {
            self.round += 1;
        }
        self.begin_turn(ai_speed_scale);
        true
    }

    fn step_ai(&mut self, dt: f32, speed_scale: f32) {
        if self.mode != ScreenMode::Playing {
            return;
        }
        if self.players[self.active_player].kind != PlayerKind::Computer {
            return;
        }
        if self.any_die_rolling() {
            return;
        }

        self.ai_timer -= dt;
        if self.ai_timer > 0.0 {
            return;
        }

        match self.ai_phase {
            AiPhase::WaitingToRoll => {
                self.roll_unheld_dice();
                self.ai_phase = AiPhase::Idle;
                self.ai_timer = 0.45 / speed_scale;
            }
            AiPhase::Idle => {
                // Finished a roll — decide whether to hold & reroll or score now
                let vals = self.dice_values();
                let card = &self.players[self.active_player].card;
                match choose_hold_or_score_p(vals, self.rolls_used, card, &self.ai_params) {
                    AiRollDecision::Reroll(hold_flags) => {
                        let any_unheld = hold_flags.iter().any(|&h| !h);
                        if any_unheld && self.rolls_used < 3 {
                            for i in 0..5 {
                                self.dice[i].held = hold_flags[i];
                            }
                            let kept_count = hold_flags.iter().filter(|&&h| h).count();
                            let name = &self.players[self.active_player].name;
                            self.status_message = if kept_count > 0 {
                                fmt2(t(self.lang, "status_ai_holds"), name, kept_count)
                            } else {
                                fmt1(t(self.lang, "status_ai_reroll_all"), name)
                            };
                            self.ai_phase = AiPhase::WaitingAfterHold;
                            self.ai_timer = 0.55 / speed_scale;
                        } else {
                            let cat = choose_best_category_p(vals, card, &self.ai_params);
                            self.enter_ai_highlight(cat, speed_scale);
                        }
                    }
                    AiRollDecision::ScoreNow(cat) => {
                        self.enter_ai_highlight(cat, speed_scale);
                    }
                }
            }
            AiPhase::WaitingAfterHold => {
                self.roll_unheld_dice();
                self.ai_phase = AiPhase::Idle;
                self.ai_timer = 0.45 / speed_scale;
            }
            AiPhase::HighlightingCategory(cat) => {
                self.commit_score(cat, speed_scale);
            }
        }
    }

    fn enter_ai_highlight(&mut self, cat: Category, speed_scale: f32) {
        let vals = self.dice_values();
        let p = &self.players[self.active_player];
        let pts = score_category(vals, cat, p.card.kniffel_scored_50());
        self.status_message = fmt3(
            t(self.lang, "status_ai_scores"),
            &p.name,
            pts,
            cat.label(self.lang),
        );
        self.ai_phase = AiPhase::HighlightingCategory(cat);
        self.ai_timer = 0.65 / speed_scale;
    }

    /// Switch UI language; renames untouched default names and remembers the choice.
    fn set_lang(&mut self, lang: Lang) {
        settings::save_lang(lang);
        if self.lang == lang {
            return;
        }
        let old = self.lang;
        self.lang = lang;
        for i in 0..4 {
            let kind = self.setup.slots[i].kind;
            if self.setup.slots[i].name == default_player_name(kind, i, old) {
                self.setup.slots[i].name = default_player_name(kind, i, lang);
            }
        }
        for p in &mut self.players {
            // find slot index = color_index for default-name matching
            let i = p.color_index;
            if p.name == default_player_name(p.kind, i, old) {
                p.name = default_player_name(p.kind, i, lang);
            }
        }
        for (i, p) in self.players.iter().enumerate() {
            if i < 4 {
                self.setup.slots[i].name = p.name.clone();
            }
        }
        self.refresh_status();
    }

    /// Remember the current setup names when they differ from the last saved set.
    fn persist_player_names(&mut self) {
        if !self.persist_data {
            return;
        }
        let names = self.setup.names();
        if names != self.saved_player_names {
            settings::save_player_names(&names);
            self.saved_player_names = names;
        }
    }

    /// Re-render the current status line in the active language.
    fn refresh_status(&mut self) {
        match self.mode {
            ScreenMode::Setup => {
                self.status_message = t(self.lang, "status_setup").to_string();
            }
            ScreenMode::Playing => {
                let p = &self.players[self.active_player];
                match p.kind {
                    PlayerKind::Human => {
                        if self.rolls_used == 0 {
                            self.status_message = fmt1(t(self.lang, "status_your_turn"), &p.name);
                        } else if self.rolls_used < 3 {
                            self.status_message =
                                fmt1(t(self.lang, "status_roll_n"), self.rolls_used);
                        } else {
                            self.status_message = t(self.lang, "status_rolls_done").to_string();
                        }
                    }
                    PlayerKind::Computer => {
                        self.status_message = fmt1(t(self.lang, "status_ai_cup"), &p.name);
                    }
                }
            }
            ScreenMode::GameOver { .. } => {
                self.status_message = t(self.lang, "status_all_rounds").to_string();
            }
        }
    }

    fn cycle_keyboard_category(&mut self, dir: i32) {
        let card = &self.players[self.active_player].card;
        let open: Vec<Category> = Category::ALL
            .iter()
            .copied()
            .filter(|&c| !card.is_filled(c))
            .collect();
        if open.is_empty() {
            self.keyboard_cat = None;
            return;
        }
        let next = match self
            .keyboard_cat
            .and_then(|c| open.iter().position(|&o| o == c))
        {
            Some(pos) => {
                let len = open.len() as i32;
                let idx = (pos as i32 + dir).rem_euclid(len) as usize;
                open[idx]
            }
            None => {
                if dir >= 0 {
                    open[0]
                } else {
                    *open.last().unwrap()
                }
            }
        };
        self.keyboard_cat = Some(next);
    }

    /// [Enter] auto-fill ("das dunkel unterlegte Feld automatisch ausfüllen"):
    /// commit the currently highlighted open field with the score for the current dice.
    /// Falls back to the best-marked field, then to any still-open field. No-op when
    /// nothing can be scored. Returns whether a score was entered.
    fn enter_auto_fill(&mut self, ai_speed_scale: f32) -> bool {
        if self.rolls_used == 0 || self.any_die_rolling() {
            return false;
        }
        let active = self.active_player;
        let card = &self.players[active].card;
        let dice_vals = self.dice_values();
        let chosen = self
            .keyboard_cat
            .filter(|&c| !card.is_filled(c))
            .or_else(|| rules::best_categories(card, dice_vals).into_iter().next())
            .or_else(|| Category::ALL.iter().copied().find(|&c| !card.is_filled(c)));
        match chosen {
            Some(cat) => self.commit_score(cat, ai_speed_scale),
            None => false,
        }
    }
}

/// End-of-game confetti rule check (user follow-up): confetti at the end must NOT
/// come for computer players — only when at least one human shares the top score.
fn confetti_rule_check() -> bool {
    let make = |kinds: &[PlayerKind], winner_idx: usize, winner_pts: u32| -> GameState {
        let mut g = GameState::new(Some(7), false);
        g.players = kinds
            .iter()
            .enumerate()
            .map(|(i, &k)| Player::new(format!("P{}", i + 1), k, i))
            .collect();
        for p in g.players.iter_mut() {
            for c in Category::ALL {
                p.card.set(c, 0);
            }
        }
        g.players[winner_idx].card.set(Category::Chance, winner_pts);
        g.mode = ScreenMode::Playing;
        g
    };

    // 1) Computer-only game, computer wins -> NO confetti
    let mut c1 = make(&[PlayerKind::Computer], 0, 24);
    c1.enter_game_over(1280.0, 800.0);
    let computer_only_ok = !c1.confetti.is_active() && !c1.confetti_allowed();

    // 2) Human + Computer, COMPUTER wins strictly -> NO confetti
    let mut c2 = make(&[PlayerKind::Human, PlayerKind::Computer], 1, 24);
    c2.enter_game_over(1280.0, 800.0);
    let computer_wins_ok = !c2.confetti.is_active() && !c2.confetti_allowed();

    // 3) Human + Computer, HUMAN wins strictly -> confetti fires
    let mut c3 = make(&[PlayerKind::Human, PlayerKind::Computer], 0, 24);
    c3.enter_game_over(1280.0, 800.0);
    let human_wins_ok = c3.confetti.is_active() && c3.confetti_allowed();

    // 4) Human + Computer tied for first -> confetti fires (a human shares the top score)
    let mut c4 = make(&[PlayerKind::Human, PlayerKind::Computer], 0, 24);
    c4.players[1].card.set(Category::Chance, 24);
    c4.enter_game_over(1280.0, 800.0);
    let human_tie_ok = c4.confetti.is_active() && c4.confetti_allowed();

    // 5) Single human player -> confetti fires
    let mut c5 = make(&[PlayerKind::Human], 0, 24);
    c5.enter_game_over(1280.0, 800.0);
    let solo_human_ok = c5.confetti.is_active() && c5.confetti_allowed();

    computer_only_ok && computer_wins_ok && human_wins_ok && human_tie_ok && solo_human_ok
}

/// Load computer-player AI parameters. Optional `ai_optimized.json`
/// (produced by the `kniffel-ai` optimiser) overrides the built-in baseline.
/// `KNIFFEL_AI_PARAMS` env var points at an explicit file. Falls back to baseline.
fn load_ai_params() -> AiParams {
    let mut candidates: Vec<std::path::PathBuf> = Vec::new();
    if let Ok(p) = std::env::var("KNIFFEL_AI_PARAMS") {
        candidates.push(p.into());
    }
    candidates.push("ai_optimized.json".into());
    candidates.push("app/ai_optimized.json".into());
    for path in candidates {
        if let Ok(text) = std::fs::read_to_string(&path) {
            if let Ok(p) = serde_json::from_str::<AiParams>(&text) {
                return p;
            }
        }
    }
    AiParams::baseline()
}

fn default_player_name(kind: PlayerKind, idx: usize, lang: Lang) -> String {
    match kind {
        PlayerKind::Human => fmt1(t(lang, "player_default"), idx + 1),
        PlayerKind::Computer => fmt1(t(lang, "computer_default"), idx + 1),
    }
}

fn build_players_from_setup(setup: &SetupState, lang: Lang) -> Vec<Player> {
    let mut players = Vec::with_capacity(setup.player_count);
    for i in 0..setup.player_count {
        let raw_name = setup.slots[i].name.trim();
        let name = if raw_name.is_empty() {
            match setup.slots[i].kind {
                PlayerKind::Human => fmt1(t(lang, "player_default"), i + 1),
                PlayerKind::Computer => fmt1(t(lang, "computer_default"), i + 1),
            }
        } else {
            raw_name.to_string()
        };
        players.push(Player::new(name, setup.slots[i].kind, i));
    }
    players
}

#[derive(Serialize)]
struct SelfTestStep {
    step: String,
    passed: bool,
    detail: String,
}

#[derive(Serialize)]
struct SelfTestReport {
    version: u32,
    steps: Vec<SelfTestStep>,
}

struct SelfTestDriver {
    output_path: String,
    stage: u8,
    timer: f32,
    move_passed: bool,
    move_detail: String,
    act_passed: bool,
    act_detail: String,
    hud_passed: bool,
    hud_detail: String,
    saved_held_values: [u8; 2],
    human_scored_cat: Option<Category>,
    human_bonus_status: i32,
    frames: u32,
}

impl SelfTestDriver {
    fn new(output_path: String) -> Self {
        Self {
            output_path,
            stage: 0,
            timer: 0.0,
            move_passed: false,
            move_detail: String::new(),
            act_passed: false,
            act_detail: String::new(),
            hud_passed: false,
            hud_detail: String::new(),
            saved_held_values: [0, 0],
            human_scored_cat: None,
            human_bonus_status: 0,
            frames: 0,
        }
    }

    fn tick(&mut self, game: &mut GameState, dt: f32, hud_ok: bool) -> bool {
        self.frames += 1;
        self.timer += dt;
        const AI_SPEED: f32 = 3.2;

        match self.stage {
            0 => {
                // Start from Setup screen just like a player: 2 players (Human with custom name + Computer)
                if self.frames >= 8 {
                    game.setup.player_count = 2;
                    game.setup.slots[0].kind = PlayerKind::Human;
                    game.setup.slots[0].name = "Anna".to_string();
                    game.setup.slots[1].kind = PlayerKind::Computer;
                    game.start_game();
                    self.stage = 1;
                    self.timer = 0.0;
                }
            }
            1 => {
                // Human triggers Roll 1
                if self.timer >= 0.12 {
                    game.roll_unheld_dice();
                    self.stage = 2;
                    self.timer = 0.0;
                }
            }
            2 => {
                // Wait for 3D dice roll animation to settle, then hold dice 0 and 2 and move category cursor
                if !game.any_die_rolling() && self.timer >= 0.10 {
                    game.toggle_hold(0);
                    game.toggle_hold(2);
                    self.saved_held_values = [game.dice[0].value, game.dice[2].value];
                    game.cycle_keyboard_category(1);
                    game.cycle_keyboard_category(1);
                    self.stage = 3;
                    self.timer = 0.0;
                }
            }
            3 => {
                // Allow dice hold lerp to move dice into the Behalten rail, then verify movement & trigger Roll 2
                if self.timer >= 0.30 {
                    let moved_0 = game.dice[0].held && game.dice[0].hold_lerp > 0.7;
                    let moved_2 = game.dice[2].held && game.dice[2].hold_lerp > 0.7;
                    let cat_nav = game.keyboard_cat.is_some();
                    self.move_passed = moved_0 && moved_2 && cat_nav;
                    self.move_detail = format!(
                        "held dice 1 & 3 moved into Behalten rail (lerp {:.2}, {:.2}); keyboard category cursor selected {:?}",
                        game.dice[0].hold_lerp, game.dice[2].hold_lerp, game.keyboard_cat
                    );
                    game.roll_unheld_dice();
                    self.stage = 4;
                    self.timer = 0.0;
                }
            }
            4 => {
                // Wait for Roll 2 to settle, verify held dice kept values, then score Vierer (upper category) to verify Bonusstatus
                if !game.any_die_rolling() && self.timer >= 0.12 {
                    let held_preserved = game.dice[0].value == self.saved_held_values[0]
                        && game.dice[2].value == self.saved_held_values[1];
                    let cat = Category::Vierer;
                    let expected_pts = score_category(game.dice_values(), cat, false);
                    let expected_delta = (expected_pts as i32) - 12;
                    let committed = game.commit_score(cat, AI_SPEED);
                    let actual_status = game.players[0].card.bonus_status();
                    self.human_scored_cat = Some(cat);
                    self.human_bonus_status = actual_status;
                    if !held_preserved || !committed || actual_status != expected_delta {
                        self.act_passed = false;
                        self.act_detail = format!(
                            "human roll/score mismatch: held_preserved={}, committed={}, bonus_status={} vs expected {}",
                            held_preserved, committed, actual_status, expected_delta
                        );
                    }
                    self.stage = 5;
                    self.timer = 0.0;
                }
            }
            5 => {
                // Watch Computer player complete its full turn and hand control back to Player 1 in Round 2
                game.step_ai(dt, AI_SPEED);
                if game.active_player == 0 && game.round == 2 {
                    let cpu_filled = game.players[1].card.filled_count();
                    let cpu_total = game.players[1].card.grand_total();
                    let human_pts = game.players[0]
                        .card
                        .get(self.human_scored_cat.unwrap_or(Category::Vierer))
                        .unwrap_or(0);
                    let bonus_ok = self.human_bonus_status == (human_pts as i32 - 12);
                    let custom_name_ok = game.players[0].name == "Anna";
                    // Verify end-of-game confetti trigger activates cleanly and stops after 10 seconds
                    let sw_test = screen_width().max(800.0);
                    let sh_test = screen_height().max(600.0);
                    game.confetti.trigger(sw_test, sh_test, 42);
                    let confetti_started = game.confetti.is_active();
                    for _ in 0..205 {
                        game.confetti.update(0.05, sw_test, sh_test);
                    }
                    let confetti_stopped = !game.confetti.is_active();
                    let confetti_ok = confetti_started && confetti_stopped;
                    game.confetti.clear();
                    // Verify end-of-game confetti rule: NEVER for computer players,
                    // fires only when a human shares the top score.
                    let confetti_rule_ok = confetti_rule_check();
                    self.act_passed = cpu_filled == 1
                        && bonus_ok
                        && custom_name_ok
                        && confetti_ok
                        && confetti_rule_ok;
                    self.act_detail = format!(
                        "custom name '{}', rolled 2x, scored Vierer={} pts (Bonusstatus {}), Computer 2 completed turn (1 category, {} pts) to Round 2, confetti stops after 10s",
                        game.players[0].name,
                        human_pts,
                        format_par_delta(self.human_bonus_status),
                        cpu_total
                    );
                    self.hud_passed = hud_ok
                        && game
                            .dice
                            .iter()
                            .all(|d| d.last_rect.w > 20.0 && d.last_rect.h > 20.0);
                    self.hud_detail = format!(
                        "drawn 5 3D dice, active player banner, Bonusstatus ({}), roll counter, and 13-category scorecard for {} players",
                        format_par_delta(self.human_bonus_status),
                        game.players.len()
                    );
                    self.write_report();
                    return true;
                } else if self.timer > 12.0 {
                    // Safety timeout so self-test always exits cleanly
                    self.act_passed = false;
                    self.act_detail = "Computer player turn timed out".to_string();
                    self.hud_passed = hud_ok;
                    self.hud_detail = "HUD rendered before timeout".to_string();
                    self.write_report();
                    return true;
                }
            }
            _ => return true,
        }

        false
    }

    fn write_report(&self) {
        let report = SelfTestReport {
            version: 1,
            steps: vec![
                SelfTestStep {
                    step: "move".to_string(),
                    passed: self.move_passed,
                    detail: self.move_detail.clone(),
                },
                SelfTestStep {
                    step: "act".to_string(),
                    passed: self.act_passed,
                    detail: self.act_detail.clone(),
                },
                SelfTestStep {
                    step: "hud".to_string(),
                    passed: self.hud_passed,
                    detail: self.hud_detail.clone(),
                },
            ],
        };
        if let Some(parent) = Path::new(&self.output_path).parent() {
            if !parent.as_os_str().is_empty() {
                let _ = std::fs::create_dir_all(parent);
            }
        }
        if let Ok(json) = serde_json::to_string_pretty(&report) {
            let _ = std::fs::write(&self.output_path, json);
        }
    }
}

fn save_screenshot_png(path: &str) {
    if let Some(parent) = Path::new(path).parent() {
        if !parent.as_os_str().is_empty() {
            let _ = std::fs::create_dir_all(parent);
        }
    }
    let img = get_screen_data();
    img.export_png(path);
}

#[macroquad::main(window_conf)]
async fn main() {
    let cli = parse_cli();
    let fonts = Fonts::load();
    let deterministic = if cli.self_test_path.is_some() {
        Some(0xC0FF_EE42_1337_55AA)
    } else {
        None
    };
    // Self-test and screenshot previews must not overwrite the real user names.
    let persist_data =
        cli.self_test_path.is_none() && !cli.preview_playing && !cli.preview_gameover;

    let mut game = GameState::new(deterministic, persist_data);

    // Optional visual-inspection preview modes (only when explicitly passed via CLI)
    if cli.preview_playing {
        game.setup.player_count = 2;
        game.setup.slots[0].name = "Anna".into();
        game.setup.slots[1].name = "Max (KI)".into();
        game.start_game();
        game.players[0].card.set(Category::Vierer, 16);
        game.players[0].card.set(Category::Fuenfer, 10);
        game.players[1].card.set(Category::Sechser, 18);
        game.players[1].card.set(Category::FullHouse, 25);
        game.round = 3;
        game.rolls_used = 1;
        let preview_vals = [1u8, 4, 4, 5, 6];
        for (i, &v) in preview_vals.iter().enumerate() {
            game.dice[i].value = v;
            game.dice[i].end_rot =
                target_rot_for_value(v, game.dice[i].rest_yaw, game.dice[i].rest_pitch);
            game.dice[i].held = i == 1 || i == 2;
            game.dice[i].hold_lerp = if game.dice[i].held { 1.0 } else { 0.0 };
        }
    } else if cli.preview_gameover {
        game.setup.player_count = 3;
        game.setup.slots[0].name = "Anna".into();
        game.setup.slots[1].name = "Computer 2".into();
        game.setup.slots[2].name = "Lukas".into();
        game.start_game();
        let sample_scores: [[u32; 13]; 3] = [
            [3, 6, 9, 16, 15, 18, 22, 24, 25, 30, 40, 50, 24],
            [2, 6, 9, 12, 15, 18, 20, 18, 25, 30, 40, 0, 21],
            [3, 4, 9, 16, 10, 18, 19, 0, 25, 30, 0, 50, 19],
        ];
        for (pi, sc) in sample_scores.iter().enumerate() {
            for (ci, &pts) in sc.iter().enumerate() {
                game.players[pi].card.set(Category::ALL[ci], pts);
            }
        }
        game.enter_game_over(1280.0, 800.0);
    }

    let mut self_test = cli.self_test_path.clone().map(SelfTestDriver::new);
    let mut frame_count: u32 = 0;

    loop {
        let dt = get_frame_time().clamp(0.001, 0.05);
        game.idle_time += dt;
        frame_count += 1;

        let sw = screen_width();
        let sh = screen_height();
        let layout = Layout::compute(sw, sh);
        let mouse: Vec2 = mouse_position().into();
        let mouse_clicked = is_mouse_button_pressed(MouseButton::Left) && self_test.is_none();
        // Clicks that may reach the game/setup/overlays underneath a modal dialog.
        let ui_clicked = mouse_clicked && !modal_blocks_underlying_input(&game);

        // Update animations
        for d in &mut game.dice {
            d.update(dt);
        }
        if let Some((_, _, ref mut t)) = game.last_scored {
            *t = (*t - dt).max(0.0);
        }
        game.confetti.update(dt, sw, sh);

        let mut setup_name_event = NameEditEvent::None;
        let mut in_game_name_event = NameEditEvent::None;

        if game.mode == ScreenMode::Setup {
            if self_test.is_none() && !modal_blocks_underlying_input(&game) {
                setup_name_event = handle_setup_text_input(&mut game.setup, dt, game.lang);
            }
        } else if game.mode == ScreenMode::Playing {
            if self_test.is_none() && !modal_blocks_underlying_input(&game) {
                in_game_name_event = handle_in_game_name_input(
                    &mut game.in_game_name_editor,
                    &mut game.players,
                    &mut game.setup,
                    dt,
                    game.lang,
                );
            }
        } else {
            // Drain stray character input on non-editable overlays
            while get_char_pressed().is_some() {}
        }

        let is_editing_in_game_name =
            game.in_game_name_editor.is_editing() || in_game_name_event == NameEditEvent::Confirmed;

        // Advance Computer AI in normal play (self-test ticks AI itself with accelerated speed)
        if self_test.is_none() && !game.show_rules && !game.show_lang_dialog {
            game.step_ai(dt, 1.0);
        }

        let is_playing = game.mode == ScreenMode::Playing;
        let active_is_human =
            is_playing && game.players[game.active_player].kind == PlayerKind::Human;
        let can_interact_dice = active_is_human
            && !game.show_rules
            && !game.show_lang_dialog
            && !is_editing_in_game_name
            && game.rolls_used > 0
            && game.rolls_used < 3
            && !game.any_die_rolling();
        let can_score_now = active_is_human
            && !game.show_rules
            && !game.show_lang_dialog
            && !is_editing_in_game_name
            && game.rolls_used > 0
            && !game.any_die_rolling();
        let can_roll_now = active_is_human
            && !game.show_rules
            && !game.show_lang_dialog
            && !is_editing_in_game_name
            && game.rolls_used < 3
            && !game.any_die_rolling()
            && game.dice.iter().any(|d| !d.held);

        let ai_preview_cat = match game.ai_phase {
            AiPhase::HighlightingCategory(cat) => Some(cat),
            _ => None,
        };

        // First draw scorecard to know if hovering an upper category previews Bonusstatus
        let dice_vals = game.dice_values();

        let mut quick_preview_bonus: Option<i32> = None;
        if can_score_now {
            if let Some(cat) = game.keyboard_cat {
                if cat.is_upper() && !game.players[game.active_player].card.is_filled(cat) {
                    let pts = score_category(
                        dice_vals,
                        cat,
                        game.players[game.active_player].card.kniffel_scored_50(),
                    );
                    if let Some(d) = rules::Scorecard::preview_par_delta(cat, pts) {
                        quick_preview_bonus =
                            Some(game.players[game.active_player].card.bonus_status() + d);
                    }
                }
            }
        }

        let mut hover_new = false;
        let hover_rules;

        if game.mode == ScreenMode::Setup {
            // Draw warm tabletop backdrop & left card frame, then Setup panel & live 3D showcase dice
            clear_background(Color::new(0.11, 0.14, 0.13, 1.0));
            draw_smooth_ellipse(
                sw * 0.5,
                sh * 0.35,
                sw * 0.68,
                sh * 0.55,
                Color::new(0.14, 0.19, 0.17, 0.48),
            );
            let lp = layout.left_panel;
            draw_rounded_rect(
                lp.x,
                lp.y,
                lp.w,
                lp.h,
                16.0,
                Color::new(0.14, 0.19, 0.17, 0.96),
            );
            draw_rounded_rect_lines(
                lp.x,
                lp.y,
                lp.w,
                lp.h,
                16.0,
                1.5,
                Color::new(0.32, 0.42, 0.36, 0.5),
            );
            fonts.draw(
                t(game.lang, "title"),
                lp.x + 18.0,
                lp.y + 34.0,
                26.0,
                Color::new(0.97, 0.89, 0.65, 1.0),
                true,
            );
            hover_rules = draw_button(
                &fonts,
                layout.rules_btn,
                t(game.lang, "rules"),
                14.0,
                Color::new(0.24, 0.30, 0.28, 1.0),
                Color::new(0.32, 0.40, 0.37, 1.0),
                Color::new(0.94, 0.95, 0.92, 1.0),
                true,
                mouse,
            );

            let hover_highscores = draw_button(
                &fonts,
                layout.highscores_btn,
                t(game.lang, "highscores"),
                13.0,
                Color::new(0.24, 0.30, 0.28, 1.0),
                Color::new(0.32, 0.40, 0.37, 1.0),
                Color::new(0.94, 0.95, 0.92, 1.0),
                true,
                mouse,
            );
            if hover_highscores && ui_clicked {
                game.open_highscores();
            }

            let clicked_start = draw_setup_panel(
                &fonts,
                &layout,
                &mut game.setup,
                mouse,
                ui_clicked,
                game.lang,
            );
            game.sync_preview_players();

            // Showcase 5 gently animated 3D rounded dice in the felt tray beneath the setup card
            let showcase_values = [1u8, 4, 4, 5, 6];
            let die_r = (layout.dice_size * 0.86).clamp(22.0, 32.0);
            for (i, &val) in showcase_values.iter().enumerate() {
                let c = setup_dice_center(&layout, i);
                let wave = (game.idle_time * 1.3 + i as f32 * 0.95).sin();
                let base_yaw = ((i as f32) - 2.0) * 0.14;
                let rot =
                    target_rot_for_value(val, base_yaw + wave * 0.16, 0.28 + wave.abs() * 0.08);
                let lift = (wave * 0.5 + 0.5) * 0.12;
                let rect = draw_die_3d(c, die_r, rot, lift, i == 1 || i == 2, false, false, false);
                game.dice[i].last_rect = rect;
            }

            // Keyboard Enter starts game ONLY when not editing (and not just confirmed) a player name
            let enter_start = self_test.is_none()
                && !modal_blocks_underlying_input(&game)
                && !game.setup.editor.is_editing()
                && setup_name_event != NameEditEvent::Confirmed
                && (is_key_pressed(KeyCode::Enter) || is_key_pressed(KeyCode::KpEnter));
            if clicked_start || enter_start {
                game.start_game();
            }
        } else {
            let (hn, hr) = draw_table_and_hud(
                &fonts,
                &layout,
                &game.players[game.active_player],
                game.round,
                game.rolls_used,
                &game.status_message,
                quick_preview_bonus,
                mouse,
                is_playing,
                game.lang,
            );
            hover_new = hn;
            hover_rules = hr;

            // Draw the 5 genuine 3D rounded dice (smoothly interpolating between arena & Behalten rail)
            let mut hovered_die: Option<usize> = None;
            for i in 0..5 {
                let arena_pos = layout.die_arena_center(i);
                let hold_pos = layout.die_hold_center(i);
                let mut pos = arena_pos.lerp(hold_pos, game.dice[i].hold_lerp);

                // During roll, scatter slightly from tossed start position back to arena center
                if game.dice[i].is_rolling {
                    let remain = (1.0 - game.dice[i].roll_t).powi(2);
                    pos += game.dice[i].scatter_start * remain;
                }

                let lift = game.dice[i].bounce_height();
                let rot = game.dice[i].current_rot();
                let hit_estimate = Rect::new(
                    pos.x - layout.dice_size * 1.25,
                    pos.y - layout.dice_size * 1.25,
                    layout.dice_size * 2.5,
                    layout.dice_size * 2.5,
                );
                let is_hov = can_interact_dice && rect_contains(hit_estimate, mouse);
                if is_hov {
                    hovered_die = Some(i);
                }

                let rect = draw_die_3d(
                    pos,
                    layout.dice_size,
                    rot,
                    lift,
                    game.dice[i].held,
                    is_hov,
                    can_interact_dice,
                    game.rolls_used == 0,
                );
                game.dice[i].last_rect = rect;

                // Crisp small badge on held dice or numbered hotkey hint
                if game.dice[i].held {
                    fonts.draw_centered(
                        t(game.lang, "held"),
                        pos.x,
                        pos.y + layout.dice_size * 1.22,
                        10.5,
                        Color::new(0.98, 0.85, 0.36, 0.95),
                        true,
                    );
                } else if game.rolls_used > 0 && !game.dice[i].is_rolling {
                    fonts.draw_centered(
                        &format!("[{}]", i + 1),
                        pos.x,
                        pos.y + layout.dice_size * 1.25,
                        11.0,
                        Color::new(0.76, 0.90, 0.82, 0.65),
                        false,
                    );
                }
            }

            if ui_clicked {
                if let Some(di) = hovered_die {
                    game.toggle_hold(di);
                }
            }

            // Roll button
            let roll_label = if game.mode != ScreenMode::Playing {
                t(game.lang, "game_over_label").to_string()
            } else if !active_is_human {
                fmt1(
                    t(game.lang, "ai_playing"),
                    &game.players[game.active_player].name,
                )
            } else if game.rolls_used == 0 {
                t(game.lang, "roll_btn").to_string()
            } else if game.rolls_used < 3 {
                let left = 3 - game.rolls_used;
                if game.dice.iter().all(|d| d.held) {
                    t(game.lang, "all_held").to_string()
                } else {
                    fmt1(t(game.lang, "reroll_left"), left)
                }
            } else {
                t(game.lang, "choose_field").to_string()
            };

            let hover_roll = draw_button(
                &fonts,
                layout.roll_button,
                &roll_label,
                17.5,
                Color::new(0.84, 0.62, 0.16, 1.0),
                Color::new(0.94, 0.72, 0.22, 1.0),
                Color::new(0.11, 0.10, 0.08, 1.0),
                can_roll_now,
                mouse,
            );
            if hover_roll && mouse_clicked && can_roll_now {
                game.roll_unheld_dice();
            }

            // Game Over inspect banner button so user can re-open podium overlay
            if let ScreenMode::GameOver {
                inspect_board: true,
            } = game.mode
            {
                let back_btn = Rect::new(
                    layout.left_panel.x + (layout.left_panel.w - 230.0) * 0.5,
                    layout.roll_button.y,
                    230.0,
                    50.0,
                );
                if draw_button(
                    &fonts,
                    back_btn,
                    t(game.lang, "show_winners"),
                    16.0,
                    Color::new(0.14, 0.52, 0.32, 1.0),
                    Color::new(0.18, 0.62, 0.38, 1.0),
                    WHITE,
                    true,
                    mouse,
                ) && ui_clicked
                {
                    game.mode = ScreenMode::GameOver {
                        inspect_board: false,
                    };
                }
            }
        }

        // Draw the full Kniffel Scorecard on the right panel (visible in ALL modes!)
        let allow_header_rename =
            game.mode == ScreenMode::Playing && !game.show_rules && !game.show_lang_dialog;
        let sc_out = draw_scorecard(
            &fonts,
            &layout,
            &game.players,
            game.active_player,
            dice_vals,
            can_score_now,
            game.keyboard_cat,
            ai_preview_cat,
            game.last_scored,
            allow_header_rename,
            if allow_header_rename {
                Some(&game.in_game_name_editor)
            } else {
                None
            },
            mouse,
            ui_clicked,
            game.lang,
        );

        // Handle inline player name clicking on the Scorecard header during gameplay
        if allow_header_rename {
            if let Some(pi) = sc_out.clicked_player_header {
                if let Some(prev) = game.in_game_name_editor.active_slot {
                    if prev != pi && game.players[prev].name.trim().is_empty() {
                        game.players[prev].name = game.setup.default_name_for(prev, game.lang);
                        if prev < 4 {
                            game.setup.slots[prev].name = game.players[prev].name.clone();
                        }
                    }
                }
                game.in_game_name_editor.focus(pi);
            } else if mouse_clicked && game.in_game_name_editor.is_editing() {
                if let Some(prev) = game.in_game_name_editor.active_slot {
                    if game.players[prev].name.trim().is_empty() {
                        game.players[prev].name = game.setup.default_name_for(prev, game.lang);
                    } else {
                        game.players[prev].name = game.players[prev].name.trim().to_string();
                    }
                    if prev < 4 {
                        game.setup.slots[prev].name = game.players[prev].name.clone();
                    }
                }
                game.in_game_name_editor.blur();
            }
        }

        // If hovering over an upper category on the scorecard, keep left Bonusstatus pill synced on next frame
        if let Some(cat) = sc_out.hovered_category {
            game.keyboard_cat = Some(cat);
        }

        if let Some(cat) = sc_out.clicked_category {
            game.commit_score(cat, 1.0);
        }

        // Top utility button clicks
        if ui_clicked {
            if hover_new {
                game.return_to_setup();
            } else if hover_rules {
                game.in_game_name_editor.blur();
                game.show_rules = true;
            }
        }

        // Keyboard shortcuts during gameplay (suppressed while typing a player name)
        if self_test.is_none()
            && !game.show_rules
            && !game.show_lang_dialog
            && !game.show_highscores
            && game.mode == ScreenMode::Playing
            && !is_editing_in_game_name
        {
            if is_key_pressed(KeyCode::Space) && can_roll_now {
                game.roll_unheld_dice();
            }
            if can_interact_dice {
                if is_key_pressed(KeyCode::Key1) {
                    game.toggle_hold(0);
                }
                if is_key_pressed(KeyCode::Key2) {
                    game.toggle_hold(1);
                }
                if is_key_pressed(KeyCode::Key3) {
                    game.toggle_hold(2);
                }
                if is_key_pressed(KeyCode::Key4) {
                    game.toggle_hold(3);
                }
                if is_key_pressed(KeyCode::Key5) {
                    game.toggle_hold(4);
                }
            }
            if can_score_now {
                if is_key_pressed(KeyCode::Down) {
                    game.cycle_keyboard_category(1);
                }
                if is_key_pressed(KeyCode::Up) {
                    game.cycle_keyboard_category(-1);
                }
                // [Enter] / [Num-Enter]: auto-fill the darkly highlighted field ("dunkel
                // unterlegtes Feld"). The highlighted open field wins; if none is explicitly
                // selected, fall back to the best-marked field, then to any open field.
                let enter_pressed =
                    is_key_pressed(KeyCode::Enter) || is_key_pressed(KeyCode::KpEnter);
                if enter_pressed {
                    game.enter_auto_fill(1.0);
                }
            }
            if is_key_pressed(KeyCode::R) {
                game.show_rules = true;
            }
            if is_key_pressed(KeyCode::N) {
                game.return_to_setup();
            }
        } else if self_test.is_none() && game.show_lang_dialog && is_key_pressed(KeyCode::Escape) {
            game.show_lang_dialog = false;
        } else if self_test.is_none() && game.show_highscores && is_key_pressed(KeyCode::Escape) {
            game.show_highscores = false;
        } else if self_test.is_none() && game.show_rules && is_key_pressed(KeyCode::Escape) {
            game.show_rules = false;
        }

        // Overlays (Game Over with layered confetti celebration, and Rules)
        match game.mode {
            ScreenMode::GameOver {
                inspect_board: false,
            } => {
                draw_game_over_backdrop(sw, sh);
                game.confetti.draw_layer(false);
                let action = draw_game_over_overlay(
                    &fonts,
                    sw,
                    sh,
                    &game.players,
                    mouse,
                    ui_clicked,
                    game.lang,
                );
                game.confetti.draw_layer(true);
                match action {
                    GameOverAction::PlayAgain => game.start_game(),
                    GameOverAction::NewSetup => game.return_to_setup(),
                    GameOverAction::InspectBoard => {
                        game.mode = ScreenMode::GameOver {
                            inspect_board: true,
                        };
                    }
                    GameOverAction::Highscores => game.open_highscores(),
                    GameOverAction::None => {}
                }
            }
            ScreenMode::GameOver {
                inspect_board: true,
            } => {
                // Keep festive gentle confetti drifting while inspecting the final scorecard
                game.confetti.draw_layer(false);
                game.confetti.draw_layer(true);
            }
            _ => {}
        }

        if game.show_highscores {
            match draw_highscores_overlay(
                &fonts,
                sw,
                sh,
                &game.highscores,
                game.highscore_tab,
                mouse,
                mouse_clicked,
                game.lang,
            ) {
                HighscoreAction::Close => game.show_highscores = false,
                HighscoreAction::Tab(tab) => game.highscore_tab = tab,
                HighscoreAction::None => {}
            }
        }

        if game.show_rules {
            if draw_rules_overlay(
                &fonts,
                sw,
                sh,
                mouse,
                mouse_clicked && !game.show_lang_dialog,
                game.lang,
            ) {
                game.show_rules = false;
            }
        }

        // Globe button opens the language dialog (top right of the left panel).
        let mut lang_button_clicked = false;
        if !game.show_rules && !game.show_highscores {
            let lr = layout.lang_switch;
            if draw_lang_button(
                &fonts,
                lr,
                game.lang,
                mouse,
                mouse_clicked,
                game.show_lang_dialog,
            ) {
                lang_button_clicked = true;
                if let Some(prev) = game.setup.editor.active_slot {
                    game.setup.normalize_blank_slot(prev, game.lang);
                }
                game.setup.editor.blur();
                game.in_game_name_editor.blur();
                game.show_lang_dialog = !game.show_lang_dialog;
            }
        }

        if game.show_lang_dialog && !game.show_highscores {
            match draw_language_dialog(
                &fonts,
                sw,
                sh,
                game.lang,
                game.lang,
                mouse,
                mouse_clicked && !lang_button_clicked,
            ) {
                LangDialogAction::Select(lang) => {
                    game.set_lang(lang);
                    game.show_lang_dialog = false;
                }
                LangDialogAction::Close => game.show_lang_dialog = false,
                LangDialogAction::None => {}
            }
        }

        // Persist player names as soon as they change (typing, language switch, ...).
        game.persist_player_names();

        // Automated --self-test driver
        if let Some(ref mut driver) = self_test {
            if driver.tick(&mut game, dt, sc_out.hud_bounds_valid) {
                next_frame().await;
                std::process::exit(0);
            }
        }

        // Automated --screenshot capture after 120 rendered frames
        if let Some(ref shot_path) = cli.screenshot_path {
            if frame_count >= 120 {
                save_screenshot_png(shot_path);
                std::process::exit(0);
            }
        }

        next_frame().await;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn playing_game_with_dice(dice: [u8; 5]) -> GameState {
        let mut g = GameState::new(Some(42), false);
        g.players = vec![Player::new("A".into(), PlayerKind::Human, 0)];
        g.active_player = 0;
        g.mode = ScreenMode::Playing;
        g.round = 1;
        g.rolls_used = 1;
        for (i, d) in g.dice.iter_mut().enumerate() {
            d.value = dice[i];
            d.is_rolling = false;
            d.held = false;
        }
        g
    }

    // [Enter] auto-fills the darkly highlighted field with the score for the current dice.
    #[test]
    fn test_enter_auto_fill_commits_highlighted_field() {
        let mut g = playing_game_with_dice([4, 4, 4, 4, 1]);
        g.keyboard_cat = Some(Category::Vierer);
        assert!(g.enter_auto_fill(1.0));
        assert_eq!(g.players[0].card.get(Category::Vierer), Some(16));
        assert!(g.players[0].card.is_filled(Category::Vierer));
    }

    // [Enter] with no explicit selection falls back to the best-marked field.
    #[test]
    fn test_enter_auto_fill_falls_back_to_best() {
        let mut g = playing_game_with_dice([4, 4, 4, 4, 1]);
        g.keyboard_cat = None;
        assert!(g.enter_auto_fill(1.0));
        // four identical -> matching open upper preferred (Auswahl.md rule A)
        assert_eq!(g.players[0].card.get(Category::Vierer), Some(16));
    }

    // [Enter] can scratch (enter 0) a field when nothing scores, but needs a roll first.
    #[test]
    fn test_enter_auto_fill_requires_roll_and_can_scratch() {
        let mut g = playing_game_with_dice([1, 1, 1, 1, 1]);
        g.rolls_used = 0;
        assert!(!g.enter_auto_fill(1.0)); // no roll yet -> nothing to fill
        g.rolls_used = 1;
        g.keyboard_cat = Some(Category::Sechser);
        assert!(g.enter_auto_fill(1.0));
        assert_eq!(g.players[0].card.get(Category::Sechser), Some(0)); // scratched
    }

    // User report repro: roll a Kniffel, then roll a Kniffel again.
    // The extra +100 is recorded in the Kniffel row (50 -> 150) instead of a
    // separate Kniffel-Bonus row; the roll still fills a free joker cell.
    // ENDSUMME == Oben mit Bonus + Unten gesamt == cells + upper bonus.
    #[test]
    fn test_second_kniffel_repro_totals_reconcile() {
        let mut g = GameState::new(Some(42), false);
        g.players = vec![Player::new("A".into(), PlayerKind::Human, 0)];
        g.active_player = 0;
        g.mode = ScreenMode::Playing;
        g.round = 1;

        // Roll 1: Kniffel (all fours) -> score Kniffel cell = 50.
        g.dice.iter_mut().for_each(|d| d.value = 4);
        g.rolls_used = 1;
        assert!(g.commit_score(Category::Kniffel, 1.0));
        assert_eq!(g.players[0].card.get(Category::Kniffel), Some(50));

        // back to player 0 (single player advances round)
        g.active_player = 0;

        // Roll 2: Kniffel again (all fours). Kniffel cell already 50.
        g.dice.iter_mut().for_each(|d| d.value = 4);
        g.rolls_used = 1;
        let before = g.players[0].card.clone();
        // choose a still-free cell (Kniffel-Joker). matching upper Vierer is free.
        assert!(!g.players[0].card.is_filled(Category::Vierer));
        assert!(g.commit_score(Category::Vierer, 1.0));

        let card = &g.players[0].card;
        // Second Kniffel is noted in the Kniffel row: 50 + 100 = 150.
        assert_eq!(card.get(Category::Kniffel), Some(150));
        // matching upper cell got its normal value (five 4s in Vierer = 20)
        assert_eq!(card.get(Category::Vierer), Some(20));
        // no other cells disturbed by the extra Kniffel
        for c in Category::ALL {
            if c != Category::Vierer && c != Category::Kniffel {
                assert_eq!(card.get(c), before.get(c), "cell {:?} changed", c);
            }
        }
        // Reconciliation shown on the scorecard rows:
        // Oben mit Bonus + Unten gesamt == ENDSUMME == grand_total
        let oben = card.upper_total_with_bonus();
        let unten = card.lower_sum();
        assert_eq!(card.grand_total(), oben + unten);
        let cells: u32 = Category::ALL.iter().filter_map(|&c| card.get(c)).sum();
        assert_eq!(card.grand_total(), cells + card.upper_bonus());
    }

    #[test]
    fn highscore_overlay_blocks_underlying_input() {
        let mut g = GameState::new(Some(7), false);
        assert!(!modal_blocks_underlying_input(&g));
        g.show_highscores = true;
        assert!(modal_blocks_underlying_input(&g));
    }

    #[test]
    fn preview_game_over_does_not_load_or_record_highscores() {
        let _env_guard = {
            static ENV_LOCK: std::sync::Mutex<()> = std::sync::Mutex::new(());
            ENV_LOCK.lock().unwrap_or_else(|e| e.into_inner())
        };
        let dir =
            std::env::temp_dir().join(format!("kniffel-preview-highscores-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("highscores.json");
        let sentinel =
            r#"{"entries":[{"name":"Sentinel","kind":"human","score":42,"date":"2026-01-01"}]}"#;
        std::fs::write(&path, sentinel).unwrap();

        let previous = std::env::var_os("KINIFFEL_CONFIG_DIR");
        std::env::set_var("KINIFFEL_CONFIG_DIR", &dir);

        let mut g = GameState::new(Some(7), false);
        assert!(g.highscores.is_empty());
        g.players = vec![Player::new("A".into(), PlayerKind::Human, 0)];
        g.players[0].card.set(Category::Chance, 123);
        g.enter_game_over(1280.0, 800.0);
        assert!(g.highscores.is_empty());
        assert_eq!(std::fs::read_to_string(&path).unwrap(), sentinel);

        match previous {
            Some(value) => std::env::set_var("KINIFFEL_CONFIG_DIR", value),
            None => std::env::remove_var("KINIFFEL_CONFIG_DIR"),
        }
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn test_window_icon_raw_sizes() {
        // raw RGBA icons embedded for the window icon
        assert_eq!(
            include_bytes!("../assets/icons/kniffel-16.rgba").len(),
            16 * 16 * 4
        );
        assert_eq!(
            include_bytes!("../assets/icons/kniffel-32.rgba").len(),
            32 * 32 * 4
        );
        assert_eq!(
            include_bytes!("../assets/icons/kniffel-64.rgba").len(),
            64 * 64 * 4
        );
    }
}
