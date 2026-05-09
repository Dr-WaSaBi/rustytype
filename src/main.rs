mod app;
mod history;
mod stats;
mod ui;
mod words;

use std::io;
use std::time::{Duration, Instant};

use crossterm::{
    event::{self, DisableMouseCapture, EnableMouseCapture, Event, KeyCode, KeyEventKind, KeyModifiers},
    execute,
    terminal::{EnterAlternateScreen, LeaveAlternateScreen, disable_raw_mode, enable_raw_mode},
};
use ratatui::{Terminal, backend::CrosstermBackend};

use app::{App, Mode};

const TICK_RATE: Duration = Duration::from_millis(50);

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
                match key.code {
                    KeyCode::Esc => {
                        app.should_quit = true;
                    }
                    KeyCode::Tab => {
                        app.restart();
                    }
                    KeyCode::Char('1') if key.modifiers.contains(KeyModifiers::CONTROL) => {
                        app.set_mode(Mode::Words(10));
                    }
                    KeyCode::Char('2') if key.modifiers.contains(KeyModifiers::CONTROL) => {
                        app.set_mode(Mode::Words(25));
                    }
                    KeyCode::Char('3') if key.modifiers.contains(KeyModifiers::CONTROL) => {
                        app.set_mode(Mode::Words(50));
                    }
                    KeyCode::Char('4') if key.modifiers.contains(KeyModifiers::CONTROL) => {
                        app.set_mode(Mode::Words(100));
                    }
                    KeyCode::Char('5') if key.modifiers.contains(KeyModifiers::CONTROL) => {
                        app.set_mode(Mode::Time(15));
                    }
                    KeyCode::Char('6') if key.modifiers.contains(KeyModifiers::CONTROL) => {
                        app.set_mode(Mode::Time(30));
                    }
                    KeyCode::Char('7') if key.modifiers.contains(KeyModifiers::CONTROL) => {
                        app.set_mode(Mode::Time(60));
                    }
                    KeyCode::Backspace => {
                        app.on_backspace();
                    }
                    KeyCode::Char(' ') => {
                        app.on_space();
                    }
                    KeyCode::Char(c) => {
                        app.on_char(c);
                    }
                    _ => {}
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
