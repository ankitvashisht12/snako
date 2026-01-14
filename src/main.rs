//! Snako - A TUI snake game with dynamite hazards
//!
//! # Features
//! - Classic snake gameplay
//! - Dynamite obstacles with countdown timers
//! - Progressive difficulty scaling
//! - Persistent high score tracking
//!
//! # Controls
//! - Arrow keys / WASD / HJKL: Move snake
//! - P / ESC: Pause
//! - Q: Quit

mod app;
mod game;
mod input;
mod storage;
mod ui;

use std::io;

use anyhow::Result;
use crossterm::{
    event::{DisableMouseCapture, EnableMouseCapture},
    execute,
    terminal::{disable_raw_mode, enable_raw_mode, EnterAlternateScreen, LeaveAlternateScreen},
};
use ratatui::prelude::*;

/// Default game grid dimensions
const GRID_WIDTH: u16 = 40;
const GRID_HEIGHT: u16 = 20;

fn main() -> Result<()> {
    // Setup panic hook to restore terminal on panic
    let original_hook = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |panic_info| {
        let _ = restore_terminal();
        original_hook(panic_info);
    }));

    // Initialize terminal
    let mut terminal = setup_terminal()?;

    // Create and run app
    let mut app = app::App::new(GRID_WIDTH, GRID_HEIGHT);
    let result = app.run(&mut terminal);

    // Restore terminal
    restore_terminal()?;

    // Return result (will print error if any)
    result
}

/// Setup terminal for TUI rendering
fn setup_terminal() -> Result<Terminal<CrosstermBackend<io::Stdout>>> {
    enable_raw_mode()?;
    let mut stdout = io::stdout();
    execute!(stdout, EnterAlternateScreen, EnableMouseCapture)?;
    let backend = CrosstermBackend::new(stdout);
    let terminal = Terminal::new(backend)?;
    Ok(terminal)
}

/// Restore terminal to original state
fn restore_terminal() -> Result<()> {
    disable_raw_mode()?;
    execute!(io::stdout(), LeaveAlternateScreen, DisableMouseCapture)?;
    Ok(())
}
