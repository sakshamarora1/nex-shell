use ratatui::{
    Frame,
    prelude::{Position, Rect},
    style::{Color, Style},
    text::{Line, Text},
    widgets::{Block, Paragraph, Wrap},
};

use crate::state::Coordinates;

pub fn render_input(
    frame: &mut Frame,
    area: Rect,
    is_focused: bool,
    title: &str,
    content: &Vec<String>,
    cursor_idx: &Coordinates,
) {
    let border_style = if is_focused {
        Style::default().fg(Color::Yellow)
    } else {
        Style::default().fg(Color::White)
    };

    frame.render_widget(
        Paragraph::new(Text::from(
            content
                .iter()
                .map(|line| Line::from(line.clone()))
                .collect::<Vec<Line>>(),
        ))
        .wrap(Wrap { trim: false })
        .block(Block::bordered().title(title).border_style(border_style)),
        area,
    );

    if is_focused {
        frame.set_cursor_position(Position::new(
            area.x + cursor_idx.x as u16 + 1,
            area.y + cursor_idx.y as u16 + 1,
        ));
    }
}

pub fn render_results(
    frame: &mut Frame,
    area: Rect,
    is_focused: bool,
    content: &Vec<String>,
    scroll_offset: usize,
) {
    let border_style = if is_focused {
        Style::default().fg(Color::Yellow)
    } else {
        Style::default().fg(Color::White)
    };

    let title = "Results";

    // Apply scroll offset to logs
    let visible_logs: Vec<String> = content
        .iter()
        .skip(scroll_offset)
        .take(area.height as usize - 2) // -2 for border
        .cloned()
        .collect();

    frame.render_widget(
        Paragraph::new(visible_logs.join("\n"))
            .wrap(Wrap { trim: false })
            .block(Block::bordered().title(title).border_style(border_style)),
        area,
    );
}
