use nex_shell_core::{FocusedLayout, Runtime, NexEvent};
use nex_shell_core::session::{Adapter, Renderable};
use crossterm::event::{KeyEvent, KeyCode, KeyModifiers};
use crate::ai_chat::results::Results;
use nex_shell_core::input::{Input};
use crate::ai_chat::input::{InputState, NotepadState};

use chrono::Utc;
use ratatui::{Frame, prelude::{Constraint, Direction, Layout}, prelude::Rect};
use serde_json::json;
use reqwest::blocking::Client;
// use std::collections::HashMap;

pub fn query_ai(prompt: &str) -> reqwest::blocking::Response {
    let client = Client::new();

    let body = json!({
        "model": "gemma3:1b",
        "messages": [
            { "role": "user", "content": prompt }
        ],
        "stream": false
    });

    let res = client
        .post("http://localhost:11434/api/chat")
        .json(&body)
        .send()
        .unwrap();
    res
}

pub struct AiChat {
    // Currently focused layout
    pub focused_layout: FocusedLayout,
    // Layout components
    pub results: Results,
    pub notepad: NotepadState,
    pub input: InputState,
    // Render miscellaneous components
    // pub components: HashMap<String, Box<dyn Renderable>>,
}

impl Default for AiChat {
    fn default() -> Self {
        Self {
            focused_layout: FocusedLayout::Input,
            results: Results::default(),
            notepad: NotepadState::new(),
            input: InputState::new(),
            // components: HashMap::from([
            //     ("popup".to_string(), Box::new(PopupState::default()) as Box<dyn Renderable>),
            // ]),
        }
    }
}

impl Renderable for AiChat {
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
            FocusedLayout::Notepad => self.notepad.handle_key(key, runtime),
            FocusedLayout::Input => self.input.handle_key(key, runtime),
        }
    }

    fn render(&mut self, frame: &mut Frame, area: Rect, _: bool) {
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
        );
        self.input.render(
            frame,
            input_area,
            self.focused_layout == FocusedLayout::Input,
        );
    }
}

impl Adapter for AiChat {
    fn handle_event(&mut self, event: NexEvent, runtime: &Runtime) {
        let results = &mut self.results;
        match event {
            NexEvent::OutputLine(line) => {
                results.push(line);
            }
            NexEvent::Command(command) => {
                results.push(format!("You ({}): {}", Utc::now().time().format("%H:%M:%S").to_string(), command));
                runtime.emit(NexEvent::Execute(command));
            }
            NexEvent::Execute(command) => {
                let response = query_ai(&command);
                match response.json::<serde_json::Value>() {
                    Ok(response) => {
                        let text = response["message"]["content"].as_str();
                        results.push(format!("NexAI ({}): {}", Utc::now().time().format("%H:%M:%S").to_string(), text.unwrap_or("")));
                    }
                    Err(e) => {
                        results.push(format!("Error: {e}"));
                    }
                }
            }
            _ => (),
        }
    }
}
