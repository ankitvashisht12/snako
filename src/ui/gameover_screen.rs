//! Game over screen rendering

use ratatui::{
    layout::Alignment,
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::{Block, Borders, Paragraph},
    Frame,
};

use crate::game::{DeathReason, GameState};

use super::game_screen::centered_rect;

/// Get a human-readable death reason message
fn death_message(reason: Option<DeathReason>) -> &'static str {
    match reason {
        Some(DeathReason::HitWall) => "You hit a wall!",
        Some(DeathReason::HitSelf) => "You hit yourself!",
        Some(DeathReason::HitDynamite) => "You hit a dynamite!",
        None => "Game Over!",
    }
}

/// Render the game over screen
pub fn render(frame: &mut Frame, state: &GameState) {
    let area = centered_rect(50, 50, frame.area());

    let is_new_high = state.is_new_high_score();

    let mut lines: Vec<Line> = vec![];

    lines.push(Line::from(""));

    // Death reason
    lines.push(Line::from(Span::styled(
        death_message(state.death_reason),
        Style::default()
            .fg(Color::Red)
            .add_modifier(Modifier::BOLD),
    )));

    // New high score message
    if is_new_high {
        lines.push(Line::from(""));
        lines.push(Line::from(Span::styled(
            "NEW HIGH SCORE!",
            Style::default()
                .fg(Color::Yellow)
                .add_modifier(Modifier::BOLD | Modifier::SLOW_BLINK),
        )));
    }

    lines.push(Line::from(""));
    lines.push(Line::from(""));

    // Score display
    lines.push(Line::from(vec![
        Span::styled("Score: ", Style::default().fg(Color::Gray)),
        Span::styled(
            format!("{}", state.score),
            Style::default()
                .fg(if is_new_high {
                    Color::Yellow
                } else {
                    Color::White
                })
                .add_modifier(Modifier::BOLD),
        ),
    ]));

    if !is_new_high {
        lines.push(Line::from(vec![
            Span::styled("High Score: ", Style::default().fg(Color::Gray)),
            Span::styled(
                format!("{}", state.high_score),
                Style::default().fg(Color::Cyan),
            ),
        ]));
    }

    // Game time
    let elapsed = state.elapsed_time();
    let minutes = elapsed.as_secs() / 60;
    let seconds = elapsed.as_secs() % 60;
    lines.push(Line::from(vec![
        Span::styled("Time: ", Style::default().fg(Color::Gray)),
        Span::styled(
            format!("{:02}:{:02}", minutes, seconds),
            Style::default().fg(Color::White),
        ),
    ]));

    // Snake length
    lines.push(Line::from(vec![
        Span::styled("Length: ", Style::default().fg(Color::Gray)),
        Span::styled(
            format!("{}", state.snake.length()),
            Style::default().fg(Color::White),
        ),
    ]));

    lines.push(Line::from(""));
    lines.push(Line::from(""));

    // Options
    lines.push(Line::from(Span::styled(
        "Press ENTER to play again",
        Style::default().fg(Color::Green),
    )));
    lines.push(Line::from(Span::styled(
        "Press Q to quit",
        Style::default().fg(Color::Gray),
    )));

    let border_color = if is_new_high {
        Color::Yellow
    } else {
        Color::Red
    };

    let gameover = Paragraph::new(lines).alignment(Alignment::Center).block(
        Block::default()
            .borders(Borders::ALL)
            .border_style(Style::default().fg(border_color))
            .title(if is_new_high {
                " New Record! "
            } else {
                " Game Over "
            }),
    );

    frame.render_widget(gameover, area);
}
