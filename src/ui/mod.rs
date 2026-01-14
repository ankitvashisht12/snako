//! User interface module
//!
//! Handles all rendering logic using Ratatui.

mod game_screen;
mod gameover_screen;
mod menu_screen;
mod renderer;

pub use game_screen::calculate_grid_from_frame;
pub use renderer::render;
