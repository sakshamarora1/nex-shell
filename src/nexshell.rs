use crate::app::{App, render};
use crate::nexevents::NexEvent;

use std::sync::mpsc;
use std::sync::mpsc::{Receiver, Sender};
use std::thread;
use std::time::Duration;

use crossterm::event::{self, Event as CrosstermEvent};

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
            _ = terminal.draw(|frame| render(&self.app, frame));
        }
        ratatui::restore();
    }
}

pub struct Runtime {
    event_rx: Receiver<NexEvent>,
    event_tx: Sender<NexEvent>,
}

impl Runtime {
    // pub fn spawn<F>(&mut self, , f: F)
    // where
    //     F: FnOnce(Sender<NexEvent>) + Send + 'static,
    // {
    //     let tx = self.event_tx.clone();
    //     std::thread::spawn(move || f(tx));
    // }

    pub fn new() -> Self {
        let (event_tx, event_rx) = mpsc::channel::<NexEvent>();
        let event_tx_clone = event_tx.clone();

        // Crossterm input listener
        thread::spawn(move || {
            loop {
                if event::poll(Duration::from_millis(200)).unwrap() {
                    if let CrosstermEvent::Key(key) = event::read().unwrap() {
                        if event_tx_clone.send(NexEvent::Key(key)).is_err() {
                            break;
                        }
                    }
                }
                event_tx_clone.send(NexEvent::Tick).ok();
            }
        });

        Self {
            event_tx: event_tx.clone(),
            event_rx,
        }
    }

    pub fn emit(&self, event: NexEvent) {
        match self.event_tx.send(event) {
            Ok(_) => (),
            Err(e) => println!("Error emitting event: {e}"),
        }
    }
}
