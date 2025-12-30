use crate::nexevents::NexEvent;
use std::sync::mpsc;
use std::sync::mpsc::{Receiver, Sender};
use std::thread;
use std::time::Duration;
use crossterm::event::{self, Event as CrosstermEvent};

pub struct Runtime {
    pub event_rx: Receiver<NexEvent>,
    pub event_tx: Sender<NexEvent>,
}

impl Runtime {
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
