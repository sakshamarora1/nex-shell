use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};
use ratatui::{
    Frame,
    prelude::Rect,
    style::{Color, Style},
    text::{Line},
    widgets::{Block, Paragraph, Wrap},
};

use crate::nexevents::NexCommand;
use crate::nexshell::Runtime;

pub struct ResultState {
    pub lines: Vec<String>,
    pub scroll_offset: usize,
    pub title: String,
}

impl ResultState {
    pub fn new(title: String) -> Self {
        Self {
            lines: vec![],
            scroll_offset: 0,
            title,
        }
    }
}

pub trait Renderable {
    fn render(&self, frame: &mut Frame, area: Rect, is_focused: bool);
    fn handle_key(&mut self, key: KeyEvent, runtime: &Runtime);
    fn push(&mut self, result: String);
}

pub struct Results {
    pub results: Vec<ResultState>,
    pub navigation: usize,
}

impl Default for Results {
    fn default() -> Self {
        Self {
            results: vec![ResultState {
                lines: vec![],
                scroll_offset: 0,
                title: "Logs".to_string(),
            }],
            navigation: 0,
        }
    }
}

impl Renderable for Results {
    fn render(&self, frame: &mut Frame, area: Rect, is_focused: bool) {
        let result = &self.results[self.navigation];
        let border_style = if is_focused {
            Style::default().fg(Color::Yellow)
        } else {
            Style::default().fg(Color::White)
        };

        // Apply scroll offset to logs
        let visible_logs: Vec<String> = result
            .lines
            .iter()
            .skip(result.scroll_offset)
            .take(area.height as usize - 2) // -2 for border
            .cloned()
            .collect();

        frame.render_widget(
            Paragraph::new(visible_logs.join("\n"))
                .wrap(Wrap { trim: false })
                .block(
                    Block::bordered()
                    .title(Line::from(result.title.clone()))
                    .border_style(border_style)
                ),
            area,
        );
    }

    fn handle_key(&mut self, key: KeyEvent, runtime: &Runtime) {
        let result = &mut self.results[self.navigation];
        match (key.modifiers, key.code) {
            (KeyModifiers::NONE, KeyCode::Up) => {
                if result.scroll_offset > 0 {
                    result.scroll_offset -= 1;
                }
            }
            (KeyModifiers::NONE, KeyCode::Down) => {
                // Allow scrolling down if there are more logs than visible
                result.scroll_offset += 1;
            }
            (KeyModifiers::SHIFT, KeyCode::Up) => {
                result.scroll_offset = 0;
            }
            (KeyModifiers::SHIFT, KeyCode::Down) => {
                result.scroll_offset = result.lines.len() - 1;
            }
            (KeyModifiers::CONTROL, KeyCode::Right) => {
                if self.navigation < self.results.len() - 1 {
                    self.navigation += 1;
                }
            }
            (KeyModifiers::CONTROL, KeyCode::Left) => {
                if self.navigation > 0 {
                    self.navigation -= 1;
                }
            }
            (KeyModifiers::CONTROL, KeyCode::Char('D') | KeyCode::Char('d')) => {
                self.clear();
            }
            (KeyModifiers::CONTROL, KeyCode::Char('Z') | KeyCode::Char('z')) => {
                self.stop(runtime);
            }
            // Handle Ctrl + <number> navigation
            (KeyModifiers::CONTROL, KeyCode::Char(c)) if c.is_ascii_digit() => {
                let idx = c.to_digit(10).unwrap() as usize;
                if idx > 0 && idx <= self.results.len() {
                    self.navigation = idx - 1;
                }
            }
            _ => (), // Event not handled
        }
    }

    fn push(&mut self, result: String) {
        self.results[self.navigation].lines.push(result);
    }
}

impl Results {
    pub fn clear(&mut self) {
        self.results[self.navigation].lines = vec![];
        self.results[self.navigation].scroll_offset = 0;
    }

    fn stop(&mut self, runtime: &Runtime) {
        runtime.send_command(NexCommand::Kill);
    }
}
