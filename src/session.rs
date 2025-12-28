use crate::state::FocusedLayout;
use crate::nexshell::Runtime;
use crossterm::event::{KeyEvent, KeyCode, KeyModifiers};
use crate::results::{Renderable, Results};
use crate::input::{Input, InputState, NotepadState};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SessionKind {
    Messages,
    Logs,
}

pub struct Session {
    pub title: String,
    // SessionKind: Messages, Logs, etc.
    pub kind: SessionKind,
    // Currently focused layout
    pub focused_layout: FocusedLayout,
    // Layout components
    pub results: Box<dyn Renderable>,
    pub notepad: Box<dyn Input>,
    pub input: Box<dyn Input>,
}

impl Default for Session {
    fn default() -> Self {
        Self {
            title: "Session 1".to_string(),
            kind: SessionKind::Logs, // TODO: Make this configurable
            focused_layout: FocusedLayout::Input, // Start with input focused
            results: Box::new(Results::default()),
            notepad: Box::new(NotepadState::new()),
            input: Box::new(InputState::new()),
        }
    }
}

impl Session {
    pub fn new(title: String) -> Self {
        Self {
            title,
            ..Session::default()
        }
    }

    // Delegate key events to the currently focused layout handler
    pub fn handle_key(&mut self, key: KeyEvent, runtime: &Runtime) {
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
}
