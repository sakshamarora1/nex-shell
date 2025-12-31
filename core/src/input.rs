use crossterm::event::{KeyCode, KeyEvent};
use crate::{Coordinates, Runtime};
use ratatui::{
    Frame,
    prelude::{Position, Rect},
    style::{Color, Style},
    text::{Line, Text},
    widgets::{Block, Paragraph, Wrap},
};

pub struct State {
    pub content: Vec<String>,
    pub cursor: Coordinates,
    pub title: String,
}

pub trait Input {
    fn new() -> Self;
    fn get_state(&self) -> &State;
    fn get_mut_state(&mut self) -> &mut State;
    fn custom_key_handler(&mut self, key: KeyEvent, runtime: &Runtime);

    fn handle_key(&mut self, key: KeyEvent, runtime: &Runtime) {
        let state = self.get_mut_state();
        let content = &mut state.content;
        let cursor = &mut state.cursor;
        match (key.modifiers, key.code) {
            (_, KeyCode::Char(c)) => {
                if cursor.x == content[cursor.y].len() {
                    content[cursor.y].push(c);
                } else {
                    content[cursor.y].insert(cursor.x, c);
                }
                cursor.x += 1;
            }
            (_, KeyCode::Backspace) => {
                if cursor.x > 0 {
                    content[cursor.y].remove(cursor.x - 1);
                    cursor.x -= 1;
                } else if cursor.y > 0 {
                    cursor.y -= 1;
                    content.remove(cursor.y);
                    cursor.x = content[cursor.y].len();
                }
            }
            (_, KeyCode::Left) => {
                if cursor.x > 0 {
                    cursor.x -= 1;
                }
            }
            (_, KeyCode::Right) => {
                if cursor.x < content[cursor.y].len() {
                    cursor.x += 1;
                }
            }
            (_, KeyCode::Up) => {
                if cursor.y > 0 {
                    cursor.y -= 1;
                }
                cursor.x = cursor.x.min(content[cursor.y].len());
            }
            (_, KeyCode::Down) => {
                if cursor.y < content.len() - 1 {
                    cursor.y += 1;
                }
                cursor.x = cursor.x.min(content[cursor.y].len());
            }
            _ => (),
        }
        self.custom_key_handler(key, runtime);
    }

    fn render(&mut self, frame: &mut Frame, area: Rect, is_focused: bool) {
        let state = self.get_mut_state();
        let content = &mut state.content;
        let cursor = &mut state.cursor;
        let title = state.title.clone();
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
            .block(
                Block::bordered()
                    .title(title.clone())
                    .border_style(border_style),
            ),
            area,
        );

        if is_focused {
            frame.set_cursor_position(Position::new(
                area.x + cursor.x as u16 + 1,
                area.y + cursor.y as u16 + 1,
            ));
        }
    }
}
