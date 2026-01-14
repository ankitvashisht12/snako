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
    cursor::{Hide, Show},
    execute,
    terminal::{disable_raw_mode, enable_raw_mode, EnterAlternateScreen, LeaveAlternateScreen},
};
use ratatui::prelude::*;

fn main() -> Result<()> {
    // Setup panic hook to restore terminal on panic
    let original_hook = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |panic_info| {
        let _ = restore_terminal();
        original_hook(panic_info);
    }));

    // Initialize terminal
    let mut terminal = setup_terminal()?;

    // Get initial frame size (will be corrected on first render from actual frame)
    let size = terminal.size()?;
    let (grid_width, grid_height) = ui::calculate_grid_from_frame(size.width, size.height);

    // Create and run app (grid dimensions will be updated on first render if needed)
    let mut app = app::App::new(grid_width, grid_height);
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
    execute!(stdout, EnterAlternateScreen, Hide)?;
    let backend = CrosstermBackend::new(stdout);
    let terminal = Terminal::new(backend)?;
    Ok(terminal)
}

/// Restore terminal to original state
fn restore_terminal() -> Result<()> {
    disable_raw_mode()?;
    execute!(io::stdout(), LeaveAlternateScreen, Show)?;
    Ok(())
}
