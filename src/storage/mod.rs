//! Storage module for persistence

pub mod highscore;

pub use highscore::{load_high_score, save_high_score, GameData};
