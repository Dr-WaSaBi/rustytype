use std::time::{Duration, Instant};

pub struct Stats {
    pub start_time: Option<Instant>,
    pub end_time: Option<Instant>,
    pub correct_chars: usize,
    pub incorrect_chars: usize,
    pub total_keystrokes: usize,
}

impl Stats {
    pub fn new() -> Self {
        Self {
            start_time: None,
            end_time: None,
            correct_chars: 0,
            incorrect_chars: 0,
            total_keystrokes: 0,
        }
    }

    pub fn start(&mut self) {
        if self.start_time.is_none() {
            self.start_time = Some(Instant::now());
        }
    }

    pub fn finish(&mut self) {
        self.end_time = Some(Instant::now());
    }

    pub fn elapsed(&self) -> Duration {
        match self.start_time {
            Some(start) => match self.end_time {
                Some(end) => end.duration_since(start),
                None => start.elapsed(),
            },
            None => Duration::ZERO,
        }
    }

    pub fn wpm(&self) -> f64 {
        let elapsed = self.elapsed().as_secs_f64();
        if elapsed < 0.1 {
            return 0.0;
        }
        // Standard: 5 chars = 1 word
        let words = self.correct_chars as f64 / 5.0;
        let minutes = elapsed / 60.0;
        words / minutes
    }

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

    pub fn accuracy(&self) -> f64 {
        if self.total_keystrokes == 0 {
            return 100.0;
        }
        (self.correct_chars as f64 / self.total_keystrokes as f64) * 100.0
    }
}
