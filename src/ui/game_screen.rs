//! Game play screen rendering

use std::env;

use ratatui::{
    layout::{Alignment, Constraint, Direction, Layout, Rect},
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::{Block, Borders, Clear, Paragraph},
    Frame,
};

use crate::game::GameState;

/// Cell width in terminal columns (2 for approximate square cells)
pub const CELL_WIDTH: u16 = 2;

/// Stats bar height in rows
pub const STATS_HEIGHT: u16 = 3;

/// Calculate grid dimensions from actual frame area
/// This is the authoritative source for grid size - it matches exactly what we render
pub fn calculate_grid_from_frame(frame_width: u16, frame_height: u16) -> (u16, u16) {
    // Game area is frame minus stats bar
    let game_area_height = frame_height.saturating_sub(STATS_HEIGHT);

    // Inner area is game area minus borders (1 pixel each side)
    let inner_width = frame_width.saturating_sub(2);
    let inner_height = game_area_height.saturating_sub(2);

    // Grid cells: width uses CELL_WIDTH columns per cell, height uses 1 row per cell
    let grid_width = inner_width / CELL_WIDTH;
    let grid_height = inner_height;

    // Ensure minimum playable size
    (grid_width.max(10), grid_height.max(10))
}

/// Check if terminal likely supports emoji/unicode
fn supports_emoji() -> bool {
    // Check common environment variables that indicate emoji support
    if let Ok(term) = env::var("TERM") {
        // Most modern terminals support emoji
        if term.contains("256color")
            || term.contains("truecolor")
            || term.contains("kitty")
            || term.contains("alacritty")
            || term.contains("iterm")
            || term.contains("xterm")
        {
            return true;
        }
    }

    // Check LANG for UTF-8
    if let Ok(lang) = env::var("LANG") {
        if lang.to_lowercase().contains("utf") {
            return true;
        }
    }

    // Check LC_ALL
    if let Ok(lc) = env::var("LC_ALL") {
        if lc.to_lowercase().contains("utf") {
            return true;
        }
    }

    // Default to ASCII for safety
    false
}

/// Get the apple symbol (emoji or ASCII)
pub fn apple_symbol() -> &'static str {
    if supports_emoji() {
        "\u{1F34E}" // Red apple emoji
    } else {
        "()"
    }
}

/// Get the bomb/dynamite symbol (emoji or ASCII)
pub fn bomb_symbol() -> &'static str {
    if supports_emoji() {
        "\u{1F4A3}" // Bomb emoji
    } else {
        "**"
    }
}

/// Render the main game screen
pub fn render(frame: &mut Frame, state: &GameState, show_pause: bool) {
    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(3), // Stats bar
            Constraint::Min(0),    // Game area
        ])
        .split(frame.area());

    render_stats_bar(frame, chunks[0], state);
    render_game_grid(frame, chunks[1], state);

    if show_pause {
        render_pause_overlay(frame);
    }
}

/// Render the stats bar at the top
fn render_stats_bar(frame: &mut Frame, area: Rect, state: &GameState) {
    let elapsed = state.elapsed_time();
    let minutes = elapsed.as_secs() / 60;
    let seconds = elapsed.as_secs() % 60;

    let stats_line = Line::from(vec![
        Span::styled(" Time: ", Style::default().fg(Color::Gray)),
        Span::styled(
            format!("{:02}:{:02}", minutes, seconds),
            Style::default().fg(Color::White),
        ),
        Span::styled(" | Score: ", Style::default().fg(Color::Gray)),
        Span::styled(
            format!("{:>5}", state.score),
            Style::default()
                .fg(Color::Yellow)
                .add_modifier(Modifier::BOLD),
        ),
        Span::styled(" | High Score: ", Style::default().fg(Color::Gray)),
        Span::styled(
            format!("{:>5}", state.high_score),
            Style::default().fg(Color::Cyan),
        ),
        Span::raw(" "),
    ]);

    let stats = Paragraph::new(stats_line).block(
        Block::default()
            .borders(Borders::ALL)
            .border_style(Style::default().fg(Color::DarkGray))
            .title(" SNAKO ")
            .title_style(
                Style::default()
                    .fg(Color::Green)
                    .add_modifier(Modifier::BOLD),
            ),
    );

    frame.render_widget(stats, area);
}

/// Render the game grid with snake, apple, and dynamites
fn render_game_grid(frame: &mut Frame, area: Rect, state: &GameState) {
    let block = Block::default()
        .borders(Borders::ALL)
        .border_style(Style::default().fg(Color::Green));

    let inner = block.inner(area);
    frame.render_widget(block, area);

    // Render snake body (from tail to head so head is on top)
    for (i, segment) in state.snake.body.iter().enumerate().rev() {
        let x = inner.x + (segment.x as u16 * CELL_WIDTH);
        let y = inner.y + segment.y as u16;

        if x + CELL_WIDTH <= inner.right() && y < inner.bottom() {
            let (symbol, style) = if i == 0 {
                // Head - bright green with eyes
                (
                    "@@",
                    Style::default().fg(Color::Black).bg(Color::LightGreen),
                )
            } else {
                // Body - darker green
                ("##", Style::default().fg(Color::Black).bg(Color::Green))
            };

            let cell = Paragraph::new(symbol).style(style);
            frame.render_widget(cell, Rect::new(x, y, CELL_WIDTH, 1));
        }
    }

    // Render apple with emoji or ASCII fallback
    let apple_x = inner.x + (state.apple.position.x as u16 * CELL_WIDTH);
    let apple_y = inner.y + state.apple.position.y as u16;

    if apple_x + CELL_WIDTH <= inner.right() && apple_y < inner.bottom() {
        let symbol = apple_symbol();
        let apple = Paragraph::new(symbol).style(Style::default().fg(Color::Red));
        frame.render_widget(apple, Rect::new(apple_x, apple_y, CELL_WIDTH, 1));
    }

    // Render dynamites with countdown (bomb emoji when critical)
    for dynamite in &state.dynamite_spawner.dynamites {
        let x = inner.x + (dynamite.position.x as u16 * CELL_WIDTH);
        let y = inner.y + dynamite.position.y as u16;

        if x + CELL_WIDTH <= inner.right() && y < inner.bottom() {
            let countdown = dynamite.countdown_seconds();
            let (symbol, style) = match countdown {
                4..=u64::MAX => (
                    format!("{:>2}", countdown),
                    Style::default().fg(Color::Yellow).bg(Color::DarkGray),
                ),
                2..=3 => (
                    format!("{:>2}", countdown),
                    Style::default()
                        .fg(Color::LightRed)
                        .bg(Color::DarkGray)
                        .add_modifier(Modifier::BOLD),
                ),
                _ => (
                    // Use bomb emoji when critical, fallback to "!!"
                    bomb_symbol().to_string(),
                    Style::default()
                        .fg(Color::Red)
                        .add_modifier(Modifier::BOLD | Modifier::RAPID_BLINK),
                ),
            };

            let dyn_widget = Paragraph::new(symbol).style(style);
            frame.render_widget(dyn_widget, Rect::new(x, y, CELL_WIDTH, 1));
        }
    }
}

/// Render the pause overlay
fn render_pause_overlay(frame: &mut Frame) {
    let area = centered_rect(40, 30, frame.area());

    // Clear the area behind the overlay
    frame.render_widget(Clear, area);

    let pause_text = vec![
        Line::from(""),
        Line::from(Span::styled(
            "PAUSED",
            Style::default()
                .fg(Color::Yellow)
                .add_modifier(Modifier::BOLD),
        )),
        Line::from(""),
        Line::from("Press P or ESC to resume"),
        Line::from("Press Q to quit"),
    ];

    let pause = Paragraph::new(pause_text)
        .alignment(Alignment::Center)
        .block(
            Block::default()
                .borders(Borders::ALL)
                .border_style(Style::default().fg(Color::Yellow))
                .title(" Paused "),
        );

    frame.render_widget(pause, area);
}

/// Helper to create a centered rectangle
pub fn centered_rect(percent_x: u16, percent_y: u16, area: Rect) -> Rect {
    let popup_layout = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Percentage((100 - percent_y) / 2),
            Constraint::Percentage(percent_y),
            Constraint::Percentage((100 - percent_y) / 2),
        ])
        .split(area);

    Layout::default()
        .direction(Direction::Horizontal)
        .constraints([
            Constraint::Percentage((100 - percent_x) / 2),
            Constraint::Percentage(percent_x),
            Constraint::Percentage((100 - percent_x) / 2),
        ])
        .split(popup_layout[1])[1]
}
