use crossterm::event::{KeyCode, KeyEvent};
use ratatui::{
    Frame,
    prelude::{Position, Rect},
    style::{Color, Style},
    text::{Line, Text},
    widgets::{Block, Paragraph, Wrap},
};

use crate::nexevents::NexCommand;
use crate::nexshell::Runtime;
use crate::state::Coordinates;


pub struct InputState {
    pub content: Vec<String>,
    pub cursor: Coordinates,
}

pub trait Input {
    fn new() -> Self where Self: Sized {
        unimplemented!()
    }

    fn get_state(&mut self) -> &mut InputState;
    fn get_content(&self) -> &Vec<String>;
    fn get_cursor(&self) -> &Coordinates;

    fn handle_key(&mut self, key: KeyEvent, runtime: Option<&Runtime>) {
        let state = self.get_state();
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

    fn custom_key_handler(&mut self, key: KeyEvent, runtime: Option<&Runtime>);

    fn render(
        &self,
        frame: &mut Frame,
        area: Rect,
        is_focused: bool,
        title: &str,
    ) {
        let content = self.get_content();
        let cursor = self.get_cursor();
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
                area.x + cursor.x as u16 + 1,
                area.y + cursor.y as u16 + 1,
            ));
        }
    }
}

impl Input for InputState {
    fn new() -> Self {
        Self {
            content: vec![String::from("")],
            cursor: Coordinates { x: 0, y: 0 },
        }
    }

    fn get_state(&mut self) -> &mut Self {
        self
    }

    fn get_content(&self) -> &Vec<String> {
        &self.content
    }

    fn get_cursor(&self) -> &Coordinates {
        &self.cursor
    }

    fn custom_key_handler(&mut self, key: KeyEvent, runtime: Option<&Runtime>) {
        if key.code == KeyCode::Enter {
            runtime.unwrap().send_command(NexCommand::WriteLine(self.content.join(" ")));
            self.content = vec![String::from("")];
            self.cursor.x = 0;
            self.cursor.y = 0;
        }
    }
}

pub struct NotepadState {
    pub state: InputState,
}

impl Input for NotepadState {
    fn new() -> Self {
        Self {
            state: InputState::new(),
        }
    }

    fn get_state(&mut self) -> &mut InputState {
        &mut self.state
    }

    fn get_content(&self) -> &Vec<String> {
        &self.state.content
    }

    fn get_cursor(&self) -> &Coordinates {
        &self.state.cursor
    }

    fn custom_key_handler(&mut self, key: KeyEvent, runtime: Option<&Runtime>) {
        let state = self.get_state();
        let content = &mut state.content;
        let cursor = &mut state.cursor;
        if key.code == KeyCode::Enter {
            runtime.unwrap().send_command(NexCommand::WriteLine(content.join(" ")));
            cursor.y += 1;
            content.insert(cursor.y, String::from(""));
            cursor.x = 0;
        }
    }
}
