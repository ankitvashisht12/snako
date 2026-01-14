//! Application controller
//!
//! Manages the main game loop and coordinates input, updates, and rendering.

use std::time::{Duration, Instant};

use anyhow::Result;
use crossterm::event::{self, Event, KeyEventKind};
use ratatui::prelude::*;

use crate::game::{
    collision::{check_dynamite_collision, check_self_collision, check_wall_collision},
    DeathReason, GamePhase, GameState,
};
use crate::input::{handle_key_event, GameAction};
use crate::storage;
use crate::ui;

/// Target frame time (~60 FPS for rendering)
const FRAME_DURATION: Duration = Duration::from_millis(16);

/// Minimum poll timeout to prevent busy-waiting
const MIN_POLL_TIMEOUT: Duration = Duration::from_millis(10);

/// Main application struct
pub struct App {
    pub game_state: GameState,
    /// Last time a game tick occurred
    last_tick: Instant,
    /// Should the app exit?
    should_quit: bool,
}

impl App {
    /// Create a new application with default grid size
    pub fn new(grid_width: u16, grid_height: u16) -> Self {
        let high_score = storage::load_high_score();

        Self {
            game_state: GameState::new(grid_width, grid_height, high_score),
            last_tick: Instant::now(),
            should_quit: false,
        }
    }

    /// Run the main game loop
    pub fn run<B: Backend>(&mut self, terminal: &mut Terminal<B>) -> Result<()> {
        loop {
            // 1. RENDER - Draw current state
            terminal.draw(|frame| {
                // Calculate grid dimensions from actual frame area
                let (grid_width, grid_height) =
                    ui::calculate_grid_from_frame(frame.area().width, frame.area().height);

                // Update game state if dimensions changed (handles resize)
                self.game_state
                    .update_grid_dimensions(grid_width, grid_height);

                ui::render(frame, &self.game_state);
            })?;

            // Check quit flag after render
            if self.should_quit {
                break;
            }

            // 2. INPUT - Poll for events (non-blocking with timeout)
            let timeout = self.calculate_poll_timeout();

            if event::poll(timeout)? {
                match event::read()? {
                    // Only handle key press events (ignore release/repeat on some terminals)
                    Event::Key(key) if key.kind == KeyEventKind::Press => {
                        self.handle_input(key);
                    }
                    // Handle resize by forcing a redraw (loop will redraw)
                    Event::Resize(_, _) => {}
                    // Ignore other events (mouse, focus, paste, etc.)
                    _ => {}
                }
            }

            // 3. UPDATE - Process game logic on tick
            if self.game_state.phase == GamePhase::Playing {
                self.update_game();
            }
        }

        // Save high score on exit
        let _ = storage::save_high_score(self.game_state.high_score);

        Ok(())
    }

    /// Calculate how long to wait for input
    fn calculate_poll_timeout(&self) -> Duration {
        if self.game_state.phase != GamePhase::Playing {
            // When not playing, just render at 60 FPS
            return FRAME_DURATION;
        }

        // Calculate time until next game tick
        let elapsed_since_tick = self.last_tick.elapsed();
        let time_to_tick = self
            .game_state
            .tick_interval
            .saturating_sub(elapsed_since_tick);

        // Return minimum of frame time and tick time, but never less than MIN_POLL_TIMEOUT
        time_to_tick.min(FRAME_DURATION).max(MIN_POLL_TIMEOUT)
    }

    /// Handle a key input event
    fn handle_input(&mut self, key: crossterm::event::KeyEvent) {
        let action = handle_key_event(key, self.game_state.phase);

        match action {
            GameAction::Move(dir) => {
                self.game_state.snake.set_direction(dir);
            }
            GameAction::Pause => self.game_state.pause(),
            GameAction::Resume => self.game_state.resume(),
            GameAction::StartGame => {
                self.game_state.start_game();
                self.last_tick = Instant::now();
            }
            GameAction::RestartGame => {
                self.game_state.reset();
                self.last_tick = Instant::now();
            }
            GameAction::Quit => self.should_quit = true,
            GameAction::None => {}
        }
    }

    /// Update game state on tick
    fn update_game(&mut self) {
        // Check if it's time for a game tick
        if self.last_tick.elapsed() < self.game_state.tick_interval {
            return;
        }
        self.last_tick = Instant::now();

        // Move the snake
        self.game_state.snake.advance();

        // Check collisions
        let head = self.game_state.snake.head();

        // Wall collision
        if check_wall_collision(
            head,
            self.game_state.grid_width,
            self.game_state.grid_height,
        ) {
            self.game_state.game_over(DeathReason::HitWall);
            return;
        }

        // Self collision
        if check_self_collision(&self.game_state.snake) {
            self.game_state.game_over(DeathReason::HitSelf);
            return;
        }

        // Dynamite collision
        if check_dynamite_collision(head, &self.game_state.dynamite_spawner) {
            self.game_state.game_over(DeathReason::HitDynamite);
            return;
        }

        // Apple collision (eating)
        if head == self.game_state.apple.position {
            self.game_state.eat_apple();
        }

        // Update dynamite spawner
        let occupied = self.game_state.occupied_positions();
        self.game_state.dynamite_spawner.update(
            self.game_state.grid_width,
            self.game_state.grid_height,
            &occupied,
            3, // Max 3 dynamites at once
        );
    }
}
