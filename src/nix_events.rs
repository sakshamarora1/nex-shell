use crossterm::event::KeyEvent;

pub enum NixEvent {
    Tick,
    Key(KeyEvent),
    OutputLine(String),
}
