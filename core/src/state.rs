// Cursor position in the layout
#[derive(Debug, Default)]
pub struct Coordinates {
    pub x: usize,
    pub y: usize,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FocusedLayout {
    Results,
    Notepad,
    Input,
}
