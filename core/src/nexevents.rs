use crossterm::event::KeyEvent;

pub enum PopupType {
    NewSession,
    RenameSession(String),
}

pub enum NexEvent {
    Tick,
    Key(KeyEvent),
    OutputLine(String),
    Command(String),
    Execute(String),
    Kill,
    RenderPopup(PopupType),
    ClosePopup,
    CreateSession(String),
    RenameSession(String),
}
