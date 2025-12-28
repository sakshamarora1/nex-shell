use ratatui::{
    Frame,
    prelude::{Position, Rect},
    style::{Color, Modifier, Style},
    text::{Line, Text},
    widgets::{Block, HighlightSpacing, List, ListItem, ListState, Paragraph, StatefulWidget, Wrap},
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

pub fn render_navigation(
    frame: &mut Frame,
    area: Rect,
    is_focused: bool,
    title: &str,
    options: &Vec<String>,
    selected: &usize,
) {
    let border_style = if is_focused {
        Style::default().fg(Color::Yellow)
    } else {
        Style::default().fg(Color::White)
    };

    // Create ListItems from the options
    let items: Vec<ListItem> = options
        .iter()
        .map(|option| ListItem::new(option.clone()))
        .collect();

    // Create a List widget
    let list = List::new(items)
        .block(Block::bordered().title(title).border_style(border_style))
        .highlight_style(
            Style::default()
                .bg(Color::Green)
                .fg(Color::Black)
                .add_modifier(Modifier::BOLD),
        )
        .highlight_symbol("> ")
        .highlight_spacing(HighlightSpacing::Always);

    // Create a temporary ListState with the selected index
    let mut state = ListState::default();
    if !options.is_empty() && *selected < options.len() {
        state.select(Some(*selected));
    }

    // Render using StatefulWidget
    StatefulWidget::render(list, area, frame.buffer_mut(), &mut state);
}
