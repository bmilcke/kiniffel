//! German/English localization. The whole UI is drawn in the active `Lang`.
//! All in-game strings live here; nothing user-visible is hard-coded elsewhere.

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Lang {
    De,
    #[default]
    En,
}

impl Lang {
    pub fn toggled(self) -> Lang {
        match self {
            Lang::De => Lang::En,
            Lang::En => Lang::De,
        }
    }

    /// Short display name of the language itself.
    pub fn self_name(self) -> &'static str {
        match self {
            Lang::De => "Deutsch",
            Lang::En => "English",
        }
    }
}

/// Translate `key` into `lang`. Unknown keys are returned unchanged.
pub fn t<'a>(lang: Lang, key: &'a str) -> &'a str {
    let s = match lang {
        Lang::De => de(key),
        Lang::En => en(key),
    };
    match s {
        Some(v) => v,
        None => key,
    }
}

fn de(key: &str) -> Option<&'static str> {
    let v = match key {
        // Titles & chrome
        "title" => "KNIFFEL",
        "app_title" => "Kniffel – Würfelspiel mit Bonusstatus",
        "rules" => "Regeln",
        "new_game" => "Neues Spiel",
        "human" => "Mensch",
        "computer" => "Computer",
        // Setup screen
        "setup_title" => "Neues Spiel einrichten",
        "setup_sub" => "1–4 Spieler · Mensch oder Computer · Bonusstatus",
        "how_many" => "Wie viele Spieler nehmen teil?",
        "players_computer" => "Spieler & Computer (Name anklicken zum Umbenennen):",
        "slot_inactive" => "Platz {} (nicht aktiv)",
        "enter_name" => "Name eingeben…",
        "rename" => "Ändern",
        "enter_to_save" => "Enter zum Speichern",
        "click_to_rename" => "Klick zum Ändern",
        "bonus_tip1" => "Bonusstatus: Ab 63 Pkt. oben gibt es +35 Bonus",
        "bonus_tip2" => "Beispiel: 4 Vierer (+4) und 2 Fünfer (−5) = Bonusstatus −1",
        "start_game" => "Spiel starten  [Enter]",
        "player_default" => "Spieler {}",
        "computer_default" => "Computer {}",
        "n_players" => "{} Spieler",
        "one_player" => "1 Spieler",
        // HUD
        "round" => "Runde {} / 13",
        "roll" => "Wurf {} / 3",
        "ready" => "Bereit",
        "active" => "Am Zug",
        "ai_thinking" => "KI denkt…",
        "bonus_status" => "Bonusstatus",
        "bonus_status_caps" => "BONUSSTATUS",
        "deviation" => "Abweichung",
        "preview" => "(Vorschau)",
        "par" => "Par",
        "bonus_earned" => "{}/63 · +35 Bonus sicher!",
        "bonus_missed" => "{}/63 · Bonus verpasst",
        "bonus_progress" => "{}/63 Pkt. (ab 63: +35)",
        "dice_cup" => "WÜRFELBECHER",
        "hold_rail" => "BEHALTEN (Klick auf Würfel oder Tasten 1–5)",
        "held" => "GEHALTEN",
        // Scorecard
        "scorecard" => "SPIELBLOCK",
        "deviation_points" => "Abweichung / Punkte",
        "upper_total" => "Gesamt oben",
        "target_63" => "Ziel 63",
        "bonus" => "Bonus",
        "at_63_35" => "ab 63: +35",
        "upper_bonus" => "Oben mit Bonus",
        "lower_total" => "Unten gesamt",
        "kniffel_bonus" => "Kniffel-Bonus",
        "total" => "ENDSUMME",
        "total_hint" => "Gesamt",
        // Roll button
        "roll_btn" => "Würfeln  [Leertaste]",
        "reroll_left" => "Neu würfeln (noch {})",
        "all_held" => "Alle Würfel gehalten",
        "choose_field" => "Kategorie im Spielblock wählen",
        "ai_playing" => "{} spielt…",
        "game_over_label" => "Partie beendet",
        "show_winners" => "Siegerehrung anzeigen",
        // Status messages
        "status_setup" => "Wähle 1–4 Spieler und starte das Spiel.",
        "status_setup_new" => "Wähle 1–4 Spieler und starte ein neues Spiel.",
        "status_all_rounds" => "Alle 13 Runden gespielt!",
        "status_your_turn" => "{} ist am Zug – klicke „Würfeln“ oder drücke [Leertaste].",
        "status_ai_cup" => "{} nimmt den Würfelbecher…",
        "status_roll_n" => "Wurf {} von 3: Würfel anklicken zum Behalten, neu würfeln oder Kategorie wählen.",
        "status_rolls_done" => "Alle 3 Würfe genutzt – wähle jetzt eine freie Kategorie im Spielblock.",
        "status_ai_rolling" => "{} würfelt (Wurf {} von 3)…",
        "status_ai_holds" => "{} behält {} Würfel und würfelt neu…",
        "status_ai_reroll_all" => "{} würfelt alle 5 Würfel neu…",
        "status_ai_scores" => "{} trägt {} Punkte bei {} ein.",
        "status_extra_kniffel" => "{}: zusätzlicher Kniffel! +{} Kniffel-Bonus, {} Punkte bei {} eingetragen.",
        // Rules overlay
        "rules_title" => "KNIFFEL – REGELN & BONUSSTATUS",
        "rules_close" => "Schließen",
        "rules_flow_h" => "Spielablauf:",
        "rules_flow1" => "• Jeder Spieler hat bis zu 3 Würfe pro Runde mit 5 Würfeln (13 Runden).",
        "rules_flow2" => "• Nach Wurf 1 oder 2 kannst du beliebige Würfel anklicken (oder 1–5 drücken),",
        "rules_flow3" => "  um sie zu behalten. Die übrigen Würfel werden neu geworfen.",
        "rules_flow4" => "• Trage dein Ergebnis in ein freies Feld im Spielblock ein (auch 0 = Streichen).",
        "rules_upper_h" => "Oberer Teil & Bonusstatus:",
        "rules_upper1" => "• Bei 1er bis 6er zählen alle gewürfelten Augen der jeweiligen Zahl.",
        "rules_upper2" => "• Ab 63 Punkten oben gibt es +35 Bonuspunkte – das entspricht 3× jeder Zahl.",
        "rules_upper3" => "• Der Bonusstatus zeigt die Gesamtabweichung vom Zielwert (3 × Augenzahl) für alle ausgefüllten Zeilen:",
        "rules_upper4" => "  Beispiel: 4 Vierer = 16 (Ziel 12 -> +4), 2 Fünfer = 10 (Ziel 15 -> −5) = Status −1.",
        "rules_upper5" => "  Steht der Bonusstatus am Ende bei ±0 oder höher, ist der +35-Bonus sicher!",
        "rules_lower_h" => "Unterer Teil:",
        "rules_lower1" => "• 3er-/4er-Pasch: Alle Augen · Full House: 25 · Kl. Straße: 30 · Gr. Straße: 40",
        "rules_lower2" => "• Kniffel (5 gleiche): 50 Punkte · Chance: Summe aller 5 Würfel.",
        // Game over
        "game_over_solo" => "Spiel beendet: {} Punkte!",
        "tie" => "Unentschieden bei {} Punkten!",
        "winner" => "Gewinner: {}!",
        "bonus_35" => "Bonusstatus {} · +35 Bonus",
        "no_bonus" => "Bonusstatus {} · kein Bonus",
        "pts" => "{} Pkt.",
        "play_again" => "Nochmal spielen",
        "new_setup" => "Neue Auswahl",
        "inspect_board" => "Spielblock ansehen",
        // Categories (upper)
        "cat_einser" => "Einser (1er)",
        "cat_zweier" => "Zweier (2er)",
        "cat_dreier" => "Dreier (3er)",
        "cat_vierer" => "Vierer (4er)",
        "cat_fuenfer" => "Fünfer (5er)",
        "cat_sechser" => "Sechser (6er)",
        // Categories (lower)
        "cat_dreierpasch" => "Dreierpasch",
        "cat_viererpasch" => "Viererpasch",
        "cat_full_house" => "Full House",
        "cat_kleine_strasse" => "Kleine Straße",
        "cat_grosse_strasse" => "Große Straße",
        "cat_kniffel" => "Kniffel",
        "cat_chance" => "Chance",
        // Category hints
        "hint_all_dice" => "Alle Augen",
        "hint_25" => "25 Pkt.",
        "hint_30" => "30 Pkt.",
        "hint_40" => "40 Pkt.",
        "hint_50" => "50 Pkt.",
        _ => return None,
    };
    Some(v)
}

fn en(key: &str) -> Option<&'static str> {
    let v = match key {
        // Titles & chrome
        "title" => "KNIFFEL",
        "app_title" => "Kniffel – dice game with bonus status",
        "rules" => "Rules",
        "new_game" => "New game",
        "human" => "Human",
        "computer" => "Computer",
        // Setup screen
        "setup_title" => "Set up new game",
        "setup_sub" => "1–4 players · Human or Computer · Bonus status",
        "how_many" => "How many players are taking part?",
        "players_computer" => "Players & Computer (click name to rename):",
        "slot_inactive" => "Slot {} (inactive)",
        "enter_name" => "Enter name…",
        "rename" => "Rename",
        "enter_to_save" => "Enter to save",
        "click_to_rename" => "Click to rename",
        "bonus_tip1" => "Bonus status: 63+ points above give +35 bonus",
        "bonus_tip2" => "Example: 4 Fours (+4) and 2 Fives (−5) = bonus status −1",
        "start_game" => "Start game  [Enter]",
        "player_default" => "Player {}",
        "computer_default" => "Computer {}",
        "n_players" => "{} players",
        "one_player" => "1 player",
        // HUD
        "round" => "Round {} / 13",
        "roll" => "Roll {} / 3",
        "ready" => "Ready",
        "active" => "Active",
        "ai_thinking" => "AI thinking…",
        "bonus_status" => "Bonus status",
        "bonus_status_caps" => "BONUS STATUS",
        "deviation" => "Deviation",
        "preview" => "(preview)",
        "par" => "Par",
        "bonus_earned" => "{}/63 · +35 bonus secured!",
        "bonus_missed" => "{}/63 · bonus missed",
        "bonus_progress" => "{}/63 pts (63+: +35)",
        "dice_cup" => "DICE CUP",
        "hold_rail" => "HOLD (click a die or keys 1–5)",
        "held" => "HELD",
        // Scorecard
        "scorecard" => "SCORECARD",
        "deviation_points" => "Deviation / Points",
        "upper_total" => "Upper total",
        "target_63" => "Target 63",
        "bonus" => "Bonus",
        "at_63_35" => "at 63: +35",
        "upper_bonus" => "Upper + bonus",
        "lower_total" => "Lower total",
        "kniffel_bonus" => "Kniffel bonus",
        "total" => "TOTAL",
        "total_hint" => "Total",
        // Roll button
        "roll_btn" => "Roll  [Space]",
        "reroll_left" => "Reroll ({} left)",
        "all_held" => "All dice held",
        "choose_field" => "Choose a field in the scorecard",
        "ai_playing" => "{} is playing…",
        "game_over_label" => "Game over",
        "show_winners" => "Show winners",
        // Status messages
        "status_setup" => "Choose 1–4 players and start the game.",
        "status_setup_new" => "Choose 1–4 players and start a new game.",
        "status_all_rounds" => "All 13 rounds played!",
        "status_your_turn" => "{}'s turn – click \"Roll\" or press [Space].",
        "status_ai_cup" => "{} takes the dice cup…",
        "status_roll_n" => "Roll {} of 3: click dice to keep, reroll, or pick a category.",
        "status_rolls_done" => "All 3 rolls used – now choose an open field in the scorecard.",
        "status_ai_rolling" => "{} rolls (roll {} of 3)…",
        "status_ai_holds" => "{} keeps {} dice and rerolls…",
        "status_ai_reroll_all" => "{} rerolls all 5 dice…",
        "status_ai_scores" => "{} scores {} points in {}.",
        "status_extra_kniffel" => "{}: extra Kniffel! +{} Kniffel bonus, {} points scored in {}.",
        // Rules overlay
        "rules_title" => "KNIFFEL – RULES & BONUS STATUS",
        "rules_close" => "Close",
        "rules_flow_h" => "How it works:",
        "rules_flow1" => "• Each player gets up to 3 rolls per round with 5 dice (13 rounds).",
        "rules_flow2" => "• After roll 1 or 2 you can click any dice (or press 1–5),",
        "rules_flow3" => "  to keep them. The remaining dice are rolled again.",
        "rules_flow4" => "• Enter your result in an open field in the scorecard (0 = scratch counts too).",
        "rules_upper_h" => "Upper section & bonus status:",
        "rules_upper1" => "• For Ones to Sixes, all rolled pips of that number count.",
        "rules_upper2" => "• 63+ points above give +35 bonus points – that is 3× each number.",
        "rules_upper3" => "• The bonus status shows the total deviation from the target (3 × die face) across all filled rows:",
        "rules_upper4" => "  Example: 4 Fours = 16 (target 12 -> +4), 2 Fives = 10 (target 15 -> −5) = status −1.",
        "rules_upper5" => "  If the bonus status ends at ±0 or higher, the +35 bonus is secured!",
        "rules_lower_h" => "Lower section:",
        "rules_lower1" => "• 3/4 of a kind: all dice · Full house: 25 · Small straight: 30 · Large straight: 40",
        "rules_lower2" => "• Kniffel (5 of a kind): 50 points · Chance: sum of all 5 dice.",
        // Game over
        "game_over_solo" => "Game over: {} points!",
        "tie" => "Tie at {} points!",
        "winner" => "Winner: {}!",
        "bonus_35" => "Bonus status {} · +35 bonus",
        "no_bonus" => "Bonus status {} · no bonus",
        "pts" => "{} pts",
        "play_again" => "Play again",
        "new_setup" => "New setup",
        "inspect_board" => "View scorecard",
        // Categories (upper)
        "cat_einser" => "Ones (1s)",
        "cat_zweier" => "Twos (2s)",
        "cat_dreier" => "Threes (3s)",
        "cat_vierer" => "Fours (4s)",
        "cat_fuenfer" => "Fives (5s)",
        "cat_sechser" => "Sixes (6s)",
        // Categories (lower)
        "cat_dreierpasch" => "Three of a kind",
        "cat_viererpasch" => "Four of a kind",
        "cat_full_house" => "Full house",
        "cat_kleine_strasse" => "Small straight",
        "cat_grosse_strasse" => "Large straight",
        "cat_kniffel" => "Kniffel",
        "cat_chance" => "Chance",
        // Category hints
        "hint_all_dice" => "All dice",
        "hint_25" => "25 pts",
        "hint_30" => "30 pts",
        "hint_40" => "40 pts",
        "hint_50" => "50 pts",
        _ => return None,
    };
    Some(v)
}

/// Replace the first `{}` placeholder.
pub fn fmt1(template: &str, a: impl std::fmt::Display) -> String {
    template.replacen("{}", &a.to_string(), 1)
}

/// Replace two `{}` placeholders in order.
pub fn fmt2(template: &str, a: impl std::fmt::Display, b: impl std::fmt::Display) -> String {
    fmt1(template, a).replacen("{}", &b.to_string(), 1)
}

/// Replace three `{}` placeholders in order.
pub fn fmt3(template: &str, a: impl std::fmt::Display, b: impl std::fmt::Display, c: impl std::fmt::Display) -> String {
    fmt2(template, a, b).replacen("{}", &c.to_string(), 1)
}

/// Replace four `{}` placeholders in order.
pub fn fmt4(
    template: &str,
    a: impl std::fmt::Display,
    b: impl std::fmt::Display,
    c: impl std::fmt::Display,
    d: impl std::fmt::Display,
) -> String {
    fmt3(template, a, b, c).replacen("{}", &d.to_string(), 1)
}
