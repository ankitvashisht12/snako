//! Game state module
//!
//! Contains the main GameState struct and phase management.

use std::time::{Duration, Instant};

use super::{
    apple::Apple, difficulty::calculate_tick_interval, dynamite::DynamiteSpawner, snake::Snake,
    Position,
};

/// Base tick interval (starting speed) - 150ms = ~6.6 moves per second
pub const BASE_TICK_INTERVAL: Duration = Duration::from_millis(150);

/// Represents the current phase of the game
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GamePhase {
    Menu,
    Playing,
    Paused,
    GameOver,
}

/// Reason for game over
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DeathReason {
    HitWall,
    HitSelf,
    HitDynamite,
}

/// Complete game state
pub struct GameState {
    pub phase: GamePhase,
    pub snake: Snake,
    pub apple: Apple,
    pub dynamite_spawner: DynamiteSpawner,
    pub score: u32,
    pub high_score: u32,
    /// Game start time (for timer display)
    pub start_time: Instant,
    /// Time spent paused (subtracted from timer)
    pub paused_duration: Duration,
    /// When pause started (if paused)
    pause_start: Option<Instant>,
    /// Final elapsed time (frozen when game ends)
    final_time: Option<Duration>,
    /// Why the game ended
    pub death_reason: Option<DeathReason>,
    /// Grid dimensions
    pub grid_width: u16,
    pub grid_height: u16,
    /// Current tick interval (decreases as difficulty increases)
    pub tick_interval: Duration,
    /// Base tick interval (starting speed)
    pub base_tick_interval: Duration,
}

impl GameState {
    /// Create a new game state with the given grid dimensions
    pub fn new(grid_width: u16, grid_height: u16, high_score: u32) -> Self {
        let start_pos = Position::new(grid_width as i16 / 4, grid_height as i16 / 2);
        let snake = Snake::new(start_pos, 3);

        let occupied: Vec<Position> = snake.body.iter().cloned().collect();
        let apple = Apple::spawn_random(grid_width, grid_height, &occupied);

        Self {
            phase: GamePhase::Menu,
            snake,
            apple,
            dynamite_spawner: DynamiteSpawner::new(8, 5), // Spawn every 8s, 5s fuse
            score: 0,
            high_score,
            start_time: Instant::now(),
            paused_duration: Duration::ZERO,
            pause_start: None,
            final_time: None,
            death_reason: None,
            grid_width,
            grid_height,
            tick_interval: BASE_TICK_INTERVAL,
            base_tick_interval: BASE_TICK_INTERVAL,
        }
    }

    /// Start the game from menu
    pub fn start_game(&mut self) {
        self.phase = GamePhase::Playing;
        self.start_time = Instant::now();
        self.dynamite_spawner.reset();
    }

    /// Pause the game
    pub fn pause(&mut self) {
        if self.phase == GamePhase::Playing {
            self.phase = GamePhase::Paused;
            self.pause_start = Some(Instant::now());
        }
    }

    /// Resume from pause
    pub fn resume(&mut self) {
        if self.phase == GamePhase::Paused {
            if let Some(pause_start) = self.pause_start.take() {
                self.paused_duration += pause_start.elapsed();
            }
            self.phase = GamePhase::Playing;
        }
    }

    /// Transition to game over state with a reason
    pub fn game_over(&mut self, reason: DeathReason) {
        // Capture the final time before changing phase
        self.final_time = Some(self.calculate_elapsed_time());
        self.death_reason = Some(reason);
        self.phase = GamePhase::GameOver;
        if self.score > self.high_score {
            self.high_score = self.score;
        }
    }

    /// Reset for a new game
    pub fn reset(&mut self) {
        let start_pos = Position::new(self.grid_width as i16 / 4, self.grid_height as i16 / 2);
        self.snake = Snake::new(start_pos, 3);

        let occupied: Vec<Position> = self.snake.body.iter().cloned().collect();
        self.apple = Apple::spawn_random(self.grid_width, self.grid_height, &occupied);

        self.dynamite_spawner.reset();
        self.score = 0;
        self.start_time = Instant::now();
        self.paused_duration = Duration::ZERO;
        self.pause_start = None;
        self.final_time = None;
        self.death_reason = None;
        self.tick_interval = self.base_tick_interval;
        self.phase = GamePhase::Playing;
    }

    /// Calculate elapsed time (internal helper)
    fn calculate_elapsed_time(&self) -> Duration {
        let total = self.start_time.elapsed();
        let pause_time = if let Some(pause_start) = self.pause_start {
            self.paused_duration + pause_start.elapsed()
        } else {
            self.paused_duration
        };
        total.saturating_sub(pause_time)
    }

    /// Get elapsed game time (excluding pauses, frozen on game over)
    pub fn elapsed_time(&self) -> Duration {
        // Return frozen time if game is over
        if let Some(final_time) = self.final_time {
            return final_time;
        }
        self.calculate_elapsed_time()
    }

    /// Get all occupied positions (for spawning new entities)
    pub fn occupied_positions(&self) -> Vec<Position> {
        let mut positions: Vec<Position> = self.snake.body.iter().cloned().collect();
        positions.push(self.apple.position);
        positions.extend(self.dynamite_spawner.positions());
        positions
    }

    /// Handle eating an apple
    pub fn eat_apple(&mut self) {
        self.score += 10;
        self.snake.should_grow = true;

        // Update difficulty (speed)
        self.tick_interval = calculate_tick_interval(self.snake.length(), self.base_tick_interval);

        // Spawn new apple
        let occupied = self.occupied_positions();
        self.apple = Apple::spawn_random(self.grid_width, self.grid_height, &occupied);
    }

    /// Check if current score is a new high score
    pub fn is_new_high_score(&self) -> bool {
        self.score > 0 && self.score >= self.high_score
    }

    /// Update grid dimensions (called when frame size is known)
    /// Returns true if dimensions changed
    pub fn update_grid_dimensions(&mut self, new_width: u16, new_height: u16) -> bool {
        if self.grid_width == new_width && self.grid_height == new_height {
            return false;
        }

        self.grid_width = new_width;
        self.grid_height = new_height;

        // If in menu phase, just update dimensions
        // If playing, we need to ensure entities are within bounds
        if self.phase == GamePhase::Playing || self.phase == GamePhase::Paused {
            // Clamp snake positions to new grid
            for segment in &mut self.snake.body {
                segment.x = segment.x.min(new_width as i16 - 1).max(0);
                segment.y = segment.y.min(new_height as i16 - 1).max(0);
            }

            // Respawn apple if outside new bounds
            if self.apple.position.x >= new_width as i16
                || self.apple.position.y >= new_height as i16
            {
                let occupied = self.occupied_positions();
                self.apple = Apple::spawn_random(new_width, new_height, &occupied);
            }

            // Remove dynamites outside new bounds
            self.dynamite_spawner.dynamites.retain(|d| {
                d.position.x < new_width as i16 && d.position.y < new_height as i16
            });
        }

        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_initial_state() {
        let state = GameState::new(40, 20, 100);

        assert_eq!(state.phase, GamePhase::Menu);
        assert_eq!(state.score, 0);
        assert_eq!(state.high_score, 100);
        assert_eq!(state.snake.length(), 3);
    }

    #[test]
    fn test_game_phases() {
        let mut state = GameState::new(40, 20, 0);

        state.start_game();
        assert_eq!(state.phase, GamePhase::Playing);

        state.pause();
        assert_eq!(state.phase, GamePhase::Paused);

        state.resume();
        assert_eq!(state.phase, GamePhase::Playing);

        state.game_over(DeathReason::HitWall);
        assert_eq!(state.phase, GamePhase::GameOver);
    }

    #[test]
    fn test_high_score_update() {
        let mut state = GameState::new(40, 20, 50);

        state.start_game();
        state.score = 100;
        state.game_over(DeathReason::HitWall);

        assert_eq!(state.high_score, 100);
    }

    #[test]
    fn test_eat_apple() {
        let mut state = GameState::new(40, 20, 0);
        state.start_game();

        let initial_length = state.snake.length();
        state.eat_apple();

        assert_eq!(state.score, 10);
        assert!(state.snake.should_grow);
        // After next advance, snake will be longer
        state.snake.advance();
        assert_eq!(state.snake.length(), initial_length + 1);
    }
}
