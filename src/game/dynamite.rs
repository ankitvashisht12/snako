//! Dynamite hazard module
//!
//! Dynamites are obstacles with countdown timers.
//! Touching one results in game over.

use std::time::{Duration, Instant};

use rand::Rng;

use super::Position;

/// Dynamite with a countdown timer - touching it = game over
pub struct Dynamite {
    pub position: Position,
    /// When the dynamite was spawned
    pub spawn_time: Instant,
    /// How long until it explodes/disappears
    pub fuse_duration: Duration,
}

impl Dynamite {
    /// Create a new dynamite at a position
    pub fn new(position: Position, fuse_duration: Duration) -> Self {
        Self {
            position,
            spawn_time: Instant::now(),
            fuse_duration,
        }
    }

    /// Spawn dynamite at a random position, avoiding occupied cells
    pub fn spawn_random(
        grid_width: u16,
        grid_height: u16,
        occupied: &[Position],
        fuse_seconds: u64,
    ) -> Self {
        let mut rng = rand::thread_rng();

        loop {
            let pos = Position::new(
                rng.gen_range(0..grid_width as i16),
                rng.gen_range(0..grid_height as i16),
            );

            if !occupied.contains(&pos) {
                return Self::new(pos, Duration::from_secs(fuse_seconds));
            }
        }
    }

    /// Remaining time on the fuse (0 if expired)
    pub fn time_remaining(&self) -> Duration {
        let elapsed = self.spawn_time.elapsed();
        self.fuse_duration.saturating_sub(elapsed)
    }

    /// Check if dynamite has expired (should be removed)
    pub fn is_expired(&self) -> bool {
        self.spawn_time.elapsed() >= self.fuse_duration
    }

    /// Get countdown value for display (seconds remaining)
    pub fn countdown_seconds(&self) -> u64 {
        self.time_remaining().as_secs()
    }
}

/// Manages multiple dynamite instances
pub struct DynamiteSpawner {
    /// Active dynamites on the field
    pub dynamites: Vec<Dynamite>,
    /// Time until next spawn attempt
    next_spawn: Instant,
    /// Base spawn interval
    spawn_interval: Duration,
    /// Fuse duration for new dynamites
    fuse_duration: Duration,
}

impl DynamiteSpawner {
    /// Create a new spawner with configurable intervals
    pub fn new(spawn_interval_secs: u64, fuse_duration_secs: u64) -> Self {
        Self {
            dynamites: Vec::new(),
            next_spawn: Instant::now() + Duration::from_secs(spawn_interval_secs),
            spawn_interval: Duration::from_secs(spawn_interval_secs),
            fuse_duration: Duration::from_secs(fuse_duration_secs),
        }
    }

    /// Update spawner: spawn new dynamites, remove expired ones
    pub fn update(
        &mut self,
        grid_width: u16,
        grid_height: u16,
        occupied: &[Position],
        max_dynamites: usize,
    ) {
        // Remove expired dynamites
        self.dynamites.retain(|d| !d.is_expired());

        // Spawn new if interval passed and under limit
        if Instant::now() >= self.next_spawn && self.dynamites.len() < max_dynamites {
            self.dynamites.push(Dynamite::spawn_random(
                grid_width,
                grid_height,
                occupied,
                self.fuse_duration.as_secs(),
            ));
            self.next_spawn = Instant::now() + self.spawn_interval;
        }
    }

    /// Get all dynamite positions
    pub fn positions(&self) -> Vec<Position> {
        self.dynamites.iter().map(|d| d.position).collect()
    }

    /// Reset the spawner (for game restart)
    pub fn reset(&mut self) {
        self.dynamites.clear();
        self.next_spawn = Instant::now() + self.spawn_interval;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_dynamite_countdown() {
        let dynamite = Dynamite::new(Position::new(5, 5), Duration::from_secs(5));

        // Initially should have ~5 seconds remaining
        assert!(dynamite.countdown_seconds() <= 5);
        assert!(!dynamite.is_expired());
    }

    #[test]
    fn test_spawner_respects_max() {
        let mut spawner = DynamiteSpawner::new(0, 10); // Instant spawn, long fuse
        let occupied = vec![];

        // Update multiple times
        for _ in 0..10 {
            spawner.update(20, 20, &occupied, 3);
        }

        // Should never exceed max
        assert!(spawner.dynamites.len() <= 3);
    }
}
