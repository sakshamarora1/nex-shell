use crossterm::event::{KeyCode, KeyEvent};
use nex_shell_core::{Coordinates, NexEvent, Runtime};
use nex_shell_core::input::{Input, State};

pub struct InputState {
    pub state: State,
}

impl Input for InputState {
    fn new() -> Self {
        Self {
            state: State {
                content: vec![String::from("")],
                cursor: Coordinates { x: 0, y: 0 },
                title: "Input".to_string(),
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
        let input = self.state.content.join(" ");
        if key.code == KeyCode::Enter && !input.is_empty() {
            runtime.emit(NexEvent::Command(input));
            self.state.content = vec![String::from("")];
            self.state.cursor.x = 0;
            self.state.cursor.y = 0;
        }
    }
}

pub struct NotepadState {
    pub state: State,
}


impl Input for NotepadState {
    fn new() -> Self {
        Self {
            state: State {
                content: vec![String::from("")],
                cursor: Coordinates { x: 0, y: 0 },
                title: "Notepad".to_string(),
            },
        }
    }

    fn get_state(&self) -> &State {
        &self.state
    }

    fn get_mut_state(&mut self) -> &mut State {
        &mut self.state
    }

    fn custom_key_handler(&mut self, key: KeyEvent, _: &Runtime) {
        let state = self.get_mut_state();
        let content = &mut state.content;
        let cursor = &mut state.cursor;
        if key.code == KeyCode::Enter {
            cursor.y += 1;
            content.insert(cursor.y, String::from(""));
            cursor.x = 0;
        }
    }
}

// pub struct PopupState {
//     pub state: State,
// }

// impl Default for PopupState {
//     fn default() -> Self {
//         Self {
//             state: State {
//                 content: vec![String::from("")],
//                 cursor: Coordinates { x: 0, y: 0 },
//                 title: "Enter New Result Title".to_string(),
//             },
//         }
//     }
// }

// impl Input for PopupState {
//     fn new() -> Self {
//         Self::default()
//     }

//     fn get_state(&self) -> &State {
//         &self.state
//     }

//     fn get_mut_state(&mut self) -> &mut State {
//         &mut self.state
//     }

//     fn custom_key_handler(&mut self, key: KeyEvent, runtime: &Runtime) {
//         let state = self.get_mut_state();
//         let content = &mut state.content;
//         let cursor = &mut state.cursor;
//         if key.code == KeyCode::Enter {
//             cursor.y += 1;
//             content.insert(cursor.y, String::from(""));
//             cursor.x = 0;
//         }
//     }

//     fn render(&mut self, frame: &mut Frame, area: Rect, is_focused: bool) {
//         let vertical = Layout::vertical([Constraint::Percentage(25)]).flex(Flex::Center);
//         let horizontal = Layout::horizontal([Constraint::Percentage(50)]).flex(Flex::Center);
//         let [area] = vertical.areas(area);
//         let [area] = horizontal.areas(area);
//         frame.render_widget(Clear, area);
//     }
// }

// impl Renderable for PopupState {
//     fn render(&mut self, frame: &mut Frame, area: Rect, is_focused: bool) {
//         Input::render(self, frame, area, is_focused);
//     }

//     fn handle_key(&mut self, key: KeyEvent, runtime: &Runtime) {
//         Input::handle_key(self, key, runtime);
//     }
// }
