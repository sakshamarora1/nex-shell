mod app;

use crate::app::{App, render};
use nex_shell_core::Runtime;

pub struct NexShell {
    app: App,
    runtime: Runtime,
}

impl NexShell {
    pub fn new() -> Self {
        Self {
            app: App::new(),
            runtime: Runtime::new(),
        }
    }

    pub fn run(&mut self) {
        let mut terminal = ratatui::init();
        while self.app.running {
            let event = self.runtime.event_rx.recv().unwrap();
            self.app.update(event, &self.runtime);
            _ = terminal.draw(|frame| render(&mut self.app, frame));
        }
        ratatui::restore();
    }
}

fn main() {
    _ = color_eyre::install();
    let mut nexshell = NexShell::new();
    nexshell.run();
}
