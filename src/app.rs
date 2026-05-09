use crate::history::{History, TestResult};
use crate::stats::Stats;
use crate::words::generate_words;

#[derive(Debug, Clone, PartialEq)]
pub enum Mode {
    Words(usize),   // word count: 10, 25, 50, 100
    Time(u64),      // seconds: 15, 30, 60
}

#[derive(Debug, Clone, PartialEq)]
pub enum AppState {
    Idle,
    Typing,
    Finished,
    History,
    KeyboardSelect,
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
    // keyboard selection
    pub current_keyboard: Option<String>,
    pub kb_list_idx: usize,
    pub kb_new_input: String,
    pub kb_adding_new: bool,
}

impl App {
    pub fn new() -> Self {
        let mode = Mode::Words(25);
        let words = generate_words(25);
        let char_states = words.iter().map(|w| vec![CharState::Pending; w.len()]).collect();
        let history = History::load();
        // Pre-populate from last run so Esc on keyboard screen keeps it
        let current_keyboard = history.results.last().and_then(|r| r.keyboard.clone());
        let kb_list_idx = current_keyboard.as_ref()
            .and_then(|kb| history.known_keyboards().iter().position(|k| k == kb))
            .unwrap_or(0);
        Self {
            mode,
            state: AppState::KeyboardSelect,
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
        }
    }

    pub fn restart(&mut self) {
        let count = match &self.mode {
            Mode::Words(n) => *n,
            Mode::Time(_) => 200,
        };
        self.words = generate_words(count);
        self.char_states = self.words.iter().map(|w| vec![CharState::Pending; w.len()]).collect();
        self.current_word = 0;
        self.current_input = String::new();
        self.stats = Stats::new();
        self.state = AppState::Idle;
        self.time_remaining = match &self.mode {
            Mode::Time(s) => Some(*s as f64),
            _ => None,
        };
    }

    pub fn set_mode(&mut self, mode: Mode) {
        self.mode = mode;
        self.restart();
    }

    pub fn open_history(&mut self) {
        self.history_scroll = 0;
        self.state = AppState::History;
    }

    pub fn close_history(&mut self) {
        self.state = AppState::Finished;
    }

    pub fn history_scroll_down(&mut self) {
        let max = self.history.results.len().saturating_sub(1);
        self.history_scroll = (self.history_scroll + 1).min(max);
    }

    pub fn history_scroll_up(&mut self) {
        self.history_scroll = self.history_scroll.saturating_sub(1);
    }

    pub fn history_page_down(&mut self, page: usize) {
        let max = self.history.results.len().saturating_sub(1);
        self.history_scroll = (self.history_scroll + page).min(max);
    }

    pub fn history_page_up(&mut self, page: usize) {
        self.history_scroll = self.history_scroll.saturating_sub(page);
    }

    // ── Keyboard selection ────────────────────────────────────────

    pub fn open_keyboard_select(&mut self) {
        let keyboards = self.history.known_keyboards();
        self.kb_list_idx = self.current_keyboard.as_ref()
            .and_then(|kb| keyboards.iter().position(|k| k == kb))
            .unwrap_or(0);
        self.kb_adding_new = false;
        self.kb_new_input.clear();
        self.state = AppState::KeyboardSelect;
    }

    pub fn kb_up(&mut self) {
        if !self.kb_adding_new {
            self.kb_list_idx = self.kb_list_idx.saturating_sub(1);
        }
    }

    pub fn kb_down(&mut self) {
        if !self.kb_adding_new {
            let max = self.history.known_keyboards().len(); // index of "add new" option
            self.kb_list_idx = (self.kb_list_idx + 1).min(max);
        }
    }

    pub fn kb_confirm(&mut self) {
        let keyboards = self.history.known_keyboards();
        if self.kb_adding_new {
            let name = self.kb_new_input.trim().to_string();
            if !name.is_empty() {
                self.current_keyboard = Some(name);
                self.kb_new_input.clear();
                self.kb_adding_new = false;
                self.state = AppState::Idle;
            }
        } else if self.kb_list_idx < keyboards.len() {
            self.current_keyboard = Some(keyboards[self.kb_list_idx].clone());
            self.state = AppState::Idle;
        } else {
            // "Add new" row selected — switch to input mode
            self.kb_adding_new = true;
        }
    }

    pub fn kb_type(&mut self, c: char) {
        if self.kb_adding_new {
            self.kb_new_input.push(c);
        }
    }

    pub fn kb_backspace(&mut self) {
        if self.kb_adding_new {
            self.kb_new_input.pop();
        }
    }

    pub fn kb_escape(&mut self) {
        if self.kb_adding_new {
            self.kb_adding_new = false;
            self.kb_new_input.clear();
        } else {
            // Skip keyboard selection — keep whatever was already set
            self.state = AppState::Idle;
        }
    }

    pub fn on_char(&mut self, c: char) {
        if matches!(self.state, AppState::Finished | AppState::History | AppState::KeyboardSelect) {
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

    pub fn on_backspace(&mut self) {
        if matches!(self.state, AppState::Finished | AppState::History | AppState::KeyboardSelect) {
            return;
        }
        if !self.current_input.is_empty() {
            self.current_input.pop();
            self.update_char_states();
        }
    }

    pub fn on_space(&mut self) {
        if matches!(self.state, AppState::Finished | AppState::History | AppState::KeyboardSelect | AppState::Idle) {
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
        // space itself counts
        self.stats.correct_chars += 1;

        self.current_word += 1;
        self.current_input.clear();

        if let Mode::Words(n) = &self.mode {
            if self.current_word >= *n {
                self.finish();
                return;
            }
        }
    }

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

    fn finish(&mut self) {
        self.stats.words_completed = self.current_word;
        self.stats.finish();
        self.state = AppState::Finished;

        let mode_str = match &self.mode {
            Mode::Words(n) => format!("words-{}", n),
            Mode::Time(s) => format!("time-{}", s),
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

    #[allow(dead_code)]
    pub fn current_word_str(&self) -> &str {
        if self.current_word < self.words.len() {
            &self.words[self.current_word]
        } else {
            ""
        }
    }
}
