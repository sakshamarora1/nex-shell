use ratatui::{
    Frame,
    prelude::Rect,
    style::{Color, Modifier, Style},
    widgets::{Block, HighlightSpacing, List, ListItem, ListState, StatefulWidget},
};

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
