//! High score persistence
//!
//! Stores game data in a JSON file in the user's data directory.

use std::fs;
use std::path::PathBuf;

use anyhow::Result;
use directories::ProjectDirs;
use serde::{Deserialize, Serialize};

/// Stored game data
#[derive(Debug, Serialize, Deserialize, Default)]
pub struct GameData {
    pub high_score: u32,
    #[serde(default)]
    pub total_games_played: u32,
    #[serde(default)]
    pub total_apples_eaten: u32,
}

/// Get the data directory path
///
/// - Linux:   ~/.local/share/snako/
/// - macOS:   ~/Library/Application Support/com.snako.Snako/
/// - Windows: C:\Users\<user>\AppData\Local\snako\
fn get_data_dir() -> Option<PathBuf> {
    ProjectDirs::from("com", "snako", "Snako").map(|dirs| dirs.data_dir().to_path_buf())
}

fn get_save_file_path() -> Option<PathBuf> {
    get_data_dir().map(|dir| dir.join("save.json"))
}

/// Load game data from persistent storage
pub fn load_game_data() -> Result<GameData> {
    let path = get_save_file_path()
        .ok_or_else(|| anyhow::anyhow!("Could not determine data directory"))?;

    if !path.exists() {
        return Ok(GameData::default());
    }

    let contents = fs::read_to_string(&path)?;
    let data: GameData = serde_json::from_str(&contents)?;
    Ok(data)
}

/// Save game data to persistent storage
pub fn save_game_data(data: &GameData) -> Result<()> {
    let dir =
        get_data_dir().ok_or_else(|| anyhow::anyhow!("Could not determine data directory"))?;

    // Ensure directory exists
    fs::create_dir_all(&dir)?;

    let path = dir.join("save.json");
    let contents = serde_json::to_string_pretty(data)?;
    fs::write(&path, contents)?;

    Ok(())
}

/// Convenience function to load just the high score
pub fn load_high_score() -> u32 {
    load_game_data().map(|d| d.high_score).unwrap_or(0)
}

/// Convenience function to save just the high score
pub fn save_high_score(score: u32) -> Result<()> {
    let mut data = load_game_data().unwrap_or_default();
    if score > data.high_score {
        data.high_score = score;
        save_game_data(&data)?;
    }
    Ok(())
}

/// Update statistics after a game
pub fn update_stats(score: u32, apples_eaten: u32) -> Result<()> {
    let mut data = load_game_data().unwrap_or_default();

    if score > data.high_score {
        data.high_score = score;
    }
    data.total_games_played += 1;
    data.total_apples_eaten += apples_eaten;

    save_game_data(&data)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_game_data_default() {
        let data = GameData::default();
        assert_eq!(data.high_score, 0);
        assert_eq!(data.total_games_played, 0);
    }

    #[test]
    fn test_serialization() {
        let data = GameData {
            high_score: 100,
            total_games_played: 5,
            total_apples_eaten: 50,
        };

        let json = serde_json::to_string(&data).unwrap();
        let parsed: GameData = serde_json::from_str(&json).unwrap();

        assert_eq!(parsed.high_score, 100);
        assert_eq!(parsed.total_games_played, 5);
        assert_eq!(parsed.total_apples_eaten, 50);
    }
}
