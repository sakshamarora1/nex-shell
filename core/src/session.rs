use crate::runtime::Runtime;
use crate::nexevents::NexEvent;
use crossterm::event::KeyEvent;
use ratatui::{Frame, prelude::Rect};

pub struct Session {
    pub title: String,
    pub ui: Box<dyn Adapter>,
}

pub trait Adapter {
    fn handle_key(&mut self, event: KeyEvent, runtime: &Runtime);
    fn render(&self, frame: &mut Frame, area: Rect);
    fn handle_event(&mut self, event: NexEvent, runtime: &Runtime);
}
