//! Apple entity module

use rand::Rng;

use super::Position;

/// An apple that the snake can eat
pub struct Apple {
    pub position: Position,
}

impl Apple {
    /// Create an apple at a specific position
    pub fn new(position: Position) -> Self {
        Self { position }
    }

    /// Spawn apple at a random position, avoiding occupied cells
    pub fn spawn_random(grid_width: u16, grid_height: u16, occupied: &[Position]) -> Self {
        let mut rng = rand::thread_rng();

        // Try random positions first (fast for sparse grids)
        for _ in 0..100 {
            let pos = Position::new(
                rng.gen_range(0..grid_width as i16),
                rng.gen_range(0..grid_height as i16),
            );

            if !occupied.contains(&pos) {
                return Self::new(pos);
            }
        }

        // Fallback: systematic search for any free position
        for y in 0..grid_height as i16 {
            for x in 0..grid_width as i16 {
                let pos = Position::new(x, y);
                if !occupied.contains(&pos) {
                    return Self::new(pos);
                }
            }
        }

        // Grid is completely full - this shouldn't happen in normal gameplay
        // Return position at (0, 0) as last resort
        Self::new(Position::new(0, 0))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_apple_spawn_avoids_occupied() {
        // Create a list of occupied positions
        let occupied = vec![
            Position::new(0, 0),
            Position::new(1, 0),
            Position::new(2, 0),
        ];

        // Spawn apple in small grid where most positions are free
        let apple = Apple::spawn_random(5, 5, &occupied);

        // Apple should not be on any occupied position
        assert!(!occupied.contains(&apple.position));
    }
}
