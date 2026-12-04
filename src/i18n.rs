//! German/English/French/Dutch/Spanish/Portuguese/Italian localization.
//! The whole UI is drawn in the active `Lang`. All in-game strings live here;
//! nothing user-visible is hard-coded elsewhere.

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Lang {
    De,
    #[default]
    En,
    Fr,
    Nl,
    Es,
    Pt,
    It,
}

impl Lang {
    pub const ALL: [Lang; 7] = [
        Lang::De,
        Lang::En,
        Lang::Fr,
        Lang::Nl,
        Lang::Es,
        Lang::Pt,
        Lang::It,
    ];

    /// Short ISO 639-1 language code.
    pub fn code(self) -> &'static str {
        match self {
            Lang::De => "de",
            Lang::En => "en",
            Lang::Fr => "fr",
            Lang::Nl => "nl",
            Lang::Es => "es",
            Lang::Pt => "pt",
            Lang::It => "it",
        }
    }

    /// Uppercase code for the compact language button.
    pub fn code_upper(self) -> &'static str {
        match self {
            Lang::De => "DE",
            Lang::En => "EN",
            Lang::Fr => "FR",
            Lang::Nl => "NL",
            Lang::Es => "ES",
            Lang::Pt => "PT",
            Lang::It => "IT",
        }
    }

    /// Display name of the language in that language itself.
    pub fn self_name(self) -> &'static str {
        match self {
            Lang::De => "Deutsch",
            Lang::En => "English",
            Lang::Fr => "Français",
            Lang::Nl => "Nederlands",
            Lang::Es => "Español",
            Lang::Pt => "Português",
            Lang::It => "Italiano",
        }
    }

    /// Parse a locale tag such as `de-DE`, `fr_CA.UTF-8` or `pt:en`.
    pub fn from_locale(tag: &str) -> Option<Lang> {
        let lower = tag.trim().to_ascii_lowercase();
        let primary = lower
            .split(|c: char| c == '-' || c == '_' || c == '.' || c == ':' || c == '@')
            .next()
            .unwrap_or("");
        match primary {
            "de" => Some(Lang::De),
            "en" => Some(Lang::En),
            "fr" => Some(Lang::Fr),
            "nl" => Some(Lang::Nl),
            "es" => Some(Lang::Es),
            "pt" => Some(Lang::Pt),
            "it" => Some(Lang::It),
            _ => None,
        }
    }

    /// Best guess for the operating-system UI language, falling back to English.
    pub fn system_default() -> Lang {
        // Unix-style environment variables (also set by Git Bash on Windows).
        for var in ["LANGUAGE", "LC_ALL", "LC_MESSAGES", "LANG"] {
            if let Ok(value) = std::env::var(var) {
                for part in value.split(':') {
                    if let Some(lang) = Lang::from_locale(part) {
                        return lang;
                    }
                }
            }
        }
        platform_default().unwrap_or(Lang::En)
    }
}

#[cfg(target_os = "macos")]
fn platform_default() -> Option<Lang> {
    let output = std::process::Command::new("defaults")
        .args(["read", "-g", "AppleLocale"])
        .output()
        .ok()?;
    let text = String::from_utf8_lossy(&output.stdout);
    if let Some(lang) = Lang::from_locale(text.trim()) {
        return Some(lang);
    }

    let output = std::process::Command::new("defaults")
        .args(["read", "-g", "AppleLanguages"])
        .output()
        .ok()?;
    let text = String::from_utf8_lossy(&output.stdout);
    for token in
        text.split(|c: char| c == '"' || c == ',' || c == '(' || c == ')' || c.is_whitespace())
    {
        if let Some(lang) = Lang::from_locale(token) {
            return Some(lang);
        }
    }
    None
}

#[cfg(target_os = "windows")]
fn platform_default() -> Option<Lang> {
    #[link(name = "kernel32")]
    extern "system" {
        #[allow(non_snake_case)]
        fn GetUserDefaultUILanguage() -> u16;
    }

    // The low 10 bits are the primary language identifier (Win32 LANGID).
    let lang_id = unsafe { GetUserDefaultUILanguage() };
    match lang_id & 0x03ff {
        0x07 => Some(Lang::De),
        0x09 => Some(Lang::En),
        0x0a => Some(Lang::Es),
        0x0c => Some(Lang::Fr),
        0x10 => Some(Lang::It),
        0x13 => Some(Lang::Nl),
        0x16 => Some(Lang::Pt),
        _ => None,
    }
}

#[cfg(not(any(target_os = "macos", target_os = "windows")))]
fn platform_default() -> Option<Lang> {
    for path in ["/etc/locale.conf", "/etc/default/locale"] {
        if let Ok(text) = std::fs::read_to_string(path) {
            for line in text.lines() {
                let line = line.trim();
                if line.is_empty() || line.starts_with('#') {
                    continue;
                }
                if let Some((_, value)) = line.split_once('=') {
                    let value = value.trim().trim_matches('"').trim_matches('\'');
                    if let Some(lang) = Lang::from_locale(value) {
                        return Some(lang);
                    }
                }
            }
        }
    }
    None
}

/// Translate `key` into `lang`. Unknown keys are returned unchanged.
pub fn t<'a>(lang: Lang, key: &'a str) -> &'a str {
    let s = match lang {
        Lang::De => de(key),
        Lang::En => en(key),
        Lang::Fr => fr(key),
        Lang::Nl => nl(key),
        Lang::Es => es(key),
        Lang::Pt => pt(key),
        Lang::It => it(key),
    };
    match s {
        Some(v) => v,
        None => key,
    }
}

fn de(key: &str) -> Option<&'static str> {
    let v = match key {
        // Titles & chrome
        "title" => "KIniffel",
        "app_title" => "KIniffel – Würfelspiel mit Bonusstatus",
        "rules" => "Regeln",
        "new_game" => "Neues Spiel",
        "human" => "Mensch",
        "computer" => "Computer",
        "language_title" => "Sprache wählen",
        "language_hint" => "Die Auswahl wird für den nächsten Start gespeichert.",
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
        "status_extra_kniffel" => "{}: zusätzlicher Kniffel! Kniffel jetzt bei {} Punkten, {} Punkte bei {} eingetragen.",
        // Rules overlay
        "rules_title" => "KIniffel – REGELN & BONUSSTATUS",
        "rules_close" => "Schließen",
        "rules_flow_h" => "Spielablauf:",
        "rules_flow1" => "• Jeder Spieler hat bis zu 3 Würfe pro Runde mit 5 Würfeln (13 Runden).",
        "rules_flow2" => "• Nach Wurf 1 oder 2 kannst du beliebige Würfel anklicken (oder 1–5 drücken),",
        "rules_flow3" => "  um sie zu behalten. Die übrigen Würfel werden neu geworfen.",
        "rules_flow4" => "• Trage dein Ergebnis in ein freies Feld im Spielblock ein (auch 0 = Streichen).",
        "rules_upper_h" => "Oberer Teil & Bonusstatus:",
        "rules_upper1" => "• 1er bis 6er: Nur Würfel dieser Augenzahl zählen (z.B. 3 Vieren = 12 Punkte).",
        "rules_upper2" => "• Ab 63 Punkten oben gibt es +35 Bonuspunkte – das entspricht 3× jeder Zahl.",
        "rules_upper3" => "• Der Bonusstatus zeigt die Gesamtabweichung vom Zielwert (3 × Augenzahl) für alle ausgefüllten Zeilen:",
        "rules_upper4" => "  Beispiel: 4 Vierer = 16 (Ziel 12 -> +4), 2 Fünfer = 10 (Ziel 15 -> −5) = Status −1.",
        "rules_upper5" => "  Steht der Bonusstatus am Ende bei ±0 oder höher, ist der +35-Bonus sicher!",
        "rules_lower_h" => "Unterer Teil – das wird für die einzelnen Kategorien benötigt:",
        "rules_lower1" => "• Dreierpasch: mindestens 3 gleiche Würfel – alle 5 Würfel zählen (Summe).",
        "rules_lower2" => "• Viererpasch: mindestens 4 gleiche Würfel – alle 5 Würfel zählen (Summe).",
        "rules_lower3" => "• Full House: 3 gleiche + 2 gleiche Würfel (z.B. 3×4 und 2×5) = 25 Punkte.",
        "rules_lower4" => "• Kleine Straße: 4 aufeinanderfolgende Zahlen (z.B. 2-3-4-5) = 30 Punkte.",
        "rules_lower5" => "• Große Straße: 5 aufeinanderfolgende Zahlen (1-5 oder 2-6) = 40 Punkte.",
        "rules_lower6" => "• Kniffel: 5 gleiche Würfel = 50 Punkte.",
        "rules_lower7" => "• Chance: beliebige Kombination – Summe aller 5 Würfel.",
        "rules_joker" => "• Joker: Nach einem Kniffel (50) zählt jeder weitere Kniffel als Full House/Straße; zusätzlich +100 auf die Kniffel-Zeile (2. Kniffel = 150).",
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
        "highscores" => "Highscores",
        "hs_tab_humans" => "Menschen",
        "hs_tab_computers" => "Computer",
        "hs_tab_all" => "Gesamt",
        "hs_name" => "Name",
        "hs_points" => "Punkte",
        "hs_date" => "Datum",
        "hs_empty" => "Noch keine Einträge.",
        "hs_close" => "Schließen",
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
        "title" => "KIniffel",
        "app_title" => "KIniffel – dice game with bonus status",
        "rules" => "Rules",
        "new_game" => "New game",
        "human" => "Human",
        "computer" => "Computer",
        "language_title" => "Choose language",
        "language_hint" => "Your choice is remembered for the next start.",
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
        "status_extra_kniffel" => "{}: extra Kniffel! Kniffel now at {}, {} points scored in {}.",
        // Rules overlay
        "rules_title" => "KIniffel – RULES & BONUS STATUS",
        "rules_close" => "Close",
        "rules_flow_h" => "How it works:",
        "rules_flow1" => "• Each player gets up to 3 rolls per round with 5 dice (13 rounds).",
        "rules_flow2" => "• After roll 1 or 2 you can click any dice (or press 1–5),",
        "rules_flow3" => "  to keep them. The remaining dice are rolled again.",
        "rules_flow4" => "• Enter your result in an open field in the scorecard (0 = scratch counts too).",
        "rules_upper_h" => "Upper section & bonus status:",
        "rules_upper1" => "• Ones to Sixes: only dice showing that number count (e.g. 3 fours = 12 points).",
        "rules_upper2" => "• 63+ points above give +35 bonus points – that is 3× each number.",
        "rules_upper3" => "• The bonus status shows the total deviation from the target (3 × die face) across all filled rows:",
        "rules_upper4" => "  Example: 4 Fours = 16 (target 12 -> +4), 2 Fives = 10 (target 15 -> −5) = status −1.",
        "rules_upper5" => "  If the bonus status ends at ±0 or higher, the +35 bonus is secured!",
        "rules_lower_h" => "Lower section – what each category needs:",
        "rules_lower1" => "• Three of a kind: at least 3 identical dice – all 5 dice count (sum).",
        "rules_lower2" => "• Four of a kind: at least 4 identical dice – all 5 dice count (sum).",
        "rules_lower3" => "• Full house: 3 of one kind + 2 of another (e.g. 3×4 and 2×5) = 25 points.",
        "rules_lower4" => "• Small straight: 4 consecutive numbers (e.g. 2-3-4-5) = 30 points.",
        "rules_lower5" => "• Large straight: 5 consecutive numbers (1-5 or 2-6) = 40 points.",
        "rules_lower6" => "• Kniffel (Yahtzee): 5 identical dice = 50 points.",
        "rules_lower7" => "• Chance: any combination – sum of all 5 dice.",
        "rules_joker" => "• Joker: after a Kniffel (50), every further Kniffel counts as full house/straight; additionally +100 goes to the Kniffel row (2nd Kniffel = 150).",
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
        "highscores" => "Highscores",
        "hs_tab_humans" => "Humans",
        "hs_tab_computers" => "Computers",
        "hs_tab_all" => "All",
        "hs_name" => "Name",
        "hs_points" => "Points",
        "hs_date" => "Date",
        "hs_empty" => "No entries yet.",
        "hs_close" => "Close",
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

fn fr(key: &str) -> Option<&'static str> {
    let v = match key {
        // Titles & chrome
        "title" => "KIniffel",
        "app_title" => "KIniffel – jeu de dés avec statut bonus",
        "rules" => "Règles",
        "new_game" => "Nouvelle partie",
        "human" => "Humain",
        "computer" => "Ordinateur",
        "language_title" => "Choisir la langue",
        "language_hint" => "Votre choix sera mémorisé pour le prochain démarrage.",
        // Setup screen
        "setup_title" => "Configurer une nouvelle partie",
        "setup_sub" => "1–4 joueurs · Humain ou ordinateur · Statut bonus",
        "how_many" => "Combien de joueurs participent ?",
        "players_computer" => "Joueurs et ordinateurs (cliquez sur un nom pour le modifier) :",
        "slot_inactive" => "Place {} (inactive)",
        "enter_name" => "Saisir un nom…",
        "rename" => "Modifier",
        "enter_to_save" => "Entrée pour enregistrer",
        "click_to_rename" => "Cliquer pour modifier",
        "bonus_tip1" => "Statut bonus : à partir de 63 pts en haut, +35 de bonus",
        "bonus_tip2" => "Exemple : 4 quatre (+4) et 2 cinq (−5) = statut bonus −1",
        "start_game" => "Démarrer la partie  [Entrée]",
        "player_default" => "Joueur {}",
        "computer_default" => "Ordinateur {}",
        "n_players" => "{} joueurs",
        "one_player" => "1 joueur",
        // HUD
        "round" => "Manche {} / 13",
        "roll" => "Lancer {} / 3",
        "ready" => "Prêt",
        "active" => "À son tour",
        "ai_thinking" => "L'IA réfléchit…",
        "bonus_status" => "Statut bonus",
        "bonus_status_caps" => "STATUT BONUS",
        "deviation" => "Écart",
        "preview" => "(aperçu)",
        "par" => "Objectif",
        "bonus_earned" => "{}/63 · bonus +35 assuré !",
        "bonus_missed" => "{}/63 · bonus manqué",
        "bonus_progress" => "{}/63 pts (63+ : +35)",
        "dice_cup" => "GOBELET",
        "hold_rail" => "GARDER (cliquez sur un dé ou touches 1–5)",
        "held" => "GARDÉ",
        // Scorecard
        "scorecard" => "FEUILLE DE SCORE",
        "deviation_points" => "Écart / Points",
        "upper_total" => "Total haut",
        "target_63" => "Objectif 63",
        "bonus" => "Bonus",
        "at_63_35" => "à 63 : +35",
        "upper_bonus" => "Haut avec bonus",
        "lower_total" => "Total bas",
        "total" => "TOTAL",
        "total_hint" => "Total",
        // Roll button
        "roll_btn" => "Lancer  [Espace]",
        "reroll_left" => "Relancer (encore {})",
        "all_held" => "Tous les dés gardés",
        "choose_field" => "Choisir une catégorie dans la feuille de score",
        "ai_playing" => "{} joue…",
        "game_over_label" => "Partie terminée",
        "show_winners" => "Afficher le classement",
        // Status messages
        "status_setup" => "Choisis 1–4 joueurs et démarre la partie.",
        "status_setup_new" => "Choisis 1–4 joueurs et démarre une nouvelle partie.",
        "status_all_rounds" => "Les 13 manches sont terminées !",
        "status_your_turn" => "Au tour de {} – clique sur « Lancer » ou appuie sur [Espace].",
        "status_ai_cup" => "{} prend le gobelet…",
        "status_roll_n" => "Lancer {} sur 3 : clique sur les dés pour les garder, relance ou choisis une catégorie.",
        "status_rolls_done" => "Les 3 lancers sont utilisés – choisis maintenant une catégorie libre dans la feuille de score.",
        "status_ai_rolling" => "{} lance (lancer {} sur 3)…",
        "status_ai_holds" => "{} garde {} dés et relance…",
        "status_ai_reroll_all" => "{} relance les 5 dés…",
        "status_ai_scores" => "{} inscrit {} points dans {}.",
        "status_extra_kniffel" => "{} : Kniffel supplémentaire ! Kniffel à {} points, {} points inscrits dans {}.",
        // Rules overlay
        "rules_title" => "KIniffel – RÈGLES ET STATUT BONUS",
        "rules_close" => "Fermer",
        "rules_flow_h" => "Déroulement :",
        "rules_flow1" => "• Chaque joueur dispose de 3 lancers par manche avec 5 dés (13 manches).",
        "rules_flow2" => "• Après le lancer 1 ou 2, tu peux cliquer sur n'importe quel dé (ou appuyer sur 1–5),",
        "rules_flow3" => "  pour le garder. Les dés restants sont relancés.",
        "rules_flow4" => "• Inscris ton résultat dans une case libre de la feuille de score (0 = barrer).",
        "rules_upper_h" => "Partie supérieure et statut bonus :",
        "rules_upper1" => "• Un à six : seuls les dés portant ce chiffre comptent (ex. 3 quatre = 12 points).",
        "rules_upper2" => "• À partir de 63 points en haut, tu obtiens +35 points de bonus – soit 3× chaque chiffre.",
        "rules_upper3" => "• Le statut bonus indique l'écart total par rapport à l'objectif (3 × la face) pour toutes les lignes remplies :",
        "rules_upper4" => "  Exemple : 4 quatre = 16 (objectif 12 -> +4), 2 cinq = 10 (objectif 15 -> −5) = statut −1.",
        "rules_upper5" => "  Si le statut bonus termine à ±0 ou plus, le bonus de +35 est assuré !",
        "rules_lower_h" => "Partie inférieure – ce qu'il faut pour chaque catégorie :",
        "rules_lower1" => "• Brelan : au moins 3 dés identiques – les 5 dés comptent (somme).",
        "rules_lower2" => "• Carré : au moins 4 dés identiques – les 5 dés comptent (somme).",
        "rules_lower3" => "• Full : 3 dés d'un chiffre + 2 dés d'un autre (ex. 3×4 et 2×5) = 25 points.",
        "rules_lower4" => "• Petite suite : 4 chiffres consécutifs (ex. 2-3-4-5) = 30 points.",
        "rules_lower5" => "• Grande suite : 5 chiffres consécutifs (1-5 ou 2-6) = 40 points.",
        "rules_lower6" => "• Kniffel (Yahtzee) : 5 dés identiques = 50 points.",
        "rules_lower7" => "• Chance : toute combinaison – somme des 5 dés.",
        "rules_joker" => "• Joker : après un Kniffel (50), chaque nouveau Kniffel vaut full/suite ; en plus, +100 sur la ligne Kniffel (2e Kniffel = 150).",
        // Game over
        "game_over_solo" => "Partie terminée : {} points !",
        "tie" => "Égalité à {} points !",
        "winner" => "Gagnant : {} !",
        "bonus_35" => "Statut bonus {} · +35 de bonus",
        "no_bonus" => "Statut bonus {} · pas de bonus",
        "pts" => "{} pts",
        "play_again" => "Rejouer",
        "new_setup" => "Nouvelle sélection",
        "inspect_board" => "Voir la feuille de score",
        "highscores" => "Meilleurs scores",
        "hs_tab_humans" => "Humains",
        "hs_tab_computers" => "Ordinateurs",
        "hs_tab_all" => "Tous",
        "hs_name" => "Nom",
        "hs_points" => "Points",
        "hs_date" => "Date",
        "hs_empty" => "Aucune entrée.",
        "hs_close" => "Fermer",
        // Categories (upper)
        "cat_einser" => "Un (1)",
        "cat_zweier" => "Deux (2)",
        "cat_dreier" => "Trois (3)",
        "cat_vierer" => "Quatre (4)",
        "cat_fuenfer" => "Cinq (5)",
        "cat_sechser" => "Six (6)",
        // Categories (lower)
        "cat_dreierpasch" => "Brelan",
        "cat_viererpasch" => "Carré",
        "cat_full_house" => "Full",
        "cat_kleine_strasse" => "Petite suite",
        "cat_grosse_strasse" => "Grande suite",
        "cat_kniffel" => "Kniffel",
        "cat_chance" => "Chance",
        // Category hints
        "hint_all_dice" => "Tous les dés",
        "hint_25" => "25 pts",
        "hint_30" => "30 pts",
        "hint_40" => "40 pts",
        "hint_50" => "50 pts",
        _ => return None,
    };
    Some(v)
}

fn nl(key: &str) -> Option<&'static str> {
    let v = match key {
        // Titles & chrome
        "title" => "KIniffel",
        "app_title" => "KIniffel – dobbelspel met bonusstatus",
        "rules" => "Spelregels",
        "new_game" => "Nieuw spel",
        "human" => "Mens",
        "computer" => "Computer",
        "language_title" => "Taal kiezen",
        "language_hint" => "Je keuze wordt onthouden voor de volgende start.",
        // Setup screen
        "setup_title" => "Nieuw spel instellen",
        "setup_sub" => "1–4 spelers · Mens of computer · Bonusstatus",
        "how_many" => "Hoeveel spelers doen mee?",
        "players_computer" => "Spelers & computers (klik op een naam om te wijzigen):",
        "slot_inactive" => "Plaats {} (inactief)",
        "enter_name" => "Naam invoeren…",
        "rename" => "Wijzigen",
        "enter_to_save" => "Enter om op te slaan",
        "click_to_rename" => "Klik om te wijzigen",
        "bonus_tip1" => "Bonusstatus: vanaf 63 ptn. boven krijg je +35 bonus",
        "bonus_tip2" => "Voorbeeld: 4 vieren (+4) en 2 vijven (−5) = bonusstatus −1",
        "start_game" => "Spel starten  [Enter]",
        "player_default" => "Speler {}",
        "computer_default" => "Computer {}",
        "n_players" => "{} spelers",
        "one_player" => "1 speler",
        // HUD
        "round" => "Ronde {} / 13",
        "roll" => "Worp {} / 3",
        "ready" => "Gereed",
        "active" => "Aan de beurt",
        "ai_thinking" => "KI denkt…",
        "bonus_status" => "Bonusstatus",
        "bonus_status_caps" => "BONUSSTATUS",
        "deviation" => "Afwijking",
        "preview" => "(voorbeeld)",
        "par" => "Par",
        "bonus_earned" => "{}/63 · +35 bonus veilig!",
        "bonus_missed" => "{}/63 · bonus gemist",
        "bonus_progress" => "{}/63 ptn. (63+: +35)",
        "dice_cup" => "DOBBELBEKER",
        "hold_rail" => "VASTHOUDEN (klik op een dobbelsteen of toetsen 1–5)",
        "held" => "VAST",
        // Scorecard
        "scorecard" => "SCOREBLOK",
        "deviation_points" => "Afwijking / Punten",
        "upper_total" => "Totaal boven",
        "target_63" => "Doel 63",
        "bonus" => "Bonus",
        "at_63_35" => "bij 63: +35",
        "upper_bonus" => "Boven met bonus",
        "lower_total" => "Totaal onder",
        "total" => "TOTAAL",
        "total_hint" => "Totaal",
        // Roll button
        "roll_btn" => "Werpen  [Spatie]",
        "reroll_left" => "Opnieuw werpen (nog {})",
        "all_held" => "Alle dobbelstenen vast",
        "choose_field" => "Kies een categorie op de scoreblok",
        "ai_playing" => "{} speelt…",
        "game_over_label" => "Spel afgelopen",
        "show_winners" => "Ereplaatsen tonen",
        // Status messages
        "status_setup" => "Kies 1–4 spelers en start het spel.",
        "status_setup_new" => "Kies 1–4 spelers en start een nieuw spel.",
        "status_all_rounds" => "Alle 13 rondes gespeeld!",
        "status_your_turn" => "{} is aan de beurt – klik op ‘Werpen’ of druk op [Spatie].",
        "status_ai_cup" => "{} pakt de dobbelbeker…",
        "status_roll_n" => "Worp {} van 3: klik op dobbelstenen om ze vast te houden, werp opnieuw of kies een categorie.",
        "status_rolls_done" => "Alle 3 worpen gebruikt – kies nu een vrije categorie op de scoreblok.",
        "status_ai_rolling" => "{} werpt (worp {} van 3)…",
        "status_ai_holds" => "{} houdt {} dobbelstenen vast en werpt opnieuw…",
        "status_ai_reroll_all" => "{} werpt alle 5 dobbelstenen opnieuw…",
        "status_ai_scores" => "{} scoort {} punten bij {}.",
        "status_extra_kniffel" => "{}: extra Kniffel! Kniffel staat nu op {}, {} punten bij {} ingevoerd.",
        // Rules overlay
        "rules_title" => "KIniffel – SPELREGELS & BONUSSTATUS",
        "rules_close" => "Sluiten",
        "rules_flow_h" => "Spelverloop:",
        "rules_flow1" => "• Elke speler heeft per ronde maximaal 3 worpen met 5 dobbelstenen (13 rondes).",
        "rules_flow2" => "• Na worp 1 of 2 kun je op willekeurige dobbelstenen klikken (of 1–5 indrukken),",
        "rules_flow3" => "  om ze vast te houden. De overige dobbelstenen worden opnieuw geworpen.",
        "rules_flow4" => "• Zet je resultaat in een vrije rij op de scoreblok (0 = wegstrepen).",
        "rules_upper_h" => "Bovenste deel & bonusstatus:",
        "rules_upper1" => "• Enen tot zessen: alleen dobbelstenen met dat getal tellen (bijv. 3 vieren = 12 punten).",
        "rules_upper2" => "• Vanaf 63 punten boven krijg je +35 bonuspunten – dat is 3× elk getal.",
        "rules_upper3" => "• De bonusstatus toont de totale afwijking van het doel (3 × ogen) voor alle ingevulde rijen:",
        "rules_upper4" => "  Voorbeeld: 4 vieren = 16 (doel 12 -> +4), 2 vijven = 10 (doel 15 -> −5) = status −1.",
        "rules_upper5" => "  Staat de bonusstatus aan het einde op ±0 of hoger, dan is de +35-bonus veilig!",
        "rules_lower_h" => "Onderste deel – dit is nodig voor de afzonderlijke categorieën:",
        "rules_lower1" => "• Drie gelijk: minstens 3 dezelfde dobbelstenen – alle 5 dobbelstenen tellen (som).",
        "rules_lower2" => "• Vier gelijk: minstens 4 dezelfde dobbelstenen – alle 5 dobbelstenen tellen (som).",
        "rules_lower3" => "• Full house: 3 van het ene + 2 van het andere getal (bijv. 3×4 en 2×5) = 25 punten.",
        "rules_lower4" => "• Kleine straat: 4 opeenvolgende getallen (bijv. 2-3-4-5) = 30 punten.",
        "rules_lower5" => "• Grote straat: 5 opeenvolgende getallen (1-5 of 2-6) = 40 punten.",
        "rules_lower6" => "• Kniffel (Yahtzee): 5 dezelfde dobbelstenen = 50 punten.",
        "rules_lower7" => "• Kans: elke combinatie – som van alle 5 dobbelstenen.",
        "rules_joker" => "• Joker: na een Kniffel (50) telt elke volgende Kniffel als full house/straat; bovendien +100 op de Kniffel-rij (2e Kniffel = 150).",
        // Game over
        "game_over_solo" => "Spel afgelopen: {} punten!",
        "tie" => "Gelijkspel bij {} punten!",
        "winner" => "Winnaar: {}!",
        "bonus_35" => "Bonusstatus {} · +35 bonus",
        "no_bonus" => "Bonusstatus {} · geen bonus",
        "pts" => "{} ptn.",
        "play_again" => "Opnieuw spelen",
        "new_setup" => "Nieuwe selectie",
        "inspect_board" => "Scoreblok bekijken",
        "highscores" => "Topscores",
        "hs_tab_humans" => "Mensen",
        "hs_tab_computers" => "Computers",
        "hs_tab_all" => "Totaal",
        "hs_name" => "Naam",
        "hs_points" => "Punten",
        "hs_date" => "Datum",
        "hs_empty" => "Nog geen resultaten.",
        "hs_close" => "Sluiten",
        // Categories (upper)
        "cat_einser" => "Enen (1)",
        "cat_zweier" => "Tweeën (2)",
        "cat_dreier" => "Drieën (3)",
        "cat_vierer" => "Vieren (4)",
        "cat_fuenfer" => "Vijven (5)",
        "cat_sechser" => "Zessen (6)",
        // Categories (lower)
        "cat_dreierpasch" => "Drie gelijk",
        "cat_viererpasch" => "Vier gelijk",
        "cat_full_house" => "Full house",
        "cat_kleine_strasse" => "Kleine straat",
        "cat_grosse_strasse" => "Grote straat",
        "cat_kniffel" => "Kniffel",
        "cat_chance" => "Kans",
        // Category hints
        "hint_all_dice" => "Alle ogen",
        "hint_25" => "25 ptn.",
        "hint_30" => "30 ptn.",
        "hint_40" => "40 ptn.",
        "hint_50" => "50 ptn.",
        _ => return None,
    };
    Some(v)
}

fn es(key: &str) -> Option<&'static str> {
    let v = match key {
        // Titles & chrome
        "title" => "KIniffel",
        "app_title" => "KIniffel – juego de dados con estado de bonus",
        "rules" => "Reglas",
        "new_game" => "Nueva partida",
        "human" => "Humano",
        "computer" => "Ordenador",
        "language_title" => "Elegir idioma",
        "language_hint" => "Tu elección se guardará para el próximo inicio.",
        // Setup screen
        "setup_title" => "Configurar nueva partida",
        "setup_sub" => "1–4 jugadores · Humano u ordenador · Estado de bonus",
        "how_many" => "¿Cuántos jugadores participan?",
        "players_computer" => "Jugadores y ordenadores (haz clic en un nombre para cambiarlo):",
        "slot_inactive" => "Puesto {} (inactivo)",
        "enter_name" => "Introducir nombre…",
        "rename" => "Cambiar",
        "enter_to_save" => "Intro para guardar",
        "click_to_rename" => "Clic para cambiar",
        "bonus_tip1" => "Estado de bonus: con 63 pts o más arriba se obtienen +35 de bonus",
        "bonus_tip2" => "Ejemplo: 4 cuatros (+4) y 2 cincos (−5) = estado de bonus −1",
        "start_game" => "Empezar partida  [Intro]",
        "player_default" => "Jugador {}",
        "computer_default" => "Ordenador {}",
        "n_players" => "{} jugadores",
        "one_player" => "1 jugador",
        // HUD
        "round" => "Ronda {} / 13",
        "roll" => "Tirada {} / 3",
        "ready" => "Listo",
        "active" => "En turno",
        "ai_thinking" => "La IA está pensando…",
        "bonus_status" => "Estado de bonus",
        "bonus_status_caps" => "ESTADO DE BONUS",
        "deviation" => "Desviación",
        "preview" => "(vista previa)",
        "par" => "Par",
        "bonus_earned" => "{}/63 · ¡+35 de bonus asegurados!",
        "bonus_missed" => "{}/63 · bonus perdido",
        "bonus_progress" => "{}/63 pts (63+: +35)",
        "dice_cup" => "CUBILETE",
        "hold_rail" => "GUARDAR (clic en un dado o teclas 1–5)",
        "held" => "GUARDADO",
        // Scorecard
        "scorecard" => "HOJA DE PUNTOS",
        "deviation_points" => "Desviación / Puntos",
        "upper_total" => "Total superior",
        "target_63" => "Objetivo 63",
        "bonus" => "Bonus",
        "at_63_35" => "con 63: +35",
        "upper_bonus" => "Superior con bonus",
        "lower_total" => "Total inferior",
        "total" => "TOTAL",
        "total_hint" => "Total",
        // Roll button
        "roll_btn" => "Tirar  [Espacio]",
        "reroll_left" => "Volver a tirar (quedan {})",
        "all_held" => "Todos los dados guardados",
        "choose_field" => "Elige una categoría en la hoja de puntos",
        "ai_playing" => "{} está jugando…",
        "game_over_label" => "Partida terminada",
        "show_winners" => "Mostrar clasificación",
        // Status messages
        "status_setup" => "Elige 1–4 jugadores e inicia la partida.",
        "status_setup_new" => "Elige 1–4 jugadores e inicia una nueva partida.",
        "status_all_rounds" => "¡Se han jugado las 13 rondas!",
        "status_your_turn" => "Turno de {}: haz clic en «Tirar» o pulsa [Espacio].",
        "status_ai_cup" => "{} coge el cubilete…",
        "status_roll_n" => "Tirada {} de 3: haz clic en los dados para guardarlos, vuelve a tirar o elige una categoría.",
        "status_rolls_done" => "Se han usado las 3 tiradas: elige ahora una categoría libre en la hoja de puntos.",
        "status_ai_rolling" => "{} tira (tirada {} de 3)…",
        "status_ai_holds" => "{} guarda {} dados y vuelve a tirar…",
        "status_ai_reroll_all" => "{} vuelve a tirar los 5 dados…",
        "status_ai_scores" => "{} anota {} puntos en {}.",
        "status_extra_kniffel" => "{}: ¡Kniffel adicional! Kniffel ahora en {}, {} puntos anotados en {}.",
        // Rules overlay
        "rules_title" => "KIniffel – REGLAS Y ESTADO DE BONUS",
        "rules_close" => "Cerrar",
        "rules_flow_h" => "Cómo se juega:",
        "rules_flow1" => "• Cada jugador tiene hasta 3 tiradas por ronda con 5 dados (13 rondas).",
        "rules_flow2" => "• Tras la tirada 1 o 2 puedes hacer clic en cualquier dado (o pulsar 1–5),",
        "rules_flow3" => "  para guardarlo. Los dados restantes se vuelven a tirar.",
        "rules_flow4" => "• Anota tu resultado en una casilla libre de la hoja de puntos (0 = tachar).",
        "rules_upper_h" => "Parte superior y estado de bonus:",
        "rules_upper1" => "• Unos a seises: solo cuentan los dados con ese número (p. ej. 3 cuatros = 12 puntos).",
        "rules_upper2" => "• Con 63 puntos o más arriba obtienes +35 puntos de bonus: 3× cada número.",
        "rules_upper3" => "• El estado de bonus muestra la desviación total respecto al objetivo (3 × la cara) en todas las filas completadas:",
        "rules_upper4" => "  Ejemplo: 4 cuatros = 16 (objetivo 12 -> +4), 2 cincos = 10 (objetivo 15 -> −5) = estado −1.",
        "rules_upper5" => "  Si el estado de bonus termina en ±0 o más, ¡el bonus de +35 está asegurado!",
        "rules_lower_h" => "Parte inferior: qué se necesita para cada categoría:",
        "rules_lower1" => "• Trío: al menos 3 dados iguales; cuentan los 5 dados (suma).",
        "rules_lower2" => "• Póker: al menos 4 dados iguales; cuentan los 5 dados (suma).",
        "rules_lower3" => "• Full: 3 dados de un número + 2 de otro (p. ej. 3×4 y 2×5) = 25 puntos.",
        "rules_lower4" => "• Escalera pequeña: 4 números consecutivos (p. ej. 2-3-4-5) = 30 puntos.",
        "rules_lower5" => "• Escalera grande: 5 números consecutivos (1-5 o 2-6) = 40 puntos.",
        "rules_lower6" => "• Kniffel (Yahtzee): 5 dados iguales = 50 puntos.",
        "rules_lower7" => "• Suerte: cualquier combinación; suma de los 5 dados.",
        "rules_joker" => "• Comodín: tras un Kniffel (50), cada Kniffel adicional vale como full/escalera; además +100 en la fila Kniffel (2.º Kniffel = 150).",
        // Game over
        "game_over_solo" => "¡Partida terminada: {} puntos!",
        "tie" => "¡Empate a {} puntos!",
        "winner" => "¡Ganador: {}!",
        "bonus_35" => "Estado de bonus {} · +35 de bonus",
        "no_bonus" => "Estado de bonus {} · sin bonus",
        "pts" => "{} pts",
        "play_again" => "Jugar de nuevo",
        "new_setup" => "Nueva selección",
        "inspect_board" => "Ver hoja de puntos",
        "highscores" => "Mejores puntuaciones",
        "hs_tab_humans" => "Humanos",
        "hs_tab_computers" => "Ordenadores",
        "hs_tab_all" => "Todos",
        "hs_name" => "Nombre",
        "hs_points" => "Puntos",
        "hs_date" => "Fecha",
        "hs_empty" => "Aún no hay resultados.",
        "hs_close" => "Cerrar",
        // Categories (upper)
        "cat_einser" => "Unos (1)",
        "cat_zweier" => "Doses (2)",
        "cat_dreier" => "Treses (3)",
        "cat_vierer" => "Cuatros (4)",
        "cat_fuenfer" => "Cincos (5)",
        "cat_sechser" => "Seises (6)",
        // Categories (lower)
        "cat_dreierpasch" => "Trío",
        "cat_viererpasch" => "Póker",
        "cat_full_house" => "Full",
        "cat_kleine_strasse" => "Escalera pequeña",
        "cat_grosse_strasse" => "Escalera grande",
        "cat_kniffel" => "Kniffel",
        "cat_chance" => "Suerte",
        // Category hints
        "hint_all_dice" => "Todos los dados",
        "hint_25" => "25 pts",
        "hint_30" => "30 pts",
        "hint_40" => "40 pts",
        "hint_50" => "50 pts",
        _ => return None,
    };
    Some(v)
}

fn pt(key: &str) -> Option<&'static str> {
    let v = match key {
        // Titles & chrome
        "title" => "KIniffel",
        "app_title" => "KIniffel – jogo de dados com status de bônus",
        "rules" => "Regras",
        "new_game" => "Novo jogo",
        "human" => "Humano",
        "computer" => "Computador",
        "language_title" => "Escolher idioma",
        "language_hint" => "Sua escolha será lembrada na próxima inicialização.",
        // Setup screen
        "setup_title" => "Configurar novo jogo",
        "setup_sub" => "1–4 jogadores · Humano ou computador · Status de bônus",
        "how_many" => "Quantos jogadores vão participar?",
        "players_computer" => "Jogadores e computadores (clique no nome para renomear):",
        "slot_inactive" => "Lugar {} (inativo)",
        "enter_name" => "Digite um nome…",
        "rename" => "Alterar",
        "enter_to_save" => "Enter para salvar",
        "click_to_rename" => "Clique para alterar",
        "bonus_tip1" => "Status de bônus: a partir de 63 pts na parte superior, +35 de bônus",
        "bonus_tip2" => "Exemplo: 4 quatros (+4) e 2 cincos (−5) = status de bônus −1",
        "start_game" => "Iniciar jogo  [Enter]",
        "player_default" => "Jogador {}",
        "computer_default" => "Computador {}",
        "n_players" => "{} jogadores",
        "one_player" => "1 jogador",
        // HUD
        "round" => "Rodada {} / 13",
        "roll" => "Jogada {} / 3",
        "ready" => "Pronto",
        "active" => "Na vez",
        "ai_thinking" => "A IA está pensando…",
        "bonus_status" => "Status de bônus",
        "bonus_status_caps" => "STATUS DE BÔNUS",
        "deviation" => "Desvio",
        "preview" => "(prévia)",
        "par" => "Par",
        "bonus_earned" => "{}/63 · +35 de bônus garantidos!",
        "bonus_missed" => "{}/63 · bônus perdido",
        "bonus_progress" => "{}/63 pts (63+: +35)",
        "dice_cup" => "COPO DE DADOS",
        "hold_rail" => "SEGURAR (clique em um dado ou teclas 1–5)",
        "held" => "SEGURADO",
        // Scorecard
        "scorecard" => "FOLHA DE PONTOS",
        "deviation_points" => "Desvio / Pontos",
        "upper_total" => "Total superior",
        "target_63" => "Meta 63",
        "bonus" => "Bônus",
        "at_63_35" => "com 63: +35",
        "upper_bonus" => "Superior com bônus",
        "lower_total" => "Total inferior",
        "total" => "TOTAL",
        "total_hint" => "Total",
        // Roll button
        "roll_btn" => "Jogar  [Espaço]",
        "reroll_left" => "Jogar novamente (restam {})",
        "all_held" => "Todos os dados segurados",
        "choose_field" => "Escolha uma categoria na folha de pontos",
        "ai_playing" => "{} está jogando…",
        "game_over_label" => "Jogo encerrado",
        "show_winners" => "Mostrar classificação",
        // Status messages
        "status_setup" => "Escolha 1–4 jogadores e inicie o jogo.",
        "status_setup_new" => "Escolha 1–4 jogadores e inicie um novo jogo.",
        "status_all_rounds" => "Todas as 13 rodadas foram jogadas!",
        "status_your_turn" => "Vez de {} – clique em “Jogar” ou pressione [Espaço].",
        "status_ai_cup" => "{} pega o copo de dados…",
        "status_roll_n" => "Jogada {} de 3: clique nos dados para segurá-los, jogue novamente ou escolha uma categoria.",
        "status_rolls_done" => "As 3 jogadas foram usadas – escolha agora uma categoria livre na folha de pontos.",
        "status_ai_rolling" => "{} joga (jogada {} de 3)…",
        "status_ai_holds" => "{} segura {} dados e joga novamente…",
        "status_ai_reroll_all" => "{} joga novamente os 5 dados…",
        "status_ai_scores" => "{} marca {} pontos em {}.",
        "status_extra_kniffel" => "{}: Kniffel extra! Kniffel agora com {}, {} pontos marcados em {}.",
        // Rules overlay
        "rules_title" => "KIniffel – REGRAS E STATUS DE BÔNUS",
        "rules_close" => "Fechar",
        "rules_flow_h" => "Como funciona:",
        "rules_flow1" => "• Cada jogador tem até 3 jogadas por rodada com 5 dados (13 rodadas).",
        "rules_flow2" => "• Após a jogada 1 ou 2, você pode clicar em qualquer dado (ou pressionar 1–5),",
        "rules_flow3" => "  para segurá-lo. Os dados restantes são jogados novamente.",
        "rules_flow4" => "• Registre seu resultado em um campo livre da folha de pontos (0 = riscar).",
        "rules_upper_h" => "Parte superior e status de bônus:",
        "rules_upper1" => "• Uns a seis: só contam os dados com esse número (ex.: 3 quatros = 12 pontos).",
        "rules_upper2" => "• A partir de 63 pontos na parte superior, você ganha +35 pontos de bônus – ou seja, 3× cada número.",
        "rules_upper3" => "• O status de bônus mostra o desvio total em relação à meta (3 × a face) em todas as linhas preenchidas:",
        "rules_upper4" => "  Exemplo: 4 quatros = 16 (meta 12 -> +4), 2 cincos = 10 (meta 15 -> −5) = status −1.",
        "rules_upper5" => "  Se o status de bônus terminar em ±0 ou mais, o bônus de +35 está garantido!",
        "rules_lower_h" => "Parte inferior: o que cada categoria exige:",
        "rules_lower1" => "• Trinca: pelo menos 3 dados iguais; contam os 5 dados (soma).",
        "rules_lower2" => "• Quadra: pelo menos 4 dados iguais; contam os 5 dados (soma).",
        "rules_lower3" => "• Full house: 3 dados de um número + 2 de outro (ex.: 3×4 e 2×5) = 25 pontos.",
        "rules_lower4" => "• Sequência pequena: 4 números consecutivos (ex.: 2-3-4-5) = 30 pontos.",
        "rules_lower5" => "• Sequência grande: 5 números consecutivos (1-5 ou 2-6) = 40 pontos.",
        "rules_lower6" => "• Kniffel (Yahtzee): 5 dados iguais = 50 pontos.",
        "rules_lower7" => "• Sorte: qualquer combinação; soma dos 5 dados.",
        "rules_joker" => "• Curinga: depois de um Kniffel (50), cada novo Kniffel vale como full/sequência; além disso +100 na linha Kniffel (2.º Kniffel = 150).",
        // Game over
        "game_over_solo" => "Jogo encerrado: {} pontos!",
        "tie" => "Empate com {} pontos!",
        "winner" => "Vencedor: {}!",
        "bonus_35" => "Status de bônus {} · +35 de bônus",
        "no_bonus" => "Status de bônus {} · sem bônus",
        "pts" => "{} pts",
        "play_again" => "Jogar novamente",
        "new_setup" => "Nova seleção",
        "inspect_board" => "Ver folha de pontos",
        "highscores" => "Melhores pontuações",
        "hs_tab_humans" => "Humanos",
        "hs_tab_computers" => "Computadores",
        "hs_tab_all" => "Todos",
        "hs_name" => "Nome",
        "hs_points" => "Pontos",
        "hs_date" => "Data",
        "hs_empty" => "Ainda sem resultados.",
        "hs_close" => "Fechar",
        // Categories (upper)
        "cat_einser" => "Uns (1)",
        "cat_zweier" => "Dois (2)",
        "cat_dreier" => "Três (3)",
        "cat_vierer" => "Quatros (4)",
        "cat_fuenfer" => "Cincos (5)",
        "cat_sechser" => "Seis (6)",
        // Categories (lower)
        "cat_dreierpasch" => "Trinca",
        "cat_viererpasch" => "Quadra",
        "cat_full_house" => "Full house",
        "cat_kleine_strasse" => "Sequência pequena",
        "cat_grosse_strasse" => "Sequência grande",
        "cat_kniffel" => "Kniffel",
        "cat_chance" => "Sorte",
        // Category hints
        "hint_all_dice" => "Todos os dados",
        "hint_25" => "25 pts",
        "hint_30" => "30 pts",
        "hint_40" => "40 pts",
        "hint_50" => "50 pts",
        _ => return None,
    };
    Some(v)
}

fn it(key: &str) -> Option<&'static str> {
    let v = match key {
        // Titles & chrome
        "title" => "KIniffel",
        "app_title" => "KIniffel – gioco di dadi con stato bonus",
        "rules" => "Regole",
        "new_game" => "Nuova partita",
        "human" => "Umano",
        "computer" => "Computer",
        "language_title" => "Scegli la lingua",
        "language_hint" => "La scelta verrà memorizzata per il prossimo avvio.",
        // Setup screen
        "setup_title" => "Configura nuova partita",
        "setup_sub" => "1–4 giocatori · Umano o computer · Stato bonus",
        "how_many" => "Quanti giocatori partecipano?",
        "players_computer" => "Giocatori e computer (clicca sul nome per rinominarlo):",
        "slot_inactive" => "Posto {} (inattivo)",
        "enter_name" => "Inserisci il nome…",
        "rename" => "Modifica",
        "enter_to_save" => "Invio per salvare",
        "click_to_rename" => "Clic per modificare",
        "bonus_tip1" => "Stato bonus: da 63 pti nella parte superiore ottieni +35 di bonus",
        "bonus_tip2" => "Esempio: 4 quattro (+4) e 2 cinque (−5) = stato bonus −1",
        "start_game" => "Inizia la partita  [Invio]",
        "player_default" => "Giocatore {}",
        "computer_default" => "Computer {}",
        "n_players" => "{} giocatori",
        "one_player" => "1 giocatore",
        // HUD
        "round" => "Manche {} / 13",
        "roll" => "Tiro {} / 3",
        "ready" => "Pronto",
        "active" => "In turno",
        "ai_thinking" => "L'IA sta pensando…",
        "bonus_status" => "Stato bonus",
        "bonus_status_caps" => "STATO BONUS",
        "deviation" => "Scostamento",
        "preview" => "(anteprima)",
        "par" => "Par",
        "bonus_earned" => "{}/63 · bonus +35 assicurato!",
        "bonus_missed" => "{}/63 · bonus mancato",
        "bonus_progress" => "{}/63 pti (da 63: +35)",
        "dice_cup" => "BUSSOLOTTO",
        "hold_rail" => "TIENI (clicca su un dado o tasti 1–5)",
        "held" => "TENUTO",
        // Scorecard
        "scorecard" => "SCHEDA PUNTEGGI",
        "deviation_points" => "Scostamento / Punti",
        "upper_total" => "Totale superiore",
        "target_63" => "Obiettivo 63",
        "bonus" => "Bonus",
        "at_63_35" => "da 63: +35",
        "upper_bonus" => "Superiore con bonus",
        "lower_total" => "Totale inferiore",
        "total" => "TOTALE",
        "total_hint" => "Totale",
        // Roll button
        "roll_btn" => "Tira  [Spazio]",
        "reroll_left" => "Rilancia (ancora {})",
        "all_held" => "Tutti i dadi tenuti",
        "choose_field" => "Scegli una categoria nella scheda punteggi",
        "ai_playing" => "{} sta giocando…",
        "game_over_label" => "Partita terminata",
        "show_winners" => "Mostra la classifica",
        // Status messages
        "status_setup" => "Scegli da 1 a 4 giocatori e inizia la partita.",
        "status_setup_new" => "Scegli da 1 a 4 giocatori e inizia una nuova partita.",
        "status_all_rounds" => "Tutte le 13 manche sono state giocate!",
        "status_your_turn" => "È il turno di {} – clicca su «Tira» o premi [Spazio].",
        "status_ai_cup" => "{} prende il bussolotto…",
        "status_roll_n" => "Tiro {} di 3: clicca sui dadi per tenerli, rilancia o scegli una categoria.",
        "status_rolls_done" => "Hai usato tutti e 3 i tiri: scegli ora una categoria libera nella scheda punteggi.",
        "status_ai_rolling" => "{} tira (tiro {} di 3)…",
        "status_ai_holds" => "{} tiene {} dadi e rilancia…",
        "status_ai_reroll_all" => "{} rilancia tutti e 5 i dadi…",
        "status_ai_scores" => "{} segna {} punti in {}.",
        "status_extra_kniffel" => "{}: Kniffel aggiuntivo! Kniffel ora a {} punti, {} punti segnati in {}.",
        // Rules overlay
        "rules_title" => "KIniffel – REGOLE E STATO BONUS",
        "rules_close" => "Chiudi",
        "rules_flow_h" => "Come si gioca:",
        "rules_flow1" => "• Ogni giocatore ha fino a 3 tiri per manche con 5 dadi (13 manche).",
        "rules_flow2" => "• Dopo il tiro 1 o 2 puoi cliccare su qualsiasi dado (o premere 1–5),",
        "rules_flow3" => "  per tenerlo. I dadi rimanenti vengono lanciati di nuovo.",
        "rules_flow4" => "• Inserisci il risultato in una casella libera della scheda punteggi (anche 0 = cancella).",
        "rules_upper_h" => "Parte superiore e stato bonus:",
        "rules_upper1" => "• Da 1 a 6: contano solo i dadi con quel numero (ad es. 3 quattro = 12 punti).",
        "rules_upper2" => "• Da 63 punti nella parte superiore ottieni +35 punti bonus: equivale a 3× ogni numero.",
        "rules_upper3" => "• Lo stato bonus mostra lo scostamento totale dall'obiettivo (3 × faccia) per tutte le righe compilate:",
        "rules_upper4" => "  Esempio: 4 quattro = 16 (obiettivo 12 -> +4), 2 cinque = 10 (obiettivo 15 -> −5) = stato −1.",
        "rules_upper5" => "  Se alla fine lo stato bonus è ±0 o superiore, il bonus di +35 è assicurato!",
        "rules_lower_h" => "Parte inferiore: cosa serve per ciascuna categoria:",
        "rules_lower1" => "• Tris: almeno 3 dadi uguali; contano tutti e 5 i dadi (somma).",
        "rules_lower2" => "• Poker: almeno 4 dadi uguali; contano tutti e 5 i dadi (somma).",
        "rules_lower3" => "• Full house: 3 dadi uguali + 2 uguali (ad es. 3×4 e 2×5) = 25 punti.",
        "rules_lower4" => "• Piccola scala: 4 numeri consecutivi (ad es. 2-3-4-5) = 30 punti.",
        "rules_lower5" => "• Grande scala: 5 numeri consecutivi (1-5 o 2-6) = 40 punti.",
        "rules_lower6" => "• Kniffel (Yahtzee): 5 dadi uguali = 50 punti.",
        "rules_lower7" => "• Fortuna: qualsiasi combinazione; somma di tutti e 5 i dadi.",
        "rules_joker" => "• Jolly: dopo un Kniffel (50), ogni altro Kniffel vale come full house/scala; inoltre +100 sulla riga Kniffel (2º Kniffel = 150).",
        // Game over
        "game_over_solo" => "Partita terminata: {} punti!",
        "tie" => "Parità a {} punti!",
        "winner" => "Vincitore: {}!",
        "bonus_35" => "Stato bonus {} · +35 di bonus",
        "no_bonus" => "Stato bonus {} · nessun bonus",
        "pts" => "{} pti",
        "play_again" => "Gioca di nuovo",
        "new_setup" => "Nuova selezione",
        "inspect_board" => "Vedi scheda punteggi",
        "highscores" => "Punteggi migliori",
        "hs_tab_humans" => "Umani",
        "hs_tab_computers" => "Computer",
        "hs_tab_all" => "Tutti",
        "hs_name" => "Nome",
        "hs_points" => "Punti",
        "hs_date" => "Data",
        "hs_empty" => "Ancora nessun risultato.",
        "hs_close" => "Chiudi",
        // Categories (upper)
        "cat_einser" => "Uno (1)",
        "cat_zweier" => "Due (2)",
        "cat_dreier" => "Tre (3)",
        "cat_vierer" => "Quattro (4)",
        "cat_fuenfer" => "Cinque (5)",
        "cat_sechser" => "Sei (6)",
        // Categories (lower)
        "cat_dreierpasch" => "Tris",
        "cat_viererpasch" => "Poker",
        "cat_full_house" => "Full house",
        "cat_kleine_strasse" => "Piccola scala",
        "cat_grosse_strasse" => "Grande scala",
        "cat_kniffel" => "Kniffel",
        "cat_chance" => "Fortuna",
        // Category hints
        "hint_all_dice" => "Tutti i dadi",
        "hint_25" => "25 pti",
        "hint_30" => "30 pti",
        "hint_40" => "40 pti",
        "hint_50" => "50 pti",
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
pub fn fmt3(
    template: &str,
    a: impl std::fmt::Display,
    b: impl std::fmt::Display,
    c: impl std::fmt::Display,
) -> String {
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

#[cfg(test)]
mod tests {
    use super::*;

    const KEYS: &[&str] = &[
        "title",
        "app_title",
        "rules",
        "new_game",
        "human",
        "computer",
        "language_title",
        "language_hint",
        "setup_title",
        "setup_sub",
        "how_many",
        "players_computer",
        "slot_inactive",
        "enter_name",
        "rename",
        "enter_to_save",
        "click_to_rename",
        "bonus_tip1",
        "bonus_tip2",
        "start_game",
        "player_default",
        "computer_default",
        "n_players",
        "one_player",
        "round",
        "roll",
        "ready",
        "active",
        "ai_thinking",
        "bonus_status",
        "bonus_status_caps",
        "deviation",
        "preview",
        "par",
        "bonus_earned",
        "bonus_missed",
        "bonus_progress",
        "dice_cup",
        "hold_rail",
        "held",
        "scorecard",
        "deviation_points",
        "upper_total",
        "target_63",
        "bonus",
        "at_63_35",
        "upper_bonus",
        "lower_total",
        "total",
        "total_hint",
        "roll_btn",
        "reroll_left",
        "all_held",
        "choose_field",
        "ai_playing",
        "game_over_label",
        "show_winners",
        "status_setup",
        "status_setup_new",
        "status_all_rounds",
        "status_your_turn",
        "status_ai_cup",
        "status_roll_n",
        "status_rolls_done",
        "status_ai_rolling",
        "status_ai_holds",
        "status_ai_reroll_all",
        "status_ai_scores",
        "status_extra_kniffel",
        "rules_title",
        "rules_close",
        "rules_flow_h",
        "rules_flow1",
        "rules_flow2",
        "rules_flow3",
        "rules_flow4",
        "rules_upper_h",
        "rules_upper1",
        "rules_upper2",
        "rules_upper3",
        "rules_upper4",
        "rules_upper5",
        "rules_lower_h",
        "rules_lower1",
        "rules_lower2",
        "rules_lower3",
        "rules_lower4",
        "rules_lower5",
        "rules_lower6",
        "rules_lower7",
        "rules_joker",
        "game_over_solo",
        "tie",
        "winner",
        "bonus_35",
        "no_bonus",
        "pts",
        "play_again",
        "new_setup",
        "inspect_board",
        "cat_einser",
        "cat_zweier",
        "cat_dreier",
        "cat_vierer",
        "cat_fuenfer",
        "cat_sechser",
        "cat_dreierpasch",
        "cat_viererpasch",
        "cat_full_house",
        "cat_kleine_strasse",
        "cat_grosse_strasse",
        "cat_kniffel",
        "cat_chance",
        "hint_all_dice",
        "hint_25",
        "hint_30",
        "hint_40",
        "hint_50",
        "highscores",
        "hs_tab_humans",
        "hs_tab_computers",
        "hs_tab_all",
        "hs_name",
        "hs_points",
        "hs_date",
        "hs_empty",
        "hs_close",
    ];

    #[test]
    fn every_key_is_translated_in_every_language() {
        for lang in Lang::ALL {
            for key in KEYS {
                assert_ne!(
                    t(lang, key),
                    *key,
                    "missing translation for '{key}' in {:?}",
                    lang
                );
            }
        }
    }

    #[test]
    fn parses_locale_tags() {
        assert_eq!(Lang::from_locale("de-DE"), Some(Lang::De));
        assert_eq!(Lang::from_locale("fr_CA.UTF-8"), Some(Lang::Fr));
        assert_eq!(Lang::from_locale("nl_NL@euro"), Some(Lang::Nl));
        assert_eq!(Lang::from_locale("es-419"), Some(Lang::Es));
        assert_eq!(Lang::from_locale("pt_BR"), Some(Lang::Pt));
        assert_eq!(Lang::from_locale("en_US"), Some(Lang::En));
        assert_eq!(Lang::from_locale("C"), None);
    }
}
