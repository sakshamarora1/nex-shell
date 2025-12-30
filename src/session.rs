use crate::state::FocusedLayout;
use crate::nexshell::Runtime;
use crossterm::event::{KeyEvent, KeyCode, KeyModifiers};
use crate::results::{Renderable, Results};
use crate::input::{Input, InputState, NotepadState};
use crate::nexevents::NexEvent;

use chrono::Utc;

use crate::example::query_ai;

use ratatui::{
    Frame,
    prelude::{Constraint, Direction, Layout},
    prelude::Rect,
};

pub struct Session {
    pub title: String,
    pub ui: Box<dyn Adapter>,
}

pub trait Adapter {
    fn handle_key(&mut self, event: KeyEvent, runtime: &Runtime);
    fn render(&self, frame: &mut Frame, area: Rect);
    fn handle_event(&mut self, event: NexEvent, runtime: &Runtime);
}

// TODO: Move to a separate module
pub struct AiChat {
    // Currently focused layout
    pub focused_layout: FocusedLayout,
    // Layout components
    pub results: Box<dyn Renderable>,
    pub notepad: Box<dyn Input>,
    pub input: Box<dyn Input>,
}

impl Default for AiChat {
    fn default() -> Self {
        Self {
            focused_layout: FocusedLayout::Input,
            results: Box::new(Results::default()),
            notepad: Box::new(NotepadState::new()),
            input: Box::new(InputState::new()),
        }
    }
}

impl Adapter for AiChat {
    // Delegate key events to the currently focused layout handler
    fn handle_key(&mut self, key: KeyEvent, runtime: &Runtime) {
        match (key.modifiers, key.code) {
            (_, KeyCode::Tab) => {
                self.focused_layout = match self.focused_layout {
                    FocusedLayout::Results => FocusedLayout::Notepad,
                    FocusedLayout::Notepad => FocusedLayout::Input,
                    FocusedLayout::Input => FocusedLayout::Results,
                };
            }
            (KeyModifiers::CONTROL, KeyCode::Char('R') | KeyCode::Char('r')) => {
                // TODO: Rename tab popup
                // self.rename_tab();
            }
            _ => (),
        }
        match self.focused_layout {
            FocusedLayout::Results => self.results.handle_key(key, runtime),
            FocusedLayout::Notepad => self.notepad.handle_key(key, Some(runtime)),
            FocusedLayout::Input => self.input.handle_key(key, Some(runtime)),
        }
    }

    fn render(&self, frame: &mut Frame, area: Rect) {
        let layout = Layout::new(
            Direction::Vertical,
            [
                Constraint::Fill(6),
                Constraint::Fill(1),
            ],
        );
        let [upper_area, input_area] = layout.areas(area);
    
        let output_layout = Layout::new(
            Direction::Horizontal,
            [Constraint::Fill(7), Constraint::Fill(3)],
        );
        let [results_area, notepad_area] = output_layout.areas(upper_area);
    
        // Render each layout with focus indication
        self.results.render(
            frame,
            results_area,
            self.focused_layout == FocusedLayout::Results,
        );
        self.notepad.render(
            frame,
            notepad_area,
            self.focused_layout == FocusedLayout::Notepad,
            "Notepad",
        );
        self.input.render(
            frame,
            input_area,
            self.focused_layout == FocusedLayout::Input,
            "Input",
        );
    }

    fn handle_event(&mut self, event: NexEvent, runtime: &Runtime) {
        match event {
            NexEvent::OutputLine(line) => {
                self.results.push(line);
            }
            NexEvent::Command(command) => {
                self.results.push(format!("You ({}): {}", Utc::now().time().format("%H:%M:%S").to_string(), command));
                runtime.emit(NexEvent::Execute(command));
            }
            NexEvent::Execute(command) => {
                let response = query_ai(&command);
                match response.json::<serde_json::Value>() {
                    Ok(response) => {
                        let text = response["message"]["content"].as_str();
                        self.results.push(format!("NexAI ({}): {}", Utc::now().time().format("%H:%M:%S").to_string(), text.unwrap_or("")));
                    }
                    Err(e) => {
                        self.results.push(format!("Error: {e}"));
                    }
                }
            }
            _ => (),
        }
    }
}
