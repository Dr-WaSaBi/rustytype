//! All terminal rendering for rustytype. The single public entry point `draw`
//! is called once per frame and delegates to per-state helper functions that
//! build ratatui widget trees for each screen.

use ratatui::{
    Frame,
    layout::{Alignment, Constraint, Direction, Layout, Rect},
    style::{Color, Modifier, Style},
    symbols,
    text::{Line, Span},
    widgets::{Axis, Block, Borders, Chart, Dataset, GraphType, Paragraph, Row, Table, TableState, Wrap},
};
use tui_big_text::{BigText, PixelSize};

use crate::app::{App, AppState, CharState, Mode, PRACTICE_ZONES};
use crate::settings::{TIME_SECS, WORD_COUNTS, MODE_WORDS, MODE_TIME, MODE_PRACTICE, MODE_SENTENCES};

// MonkeyType-inspired color palette
const COLOR_BG: Color = Color::Rgb(35, 35, 35);
const COLOR_PENDING: Color = Color::Rgb(100, 102, 105);
const COLOR_CORRECT: Color = Color::Rgb(230, 230, 230);
const COLOR_INCORRECT: Color = Color::Rgb(202, 71, 71);
const COLOR_CURSOR: Color = Color::Rgb(229, 183, 90);
const COLOR_ACCENT: Color = Color::Rgb(229, 183, 90);
const COLOR_MUTED: Color = Color::Rgb(80, 82, 86);
const COLOR_STAT: Color = Color::Rgb(180, 180, 180);

/// Entry point for rendering one frame: fills the background, then draws the
/// header, state-specific content area, and footer key-hints into `frame`.
pub fn draw(frame: &mut Frame, app: &App) {
    let area = frame.area();

    // Main background
    let bg = Block::default().style(Style::default().bg(COLOR_BG));
    frame.render_widget(bg, area);

    let outer = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(3),  // header
            Constraint::Min(10),    // content
            Constraint::Length(3),  // footer
        ])
        .split(area);

    draw_header(frame, app, outer[0]);
    draw_content(frame, app, outer[1]);
    draw_footer(frame, app, outer[2]);
}

/// Renders the top bar into `area` showing the app name, current mode label,
/// and the active keyboard name if one has been set.
fn draw_header(frame: &mut Frame, app: &App, area: Rect) {
    let mode_str = match &app.mode {
        Mode::Words(n)       => format!("words  {}", n),
        Mode::Time(s)        => format!("time  {}s", s),
        Mode::Practice(zone) => format!("practice  {}", zone.name()),
        Mode::Sentences(n)   => format!("sentences  {}", n),
    };

    let mut spans = vec![
        Span::styled("rustytype", Style::default().fg(COLOR_ACCENT).add_modifier(Modifier::BOLD)),
        Span::styled(format!("  ·  {}", mode_str), Style::default().fg(COLOR_MUTED)),
    ];

    if let Some(ref kb) = app.current_keyboard {
        spans.push(Span::styled(
            format!("  ·  {}", kb),
            Style::default().fg(Color::Rgb(130, 130, 130)),
        ));
    }

    let header = Paragraph::new(Line::from(spans))
        .alignment(Alignment::Center)
        .block(Block::default().borders(Borders::NONE))
        .style(Style::default().bg(COLOR_BG));

    frame.render_widget(header, area);
}

/// Routes rendering to the correct screen function based on `app.state`;
/// Typing and Idle both go to the typing area.
fn draw_content(frame: &mut Frame, app: &App, area: Rect) {
    match app.state {
        AppState::Finished => draw_results(frame, app, area),
        AppState::History  => draw_history(frame, app, area),
        AppState::Settings => draw_settings(frame, app, area),
        _                  => draw_typing_area(frame, app, area),
    }
}

/// Renders the main typing test into `area`: a live stats bar above the word
/// display, with each character colored by correctness and a block cursor at
/// the current position; branches to `draw_big_typing_area` when big font is on.
fn draw_typing_area(frame: &mut Frame, app: &App, area: Rect) {
    if app.settings.big_font {
        draw_big_typing_area(frame, app, area);
        return;
    }
    // Center the typing area vertically
    let vert = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Percentage(30),
            Constraint::Length(10),
            Constraint::Percentage(30),
        ])
        .split(area);

    let center = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([
            Constraint::Percentage(10),
            Constraint::Percentage(80),
            Constraint::Percentage(10),
        ])
        .split(vert[1]);

    let typing_area = center[1];

    // Build the word spans
    let mut word_lines: Vec<Line> = Vec::new();
    let max_width = typing_area.width as usize;
    let mut current_line_len = 0;
    let mut current_spans: Vec<Span> = Vec::new();

    for (wi, word) in app.words.iter().enumerate() {
        let is_current = wi == app.current_word;
        let word_len = word.len() + 1; // +1 for space

        if current_line_len + word_len > max_width && !current_spans.is_empty() {
            word_lines.push(Line::from(current_spans.clone()));
            current_spans.clear();
            current_line_len = 0;
        }

        if is_current {
            // Render char by char with cursor
            for (ci, ch) in word.chars().enumerate() {
                let state = &app.char_states[wi][ci];
                let (fg, is_cursor) = if ci == app.current_input.len() {
                    (COLOR_CURSOR, true)
                } else {
                    (match state {
                        CharState::Correct => COLOR_CORRECT,
                        CharState::Incorrect => COLOR_INCORRECT,
                        _ => COLOR_PENDING,
                    }, false)
                };
                let style = if is_cursor {
                    Style::default().fg(COLOR_BG).bg(COLOR_CURSOR)
                } else {
                    Style::default().fg(fg)
                };
                current_spans.push(Span::styled(ch.to_string(), style));
            }
            // Cursor past end of word
            if app.current_input.len() >= word.len() && app.current_input.len() == word.len() {
                current_spans.push(Span::styled(
                    " ",
                    Style::default().fg(COLOR_BG).bg(COLOR_CURSOR),
                ));
            } else {
                current_spans.push(Span::raw(" "));
            }
        } else if wi < app.current_word {
            // Already typed words
            for (ci, ch) in word.chars().enumerate() {
                let state = &app.char_states[wi][ci];
                let fg = match state {
                    CharState::Correct => COLOR_CORRECT,
                    CharState::Incorrect => COLOR_INCORRECT,
                    _ => COLOR_MUTED,
                };
                current_spans.push(Span::styled(ch.to_string(), Style::default().fg(fg)));
            }
            current_spans.push(Span::raw(" "));
        } else {
            // Upcoming words
            current_spans.push(Span::styled(
                format!("{} ", word),
                Style::default().fg(COLOR_PENDING),
            ));
        }

        current_line_len += word_len;
    }

    if !current_spans.is_empty() {
        word_lines.push(Line::from(current_spans));
    }

    // Live stats bar above words
    let wpm = app.stats.wpm();
    let acc = app.stats.accuracy();

    let stats_text = if app.state == AppState::Idle {
        match &app.mode {
            Mode::Time(s)        => format!("{}s   s·settings", s),
            Mode::Words(n)       => format!("{} words   s·settings", n),
            Mode::Practice(zone) => format!("{}   s·settings", zone.name()),
            Mode::Sentences(n)   => format!("{} sentences   s·settings", n),
        }
    } else {
        let timer = match &app.mode {
            Mode::Time(_)        => format!("{:.0}s  ", app.time_remaining.unwrap_or(0.0)),
            Mode::Words(n)       => format!("{}/{}  ", app.current_word, n),
            Mode::Practice(_) |
            Mode::Sentences(_)   => format!("{}/{}  ", app.current_word, app.words.len()),
        };
        format!("{}wpm {:.0}   acc {:.0}%", timer, wpm, acc)
    };

    let stats_line = Paragraph::new(stats_text)
        .style(Style::default().fg(COLOR_ACCENT).bg(COLOR_BG))
        .alignment(Alignment::Left);

    let layout = Layout::default()
        .direction(Direction::Vertical)
        .constraints([Constraint::Length(1), Constraint::Length(1), Constraint::Min(5)])
        .split(typing_area);

    frame.render_widget(stats_line, layout[0]);

    let words_widget = Paragraph::new(word_lines)
        .style(Style::default().bg(COLOR_BG))
        .wrap(Wrap { trim: false });

    frame.render_widget(words_widget, layout[2]);

}

/// Renders the current word using large tui-big-text glyphs (8 terminal rows
/// tall) with a stats bar above and the next 15 upcoming words beneath.
fn draw_big_typing_area(frame: &mut Frame, app: &App, area: Rect) {
    let layout = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(1),  // stats bar
            Constraint::Length(1),  // gap
            Constraint::Length(8),  // big word (Full = 8 rows)
            Constraint::Length(1),  // gap
            Constraint::Min(2),     // upcoming words
        ])
        .split(area);

    // ── Stats bar ─────────────────────────────────────────────────
    let wpm = app.stats.wpm();
    let acc = app.stats.accuracy();
    let stats_text = if app.state == AppState::Idle {
        match &app.mode {
            Mode::Time(s)        => format!("{}s   s·settings", s),
            Mode::Words(n)       => format!("{} words   s·settings", n),
            Mode::Practice(zone) => format!("{}   s·settings", zone.name()),
            Mode::Sentences(n)   => format!("{} sentences   s·settings", n),
        }
    } else {
        let timer = match &app.mode {
            Mode::Time(_)        => format!("{:.0}s  ", app.time_remaining.unwrap_or(0.0)),
            Mode::Words(n)       => format!("{}/{}  ", app.current_word, n),
            Mode::Practice(_) |
            Mode::Sentences(_)   => format!("{}/{}  ", app.current_word, app.words.len()),
        };
        format!("{}wpm {:.0}   acc {:.0}%", timer, wpm, acc)
    };
    frame.render_widget(
        Paragraph::new(stats_text)
            .style(Style::default().fg(COLOR_ACCENT).bg(COLOR_BG))
            .alignment(Alignment::Left),
        layout[0],
    );

    // ── Big current word ──────────────────────────────────────────
    if app.current_word < app.words.len() {
        let word = &app.words[app.current_word];
        let mut spans: Vec<Span> = Vec::new();

        for (ci, ch) in word.chars().enumerate() {
            let style = if ci == app.current_input.len() {
                Style::default().fg(COLOR_CURSOR)
            } else {
                let state = &app.char_states[app.current_word][ci];
                Style::default().fg(match state {
                    CharState::Correct   => COLOR_CORRECT,
                    CharState::Incorrect => COLOR_INCORRECT,
                    _                    => COLOR_PENDING,
                })
            };
            spans.push(Span::styled(ch.to_string(), style));
        }
        // Cursor past end of word
        if app.current_input.len() >= word.len() {
            spans.push(Span::styled("_", Style::default().fg(COLOR_CURSOR)));
        }

        let big_text = BigText::builder()
            .pixel_size(PixelSize::Full)
            .lines(vec![Line::from(spans)])
            .style(Style::default().bg(COLOR_BG))
            .build();

        let horiz = Layout::default()
            .direction(Direction::Horizontal)
            .constraints([Constraint::Percentage(5), Constraint::Percentage(90), Constraint::Percentage(5)])
            .split(layout[2]);

        frame.render_widget(big_text, horiz[1]);
    }

    // ── Upcoming words ─────────────────────────────────────────────
    let next_start = (app.current_word + 1).min(app.words.len());
    let upcoming: String = app.words[next_start..]
        .iter()
        .take(15)
        .cloned()
        .collect::<Vec<_>>()
        .join(" ");

    frame.render_widget(
        Paragraph::new(upcoming)
            .style(Style::default().fg(COLOR_PENDING).bg(COLOR_BG))
            .alignment(Alignment::Center)
            .wrap(Wrap { trim: false }),
        layout[4],
    );
}

/// Renders the post-test results screen into `area`: a left panel with WPM,
/// accuracy, raw WPM, chars, time, and history bests, plus a right-side WPM
/// history line chart using the last 30 runs.
fn draw_results(frame: &mut Frame, app: &App, area: Rect) {
    let wpm = app.stats.wpm();
    let raw = app.stats.raw_wpm();
    let acc = app.stats.accuracy();
    let elapsed = app.stats.elapsed().as_secs_f64();
    let correct = app.stats.correct_chars;
    let incorrect = app.stats.incorrect_chars;
    let words = app.stats.words_completed;

    let acc_color = if acc >= 95.0 {
        Color::Rgb(120, 200, 120)
    } else if acc >= 80.0 {
        COLOR_ACCENT
    } else {
        COLOR_INCORRECT
    };

    let mode_label = match &app.mode {
        Mode::Words(n)       => format!("words  {}", n),
        Mode::Time(s)        => format!("time  {}s", s),
        Mode::Practice(zone) => format!("practice  {}", zone.name()),
        Mode::Sentences(n)   => format!("sentences  {}", n),
    };

    // Prepare chart data before layout (borrow must outlive widgets)
    let chart_data = app.history.chart_data(30);
    let best = app.history.best_wpm();
    let avg10 = app.history.avg_wpm(10);

    // Outer vertical: main content + hints row
    let vert = Layout::default()
        .direction(Direction::Vertical)
        .constraints([Constraint::Min(6), Constraint::Length(2)])
        .split(area);

    // Horizontal: stats panel (fixed width) + chart
    let horiz = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([Constraint::Length(26), Constraint::Min(20)])
        .split(vert[0]);

    let stats_area = horiz[0];
    let chart_area = horiz[1];

    // ── Stats panel ──────────────────────────────────────────────
    let mut stat_lines: Vec<Line> = vec![
        Line::from(Span::styled(&mode_label as &str, Style::default().fg(COLOR_MUTED))),
        Line::from(""),
        Line::from(vec![
            Span::styled("wpm", Style::default().fg(COLOR_MUTED)),
            Span::styled("        ", Style::default()),
            Span::styled("acc", Style::default().fg(COLOR_MUTED)),
        ]),
        Line::from(vec![
            Span::styled(
                format!("{:.0}", wpm),
                Style::default().fg(COLOR_ACCENT).add_modifier(Modifier::BOLD),
            ),
            Span::styled("        ", Style::default()),
            Span::styled(
                format!("{:.1}%", acc),
                Style::default().fg(acc_color).add_modifier(Modifier::BOLD),
            ),
        ]),
        Line::from(""),
        Line::from(vec![
            Span::styled("raw", Style::default().fg(COLOR_MUTED)),
            Span::styled("   ", Style::default()),
            Span::styled("chars", Style::default().fg(COLOR_MUTED)),
        ]),
        Line::from(vec![
            Span::styled(format!("{:.0}", raw), Style::default().fg(COLOR_STAT)),
            Span::styled("   ", Style::default()),
            Span::styled(format!("{}", correct), Style::default().fg(COLOR_CORRECT)),
            Span::styled("/", Style::default().fg(COLOR_MUTED)),
            Span::styled(format!("{}", incorrect), Style::default().fg(COLOR_INCORRECT)),
        ]),
        Line::from(""),
        Line::from(vec![
            Span::styled("time", Style::default().fg(COLOR_MUTED)),
            Span::styled("  ", Style::default()),
            Span::styled("words", Style::default().fg(COLOR_MUTED)),
        ]),
        Line::from(vec![
            Span::styled(format!("{:.1}s", elapsed), Style::default().fg(COLOR_STAT)),
            Span::styled("  ", Style::default()),
            Span::styled(format!("{}", words), Style::default().fg(COLOR_STAT)),
        ]),
    ];

    if best.is_some() || avg10.is_some() {
        stat_lines.push(Line::from(""));
        stat_lines.push(Line::from(vec![
            Span::styled("best", Style::default().fg(COLOR_MUTED)),
            Span::styled("  ", Style::default()),
            Span::styled("avg(10)", Style::default().fg(COLOR_MUTED)),
        ]));
        stat_lines.push(Line::from(vec![
            Span::styled(
                best.map(|v| format!("{:.0}", v)).unwrap_or_else(|| "-".into()),
                Style::default().fg(COLOR_ACCENT),
            ),
            Span::styled("  ", Style::default()),
            Span::styled(
                avg10.map(|v| format!("{:.0}", v)).unwrap_or_else(|| "-".into()),
                Style::default().fg(COLOR_STAT),
            ),
        ]));
    }

    frame.render_widget(
        Paragraph::new(stat_lines).style(Style::default().bg(COLOR_BG)),
        stats_area,
    );

    // ── Chart panel ──────────────────────────────────────────────
    if chart_data.len() < 2 {
        let msg = if chart_data.is_empty() {
            "no history yet"
        } else {
            "complete another test\nto see history"
        };
        frame.render_widget(
            Paragraph::new(msg)
                .alignment(Alignment::Center)
                .style(Style::default().fg(COLOR_MUTED).bg(COLOR_BG)),
            chart_area,
        );
    } else {
        let max_y = chart_data.iter().map(|(_, y)| *y).fold(0.0f64, f64::max);
        let max_y = ((max_y + 20.0) / 10.0).ceil() * 10.0; // round up to nearest 10
        let max_x = (chart_data.len() - 1) as f64;

        let y_mid = format!("{:.0}", max_y / 2.0);
        let y_top = format!("{:.0}", max_y);
        let x_last = format!("{}", chart_data.len());

        let dataset = Dataset::default()
            .name("wpm")
            .marker(symbols::Marker::Braille)
            .graph_type(GraphType::Line)
            .style(Style::default().fg(COLOR_ACCENT))
            .data(&chart_data);

        let chart = Chart::new(vec![dataset])
            .block(
                Block::default()
                    .title(Span::styled(
                        " wpm history ",
                        Style::default().fg(COLOR_MUTED),
                    ))
                    .borders(Borders::NONE),
            )
            .x_axis(
                Axis::default()
                    .bounds([0.0, max_x])
                    .labels(vec![
                        Span::styled("1", Style::default().fg(COLOR_MUTED)),
                        Span::styled(x_last.as_str(), Style::default().fg(COLOR_MUTED)),
                    ])
                    .style(Style::default().fg(COLOR_MUTED)),
            )
            .y_axis(
                Axis::default()
                    .bounds([0.0, max_y])
                    .labels(vec![
                        Span::styled("0", Style::default().fg(COLOR_MUTED)),
                        Span::styled(y_mid.as_str(), Style::default().fg(COLOR_MUTED)),
                        Span::styled(y_top.as_str(), Style::default().fg(COLOR_MUTED)),
                    ])
                    .style(Style::default().fg(COLOR_MUTED)),
            )
            .style(Style::default().bg(COLOR_BG));

        frame.render_widget(chart, chart_area);
    }

    // hints row intentionally empty — footer handles hints for all states
    frame.render_widget(
        Block::default().style(Style::default().bg(COLOR_BG)),
        vert[1],
    );
}

/// Renders the bottom key-hint bar into `area`, adapting the displayed shortcuts
/// to the current app state (and to keyboard-add-new mode within settings).
fn draw_footer(frame: &mut Frame, app: &App, area: Rect) {
    let hints: Vec<Span> = match app.state {
        AppState::Settings if app.settings_row == 3 && app.kb_adding_new => vec![
            Span::styled(" enter ", Style::default().fg(COLOR_BG).bg(COLOR_MUTED)),
            Span::styled(" save keyboard  ", Style::default().fg(COLOR_MUTED)),
            Span::styled(" esc ", Style::default().fg(COLOR_BG).bg(COLOR_MUTED)),
            Span::styled(" cancel", Style::default().fg(COLOR_MUTED)),
        ],
        AppState::Settings => vec![
            Span::styled(" ↑↓ ", Style::default().fg(COLOR_BG).bg(COLOR_MUTED)),
            Span::styled(" row  ", Style::default().fg(COLOR_MUTED)),
            Span::styled(" ←→ ", Style::default().fg(COLOR_BG).bg(COLOR_MUTED)),
            Span::styled(" change  ", Style::default().fg(COLOR_MUTED)),
            Span::styled(" esc ", Style::default().fg(COLOR_BG).bg(COLOR_MUTED)),
            Span::styled(" save & start", Style::default().fg(COLOR_MUTED)),
        ],
        AppState::History => vec![
            Span::styled(" ↑↓ ", Style::default().fg(COLOR_BG).bg(COLOR_MUTED)),
            Span::styled(" scroll  ", Style::default().fg(COLOR_MUTED)),
            Span::styled(" tab ", Style::default().fg(COLOR_BG).bg(COLOR_MUTED)),
            Span::styled(" restart  ", Style::default().fg(COLOR_MUTED)),
            Span::styled(" esc/h ", Style::default().fg(COLOR_BG).bg(COLOR_MUTED)),
            Span::styled(" back", Style::default().fg(COLOR_MUTED)),
        ],
        AppState::Finished => vec![
            Span::styled(" h ", Style::default().fg(COLOR_BG).bg(COLOR_MUTED)),
            Span::styled(" history  ", Style::default().fg(COLOR_MUTED)),
            Span::styled(" s ", Style::default().fg(COLOR_BG).bg(COLOR_MUTED)),
            Span::styled(" settings  ", Style::default().fg(COLOR_MUTED)),
            Span::styled(" tab ", Style::default().fg(COLOR_BG).bg(COLOR_MUTED)),
            Span::styled(" restart  ", Style::default().fg(COLOR_MUTED)),
            Span::styled(" esc ", Style::default().fg(COLOR_BG).bg(COLOR_MUTED)),
            Span::styled(" quit", Style::default().fg(COLOR_MUTED)),
        ],
        _ => vec![
            Span::styled(" tab ", Style::default().fg(COLOR_BG).bg(COLOR_MUTED)),
            Span::styled(" restart  ", Style::default().fg(COLOR_MUTED)),
            Span::styled(" esc ", Style::default().fg(COLOR_BG).bg(COLOR_MUTED)),
            Span::styled(" quit", Style::default().fg(COLOR_MUTED)),
        ],
    };

    frame.render_widget(
        Paragraph::new(Line::from(hints))
            .alignment(Alignment::Center)
            .style(Style::default().bg(COLOR_BG)),
        area,
    );
}

/// Renders the scrollable run-history table into `area`, showing each past
/// result as a row with run number, WPM, raw WPM, accuracy, time, words,
/// mode, and keyboard; the row at `app.history_scroll` is highlighted.
fn draw_history(frame: &mut Frame, app: &App, area: Rect) {
    let results = &app.history.results;

    if results.is_empty() {
        frame.render_widget(
            Paragraph::new("no history yet — complete a test first")
                .alignment(Alignment::Center)
                .style(Style::default().fg(COLOR_MUTED).bg(COLOR_BG)),
            area,
        );
        return;
    }

    // Column widths:  #   wpm  raw  acc    time  words  mode          keyboard
    let col_widths = [
        Constraint::Length(5),   // #
        Constraint::Length(6),   // wpm
        Constraint::Length(6),   // raw
        Constraint::Length(7),   // acc
        Constraint::Length(7),   // time
        Constraint::Length(6),   // words
        Constraint::Length(10),  // mode
        Constraint::Min(10),     // keyboard
    ];

    let header = Row::new(vec!["#", "wpm", "raw", "acc", "time", "words", "mode", "keyboard"])
        .style(Style::default().fg(COLOR_MUTED).add_modifier(Modifier::BOLD))
        .bottom_margin(1);

    // Rows in reverse-chronological order (newest first)
    let total = results.len();
    let rows: Vec<Row> = results
        .iter()
        .enumerate()
        .rev()
        .map(|(i, r)| {
            let run_num = format!("{}", i + 1);
            let wpm     = format!("{:.0}", r.wpm);
            let raw     = format!("{:.0}", r.raw_wpm);
            let acc     = format!("{:.1}%", r.accuracy);
            let time    = format!("{:.1}s", r.elapsed_secs);
            let words   = format!("{}", r.words_completed);
            let mode    = r.mode.clone();
            let kb      = r.keyboard.clone().unwrap_or_else(|| "-".into());

            let acc_color = if r.accuracy >= 95.0 {
                Color::Rgb(120, 200, 120)
            } else if r.accuracy >= 80.0 {
                COLOR_ACCENT
            } else {
                COLOR_INCORRECT
            };

            Row::new(vec![
                Span::styled(run_num, Style::default().fg(COLOR_MUTED)),
                Span::styled(wpm,  Style::default().fg(COLOR_ACCENT)),
                Span::styled(raw,  Style::default().fg(COLOR_STAT)),
                Span::styled(acc,  Style::default().fg(acc_color)),
                Span::styled(time, Style::default().fg(COLOR_STAT)),
                Span::styled(words, Style::default().fg(COLOR_STAT)),
                Span::styled(mode, Style::default().fg(COLOR_STAT)),
                Span::styled(kb,   Style::default().fg(COLOR_PENDING)),
            ])
        })
        .collect();

    // Map scroll index (0 = newest) into the reversed list
    let selected = app.history_scroll.min(total.saturating_sub(1));

    let table = Table::new(rows, col_widths)
        .header(header)
        .block(
            Block::default()
                .title(Span::styled(
                    format!(" run history  ({} runs) ", total),
                    Style::default().fg(COLOR_MUTED),
                ))
                .borders(Borders::NONE),
        )
        .row_highlight_style(
            Style::default()
                .bg(Color::Rgb(50, 50, 50))
                .add_modifier(Modifier::BOLD),
        )
        .style(Style::default().bg(COLOR_BG));

    let mut table_state = TableState::default();
    table_state.select(Some(selected));

    frame.render_stateful_widget(table, area, &mut table_state);
}


/// Renders the settings panel into the center third of `area`, showing four
/// rows (mode, count/zone/duration, font, keyboard) with the focused row
/// highlighted in accent color and left/right arrow chips for selection.
fn draw_settings(frame: &mut Frame, app: &App, area: Rect) {
    let vert = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Percentage(10),
            Constraint::Min(16),
            Constraint::Percentage(10),
        ])
        .split(area);

    let horiz = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([
            Constraint::Percentage(25),
            Constraint::Percentage(50),
            Constraint::Percentage(25),
        ])
        .split(vert[1]);

    let panel = horiz[1];

    // Helper: render a row label (highlighted when focused)
    let row_label = |text: &str, focused: bool| -> Line<'static> {
        Line::from(Span::styled(
            text.to_string(),
            if focused {
                Style::default().fg(COLOR_ACCENT).add_modifier(Modifier::BOLD)
            } else {
                Style::default().fg(COLOR_MUTED)
            },
        ))
    };

    // Helper: render a single selectable option chip
    let option_chip = |label: String, active: bool, row_focused: bool| -> Span<'static> {
        if active {
            Span::styled(
                format!(" {} ", label),
                Style::default()
                    .fg(COLOR_BG)
                    .bg(if row_focused { COLOR_ACCENT } else { COLOR_STAT }),
            )
        } else {
            Span::styled(
                format!(" {} ", label),
                Style::default().fg(COLOR_MUTED),
            )
        }
    };

    let mode_focused  = app.settings_row == 0;
    let count_focused = app.settings_row == 1;
    let mode_type     = app.settings.mode_type;

    // ── Row 0: Mode ───────────────────────────────────────────────
    let mode_chips = Line::from(vec![
        option_chip("words".into(),     mode_type == MODE_WORDS,     mode_focused),
        Span::raw("  "),
        option_chip("time".into(),      mode_type == MODE_TIME,      mode_focused),
        Span::raw("  "),
        option_chip("practice".into(),  mode_type == MODE_PRACTICE,  mode_focused),
        Span::raw("  "),
        option_chip("sentences".into(), mode_type == MODE_SENTENCES, mode_focused),
    ]);

    // ── Row 1: Count, Duration, or Zone ──────────────────────────
    let (count_label, count_row) = match mode_type {
        MODE_TIME => {
            let chips: Vec<Span> = TIME_SECS
                .iter()
                .flat_map(|&t| {
                    let active = t == app.settings.time_secs;
                    vec![
                        option_chip(format!("{}s", t), active, count_focused),
                        Span::raw("  "),
                    ]
                })
                .collect();
            ("duration", Line::from(chips))
        }
        MODE_PRACTICE => {
            let idx = app.settings.practice_zone.min(PRACTICE_ZONES.len() - 1);
            let zone_name = PRACTICE_ZONES[idx].name().to_string();
            let zone_line = Line::from(vec![
                Span::styled(
                    "◄  ",
                    if count_focused { Style::default().fg(COLOR_ACCENT) } else { Style::default().fg(COLOR_MUTED) },
                ),
                Span::styled(
                    zone_name,
                    if count_focused {
                        Style::default().fg(COLOR_ACCENT).add_modifier(Modifier::BOLD)
                    } else {
                        Style::default().fg(COLOR_STAT)
                    },
                ),
                Span::styled(
                    "  ►",
                    if count_focused { Style::default().fg(COLOR_ACCENT) } else { Style::default().fg(COLOR_MUTED) },
                ),
            ]);
            ("zone", zone_line)
        }
        MODE_SENTENCES => {
            let chips: Vec<Span> = WORD_COUNTS
                .iter()
                .flat_map(|&n| {
                    let active = n == app.settings.word_count;
                    vec![
                        option_chip(n.to_string(), active, count_focused),
                        Span::raw("  "),
                    ]
                })
                .collect();
            ("sentences", Line::from(chips))
        }
        _ => {
            let chips: Vec<Span> = WORD_COUNTS
                .iter()
                .flat_map(|&n| {
                    let active = n == app.settings.word_count;
                    vec![
                        option_chip(n.to_string(), active, count_focused),
                        Span::raw("  "),
                    ]
                })
                .collect();
            ("word count", Line::from(chips))
        }
    };

    let font_focused = app.settings_row == 2;
    let font_chips = Line::from(vec![
        option_chip("normal".into(), !app.settings.big_font, font_focused),
        Span::raw("   "),
        option_chip("big".into(),    app.settings.big_font,  font_focused),
    ]);

    // ── Row 3: Keyboard ───────────────────────────────────────────
    let kb_focused = app.settings_row == 3;
    let keyboards = app.history.known_keyboards();

    let kb_row = if app.kb_adding_new && kb_focused {
        Line::from(vec![
            Span::styled(
                app.kb_new_input.as_str().to_string(),
                Style::default().fg(COLOR_CORRECT),
            ),
            Span::styled("█", Style::default().fg(COLOR_CURSOR)),
        ])
    } else {
        let kb_name = if app.kb_list_idx < keyboards.len() {
            keyboards[app.kb_list_idx].clone()
        } else if let Some(ref kb) = app.current_keyboard {
            if keyboards.is_empty() { kb.clone() } else { "[ + add new ]".to_string() }
        } else {
            "[ + add new ]".to_string()
        };
        Line::from(vec![
            Span::styled(
                "◄  ",
                if kb_focused { Style::default().fg(COLOR_ACCENT) } else { Style::default().fg(COLOR_MUTED) },
            ),
            Span::styled(
                kb_name,
                if kb_focused {
                    Style::default().fg(COLOR_ACCENT).add_modifier(Modifier::BOLD)
                } else {
                    Style::default().fg(COLOR_STAT)
                },
            ),
            Span::styled(
                "  ►",
                if kb_focused { Style::default().fg(COLOR_ACCENT) } else { Style::default().fg(COLOR_MUTED) },
            ),
        ])
    };

    let lines: Vec<Line> = vec![
        Line::from(Span::styled("settings", Style::default().fg(COLOR_ACCENT).add_modifier(Modifier::BOLD))),
        Line::from(""),
        row_label("mode", mode_focused),
        mode_chips,
        Line::from(""),
        row_label(count_label, count_focused),
        count_row,
        Line::from(""),
        row_label("font", font_focused),
        font_chips,
        Line::from(""),
        row_label("keyboard", kb_focused),
        kb_row,
    ];

    frame.render_widget(
        Paragraph::new(lines).style(Style::default().bg(COLOR_BG)),
        panel,
    );
}
