# rustytype

A terminal-based typing tutor written in Rust, inspired by MonkeyType. Practice typing with random words, timed tests, finger-zone drills, or real sentences — all from your terminal.

![rustytype screenshot](https://github.com/Dr-WaSaBi/rustytype)

---

## Features

- **Words mode** — type a fixed number of words (10 / 25 / 50 / 100)
- **Time mode** — type as many words as you can in 15, 30, or 60 seconds
- **Practice mode** — drill a specific key zone (home row, top row, left hand, individual fingers, etc.)
- **Sentences mode** — type real English sentences for a more natural feel
- **Big font** — render the current word in large terminal glyphs for focused practice
- **Run history** — every test is saved; view a scrollable table and a WPM trend chart
- **Keyboard tracking** — tag runs with a keyboard name to compare gear over time
- **Settings persist** — your last mode, count, font, and keyboard are saved between sessions

---

## Requirements

- [Rust toolchain](https://rustup.rs/) (stable, 1.75 or later)
- A terminal that supports 256-color or truecolor (Windows Terminal, iTerm2, etc.)

---

## Install from GitHub

```bash
# 1. Clone the repository
git clone https://github.com/Dr-WaSaBi/rustytype.git
cd rustytype

# 2. Build in release mode
cargo build --release

# 3. Run the binary
./target/release/rustytype          # Linux / macOS
.\target\release\rustytype.exe      # Windows
```

Optionally copy the binary somewhere on your PATH:

```bash
# Linux / macOS
cp target/release/rustytype ~/.local/bin/

# Windows (PowerShell — pick any folder already on your PATH)
Copy-Item .\target\release\rustytype.exe "$env:USERPROFILE\bin\"
```

**Windows note:** if the build fails with a linker error, make sure you have the MSVC build tools or MinGW installed. With Scoop:

```powershell
scoop install mingw
```

---

## How to use

The app opens on the **Settings** screen so you can configure your test before starting.

### Settings screen

| Key | Action |
|-----|--------|
| `↑` / `↓` or `k` / `j` | Move between setting rows |
| `←` / `→` or `h` / `l` | Change the focused setting |
| `Esc` or `Enter` | Save settings and start a new test |

**Setting rows:**

1. **Mode** — words / time / practice / sentences
2. **Count / Duration / Zone** — changes based on the selected mode
3. **Font** — normal or big
4. **Keyboard** — cycle through saved keyboard names or add a new one

### Typing screen

Just start typing — the timer begins on the first keystroke.

| Key | Action |
|-----|--------|
| `Space` | Submit the current word and advance |
| `Backspace` | Delete the last typed character |
| `Tab` | Restart with a new word set |
| `s` | Open settings (only available before typing starts) |
| `Esc` | Quit |
| `Ctrl+1` – `Ctrl+4` | Switch to Words 10 / 25 / 50 / 100 |
| `Ctrl+5` – `Ctrl+7` | Switch to Time 15s / 30s / 60s |

Character colors:
- **Gold** — cursor position
- **White** — correct
- **Red** — incorrect
- **Grey** — pending / upcoming

### Results screen

Shown automatically when the test ends. Displays WPM, accuracy, raw WPM, correct/incorrect characters, elapsed time, words completed, and a WPM history chart.

| Key | Action |
|-----|--------|
| `h` | Open run history |
| `s` | Open settings |
| `Tab` | Start a new test |
| `Esc` | Quit |

### History screen

A scrollable table of every past run, newest first.

| Key | Action |
|-----|--------|
| `↑` / `↓` or `k` / `j` | Scroll one row |
| `Page Up` / `Page Down` | Scroll ten rows |
| `Home` / `End` | Jump to top / bottom |
| `Tab` | Start a new test |
| `Esc` or `h` | Return to results |

### Data files

Settings and history are stored in your OS app-data directory:

- **Windows:** `%APPDATA%\rustytype\`
- **Linux / macOS:** `~/.config/rustytype/` *(falls back to the current directory)*

Both files are plain JSON and can be edited or deleted manually.

---

## Source file overview

| File | Purpose |
|------|---------|
| `src/main.rs` | Entry point. Initializes the crossterm terminal in raw/alternate-screen mode, runs the 50 ms event loop, dispatches key events to `app.rs` handlers by `AppState`, and restores the terminal on exit. |
| `src/app.rs` | Core state machine. Owns all mutable game state — word list, per-character correctness, live stats, settings, history — and exposes the handler methods (`on_char`, `on_space`, `on_backspace`, `tick`, etc.) that `main.rs` calls. Also manages settings navigation and keyboard-name input. |
| `src/ui.rs` | All rendering. The single public function `draw` is called once per frame and delegates to per-screen helpers: `draw_typing_area`, `draw_big_typing_area`, `draw_results`, `draw_history`, `draw_settings`, plus shared `draw_header` and `draw_footer`. Uses ratatui and tui-big-text. |
| `src/words.rs` | Word and sentence data. Contains the static `WORD_LIST` (~250 common English words) and `SENTENCE_LIST` (100+ sentences), plus the three generator functions: `generate_words`, `generate_practice_words`, and `generate_sentences`. |
| `src/settings.rs` | User preference persistence. Defines the `Settings` struct (mode type, word count, time duration, practice zone, big-font flag) and serializes it to `settings.json` via serde\_json. |
| `src/history.rs` | Run history persistence. Defines `TestResult` and the `History` struct, which appends results to `history.json` after every test and exposes helpers for best WPM, rolling average, chart data, and known keyboard names. |
| `src/stats.rs` | In-flight test metrics. Tracks start/end times, correct chars, incorrect chars, and total keystrokes, then computes corrected WPM, raw WPM, and accuracy on demand. |

---

## Dependencies

| Crate | Use |
|-------|-----|
| [ratatui](https://github.com/ratatui-org/ratatui) | Terminal UI framework |
| [crossterm](https://github.com/crossterm-rs/crossterm) | Cross-platform terminal input/output |
| [tui-big-text](https://github.com/joshka/tui-big-text) | Large pixel-font rendering |
| [rand](https://github.com/rust-random/rand) | Word and sentence shuffling |
| [serde](https://serde.rs/) + [serde\_json](https://github.com/serde-rs/json) | Settings and history serialization |

---

## License

MIT
