//! Difficulty scaling module
//!
//! Controls how game speed increases as the snake grows.

use std::time::Duration;

/// Minimum tick interval (maximum speed)
pub const MIN_TICK_MS: u64 = 50;

/// Calculate tick interval based on snake length
///
/// Uses an asymptotic curve that:
/// - Starts at base_interval (e.g., 150ms) at length 3
/// - Decreases rapidly initially
/// - Approaches a minimum (50ms) asymptotically
/// - Never goes below the minimum
pub fn calculate_tick_interval(snake_length: usize, base_interval: Duration) -> Duration {
    let base_ms = base_interval.as_millis() as f64;
    let min_ms = MIN_TICK_MS as f64;

    // Asymptotic curve: interval = min + (base - min) / (1 + k * (length - 3))
    // k controls how fast difficulty increases
    let k = 0.15;
    let length = (snake_length as f64).max(1.0);

    let new_ms = min_ms + (base_ms - min_ms) / (1.0 + k * (length - 3.0).max(0.0));

    Duration::from_millis(new_ms.max(min_ms) as u64)
}

/// Alternative: stepped difficulty (clearer milestones)
#[allow(dead_code)]
pub fn calculate_tick_interval_stepped(snake_length: usize, base_interval: Duration) -> Duration {
    let base_ms = base_interval.as_millis() as u64;

    let reduction = match snake_length {
        0..=5 => 0,
        6..=10 => 20,
        11..=15 => 40,
        16..=20 => 60,
        21..=30 => 80,
        31..=40 => 95,
        _ => 100,
    };

    let new_ms = base_ms.saturating_sub(reduction).max(MIN_TICK_MS);

    Duration::from_millis(new_ms)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_difficulty_increases_with_length() {
        let base = Duration::from_millis(150);

        let short = calculate_tick_interval(3, base);
        let medium = calculate_tick_interval(15, base);
        let long = calculate_tick_interval(30, base);

        // Longer snake = shorter interval = faster game
        assert!(short > medium, "Medium snake should be faster than short");
        assert!(medium > long, "Long snake should be faster than medium");
    }

    #[test]
    fn test_never_below_minimum() {
        let base = Duration::from_millis(150);

        let very_long = calculate_tick_interval(100, base);
        let extremely_long = calculate_tick_interval(1000, base);

        assert!(
            very_long >= Duration::from_millis(MIN_TICK_MS),
            "Should never go below minimum"
        );
        assert!(
            extremely_long >= Duration::from_millis(MIN_TICK_MS),
            "Should never go below minimum even with very long snake"
        );
    }

    #[test]
    fn test_initial_speed() {
        let base = Duration::from_millis(150);

        let initial = calculate_tick_interval(3, base);

        // Initial speed should be close to base (within 10%)
        let diff = (initial.as_millis() as i64 - base.as_millis() as i64).abs();
        assert!(
            diff < 15,
            "Initial speed should be close to base: got {:?}",
            initial
        );
    }

    #[test]
    fn test_stepped_difficulty() {
        let base = Duration::from_millis(150);

        let level1 = calculate_tick_interval_stepped(3, base);
        let level2 = calculate_tick_interval_stepped(8, base);
        let level3 = calculate_tick_interval_stepped(25, base);

        assert_eq!(level1.as_millis(), 150);
        assert_eq!(level2.as_millis(), 130);
        assert_eq!(level3.as_millis(), 70);
    }
}
