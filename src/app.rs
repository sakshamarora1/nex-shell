use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};

use ratatui::{
    Frame,
    prelude::{Constraint, Direction, Layout, Margin},
    style::{Color, Style, Stylize},
    text::Line,
    widgets::{Block, Paragraph},
};

use crate::nix_events::{NixCommand, NixEvent};
use crate::render::{render_input, render_results};
use crate::state::{Coordinates, CursorState, ScrollState};
use std::sync::mpsc::Sender;

// Enum to represent which layout has focus
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FocusedLayout {
    Results,
    Notepad,
    Input,
}

// The main application which holds the state and logic of the application.
#[derive(Debug)]
pub struct App {
    // Is the application running?
    pub running: bool,
    // Currently focused layout
    pub focused_layout: FocusedLayout,
    // Layout components
    pub results: Vec<String>,
    pub notepad: Vec<String>,
    pub input: Vec<String>,
    // Cursor positions
    pub cursors: CursorState,
    pub scrolls: ScrollState,
    // Exit process flag
    pub nix_command_tx: Option<Sender<NixCommand>>,
}

impl Default for App {
    fn default() -> Self {
        Self {
            running: true,
            focused_layout: FocusedLayout::Input, // Start with input focused
            results: vec![],
            notepad: vec!["".to_string()],
            input: vec!["".to_string()],
            cursors: CursorState {
                notepad: Coordinates { x: 0, y: 0 },
                input: Coordinates { x: 0, y: 0 },
            },
            scrolls: ScrollState { results: 0 },
            nix_command_tx: Option::<Sender<NixCommand>>::None,
        }
    }
}

impl App {
    // Construct a new instance of [`App`].
    pub fn new() -> Self {
        Self::default()
    }

    pub fn update(&mut self, event: NixEvent, command: Sender<NixCommand>) {
        match event {
            NixEvent::Key(key) => {
                self.handle_crossterm_events(key);
                self.nix_command_tx = Some(command);
            }
            NixEvent::OutputLine(line) => {
                self.results.push(line);
            }
            _ => {}
        }
    }

    // Reads the crossterm events and updates the state of [`App`].
    fn handle_crossterm_events(&mut self, key: KeyEvent) {
        // First, handle global navigation events
        if self.handle_navigation(key) {
            return;
        }
        // Then delegate to the focused layout
        self.handle_focused_layout_event(key);
    }

    // Handle navigation between layouts (global events)
    fn handle_navigation(&mut self, key: KeyEvent) -> bool {
        match (key.modifiers, key.code) {
            (_, KeyCode::Esc) => {
                self.quit();
                true
            }
            (KeyModifiers::CONTROL, KeyCode::Char('c') | KeyCode::Char('C')) => {
                self.quit();
                true
            }
            (_, KeyCode::Tab) => {
                // Cycle through layouts
                self.focused_layout = match self.focused_layout {
                    FocusedLayout::Results => FocusedLayout::Notepad,
                    FocusedLayout::Notepad => FocusedLayout::Input,
                    FocusedLayout::Input => FocusedLayout::Results,
                };
                true
            }
            _ => false,
        }
    }

    // Delegate key events to the currently focused layout handler
    fn handle_focused_layout_event(&mut self, key: KeyEvent) {
        match self.focused_layout {
            FocusedLayout::Results => self.handle_results_key(key),
            FocusedLayout::Notepad => self.handle_input_key(key, FocusedLayout::Notepad),
            FocusedLayout::Input => self.handle_input_key(key, FocusedLayout::Input),
        }
    }

    fn handle_results_key(&mut self, key: KeyEvent) {
        match (key.modifiers, key.code) {
            (KeyModifiers::NONE, KeyCode::Up) => {
                if self.scrolls.results > 0 {
                    self.scrolls.results -= 1;
                }
            }
            (KeyModifiers::NONE, KeyCode::Down) => {
                // Allow scrolling down if there are more logs than visible
                self.scrolls.results += 1;
            }
            (KeyModifiers::SHIFT, KeyCode::Up) => {
                self.scrolls.results = 0;
            }
            (KeyModifiers::SHIFT, KeyCode::Down) => {
                self.scrolls.results = self.results.len() - 1;
            }
            (KeyModifiers::CONTROL, KeyCode::Char('D') | KeyCode::Char('d')) => {
                self.results = vec![];
                self.scrolls.results = 0;
            }
            (KeyModifiers::CONTROL, KeyCode::Char('Z') | KeyCode::Char('z')) => {
                self.nix_command_tx
                    .as_ref()
                    .unwrap()
                    .send(NixCommand::Kill)
                    .ok();
            }
            _ => (), // Event not handled
        }
    }

    fn handle_input_key(&mut self, key: KeyEvent, layout: FocusedLayout) {
        let (cursor_idx, content) = match layout {
            FocusedLayout::Notepad => (&mut self.cursors.notepad, &mut self.notepad),
            FocusedLayout::Input => (&mut self.cursors.input, &mut self.input),
            FocusedLayout::Results => return,
        };
        match (key.modifiers, key.code) {
            (_, KeyCode::Char(c)) => {
                if cursor_idx.x == content[cursor_idx.y].len() {
                    content[cursor_idx.y].push(c);
                } else {
                    content[cursor_idx.y].insert(cursor_idx.x, c);
                }
                cursor_idx.x += 1;
            }
            (_, KeyCode::Backspace) => {
                if cursor_idx.x > 0 {
                    content[cursor_idx.y].remove(cursor_idx.x - 1);
                    cursor_idx.x -= 1;
                } else if cursor_idx.y > 0 {
                    cursor_idx.y -= 1;
                    content.remove(cursor_idx.y);
                    cursor_idx.x = content[cursor_idx.y].len();
                }
            }
            (_, KeyCode::Enter) => {
                if layout == FocusedLayout::Input {
                    self.nix_command_tx
                        .as_ref()
                        .unwrap()
                        .send(NixCommand::WriteLine(content.join(" ")))
                        .ok();
                    *content = vec![String::from("")];
                    cursor_idx.x = 0;
                    cursor_idx.y = 0;
                } else {
                    cursor_idx.y += 1;
                    content.insert(cursor_idx.y, String::from(""));
                    cursor_idx.x = 0;
                }
            }
            (_, KeyCode::Left) => {
                if cursor_idx.x > 0 {
                    cursor_idx.x -= 1;
                }
            }
            (_, KeyCode::Right) => {
                if cursor_idx.x < content[cursor_idx.y].len() {
                    cursor_idx.x += 1;
                }
            }
            (_, KeyCode::Up) => {
                if cursor_idx.y > 0 {
                    cursor_idx.y -= 1;
                }
                cursor_idx.x = cursor_idx.x.min(content[cursor_idx.y].len());
            }
            (_, KeyCode::Down) => {
                if cursor_idx.y < content.len() - 1 {
                    cursor_idx.y += 1;
                }
                cursor_idx.x = cursor_idx.x.min(content[cursor_idx.y].len());
            }
            _ => (),
        }
    }

    // Set running to false to quit the application.
    fn quit(&mut self) {
        self.running = false;
    }
}

// Renders the user interface.
pub fn render(app: &App, frame: &mut Frame) {
    let title = Line::from("Nex Shell").bold().blue().centered();
    let help_text = "Press `Tab` to switch focus, `Esc` or `Ctrl-C` to quit.";
    frame.render_widget(
        Paragraph::new(help_text)
            .block(
                Block::bordered()
                    .title(title)
                    .border_style(Style::default().fg(Color::Blue)),
            )
            .centered(),
        frame.area(),
    );

    let layout = Layout::new(
        Direction::Vertical,
        [
            Constraint::Percentage(5),
            Constraint::Percentage(75),
            Constraint::Percentage(20),
        ],
    );
    let [_, output_area, input_area] = layout.areas(frame.area().inner(Margin::new(2, 1)));

    let output_layout = Layout::new(
        Direction::Horizontal,
        [Constraint::Percentage(70), Constraint::Percentage(30)],
    );
    let [results_area, notepad_area] = output_layout.areas(output_area);

    // Render each layout with focus indication
    render_results(
        frame,
        results_area,
        app.focused_layout == FocusedLayout::Results,
        &app.results,
        app.scrolls.results,
    );
    render_input(
        frame,
        notepad_area,
        app.focused_layout == FocusedLayout::Notepad,
        "Notepad",
        &app.notepad,
        &app.cursors.notepad,
    );
    render_input(
        frame,
        input_area,
        app.focused_layout == FocusedLayout::Input,
        "Input",
        &app.input,
        &app.cursors.input,
    );
}
