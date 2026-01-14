//! Main rendering orchestration

use ratatui::Frame;

use crate::game::{GamePhase, GameState};

use super::{game_screen, gameover_screen, menu_screen};

/// Render the current game state to the terminal
pub fn render(frame: &mut Frame, state: &GameState) {
    match state.phase {
        GamePhase::Menu => menu_screen::render(frame, state),
        GamePhase::Playing => game_screen::render(frame, state, false),
        GamePhase::Paused => game_screen::render(frame, state, true),
        GamePhase::GameOver => gameover_screen::render(frame, state),
    }
}
