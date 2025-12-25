use crossterm::event::KeyEvent;

pub enum NixEvent {
    Tick,
    Key(KeyEvent),
    OutputLine(String),
}

#[derive(Debug)]
pub enum NixCommand {
    WriteLine(String),
    Kill,
}
