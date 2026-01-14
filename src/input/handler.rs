//! Keyboard event processing

use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};

use crate::game::{Direction, GamePhase};

/// Actions that can be triggered by input
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GameAction {
    Move(Direction),
    Pause,
    Resume,
    StartGame,
    RestartGame,
    Quit,
    None,
}

/// Convert a key event to a game action based on current phase
pub fn handle_key_event(key: KeyEvent, phase: GamePhase) -> GameAction {
    // Ctrl+C always quits
    if key.modifiers.contains(KeyModifiers::CONTROL) && key.code == KeyCode::Char('c') {
        return GameAction::Quit;
    }

    match phase {
        GamePhase::Menu => handle_menu_input(key),
        GamePhase::Playing => handle_playing_input(key),
        GamePhase::Paused => handle_paused_input(key),
        GamePhase::GameOver => handle_game_over_input(key),
    }
}

fn handle_menu_input(key: KeyEvent) -> GameAction {
    match key.code {
        KeyCode::Enter | KeyCode::Char(' ') => GameAction::StartGame,
        KeyCode::Char('q') | KeyCode::Char('Q') | KeyCode::Esc => GameAction::Quit,
        _ => GameAction::None,
    }
}

fn handle_playing_input(key: KeyEvent) -> GameAction {
    match key.code {
        // Arrow keys
        KeyCode::Up => GameAction::Move(Direction::Up),
        KeyCode::Down => GameAction::Move(Direction::Down),
        KeyCode::Left => GameAction::Move(Direction::Left),
        KeyCode::Right => GameAction::Move(Direction::Right),

        // WASD
        KeyCode::Char('w') | KeyCode::Char('W') => GameAction::Move(Direction::Up),
        KeyCode::Char('s') | KeyCode::Char('S') => GameAction::Move(Direction::Down),
        KeyCode::Char('a') | KeyCode::Char('A') => GameAction::Move(Direction::Left),
        KeyCode::Char('d') | KeyCode::Char('D') => GameAction::Move(Direction::Right),

        // Vi keys (hjkl)
        KeyCode::Char('k') => GameAction::Move(Direction::Up),
        KeyCode::Char('j') => GameAction::Move(Direction::Down),
        KeyCode::Char('h') => GameAction::Move(Direction::Left),
        KeyCode::Char('l') => GameAction::Move(Direction::Right),

        // Pause
        KeyCode::Esc | KeyCode::Char('p') | KeyCode::Char('P') => GameAction::Pause,

        // Quit
        KeyCode::Char('q') | KeyCode::Char('Q') => GameAction::Quit,

        _ => GameAction::None,
    }
}

fn handle_paused_input(key: KeyEvent) -> GameAction {
    match key.code {
        KeyCode::Esc | KeyCode::Char('p') | KeyCode::Char('P') | KeyCode::Enter => {
            GameAction::Resume
        }
        KeyCode::Char('q') | KeyCode::Char('Q') => GameAction::Quit,
        _ => GameAction::None,
    }
}

fn handle_game_over_input(key: KeyEvent) -> GameAction {
    match key.code {
        KeyCode::Enter | KeyCode::Char(' ') | KeyCode::Char('r') | KeyCode::Char('R') => {
            GameAction::RestartGame
        }
        KeyCode::Char('q') | KeyCode::Char('Q') | KeyCode::Esc => GameAction::Quit,
        _ => GameAction::None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn make_key(code: KeyCode) -> KeyEvent {
        KeyEvent::new(code, KeyModifiers::NONE)
    }

    #[test]
    fn test_menu_input() {
        assert_eq!(
            handle_key_event(make_key(KeyCode::Enter), GamePhase::Menu),
            GameAction::StartGame
        );
        assert_eq!(
            handle_key_event(make_key(KeyCode::Char('q')), GamePhase::Menu),
            GameAction::Quit
        );
    }

    #[test]
    fn test_playing_movement() {
        assert_eq!(
            handle_key_event(make_key(KeyCode::Up), GamePhase::Playing),
            GameAction::Move(Direction::Up)
        );
        assert_eq!(
            handle_key_event(make_key(KeyCode::Char('w')), GamePhase::Playing),
            GameAction::Move(Direction::Up)
        );
        assert_eq!(
            handle_key_event(make_key(KeyCode::Char('k')), GamePhase::Playing),
            GameAction::Move(Direction::Up)
        );
    }

    #[test]
    fn test_pause_resume() {
        assert_eq!(
            handle_key_event(make_key(KeyCode::Char('p')), GamePhase::Playing),
            GameAction::Pause
        );
        assert_eq!(
            handle_key_event(make_key(KeyCode::Char('p')), GamePhase::Paused),
            GameAction::Resume
        );
    }

    #[test]
    fn test_ctrl_c_always_quits() {
        let ctrl_c = KeyEvent::new(KeyCode::Char('c'), KeyModifiers::CONTROL);

        assert_eq!(handle_key_event(ctrl_c, GamePhase::Menu), GameAction::Quit);
        assert_eq!(
            handle_key_event(ctrl_c, GamePhase::Playing),
            GameAction::Quit
        );
        assert_eq!(
            handle_key_event(ctrl_c, GamePhase::Paused),
            GameAction::Quit
        );
        assert_eq!(
            handle_key_event(ctrl_c, GamePhase::GameOver),
            GameAction::Quit
        );
    }
}
