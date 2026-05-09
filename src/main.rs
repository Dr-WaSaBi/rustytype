//! Entry point for rustytype.
//! Initializes the crossterm terminal, runs the main event loop, and restores
//! the terminal to its original state on exit.

mod app;
mod history;
mod settings;
mod stats;
mod ui;
mod words;

use std::io;
use std::time::{Duration, Instant};

use crossterm::{
    event::{self, DisableMouseCapture, EnableMouseCapture, Event, KeyCode::*, KeyEventKind, KeyModifiers},
    execute,
    terminal::{EnterAlternateScreen, LeaveAlternateScreen, disable_raw_mode, enable_raw_mode},
};
use ratatui::{Terminal, backend::CrosstermBackend};

use app::{App, AppState, Mode};

const TICK_RATE: Duration = Duration::from_millis(50);

/// Sets up the terminal in raw/alternate-screen mode, runs the event loop,
/// then restores the terminal and returns any I/O error from the loop.
fn main() -> io::Result<()> {
    enable_raw_mode()?;
    let mut stdout = io::stdout();
    execute!(stdout, EnterAlternateScreen, EnableMouseCapture)?;
    let backend = CrosstermBackend::new(stdout);
    let mut terminal = Terminal::new(backend)?;

    let mut app = App::new();
    let result = run(&mut terminal, &mut app);

    disable_raw_mode()?;
    execute!(
        terminal.backend_mut(),
        LeaveAlternateScreen,
        DisableMouseCapture
    )?;
    terminal.show_cursor()?;

    result
}

/// Draws one frame per tick and dispatches each key event to the correct app
/// handler based on the current AppState; returns when `app.should_quit` is set.
fn run<B: ratatui::backend::Backend>(
    terminal: &mut Terminal<B>,
    app: &mut App,
) -> io::Result<()> {
    let mut last_tick = Instant::now();

    loop {
        terminal.draw(|f| ui::draw(f, app))?;

        let timeout = TICK_RATE
            .checked_sub(last_tick.elapsed())
            .unwrap_or(Duration::ZERO);

        if event::poll(timeout)? {
            if let Event::Key(key) = event::read()? {
                if key.kind != KeyEventKind::Press {
                    continue;
                }
                match app.state {
                    // ── Settings screen ───────────────────────────
                    AppState::Settings => {
                        // When on keyboard row in add-new mode, route typing to kb input
                        if app.settings_row == 3 && app.kb_adding_new {
                            match key.code {
                                Esc       => { app.kb_adding_new = false; app.kb_new_input.clear(); }
                                Enter     => app.settings_confirm_new_keyboard(),
                                Backspace => app.kb_backspace(),
                                Char(c)   => app.kb_type(c),
                                _         => {}
                            }
                        } else {
                            match key.code {
                                Esc | Enter      => app.close_settings(),
                                Up   | Char('k') => app.settings_up(),
                                Down | Char('j') => app.settings_down(),
                                Left | Char('h') => app.settings_left(),
                                Right| Char('l') => app.settings_right(),
                                _                => {}
                            }
                        }
                    }

                    // ── History screen ────────────────────────────
                    AppState::History => match key.code {
                        Esc | Char('h') => app.close_history(),
                        Tab            => app.restart(),
                        Down | Char('j') => app.history_scroll_down(),
                        Up   | Char('k') => app.history_scroll_up(),
                        PageDown       => app.history_page_down(10),
                        PageUp         => app.history_page_up(10),
                        Home           => app.history_scroll = 0,
                        End => {
                            app.history_scroll =
                                app.history.results.len().saturating_sub(1);
                        }
                        _ => {}
                    },

                    // ── Results screen ────────────────────────────
                    AppState::Finished => match key.code {
                        Esc       => app.should_quit = true,
                        Tab       => app.restart(),
                        Char('h') => app.open_history(),
                        Char('s') => app.open_settings(),
                        _         => {}
                    },

                    // ── Typing / Idle ─────────────────────────────
                    _ => match key.code {
                        Esc => app.should_quit = true,
                        Tab => app.restart(),
                        Char('s') if app.state == AppState::Idle => app.open_settings(),
                        Char('1') if key.modifiers.contains(KeyModifiers::CONTROL) => {
                            app.set_mode(Mode::Words(10));
                        }
                        Char('2') if key.modifiers.contains(KeyModifiers::CONTROL) => {
                            app.set_mode(Mode::Words(25));
                        }
                        Char('3') if key.modifiers.contains(KeyModifiers::CONTROL) => {
                            app.set_mode(Mode::Words(50));
                        }
                        Char('4') if key.modifiers.contains(KeyModifiers::CONTROL) => {
                            app.set_mode(Mode::Words(100));
                        }
                        Char('5') if key.modifiers.contains(KeyModifiers::CONTROL) => {
                            app.set_mode(Mode::Time(15));
                        }
                        Char('6') if key.modifiers.contains(KeyModifiers::CONTROL) => {
                            app.set_mode(Mode::Time(30));
                        }
                        Char('7') if key.modifiers.contains(KeyModifiers::CONTROL) => {
                            app.set_mode(Mode::Time(60));
                        }
                        Backspace  => app.on_backspace(),
                        Char(' ')  => app.on_space(),
                        Char(c)    => app.on_char(c),
                        _          => {}
                    },
                }
            }
        }

        let delta = last_tick.elapsed().as_secs_f64();
        if last_tick.elapsed() >= TICK_RATE {
            app.tick(delta);
            last_tick = Instant::now();
        }

        if app.should_quit {
            break;
        }
    }

    Ok(())
}
