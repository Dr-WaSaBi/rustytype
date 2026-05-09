//! In-flight test metrics: keystroke counts, character tallies, and the WPM /
//! accuracy calculations derived from them.

use std::time::{Duration, Instant};

pub struct Stats {
    pub start_time: Option<Instant>,
    pub end_time: Option<Instant>,
    pub correct_chars: usize,
    pub incorrect_chars: usize,
    pub total_keystrokes: usize,
    pub words_completed: usize,
}

impl Stats {
    /// Creates a zeroed Stats with no start or end time recorded.
    pub fn new() -> Self {
        Self {
            start_time: None,
            end_time: None,
            correct_chars: 0,
            incorrect_chars: 0,
            total_keystrokes: 0,
            words_completed: 0,
        }
    }

    /// Records the test start time on the first keystroke; no-op on subsequent calls.
    pub fn start(&mut self) {
        if self.start_time.is_none() {
            self.start_time = Some(Instant::now());
        }
    }

    /// Snapshots the end time when the test completes.
    pub fn finish(&mut self) {
        self.end_time = Some(Instant::now());
    }

    /// Returns the duration from start to end, or from start to now if still in progress;
    /// returns zero if the test has not started.
    pub fn elapsed(&self) -> Duration {
        match self.start_time {
            Some(start) => match self.end_time {
                Some(end) => end.duration_since(start),
                None => start.elapsed(),
            },
            None => Duration::ZERO,
        }
    }

    /// Returns corrected WPM: correct_chars / 5 / elapsed minutes; returns 0.0
    /// until at least 0.1 seconds have elapsed.
    pub fn wpm(&self) -> f64 {
        let elapsed = self.elapsed().as_secs_f64();
        if elapsed < 0.1 {
            return 0.0;
        }
        let words = self.correct_chars as f64 / 5.0;
        let minutes = elapsed / 60.0;
        words / minutes
    }

    /// Returns raw WPM: (correct + incorrect chars) / 5 / elapsed minutes, ignoring
    /// backspaces; returns 0.0 until at least 0.1 seconds have elapsed.
    pub fn raw_wpm(&self) -> f64 {
        let elapsed = self.elapsed().as_secs_f64();
        if elapsed < 0.1 {
            return 0.0;
        }
        let all_chars = (self.correct_chars + self.incorrect_chars) as f64;
        let words = all_chars / 5.0;
        let minutes = elapsed / 60.0;
        words / minutes
    }

    /// Returns correct_chars as a percentage of all submitted chars; returns 100.0
    /// if no chars have been submitted yet.
    pub fn accuracy(&self) -> f64 {
        let total = self.correct_chars + self.incorrect_chars;
        if total == 0 {
            return 100.0;
        }
        (self.correct_chars as f64 / total as f64) * 100.0
    }
}
