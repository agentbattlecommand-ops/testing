//! Binary entrypoint for TaskTUI.
//!
//! Initialises the crossterm terminal backend, runs the event loop, and
//! ensures the terminal is restored to its original state on exit.

use std::time::{Duration, Instant};

use anyhow::Context;
use crossterm::{
    event::{self, DisableMouseCapture, EnableMouseCapture, Event},
    execute,
    terminal::{disable_raw_mode, enable_raw_mode, EnterAlternateScreen, LeaveAlternateScreen},
};
use ratatui::{backend::CrosstermBackend, Terminal};
use tasktui::{events::handle_event, ui::draw, App};

fn main() -> anyhow::Result<()> {
    run()
}

/// Initialise the terminal, run the event loop, then restore the terminal.
fn run() -> anyhow::Result<()> {
    // Load (or create) app state.
    let mut app = App::load()?;

    // Set up terminal.
    enable_raw_mode().context("Failed to initialize terminal")?;
    let mut stdout = std::io::stdout();
    execute!(stdout, EnterAlternateScreen, EnableMouseCapture)
        .context("Failed to initialize terminal")?;
    let backend = CrosstermBackend::new(stdout);
    let mut terminal = Terminal::new(backend).context("Failed to initialize terminal")?;

    // Status message timeout tracking.
    let mut status_set_at: Option<Instant> = None;
    let status_timeout = Duration::from_secs(3);

    let result = event_loop(&mut app, &mut terminal, &mut status_set_at, status_timeout);

    // Always restore terminal, even on error.
    disable_raw_mode().ok();
    execute!(
        terminal.backend_mut(),
        LeaveAlternateScreen,
        DisableMouseCapture
    )
    .ok();
    terminal.show_cursor().ok();

    // Save on exit.
    if let Err(e) = app.save() {
        eprintln!("Warning: failed to save tasks on exit: {}", e);
    }

    result
}

fn event_loop(
    app: &mut App,
    terminal: &mut Terminal<CrosstermBackend<std::io::Stdout>>,
    status_set_at: &mut Option<Instant>,
    status_timeout: Duration,
) -> anyhow::Result<()> {
    loop {
        // Expire status message after timeout.
        if let Some(set_at) = *status_set_at {
            if set_at.elapsed() >= status_timeout {
                app.clear_status();
                *status_set_at = None;
            }
        }

        // Draw frame.
        terminal
            .draw(|frame| draw(app, frame))
            .context("Failed to render frame")?;

        // Poll for events with a 200 ms timeout so status expiry is checked.
        if event::poll(Duration::from_millis(200)).context("Failed to read crossterm event")? {
            let ev = event::read().context("Failed to read crossterm event")?;

            // Track whether a status message was set before handling.
            let had_status = app.status_message.is_some();

            handle_event(app, ev)?;

            // If a new status message appeared, start the timer.
            if !had_status && app.status_message.is_some() {
                *status_set_at = Some(Instant::now());
            } else if had_status && app.status_message.is_none() {
                *status_set_at = None;
            }
        }

        if app.should_quit {
            break;
        }
    }
    Ok(())
}