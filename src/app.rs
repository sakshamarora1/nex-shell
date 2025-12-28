use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};

use ratatui::{
    Frame,
    prelude::{Constraint, Direction, Layout},
    style::{Color, Style, Stylize},
    text::Line,
    widgets::{Block, Paragraph},
};

use crate::nexevents::{NexCommand, NexEvent};
use crate::nexshell::Runtime;
use crate::render::{render_input, render_navigation, render_results};
use crate::state::{Coordinates, CursorState, NavigationState};

// Enum to represent which layout has focus
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FocusedLayout {
    Results,
    Notepad,
    Input,
    Navigation,
}

// The main application which holds the state and logic of the application.
#[derive(Debug)]
pub struct App {
    // Is the application running?
    pub running: bool,
    // Currently focused layout
    pub focused_layout: FocusedLayout,
    // Sessions
    pub sessions: Vec<Session>,
    pub active_session_id: usize,
}

#[derive(Debug)]
pub struct Session {
    // Layout components
    pub title: String,
    pub results: Vec<String>,
    pub notepad: Vec<String>,
    pub input: Vec<String>,
    pub tabs: Vec<String>,
    // Cursor and navigation positions
    pub cursors: CursorState,
    pub navigations: NavigationState,
}

impl Default for Session {
    fn default() -> Self {
        Self {
            title: "Session 1".to_string(),
            results: vec![],
            notepad: vec!["".to_string()],
            input: vec!["".to_string()],
            tabs: vec!["A".to_string(), "B".to_string(), "C".to_string()],
            cursors: CursorState {
                notepad: Coordinates { x: 0, y: 0 },
                input: Coordinates { x: 0, y: 0 },
            },
            navigations: NavigationState {
                results: 0,
                navigation: 0,
            },
        }
    }
}

impl Default for App {
    fn default() -> Self {
        let session = Session::default();
        Self {
            running: true,
            focused_layout: FocusedLayout::Input, // Start with input focused
            sessions: vec![session],
            active_session_id: 0,
        }
    }
}

impl App {
    // Construct a new instance of [`App`].
    pub fn new() -> Self {
        Self::default()
    }

    pub fn update(&mut self, event: NexEvent, runtime: &Runtime) {
        match event {
            NexEvent::Key(key) => {
                self.handle_crossterm_events(key, runtime);
            }
            NexEvent::OutputLine(line) => {
                self.sessions[self.active_session_id].results.push(line);
            }
            _ => {}
        }
    }

    // Reads the crossterm events and updates the state of [`App`].
    fn handle_crossterm_events(&mut self, key: KeyEvent, runtime: &Runtime) {
        // First, handle global navigation events
        if self.handle_global_navigation(key) {
            return;
        }
        // Then delegate to the focused layout
        self.handle_focused_layout_event(key, runtime);
    }

    // Handle navigation between layouts (global events)
    fn handle_global_navigation(&mut self, key: KeyEvent) -> bool {
        match (key.modifiers, key.code) {
            (_, KeyCode::Esc) => {
                self.quit();
                true
            }
            (KeyModifiers::CONTROL, KeyCode::Char('c') | KeyCode::Char('C')) => {
                self.quit();
                true
            }
            (KeyModifiers::SHIFT, KeyCode::Left) => {
                if self.active_session_id > 0 {
                    self.active_session_id -= 1;
                    self.sessions[self.active_session_id].results.push(format!("Switched from session: {}", self.active_session_id + 1));
                }
                true
            }
            (KeyModifiers::SHIFT, KeyCode::Right) => {
                if self.active_session_id < self.sessions.len() - 1 {
                    self.active_session_id += 1;
                    self.sessions[self.active_session_id].results.push(format!("Switched from session: {}", self.active_session_id - 1));
                }
                true
            }
            (KeyModifiers::CONTROL, KeyCode::Char('T') | KeyCode::Char('t')) => {
                // Create a new tab
                self.sessions.push(Session {
                    title: format!("Session {}", self.sessions.len()),
                    ..Session::default()
                });
                // TODO: Ctrl + R to rename tab
                self.active_session_id = self.sessions.len() - 1;
                true
            }
            (_, KeyCode::Tab) => {
                // Cycle through layouts
                self.focused_layout = match self.focused_layout {
                    FocusedLayout::Results => FocusedLayout::Notepad,
                    FocusedLayout::Notepad => FocusedLayout::Navigation,
                    FocusedLayout::Navigation => FocusedLayout::Input,
                    FocusedLayout::Input => FocusedLayout::Results,
                };
                true
            }
            _ => false,
        }
    }

    // Delegate key events to the currently focused layout handler
    fn handle_focused_layout_event(&mut self, key: KeyEvent, runtime: &Runtime) {
        match self.focused_layout {
            FocusedLayout::Results => self.handle_results_key(key, runtime),
            FocusedLayout::Notepad => self.handle_input_key(key, FocusedLayout::Notepad, runtime),
            FocusedLayout::Input => self.handle_input_key(key, FocusedLayout::Input, runtime),
            FocusedLayout::Navigation => self.handle_navigation_key(key, runtime),
        }
    }

    fn handle_results_key(&mut self, key: KeyEvent, runtime: &Runtime) {
        let active_session = &mut self.sessions[self.active_session_id];
        match (key.modifiers, key.code) {
            (KeyModifiers::NONE, KeyCode::Up) => {
                if active_session.navigations.results > 0 {
                    active_session.navigations.results -= 1;
                }
            }
            (KeyModifiers::NONE, KeyCode::Down) => {
                // Allow scrolling down if there are more logs than visible
                active_session.navigations.results += 1;
            }
            (KeyModifiers::SHIFT, KeyCode::Up) => {
                active_session.navigations.results = 0;
            }
            (KeyModifiers::SHIFT, KeyCode::Down) => {
                active_session.navigations.results = active_session.results.len() - 1;
            }
            (KeyModifiers::CONTROL, KeyCode::Char('D') | KeyCode::Char('d')) => {
                active_session.results = vec![];
                active_session.navigations.results = 0;
            }
            (KeyModifiers::CONTROL, KeyCode::Char('Z') | KeyCode::Char('z')) => {
                runtime.send_command(NexCommand::Kill);
            }
            _ => (), // Event not handled
        }
    }

    fn handle_input_key(&mut self, key: KeyEvent, layout: FocusedLayout, runtime: &Runtime) {
        let active_session = &mut self.sessions[self.active_session_id];
        let (cursor_idx, content) = match layout {
            FocusedLayout::Notepad => (
                &mut active_session.cursors.notepad,
                &mut active_session.notepad,
            ),
            FocusedLayout::Input => (&mut active_session.cursors.input, &mut active_session.input),
            FocusedLayout::Results => return,
            FocusedLayout::Navigation => return,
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
                    runtime.send_command(NexCommand::WriteLine(content.join(" ")));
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

    fn handle_navigation_key(&mut self, key: KeyEvent, runtime: &Runtime) {
        let active_session = &mut self.sessions[self.active_session_id];
        match (key.modifiers, key.code) {
            (_, KeyCode::Up) => {
                if active_session.navigations.navigation > 0 {
                    active_session.navigations.navigation -= 1;
                }
            }
            (_, KeyCode::Down) => {
                if active_session.navigations.navigation < active_session.tabs.len() - 1 {
                    active_session.navigations.navigation += 1;
                }
            }
            _ => {}
        }
    }

    // Set running to false to quit the application.
    fn quit(&mut self) {
        self.running = false;
    }
}

// Renders the user interface.
pub fn render(app: &App, frame: &mut Frame) {
    let title = Line::from(" Nex Shell ").bold().blue().centered();
    let tab_titles = app.sessions.iter().map(|session| Line::from(session.title.clone())).collect::<Vec<_>>();
    let help_text = "Press `Tab` to switch focus, `Shift` + `<`/`>` to navigate tabs, `Esc` or `Ctrl-C` to quit.";

    let layout = Layout::new(
        Direction::Vertical,
        [
            Constraint::Length(2),
            Constraint::Length(3),
            Constraint::Fill(2),
            Constraint::Fill(1),
        ],
    );
    let [help_area, header_area, upper_area, lower_area] = layout.areas(frame.area());

    frame.render_widget(
        Paragraph::new(help_text)
            .block(
                Block::bordered()
                    .border_type(ratatui::widgets::BorderType::Double)
                    .borders(ratatui::widgets::Borders::TOP)
                    .title(title)
                    .border_style(Style::default().fg(Color::Blue)),
            )
            .centered(),
        help_area,
    );

    let tabs_layout = Layout::new(
        Direction::Horizontal,
        (0..tab_titles.len())
            .map(|_| Constraint::Ratio(1, tab_titles.len() as u32))
            .collect::<Vec<_>>(),
    )
    .spacing(1)
    .vertical_margin(1);
    let tabs_area: Vec<ratatui::layout::Rect> = tabs_layout.split(header_area).to_vec();
    for (i, (area, tab_title)) in tabs_area.iter().zip(tab_titles.iter()).enumerate() {
        frame.render_widget(
            Block::default()
                .title(
                    Line::from(tab_title.clone())
                        .centered()
                        .style(Style::default().fg(Color::Black)),
                )
                .style(Style::default().bg(
                    if app.active_session_id == i {
                        Color::Yellow
                    } else {
                        Color::Gray
                    },
                )),
            *area,
        );
    }

    let output_layout = Layout::new(
        Direction::Horizontal,
        [Constraint::Percentage(70), Constraint::Percentage(30)],
    );
    let [results_area, notepad_area] = output_layout.areas(upper_area);
    let input_layout = Layout::new(
        Direction::Horizontal,
        [Constraint::Percentage(70), Constraint::Percentage(30)],
    );
    let [input_area, navigation_area] = input_layout.areas(lower_area);

    // Render each layout with focus indication
    render_results(
        frame,
        results_area,
        app.focused_layout == FocusedLayout::Results,
        &app.sessions[app.active_session_id].results,
        app.sessions[app.active_session_id].navigations.results,
    );
    render_input(
        frame,
        notepad_area,
        app.focused_layout == FocusedLayout::Notepad,
        "Notepad",
        &app.sessions[app.active_session_id].notepad,
        &app.sessions[app.active_session_id].cursors.notepad,
    );
    render_input(
        frame,
        input_area,
        app.focused_layout == FocusedLayout::Input,
        "Input",
        &app.sessions[app.active_session_id].input,
        &app.sessions[app.active_session_id].cursors.input,
    );
    render_navigation(
        frame,
        navigation_area,
        app.focused_layout == FocusedLayout::Navigation,
        "Navigation",
        &app.sessions[app.active_session_id].tabs,
        &app.sessions[app.active_session_id].navigations.navigation,
    );
}
