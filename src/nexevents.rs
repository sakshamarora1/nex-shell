use crossterm::event::KeyEvent;

pub enum NexEvent {
    Tick,
    Key(KeyEvent),
    OutputLine(String),
}

#[derive(Debug)]
pub enum NexCommand {
    WriteLine(String),
    Kill,
}
