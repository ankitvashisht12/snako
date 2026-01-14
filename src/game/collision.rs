//! Collision detection module

use super::{dynamite::DynamiteSpawner, snake::Snake, Position};

/// Check if position is outside the game grid (wall collision)
pub fn check_wall_collision(pos: Position, grid_width: u16, grid_height: u16) -> bool {
    pos.x < 0 || pos.y < 0 || pos.x >= grid_width as i16 || pos.y >= grid_height as i16
}

/// Check if snake head collides with its own body
pub fn check_self_collision(snake: &Snake) -> bool {
    let head = snake.head();

    // Skip the head itself (index 0) and check against rest of body
    snake.body.iter().skip(1).any(|segment| *segment == head)
}

/// Check if position collides with any dynamite
pub fn check_dynamite_collision(pos: Position, spawner: &DynamiteSpawner) -> bool {
    spawner.dynamites.iter().any(|d| d.position == pos)
}

/// Check if position collides with apple
pub fn check_apple_collision(pos: Position, apple_pos: Position) -> bool {
    pos == apple_pos
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::game::Direction;

    #[test]
    fn test_wall_collision_boundaries() {
        let width = 40u16;
        let height = 20u16;

        // Outside boundaries should collide
        assert!(check_wall_collision(Position::new(-1, 5), width, height));
        assert!(check_wall_collision(Position::new(5, -1), width, height));
        assert!(check_wall_collision(Position::new(40, 5), width, height));
        assert!(check_wall_collision(Position::new(5, 20), width, height));

        // Inside boundaries should not collide
        assert!(!check_wall_collision(Position::new(0, 0), width, height));
        assert!(!check_wall_collision(Position::new(39, 19), width, height));
        assert!(!check_wall_collision(Position::new(20, 10), width, height));
    }

    #[test]
    fn test_self_collision_initial() {
        let snake = Snake::new(Position::new(10, 5), 3);
        // Initially no self collision
        assert!(!check_self_collision(&snake));
    }

    #[test]
    fn test_self_collision_after_turn() {
        let mut snake = Snake::new(Position::new(10, 5), 5);

        // Make the snake long enough and turn back on itself
        snake.should_grow = true;
        snake.advance(); // Length 6

        snake.set_direction(Direction::Down);
        snake.should_grow = true;
        snake.advance(); // Length 7

        snake.set_direction(Direction::Left);
        snake.should_grow = true;
        snake.advance(); // Length 8

        snake.set_direction(Direction::Up);
        snake.advance(); // Should collide with body

        assert!(check_self_collision(&snake));
    }

    #[test]
    fn test_apple_collision() {
        let snake_head = Position::new(10, 5);
        let apple_pos = Position::new(10, 5);
        let other_pos = Position::new(15, 8);

        assert!(check_apple_collision(snake_head, apple_pos));
        assert!(!check_apple_collision(snake_head, other_pos));
    }
}
