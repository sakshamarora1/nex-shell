use crate::runtime::Runtime;
use crate::nexevents::NexEvent;
use crossterm::event::KeyEvent;
use ratatui::{Frame, prelude::Rect};

pub struct Session {
    pub title: String,
    pub ui: Box<dyn Adapter>,
}

pub trait Renderable {
    fn render(&mut self, frame: &mut Frame, area: Rect, is_focused: bool);
    fn handle_key(&mut self, key: KeyEvent, runtime: &Runtime);
}

pub trait Adapter: Renderable {
    fn handle_event(&mut self, event: NexEvent, runtime: &Runtime);
}
