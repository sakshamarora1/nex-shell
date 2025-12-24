use crossterm::event::{KeyCode, KeyEvent};
use ratatui::{
    Frame,
    style::{Color, Style},
    text::{Line, Text},
    widgets::{Block, Paragraph},
    prelude::{Position, Rect},
};

// Results layout - handles log display and scrolling
#[derive(Debug, Default)]
pub struct ResultsLayout {
    logs: Vec<String>,
    scroll_offset: usize,
}

impl ResultsLayout {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn update_logs(&mut self, logs: Vec<String>) {
        self.logs = logs;
    }

    pub fn handle_key_event(&mut self, key: KeyEvent) -> bool {
        match key.code {
            KeyCode::Up => {
                if self.scroll_offset > 0 {
                    self.scroll_offset -= 1;
                }
                true
            }
            KeyCode::Down => {
                // Allow scrolling down if there are more logs than visible
                self.scroll_offset += 1;
                true
            }
            KeyCode::PageUp => {
                self.scroll_offset = self.scroll_offset.saturating_sub(10);
                true
            }
            KeyCode::PageDown => {
                self.scroll_offset += 10;
                true
            }
            KeyCode::Home => {
                self.scroll_offset = 0;
                true
            }
            _ => false, // Event not handled
        }
    }

    pub fn render(&self, frame: &mut Frame, area: Rect, is_focused: bool) {
        let border_style = if is_focused {
            Style::default().fg(Color::Yellow)
        } else {
            Style::default().fg(Color::White)
        };
        
        let title = "Results";

        // Apply scroll offset to logs
        let visible_logs: Vec<String> = self.logs
            .iter()
            .skip(self.scroll_offset)
            .take(area.height as usize - 2) // -2 for border
            .cloned()
            .collect();

        frame.render_widget(
            Paragraph::new(visible_logs.join("\n"))
                .block(Block::bordered().title(title).border_style(border_style)),
            area
        );
    }
}

// Notepad layout - handles text editing
#[derive(Debug, Default)]
pub struct NotepadLayout {
    content: String,
    cursor_idx: usize,
}

impl NotepadLayout {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn handle_key_event(&mut self, key: KeyEvent) -> bool {
        match (key.modifiers, key.code) {
            (_, KeyCode::Char(c)) => {
                if self.cursor_idx == self.content.len() {
                    self.content.push(c);
                } else {
                    self.content.insert(self.cursor_idx, c);
                }
                self.cursor_idx += 1;
                true
            }
            (_, KeyCode::Backspace) => {
                if self.cursor_idx > 0 {
                    self.content.remove(self.cursor_idx - 1);
                    self.cursor_idx -= 1;
                }
                true
            }
            (_, KeyCode::Left) => {
                if self.cursor_idx > 0 {
                    self.cursor_idx -= 1;
                }
                true
            }
            (_, KeyCode::Right) => {
                if self.cursor_idx < self.content.len() {
                    self.cursor_idx += 1;
                }
                true
            }
            (_, KeyCode::Enter) => {
                self.content.insert(self.cursor_idx, '\n');
                self.cursor_idx += 1;
                true
            }
            _ => false,
        }
    }

    pub fn render(&self, frame: &mut Frame, area: Rect, is_focused: bool) {
        let border_style = if is_focused {
            Style::default().fg(Color::Yellow)
        } else {
            Style::default().fg(Color::White)
        };

        let title = "Notepad";

        frame.render_widget(
            Paragraph::new(Text::from(Line::from(self.content.clone())))
                .block(Block::bordered().title(title).border_style(border_style)),
            area
        );

        if is_focused {
            // Calculate cursor position
            let lines: Vec<&str> = self.content[..self.cursor_idx.min(self.content.len())]
                .lines()
                .collect();
            let line = lines.len().saturating_sub(1);
            let col = if line < lines.len() {
                lines[line].len()
            } else {
                0
            };
            frame.set_cursor_position(Position::new(
                area.x + col as u16 + 1,
                area.y + line as u16 + 1,
            ));
        }
    }
}

// Input layout - handles command input
#[derive(Debug, Default)]
pub struct InputLayout {
    text: String,
    cursor_idx: usize,
}

impl InputLayout {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn handle_key_event(&mut self, key: KeyEvent) -> bool {
        match (key.modifiers, key.code) {
            (_, KeyCode::Char(c)) => {
                if self.cursor_idx == self.text.len() {
                    self.text.push(c);
                } else {
                    self.text.insert(self.cursor_idx, c);
                }
                self.cursor_idx += 1;
                true
            }
            (_, KeyCode::Backspace) => {
                if self.cursor_idx > 0 {
                    self.text.remove(self.cursor_idx - 1);
                    self.cursor_idx -= 1;
                }
                true
            }
            (_, KeyCode::Left) => {
                if self.cursor_idx > 0 {
                    self.cursor_idx -= 1;
                }
                true
            }
            (_, KeyCode::Right) => {
                if self.cursor_idx < self.text.len() {
                    self.cursor_idx += 1;
                }
                true
            }
            (_, KeyCode::Enter) => {
                // Handle command execution here
                // For now, just clear the input
                self.text.clear();
                self.cursor_idx = 0;
                true
            }
            _ => false,
        }
    }

    pub fn render(&self, frame: &mut Frame, area: Rect, is_focused: bool) {
        let border_style = if is_focused {
            Style::default().fg(Color::Yellow)
        } else {
            Style::default().fg(Color::White)
        };

        let title = "Input";

        frame.render_widget(
            Paragraph::new(Text::from(Line::from(self.text.clone())))
                .block(Block::bordered().title(title).border_style(border_style)),
            area
        );

        if is_focused {
            frame.set_cursor_position(Position::new(
                area.x + self.cursor_idx as u16 + 1,
                area.y + 1,
            ));
        }
    }
}
