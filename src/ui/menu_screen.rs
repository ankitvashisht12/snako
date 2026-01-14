//! Menu screen rendering

use ratatui::{
    layout::Alignment,
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::{Block, Borders, Paragraph},
    Frame,
};

use crate::game::GameState;

use super::game_screen::{apple_symbol, bomb_symbol, centered_rect};

/// ASCII art title
const TITLE: &str = r#"
   ____  _   _    _    _  _____
  / ___|| \ | |  / \  | |/ / _ \
  \___ \|  \| | / _ \ | ' / | | |
   ___) | |\  |/ ___ \| . \ |_| |
  |____/|_| \_/_/   \_\_|\_\___/
"#;

/// Render the menu screen
pub fn render(frame: &mut Frame, state: &GameState) {
    let area = centered_rect(70, 80, frame.area());

    let mut lines: Vec<Line> = vec![];

    // Title
    for line in TITLE.lines() {
        lines.push(Line::from(Span::styled(
            line,
            Style::default()
                .fg(Color::Green)
                .add_modifier(Modifier::BOLD),
        )));
    }

    lines.push(Line::from(""));

    // High score
    if state.high_score > 0 {
        lines.push(Line::from(vec![
            Span::styled("High Score: ", Style::default().fg(Color::Gray)),
            Span::styled(
                format!("{}", state.high_score),
                Style::default()
                    .fg(Color::Yellow)
                    .add_modifier(Modifier::BOLD),
            ),
        ]));
    }

    lines.push(Line::from(""));
    lines.push(Line::from(""));

    // Controls section
    lines.push(Line::from(Span::styled(
        "Controls",
        Style::default()
            .fg(Color::Cyan)
            .add_modifier(Modifier::UNDERLINED),
    )));
    lines.push(Line::from(""));
    lines.push(Line::from(Span::styled(
        "Arrow Keys / WASD / HJKL - Move",
        Style::default().fg(Color::White),
    )));
    lines.push(Line::from(Span::styled(
        "P / ESC - Pause",
        Style::default().fg(Color::White),
    )));
    lines.push(Line::from(Span::styled(
        "Q - Quit",
        Style::default().fg(Color::White),
    )));

    lines.push(Line::from(""));
    lines.push(Line::from(""));

    // Game rules
    lines.push(Line::from(Span::styled(
        "Rules",
        Style::default()
            .fg(Color::Cyan)
            .add_modifier(Modifier::UNDERLINED),
    )));
    lines.push(Line::from(""));
    lines.push(Line::from(vec![
        Span::styled(
            format!("{} ", apple_symbol()),
            Style::default().fg(Color::Red),
        ),
        Span::styled(
            "Eat apples to grow and score",
            Style::default().fg(Color::White),
        ),
    ]));
    lines.push(Line::from(vec![
        Span::styled(
            format!("{} ", bomb_symbol()),
            Style::default().fg(Color::Yellow),
        ),
        Span::styled(
            "Avoid dynamite (countdown timers)",
            Style::default().fg(Color::White),
        ),
    ]));
    lines.push(Line::from(Span::styled(
        "Don't hit walls or yourself!",
        Style::default().fg(Color::White),
    )));

    lines.push(Line::from(""));
    lines.push(Line::from(""));

    // Start prompt
    lines.push(Line::from(Span::styled(
        "Press ENTER or SPACE to start!",
        Style::default()
            .fg(Color::Green)
            .add_modifier(Modifier::BOLD | Modifier::SLOW_BLINK),
    )));

    let menu = Paragraph::new(lines).alignment(Alignment::Center).block(
        Block::default()
            .borders(Borders::ALL)
            .border_style(Style::default().fg(Color::Green)),
    );

    frame.render_widget(menu, area);
}
