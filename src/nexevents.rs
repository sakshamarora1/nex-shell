use crossterm::event::KeyEvent;

pub enum NexEvent {
    Tick,
    Key(KeyEvent),
    OutputLine(String),
    Command(String),
    Execute(String),
    Kill,
}
