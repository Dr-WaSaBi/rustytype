use serde::{Deserialize, Serialize};
use std::fs;
use std::path::PathBuf;

pub const WORD_COUNTS: &[usize] = &[10, 25, 50, 100];
pub const TIME_SECS: &[u64] = &[15, 30, 60];

pub const MODE_WORDS: u8 = 0;
pub const MODE_TIME: u8 = 1;
pub const MODE_PRACTICE: u8 = 2;
pub const MODE_SENTENCES: u8 = 3;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Settings {
    pub word_count: usize,
    pub time_secs: u64,
    #[serde(default)]
    pub mode_type: u8,  // 0=Words, 1=Time, 2=Practice
    #[serde(default)]
    pub practice_zone: usize,
    #[serde(default)]
    pub big_font: bool,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            word_count: 25,
            time_secs: 30,
            mode_type: MODE_WORDS,
            practice_zone: 0,
            big_font: false,
        }
    }
}

impl Settings {
    pub fn load() -> Self {
        let path = settings_path();
        if path.exists() {
            fs::read_to_string(&path)
                .ok()
                .and_then(|s| serde_json::from_str(&s).ok())
                .unwrap_or_default()
        } else {
            Self::default()
        }
    }

    pub fn save(&self) {
        let Ok(json) = serde_json::to_string_pretty(self) else {
            return;
        };
        let path = settings_path();
        if let Some(parent) = path.parent() {
            let _ = fs::create_dir_all(parent);
        }
        let _ = fs::write(&path, json);
    }

    pub fn word_count_idx(&self) -> usize {
        WORD_COUNTS
            .iter()
            .position(|&n| n == self.word_count)
            .unwrap_or(1)
    }

    pub fn time_secs_idx(&self) -> usize {
        TIME_SECS
            .iter()
            .position(|&t| t == self.time_secs)
            .unwrap_or(1)
    }
}

fn settings_path() -> PathBuf {
    let base = std::env::var("APPDATA")
        .map(PathBuf::from)
        .unwrap_or_else(|_| std::env::current_dir().unwrap_or_else(|_| PathBuf::from(".")));
    base.join("rustytype").join("settings.json")
}
