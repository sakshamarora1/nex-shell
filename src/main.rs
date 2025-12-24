use crossterm::event::{self, Event, KeyCode, KeyEvent, KeyEventKind, KeyModifiers};
use ratatui::{
    DefaultTerminal, Frame,
    style::{Color, Style, Stylize},
    text::Line,
    widgets::{Block, Paragraph},
    prelude::{Margin, Constraint, Layout, Direction},
};
use std::thread::{sleep, spawn};
use std::time::Duration;
use chrono::Utc;
use std::sync::{Arc, Mutex};

mod layouts;
use layouts::{ResultsLayout, NotepadLayout, InputLayout};

fn main() -> color_eyre::Result<()> {
    color_eyre::install()?;
    let terminal = ratatui::init();

    // Create an Arc<Mutex<Vec<String>>> for shared logs
    let logs = Arc::new(Mutex::new(Vec::<String>::new()));

    // Clone the Arc for the thread
    let logs_thread = Arc::clone(&logs);

    // Spawn the logging thread, fake output to the logs every 3 seconds
    let _handle = spawn(move || {
        loop {
            // Lock the mutex and push a new log entry
            if let Ok(mut logs_locked) = logs_thread.lock() {
                logs_locked.push("Fake output at ".to_string() + &Utc::now().to_string());
            }
            sleep(Duration::from_secs(1));
        }
    });

    // Pass logs Arc or otherwise integrate as desired:
    let result = App::new().run(terminal, logs);
    ratatui::restore();
    result
}

// Enum to represent which layout has focus
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum FocusedLayoutEnum {
    Results,
    Notepad,
    Input,
}

/// The main application which holds the state and logic of the application.
#[derive(Debug)]
pub struct App {
    /// Is the application running?
    running: bool,
    /// Currently focused layout
    focused_layout: FocusedLayoutEnum,
    /// Layout components
    results: ResultsLayout,
    notepad: NotepadLayout,
    input: InputLayout,
}

impl Default for App {
    fn default() -> Self {
        Self {
            running: true,
            focused_layout: FocusedLayoutEnum::Input, // Start with input focused
            results: ResultsLayout::new(),
            notepad: NotepadLayout::new(),
            input: InputLayout::new(),
        }
    }
}

impl App {
    /// Construct a new instance of [`App`].
    pub fn new() -> Self {
        Self::default()
    }

    /// Run the application's main loop.
    pub fn run(mut self, mut terminal: DefaultTerminal, logs: Arc<Mutex<Vec<String>>>) -> color_eyre::Result<()> {
        self.running = true;
        while self.running {
            // Update logs from shared state
            if let Ok(logs_locked) = logs.lock() {
                self.results.update_logs(logs_locked.clone());
            }

            terminal.draw(|frame| self.render(frame))?;
            
            // Use poll with timeout to allow non-blocking updates
            if event::poll(Duration::from_millis(100))? {
                self.handle_crossterm_events()?;
            }
        }
        Ok(())
    }

    /// Renders the user interface.
    fn render(&mut self, frame: &mut Frame) {
        let title = Line::from("Nex Shell")
            .bold()
            .blue()
            .centered();
        let help_text = "Press `Tab` to switch focus, `Esc` or `Ctrl-C` to quit.";
        frame.render_widget(
            Paragraph::new(help_text)
                .block(Block::bordered().title(title).border_style(Style::default().fg(Color::Blue)))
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
            [
                Constraint::Percentage(70),
                Constraint::Percentage(30),
            ],
        );
        let [results_area, notepad_area] = output_layout.areas(output_area);

        // Render each layout with focus indication
        self.results.render(
            frame,
            results_area,
            self.focused_layout == FocusedLayoutEnum::Results,
        );
        self.notepad.render(
            frame,
            notepad_area,
            self.focused_layout == FocusedLayoutEnum::Notepad,
        );
        self.input.render(
            frame,
            input_area,
            self.focused_layout == FocusedLayoutEnum::Input,
        );
    }

    /// Reads the crossterm events and updates the state of [`App`].
    fn handle_crossterm_events(&mut self) -> color_eyre::Result<()> {
        match event::read()? {
            Event::Key(key) if key.kind == KeyEventKind::Press => {
                // First, handle global navigation events
                if self.handle_navigation(key) {
                    return Ok(());
                }
                // Then delegate to the focused layout
                self.handle_focused_layout_event(key);
            }
            Event::Mouse(_) => {}
            Event::Resize(_, _) => {}
            _ => {}
        }
        Ok(())
    }

    /// Handle navigation between layouts (global events)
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
                    FocusedLayoutEnum::Results => FocusedLayoutEnum::Notepad,
                    FocusedLayoutEnum::Notepad => FocusedLayoutEnum::Input,
                    FocusedLayoutEnum::Input => FocusedLayoutEnum::Results,
                };
                true
            }
            _ => false,
        }
    }

    /// Delegate key events to the currently focused layout
    fn handle_focused_layout_event(&mut self, key: KeyEvent) {
        match self.focused_layout {
            FocusedLayoutEnum::Results => {
                self.results.handle_key_event(key);
            }
            FocusedLayoutEnum::Notepad => {
                self.notepad.handle_key_event(key);
            }
            FocusedLayoutEnum::Input => {
                self.input.handle_key_event(key);
            }
        }
    }

    /// Set running to false to quit the application.
    fn quit(&mut self) {
        self.running = false;
    }
}
