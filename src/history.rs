//! Per-run test result persistence. Results are appended to a JSON array stored
//! at %APPDATA%\rustytype\history.json and reloaded on startup.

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
    /// Returns the current Unix timestamp in seconds for stamping a new result.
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
    /// Reads the history JSON from disk into `results`; starts with an empty
    /// Vec if the file is absent or cannot be deserialized.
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

    /// Appends `result` to the in-memory list and immediately persists the
    /// updated list to disk.
    pub fn push(&mut self, result: TestResult) {
        self.results.push(result);
        self.save();
    }

    /// Serializes all results to pretty JSON and writes them to the history
    /// file, creating the parent directory if needed.
    fn save(&self) {
        let Ok(json) = serde_json::to_string_pretty(&self.results) else {
            return;
        };
        if let Some(parent) = self.path.parent() {
            let _ = fs::create_dir_all(parent);
        }
        let _ = fs::write(&self.path, &json);
    }

    /// Returns the highest WPM across all recorded results, or None if history
    /// is empty.
    pub fn best_wpm(&self) -> Option<f64> {
        self.results.iter().map(|r| r.wpm).reduce(f64::max)
    }

    /// Returns the mean WPM of the most recent `last_n` results, or None if
    /// history is empty.
    pub fn avg_wpm(&self, last_n: usize) -> Option<f64> {
        let recent: Vec<f64> = self.results.iter().rev().take(last_n).map(|r| r.wpm).collect();
        if recent.is_empty() {
            return None;
        }
        Some(recent.iter().sum::<f64>() / recent.len() as f64)
    }

    /// Returns up to `n` most-recent results as `(x=index, y=wpm)` pairs
    /// suitable for passing directly to a ratatui Chart dataset.
    pub fn chart_data(&self, n: usize) -> Vec<(f64, f64)> {
        let start = self.results.len().saturating_sub(n);
        self.results[start..]
            .iter()
            .enumerate()
            .map(|(i, r)| (i as f64, r.wpm))
            .collect()
    }

    /// Returns a deduplicated list of keyboard names seen across all results,
    /// ordered most-recently-used first.
    pub fn known_keyboards(&self) -> Vec<String> {
        let mut seen = std::collections::HashSet::new();
        self.results
            .iter()
            .rev()
            .filter_map(|r| r.keyboard.as_ref())
            .filter(|kb| seen.insert((*kb).clone()))
            .cloned()
            .collect()
    }
}

/// Returns the canonical path to the history JSON file under %APPDATA%\rustytype;
/// falls back to the current working directory if APPDATA is unset.
fn history_path() -> PathBuf {
    let base = std::env::var("APPDATA")
        .map(PathBuf::from)
        .unwrap_or_else(|_| std::env::current_dir().unwrap_or_else(|_| PathBuf::from(".")));
    base.join("rustytype").join("history.json")
}
