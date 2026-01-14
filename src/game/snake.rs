//! Snake entity module

use std::collections::VecDeque;

use super::{Direction, Position};

/// The snake entity - a queue of body segments
pub struct Snake {
    /// Body segments, head is at front (index 0)
    pub body: VecDeque<Position>,
    /// Current movement direction
    pub direction: Direction,
    /// Queued direction change (processed on next tick)
    pub next_direction: Option<Direction>,
    /// Whether the snake should grow on next move
    pub should_grow: bool,
}

impl Snake {
    /// Create a new snake at the given position with initial length
    pub fn new(start_pos: Position, initial_length: usize) -> Self {
        let mut body = VecDeque::with_capacity(initial_length);
        // Create initial body extending left from head
        for i in 0..initial_length {
            body.push_back(Position::new(start_pos.x - i as i16, start_pos.y));
        }

        Self {
            body,
            direction: Direction::Right,
            next_direction: None,
            should_grow: false,
        }
    }

    /// Get the head position
    pub fn head(&self) -> Position {
        *self.body.front().expect("Snake must have a head")
    }

    /// Queue a direction change (prevents multiple changes per tick)
    pub fn set_direction(&mut self, new_dir: Direction) {
        // Prevent 180-degree turns
        if new_dir != self.direction.opposite() {
            self.next_direction = Some(new_dir);
        }
    }

    /// Move the snake forward, optionally growing
    pub fn advance(&mut self) {
        // Apply queued direction
        if let Some(dir) = self.next_direction.take() {
            self.direction = dir;
        }

        let new_head = self.head().move_in_direction(self.direction);
        self.body.push_front(new_head);

        if self.should_grow {
            self.should_grow = false;
        } else {
            self.body.pop_back();
        }
    }

    /// Get the snake's current length
    pub fn length(&self) -> usize {
        self.body.len()
    }

    /// Get all body positions (for collision checking and rendering)
    pub fn positions(&self) -> impl Iterator<Item = &Position> {
        self.body.iter()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_snake_creation() {
        let snake = Snake::new(Position::new(10, 5), 3);
        assert_eq!(snake.length(), 3);
        assert_eq!(snake.head(), Position::new(10, 5));
        assert_eq!(snake.direction, Direction::Right);
    }

    #[test]
    fn test_snake_movement() {
        let mut snake = Snake::new(Position::new(10, 5), 3);
        snake.advance();
        assert_eq!(snake.head(), Position::new(11, 5));
        assert_eq!(snake.length(), 3); // Length should stay same
    }

    #[test]
    fn test_snake_growth() {
        let mut snake = Snake::new(Position::new(10, 5), 3);
        snake.should_grow = true;
        snake.advance();
        assert_eq!(snake.length(), 4);
    }

    #[test]
    fn test_direction_change() {
        let mut snake = Snake::new(Position::new(10, 5), 3);

        // Valid direction change
        snake.set_direction(Direction::Up);
        snake.advance();
        assert_eq!(snake.head(), Position::new(10, 4));

        // Invalid 180-degree turn should be ignored
        snake.set_direction(Direction::Down);
        snake.advance();
        assert_eq!(snake.head(), Position::new(10, 3)); // Still going up
    }
}
