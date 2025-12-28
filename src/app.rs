use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};

use ratatui::{
    Frame,
    prelude::{Constraint, Direction, Layout},
    style::{Color, Style, Stylize},
    text::Line,
    widgets::{Block, Paragraph},
};

use crate::nexevents::NexEvent;
use crate::nexshell::Runtime;
use crate::session::Session;
use crate::state::FocusedLayout;

// The main application which holds the state and logic of the application.
pub struct App {
    // Is the application running?
    pub running: bool,
    // Sessions
    pub sessions: Vec<Session>,
    pub active_session_id: usize,
}

impl Default for App {
    fn default() -> Self {
        let session = Session::default();
        Self {
            running: true,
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

    pub fn get_total_sessions(&self) -> usize {
        self.sessions.len()
    }

    pub fn create_session(&mut self) {
        self.sessions.push(Session::new(format!(
            "Session {}",
            self.get_total_sessions() + 1
        )));
        self.active_session_id = self.get_total_sessions() - 1;
    }

    pub fn update(&mut self, event: NexEvent, runtime: &Runtime) {
        match event {
            NexEvent::Key(key) => {
                self.handle_crossterm_events(key, runtime);
            }
            NexEvent::OutputLine(line) => {
                // Create a new result based on the session kind and it should not be in the App
                // it should live in the Session, but for now we will just create a new result here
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
        self.sessions[self.active_session_id].handle_key(key, runtime);
    }

    // Handle navigation between layouts (global events)
    fn handle_global_navigation(&mut self, key: KeyEvent) -> bool {
        let total_sessions = self.get_total_sessions();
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
                }
                true
            }
            (KeyModifiers::SHIFT, KeyCode::Right) => {
                if self.active_session_id < total_sessions - 1 {
                    self.active_session_id += 1;
                }
                true
            }
            (KeyModifiers::CONTROL, KeyCode::Char('T') | KeyCode::Char('t')) => {
                // Create a new tab
                self.create_session();
                true
            }
            _ => false,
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
    let tab_titles = app
        .sessions
        .iter()
        .map(|session| Line::from(session.title.clone()))
        .collect::<Vec<_>>();
    let help_text = "Press `Tab` to switch focus, `Shift` + `<`/`>` to navigate tabs, `Esc` or `Ctrl-C` to quit.";

    let layout = Layout::new(
        Direction::Vertical,
        [
            Constraint::Length(2),
            Constraint::Length(3),
            Constraint::Fill(6),
            Constraint::Fill(1),
        ],
    );
    let [help_area, header_area, upper_area, input_area] = layout.areas(frame.area());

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
                .style(Style::default().bg(if app.active_session_id == i {
                    Color::Yellow
                } else {
                    Color::Gray
                })),
            *area,
        );
    }

    let output_layout = Layout::new(
        Direction::Horizontal,
        [Constraint::Fill(7), Constraint::Fill(3)],
    );
    let [results_area, notepad_area] = output_layout.areas(upper_area);

    let active_session = &app.sessions[app.active_session_id];
    // Render each layout with focus indication
    active_session.results.render(
        frame,
        results_area,
        active_session.focused_layout == FocusedLayout::Results,
    );
    active_session.notepad.render(
        frame,
        notepad_area,
        active_session.focused_layout == FocusedLayout::Notepad,
        "Notepad",
    );
    active_session.input.render(
        frame,
        input_area,
        active_session.focused_layout == FocusedLayout::Input,
        "Input",
    );
}
