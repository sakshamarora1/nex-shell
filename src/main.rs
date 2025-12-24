use crossterm::event::{self, Event, KeyCode, KeyEvent, KeyEventKind, KeyModifiers};
use ratatui::{
    DefaultTerminal, Frame,
    style::{Color, Style, Stylize},
    text::Line,
    widgets::{Block, Paragraph},
    prelude::{Margin, Constraint, Layout, Direction},
};

fn main() -> color_eyre::Result<()> {
    color_eyre::install()?;
    let terminal = ratatui::init();
    let result = App::new().run(terminal);
    ratatui::restore();
    result
}

/// The main application which holds the state and logic of the application.
#[derive(Debug, Default)]
pub struct App {
    /// Is the application running?
    running: bool,
    text: String,
}

impl App {
    /// Construct a new instance of [`App`].
    pub fn new() -> Self {
        Self::default()
    }

    /// Run the application's main loop.
    pub fn run(mut self, mut terminal: DefaultTerminal) -> color_eyre::Result<()> {
        self.running = true;
        while self.running {
            terminal.draw(|frame| self.render(frame))?;
            self.handle_crossterm_events()?;
        }
        Ok(())
    }

    /// Renders the user interface.
    ///
    /// This is where you add new widgets. See the following resources for more information:
    ///
    /// - <https://docs.rs/ratatui/latest/ratatui/widgets/index.html>
    /// - <https://github.com/ratatui/ratatui/tree/main/ratatui-widgets/examples>
    fn render(&mut self, frame: &mut Frame) {
        let title = Line::from("Nex Shell")
            .bold()
            .blue()
            .centered();
        let help_text = "Press `Esc`, `Ctrl-C` or `q` to stop running.";
        frame.render_widget(
        Paragraph::new(help_text)
                .block(Block::bordered().title(title).border_style(Style::default().fg(Color::Blue)))
                .centered(),
            frame.area(),
        );
        let layout = Layout::new(
            Direction::Vertical,
            [
                Constraint::Percentage(80),
                Constraint::Percentage(20),
            ],
        );
        let layout_area = layout.split(frame.area().inner(Margin::new(2, 1)));
        let output_layout = Layout::new(
            Direction::Horizontal,
            [
                Constraint::Percentage(70),
                Constraint::Percentage(30),
            ],
        );
        let output_area = output_layout.split(layout_area[0]);
        // Render the output area on the top of the screen
        frame.render_widget(Paragraph::new("").
            block(Block::bordered().title("Results")), output_area[0]);
        frame.render_widget(Paragraph::new("").
            block(Block::bordered().title("Notepad")), output_area[1]);
        // Render the input area on the bottom of the screen
        frame.render_widget(Paragraph::new(self.text.clone()).
            block(Block::bordered().title("Input")), layout_area[1]);
    }

    /// Reads the crossterm events and updates the state of [`App`].
    ///
    /// If your application needs to perform work in between handling events, you can use the
    /// [`event::poll`] function to check if there are any events available with a timeout.
    fn handle_crossterm_events(&mut self) -> color_eyre::Result<()> {
        match event::read()? {
            // it's important to check KeyEventKind::Press to avoid handling key release events
            Event::Key(key) if key.kind == KeyEventKind::Press => self.on_key_event(key),
            Event::Mouse(_) => {}
            Event::Resize(_, _) => {}
            _ => {}
        }
        Ok(())
    }

    /// Handles the key events and updates the state of [`App`].
    fn on_key_event(&mut self, key: KeyEvent) {
        match (key.modifiers, key.code) {
            (_, KeyCode::Esc | KeyCode::Char('q'))
            | (KeyModifiers::CONTROL, KeyCode::Char('c') | KeyCode::Char('C')) => self.quit(),
            // Add other key handlers here.
            (_, KeyCode::Char(c)) => {
                self.text.push(c);
            }
            (_, KeyCode::Backspace) => {
                self.text.pop();
            }
            (_, KeyCode::Enter) => {
                self.text.push('\n');
            }
            (_, _) => {}
        }
    }

    /// Set running to false to quit the application.
    fn quit(&mut self) {
        self.running = false;
    }
}
