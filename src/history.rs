use serde::{Deserialize, Serialize};
use std::fs;
use std::path::PathBuf;
use std::time::{SystemTime, UNIX_EPOCH};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TestResult {
    pub timestamp: u64,
    pub wpm: f64,
    pub raw_wpm: f64,
    pub accuracy: f64,
    pub elapsed_secs: f64,
    pub words_completed: usize,
    pub mode: String,
    pub keyboard: Option<String>,
}

impl TestResult {
    pub fn now_timestamp() -> u64 {
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap_or_default()
            .as_secs()
    }
}

pub struct History {
    pub results: Vec<TestResult>,
    path: PathBuf,
}

impl History {
    pub fn load() -> Self {
        let path = history_path();
        let results = if path.exists() {
            fs::read_to_string(&path)
                .ok()
                .and_then(|s| serde_json::from_str(&s).ok())
                .unwrap_or_default()
        } else {
            Vec::new()
        };
        Self { results, path }
    }

    pub fn push(&mut self, result: TestResult) {
        self.results.push(result);
        self.save();
    }

    fn save(&self) {
        let Ok(json) = serde_json::to_string_pretty(&self.results) else {
            return;
        };
        if let Some(parent) = self.path.parent() {
            let _ = fs::create_dir_all(parent);
        }
        let _ = fs::write(&self.path, &json);
    }

    pub fn best_wpm(&self) -> Option<f64> {
        self.results.iter().map(|r| r.wpm).reduce(f64::max)
    }

    pub fn avg_wpm(&self, last_n: usize) -> Option<f64> {
        let recent: Vec<f64> = self.results.iter().rev().take(last_n).map(|r| r.wpm).collect();
        if recent.is_empty() {
            return None;
        }
        Some(recent.iter().sum::<f64>() / recent.len() as f64)
    }

    // Last `n` results as chart points (x = index, y = wpm)
    pub fn chart_data(&self, n: usize) -> Vec<(f64, f64)> {
        let start = self.results.len().saturating_sub(n);
        self.results[start..]
            .iter()
            .enumerate()
            .map(|(i, r)| (i as f64, r.wpm))
            .collect()
    }

    #[allow(dead_code)]
    pub fn known_keyboards(&self) -> Vec<String> {
        let mut seen = std::collections::HashSet::new();
        let mut out = Vec::new();
        for r in &self.results {
            if let Some(kb) = &r.keyboard {
                if seen.insert(kb.clone()) {
                    out.push(kb.clone());
                }
            }
        }
        out
    }
}

fn history_path() -> PathBuf {
    let base = std::env::var("APPDATA")
        .map(PathBuf::from)
        .unwrap_or_else(|_| std::env::current_dir().unwrap_or_else(|_| PathBuf::from(".")));
    base.join("rustytype").join("history.json")
}
