//! Core application state machine. Owns all mutable game state (words, char
//! correctness, stats, settings, history) and exposes handler methods that
//! main.rs calls in response to key events and timer ticks.

use crate::history::{History, TestResult};
use crate::settings::{Settings, TIME_SECS, WORD_COUNTS, MODE_TIME, MODE_PRACTICE, MODE_SENTENCES};
use crate::stats::Stats;
use crate::words::{generate_words, generate_practice_words, generate_sentences};

#[derive(Debug, Clone, PartialEq)]
pub enum PracticeZone {
    HomeRow,
    TopRow,
    BottomRow,
    LeftHand,
    RightHand,
    LeftPinky,
    LeftRing,
    LeftMiddle,
    LeftIndex,
    RightIndex,
    RightMiddle,
    RightRing,
    RightPinky,
}

impl PracticeZone {
    /// Returns the human-readable display name for this practice zone.
    pub fn name(&self) -> &'static str {
        match self {
            PracticeZone::HomeRow     => "home row",
            PracticeZone::TopRow      => "top row",
            PracticeZone::BottomRow   => "bottom row",
            PracticeZone::LeftHand    => "left hand",
            PracticeZone::RightHand   => "right hand",
            PracticeZone::LeftPinky   => "left pinky",
            PracticeZone::LeftRing    => "left ring",
            PracticeZone::LeftMiddle  => "left middle",
            PracticeZone::LeftIndex   => "left index",
            PracticeZone::RightIndex  => "right index",
            PracticeZone::RightMiddle => "right middle",
            PracticeZone::RightRing   => "right ring",
            PracticeZone::RightPinky  => "right pinky",
        }
    }

    /// Returns the slice of characters assigned to this practice zone, used
    /// by `generate_practice_words` to build the word list.
    pub fn keys(&self) -> &'static [char] {
        match self {
            PracticeZone::HomeRow     => &['a','s','d','f','g','h','j','k','l'],
            PracticeZone::TopRow      => &['q','w','e','r','t','y','u','i','o','p'],
            PracticeZone::BottomRow   => &['z','x','c','v','b','n','m'],
            PracticeZone::LeftHand    => &['q','w','e','r','t','a','s','d','f','g','z','x','c','v','b'],
            PracticeZone::RightHand   => &['y','u','i','o','p','h','j','k','l','n','m'],
            PracticeZone::LeftPinky   => &['q','a','z'],
            PracticeZone::LeftRing    => &['w','s','x'],
            PracticeZone::LeftMiddle  => &['e','d','c'],
            PracticeZone::LeftIndex   => &['r','f','v','t','g','b'],
            PracticeZone::RightIndex  => &['y','h','n','u','j','m'],
            PracticeZone::RightMiddle => &['i','k'],
            PracticeZone::RightRing   => &['o','l'],
            PracticeZone::RightPinky  => &['p'],
        }
    }
}

pub const PRACTICE_ZONES: &[PracticeZone] = &[
    PracticeZone::HomeRow,
    PracticeZone::TopRow,
    PracticeZone::BottomRow,
    PracticeZone::LeftHand,
    PracticeZone::RightHand,
    PracticeZone::LeftPinky,
    PracticeZone::LeftRing,
    PracticeZone::LeftMiddle,
    PracticeZone::LeftIndex,
    PracticeZone::RightIndex,
    PracticeZone::RightMiddle,
    PracticeZone::RightRing,
    PracticeZone::RightPinky,
];

#[derive(Debug, Clone, PartialEq)]
pub enum Mode {
    Words(usize),
    Time(u64),
    Practice(PracticeZone),
    Sentences(usize),
}

#[derive(Debug, Clone, PartialEq)]
pub enum AppState {
    Idle,
    Typing,
    Finished,
    History,
    Settings,
}

#[derive(Debug, Clone, PartialEq)]
pub enum CharState {
    Pending,
    Correct,
    Incorrect,
    #[allow(dead_code)]
    Extra,
}

pub struct App {
    pub mode: Mode,
    pub state: AppState,
    pub words: Vec<String>,
    pub char_states: Vec<Vec<CharState>>,
    pub current_word: usize,
    pub current_input: String,
    pub stats: Stats,
    pub time_remaining: Option<f64>,
    pub should_quit: bool,
    pub history: History,
    pub history_scroll: usize,
    // keyboard (managed within settings)
    pub current_keyboard: Option<String>,
    pub kb_list_idx: usize,
    pub kb_new_input: String,
    pub kb_adding_new: bool,
    // settings
    pub settings: Settings,
    pub settings_row: usize,
    pub settings_prev_finished: bool,
}

impl App {
    /// Constructs a new App by loading settings and history from disk, derives
    /// the initial mode and word list, and starts on the Settings screen so the
    /// user can configure before the first test.
    pub fn new() -> Self {
        let settings = Settings::load();
        let mode = Self::mode_from_settings(&settings);
        let words = Self::make_words(&mode, &settings);
        let char_states = words.iter().map(|w| vec![CharState::Pending; w.len()]).collect();
        let history = History::load();
        let current_keyboard = history.results.last().and_then(|r| r.keyboard.clone());
        let kb_list_idx = current_keyboard.as_ref()
            .and_then(|kb| history.known_keyboards().iter().position(|k| k == kb))
            .unwrap_or(0);
        Self {
            mode,
            state: AppState::Settings,  // start on settings so user can configure before first run
            words,
            char_states,
            current_word: 0,
            current_input: String::new(),
            stats: Stats::new(),
            time_remaining: None,
            should_quit: false,
            history,
            history_scroll: 0,
            current_keyboard,
            kb_list_idx,
            kb_new_input: String::new(),
            kb_adding_new: false,
            settings,
            settings_row: 0,
            settings_prev_finished: false,
        }
    }

    /// Converts the numeric `mode_type` from Settings into a typed Mode enum
    /// value, clamping the practice_zone index to valid bounds.
    fn mode_from_settings(s: &Settings) -> Mode {
        match s.mode_type {
            MODE_TIME      => Mode::Time(s.time_secs),
            MODE_PRACTICE  => {
                let idx = s.practice_zone.min(PRACTICE_ZONES.len() - 1);
                Mode::Practice(PRACTICE_ZONES[idx].clone())
            }
            MODE_SENTENCES => Mode::Sentences(s.word_count),
            _              => Mode::Words(s.word_count),
        }
    }

    /// Generates the word list for the given mode by delegating to the
    /// appropriate words.rs function; Time mode pre-generates 200 words.
    fn make_words(mode: &Mode, settings: &Settings) -> Vec<String> {
        match mode {
            Mode::Words(n)       => generate_words(*n),
            Mode::Time(_)        => generate_words(200),
            Mode::Practice(zone) => generate_practice_words(zone.keys(), settings.word_count),
            Mode::Sentences(n)   => generate_sentences(*n),
        }
    }

    /// Resets all per-test state (words, char states, stats, input) and
    /// transitions to Idle; also resets `time_remaining` for Time mode.
    pub fn restart(&mut self) {
        self.words = Self::make_words(&self.mode, &self.settings);
        self.char_states = self.words.iter().map(|w| vec![CharState::Pending; w.len()]).collect();
        self.current_word = 0;
        self.current_input = String::new();
        self.stats = Stats::new();
        self.state = AppState::Idle;
        self.time_remaining = match &self.mode {
            Mode::Time(s) => Some(*s as f64),
            _             => None,
        };
    }

    /// Sets a new mode and immediately restarts the test with fresh words.
    pub fn set_mode(&mut self, mode: Mode) {
        self.mode = mode;
        self.restart();
    }

    /// Transitions to the History screen and resets the scroll offset to show
    /// the most recent result at the top.
    pub fn open_history(&mut self) {
        self.history_scroll = 0;
        self.state = AppState::History;
    }

    /// Returns to the Finished/results screen from the history view.
    pub fn close_history(&mut self) {
        self.state = AppState::Finished;
    }

    /// Advances the history scroll offset by one row, clamped to the last result.
    pub fn history_scroll_down(&mut self) {
        let max = self.history.results.len().saturating_sub(1);
        self.history_scroll = (self.history_scroll + 1).min(max);
    }

    /// Decrements the history scroll offset by one row, clamped to zero.
    pub fn history_scroll_up(&mut self) {
        self.history_scroll = self.history_scroll.saturating_sub(1);
    }

    /// Advances the history scroll offset by `page` rows, clamped to the last result.
    pub fn history_page_down(&mut self, page: usize) {
        let max = self.history.results.len().saturating_sub(1);
        self.history_scroll = (self.history_scroll + page).min(max);
    }

    /// Decrements the history scroll offset by `page` rows, clamped to zero.
    pub fn history_page_up(&mut self, page: usize) {
        self.history_scroll = self.history_scroll.saturating_sub(page);
    }

    // ── Settings ──────────────────────────────────────────────────

    /// Transitions to the Settings screen; records whether we came from Finished
    /// so `close_settings` can return to the results view instead of restarting.
    pub fn open_settings(&mut self) {
        self.settings_prev_finished = self.state == AppState::Finished;
        self.settings_row = 0;
        let keyboards = self.history.known_keyboards();
        self.kb_list_idx = self.current_keyboard.as_ref()
            .and_then(|kb| keyboards.iter().position(|k| k == kb))
            .unwrap_or(0);
        self.kb_adding_new = false;
        self.kb_new_input.clear();
        self.state = AppState::Settings;
    }

    /// Moves the settings focus up one row, clamped to row 0.
    pub fn settings_up(&mut self) {
        self.settings_row = self.settings_row.saturating_sub(1);
    }

    /// Moves the settings focus down one row, clamped to the last row (3).
    pub fn settings_down(&mut self) {
        self.settings_row = (self.settings_row + 1).min(3);
    }

    /// Cycles the currently focused setting one step to the left.
    pub fn settings_left(&mut self) {
        self.change_setting(-1);
    }

    /// Cycles the currently focused setting one step to the right.
    pub fn settings_right(&mut self) {
        self.change_setting(1);
    }

    /// Applies a directional step (`dir` = +1 or -1) to whichever settings row
    /// is focused; saves to disk for rows 0–2 and updates `mode` accordingly.
    fn change_setting(&mut self, dir: i32) {
        match self.settings_row {
            0 => {
                let new_type = (self.settings.mode_type as i32 + dir).rem_euclid(4) as u8;
                self.settings.mode_type = new_type;
                self.settings.save();
            }
            1 => {
                match self.settings.mode_type {
                    MODE_TIME => {
                        let idx = self.settings.time_secs_idx();
                        let new_idx = (idx as i32 + dir).rem_euclid(TIME_SECS.len() as i32) as usize;
                        self.settings.time_secs = TIME_SECS[new_idx];
                    }
                    MODE_PRACTICE => {
                        let n = PRACTICE_ZONES.len();
                        let new_idx = (self.settings.practice_zone as i32 + dir).rem_euclid(n as i32) as usize;
                        self.settings.practice_zone = new_idx;
                    }
                    MODE_SENTENCES | _ => {
                        let idx = self.settings.word_count_idx();
                        let new_idx = (idx as i32 + dir).rem_euclid(WORD_COUNTS.len() as i32) as usize;
                        self.settings.word_count = WORD_COUNTS[new_idx];
                    }
                }
                self.settings.save();
            }
            2 => {
                self.settings.big_font = !self.settings.big_font;
                self.settings.save();
            }
            3 => {
                // Cycle through known keyboards + "add new" slot
                let keyboards = self.history.known_keyboards();
                let n = keyboards.len() + 1; // +1 for "add new"
                let new_idx = (self.kb_list_idx as i32 + dir).rem_euclid(n as i32) as usize;
                self.kb_list_idx = new_idx;
                if new_idx < keyboards.len() {
                    self.current_keyboard = Some(keyboards[new_idx].clone());
                    self.kb_adding_new = false;
                    self.kb_new_input.clear();
                } else {
                    self.kb_adding_new = true;
                }
            }
            _ => {}
        }
        self.mode = Self::mode_from_settings(&self.settings);
    }

    /// Saves the typed keyboard name from `kb_new_input` as `current_keyboard`
    /// and exits add-new mode; does nothing if the input is blank.
    pub fn settings_confirm_new_keyboard(&mut self) {
        let name = self.kb_new_input.trim().to_string();
        if !name.is_empty() {
            self.current_keyboard = Some(name);
        }
        self.kb_new_input.clear();
        self.kb_adding_new = false;
        let keyboards = self.history.known_keyboards();
        self.kb_list_idx = self.current_keyboard.as_ref()
            .and_then(|kb| keyboards.iter().position(|k| k == kb))
            .unwrap_or(0);
    }

    /// Commits any in-progress keyboard name, updates mode from settings, then
    /// returns to Finished if settings was opened from there, or restarts otherwise.
    pub fn close_settings(&mut self) {
        if self.kb_adding_new {
            let name = self.kb_new_input.trim().to_string();
            if !name.is_empty() {
                self.current_keyboard = Some(name);
            }
            self.kb_new_input.clear();
            self.kb_adding_new = false;
        }
        self.mode = Self::mode_from_settings(&self.settings);
        if self.settings_prev_finished {
            self.state = AppState::Finished;
        } else {
            self.restart();
        }
    }

    /// Appends `c` to the keyboard name input buffer; only active while
    /// `kb_adding_new` is true.
    pub fn kb_type(&mut self, c: char) {
        if self.kb_adding_new {
            self.kb_new_input.push(c);
        }
    }

    /// Removes the last character from the keyboard name input buffer; only
    /// active while `kb_adding_new` is true.
    pub fn kb_backspace(&mut self) {
        if self.kb_adding_new {
            self.kb_new_input.pop();
        }
    }

    /// Handles a typed character: starts the timer on the first keystroke,
    /// appends `c` to `current_input`, and refreshes char-correctness states.
    pub fn on_char(&mut self, c: char) {
        if matches!(self.state, AppState::Finished | AppState::History | AppState::Settings) {
            return;
        }
        if self.state == AppState::Idle {
            self.state = AppState::Typing;
            self.stats.start();
            if let Mode::Time(s) = &self.mode {
                self.time_remaining = Some(*s as f64);
            }
        }

        self.stats.total_keystrokes += 1;
        self.current_input.push(c);
        self.update_char_states();
    }

    /// Removes the last character from `current_input` and refreshes
    /// char-correctness states; no-op if input is already empty.
    pub fn on_backspace(&mut self) {
        if matches!(self.state, AppState::Finished | AppState::History | AppState::Settings) {
            return;
        }
        if !self.current_input.is_empty() {
            self.current_input.pop();
            self.update_char_states();
        }
    }

    /// Advances to the next word: tallies correct/incorrect chars for the
    /// completed word (including the space), then checks whether the test is done.
    pub fn on_space(&mut self) {
        if matches!(self.state, AppState::Finished | AppState::History | AppState::Settings | AppState::Idle) {
            return;
        }
        if self.current_input.is_empty() {
            return;
        }

        let word = &self.words[self.current_word];
        for (i, c) in self.current_input.chars().enumerate() {
            if i < word.len() {
                if c == word.chars().nth(i).unwrap() {
                    self.stats.correct_chars += 1;
                } else {
                    self.stats.incorrect_chars += 1;
                }
            } else {
                self.stats.incorrect_chars += 1;
            }
        }
        self.stats.correct_chars += 1; // space

        self.current_word += 1;
        self.current_input.clear();

        if let Mode::Words(n) = &self.mode {
            if self.current_word >= *n {
                self.finish();
                return;
            }
        }
        if matches!(self.mode, Mode::Practice(_) | Mode::Sentences(_)) {
            if self.current_word >= self.words.len() {
                self.finish();
                return;
            }
        }
    }

    /// Updates the per-character correctness state for the current word by
    /// comparing each position in `current_input` against the expected character.
    fn update_char_states(&mut self) {
        if self.current_word >= self.words.len() {
            return;
        }
        let word = &self.words[self.current_word];
        let states = &mut self.char_states[self.current_word];

        for (i, state) in states.iter_mut().enumerate() {
            if i < self.current_input.len() {
                let typed = self.current_input.chars().nth(i).unwrap();
                let expected = word.chars().nth(i).unwrap();
                *state = if typed == expected {
                    CharState::Correct
                } else {
                    CharState::Incorrect
                };
            } else {
                *state = CharState::Pending;
            }
        }
    }

    /// Called every frame tick with the elapsed `delta` in seconds; decrements
    /// `time_remaining` in Time mode and calls `finish()` when it reaches zero.
    pub fn tick(&mut self, delta: f64) {
        if self.state != AppState::Typing {
            return;
        }
        if let Mode::Time(_) = &self.mode {
            if let Some(remaining) = self.time_remaining.as_mut() {
                *remaining -= delta;
                if *remaining <= 0.0 {
                    *remaining = 0.0;
                    self.finish();
                }
            }
        }
    }

    /// Transitions to the Finished state, records final stats, and appends
    /// the completed TestResult to history (which persists it to disk).
    fn finish(&mut self) {
        self.stats.words_completed = self.current_word;
        self.stats.finish();
        self.state = AppState::Finished;

        let mode_str = match &self.mode {
            Mode::Words(n)       => format!("words-{}", n),
            Mode::Time(s)        => format!("time-{}", s),
            Mode::Practice(zone) => format!("practice-{}", zone.name().replace(' ', "-")),
            Mode::Sentences(n)   => format!("sentences-{}", n),
        };
        self.history.push(TestResult {
            timestamp: TestResult::now_timestamp(),
            wpm: self.stats.wpm(),
            raw_wpm: self.stats.raw_wpm(),
            accuracy: self.stats.accuracy(),
            elapsed_secs: self.stats.elapsed().as_secs_f64(),
            words_completed: self.stats.words_completed,
            mode: mode_str,
            keyboard: self.current_keyboard.clone(),
        });
    }

    /// Returns the current word as a `&str`, or an empty string if past the end
    /// of the word list.
    #[allow(dead_code)]
    pub fn current_word_str(&self) -> &str {
        if self.current_word < self.words.len() {
            &self.words[self.current_word]
        } else {
            ""
        }
    }
}
