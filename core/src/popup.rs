use ratatui::prelude::Rect;
use ratatui::Frame;
use ratatui::layout::{Constraint, Flex, Layout};
use ratatui::widgets::Clear;
use crossterm::event::{KeyCode, KeyEvent};
use crate::{Coordinates, NexEvent, Runtime};
use crate::nexevents::PopupType;
use crate::input::{Input, State};
use ratatui::widgets::Paragraph;
use ratatui::text::Text;
use ratatui::widgets::Block;
use ratatui::style::Style;
use ratatui::style::Color;

pub struct Popup {
    pub active: bool,
    pub popup_type: PopupType,
    pub state: State,
}

impl Input for Popup {
    fn new() -> Self {
        Self {
            active: false,
            popup_type: PopupType::NewSession,
            state: State {
                content: vec![String::from("")],
                cursor: Coordinates { x: 0, y: 0 },
                title: "New Session Name : ".to_string(),
            },
        }
    }

    fn get_state(&self) -> &State {
        &self.state
    }

    fn get_mut_state(&mut self) -> &mut State {
        &mut self.state
    }

    fn custom_key_handler(&mut self, key: KeyEvent, runtime: &Runtime) {
        match key.code {
            KeyCode::Enter => {
                let input = self.state.content.join(" ");
                if !input.is_empty() {
                    runtime.emit(NexEvent::ClosePopup);
                    match &self.popup_type {
                        PopupType::NewSession => {
                            runtime.emit(NexEvent::CreateSession(input));
                        }
                        PopupType::RenameSession(_) => {
                            runtime.emit(NexEvent::RenameSession(input));
                        }
                    }
                }
            }
            KeyCode::Esc => {
                runtime.emit(NexEvent::ClosePopup);
            }
            _ => (),
        }
    }

    fn render(&mut self, frame: &mut Frame, area: Rect, _: bool) {
        if !self.active {
            return;
        }
        let vertical = Layout::vertical([Constraint::Length(5)]).flex(Flex::Center);
        let horizontal = Layout::horizontal([Constraint::Length(30)]).flex(Flex::Center);
        let [area] = vertical.areas(area);
        let [area] = horizontal.areas(area);
        frame.render_widget(Clear, area);
        frame.render_widget(
            Paragraph::new(Text::from(self.state.content.join("\n")))
                .block(
                    Block::bordered()
                        .border_type(ratatui::widgets::BorderType::Rounded)
                        .borders(ratatui::widgets::Borders::ALL)
                        .title(self.state.title.clone())
                        .border_style(Style::default().fg(Color::Blue)),
                )
                .wrap(ratatui::widgets::Wrap { trim: false }),
            area,
        );
    }
}

impl Popup {
    pub fn handle_event(&mut self, event: NexEvent, _: &Runtime) {
        match event {
            NexEvent::RenderPopup(PopupType::NewSession) => {
                self.state = State {
                    content: vec![String::from("")],
                    cursor: Coordinates { x: 0, y: 0 },
                    title: "New Session Name : ".to_string(),
                };
                self.popup_type = PopupType::NewSession;
            }
            NexEvent::RenderPopup(PopupType::RenameSession(title)) => {
                self.state = State {
                    content: vec![String::from(title.clone())],
                    cursor: Coordinates { x: title.clone().len(), y: 0 },
                    title: "Rename Session Name : ".to_string(),
                };
                self.popup_type = PopupType::RenameSession(title);
            }
            NexEvent::ClosePopup => {
                self.active = false;
            }
            _ => (),
        }
    }
}
