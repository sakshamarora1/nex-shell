// Cursor position in the layout
#[derive(Debug, Default)]
pub struct Coordinates {
    pub x: usize,
    pub y: usize,
}

#[derive(Debug, Default)]
pub struct CursorState {
    pub notepad: Coordinates,
    pub input: Coordinates,
}

#[derive(Debug, Default)]
pub struct NavigationState {
    pub results: usize,
    // pub notepad: usize,
    // pub input: usize,
    pub navigation: usize,
}
