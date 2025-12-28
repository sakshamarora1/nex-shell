use crate::app::{App, render};
use crate::nexevents::{NexCommand, NexEvent};

use std::sync::mpsc;
use std::sync::mpsc::{Receiver, Sender};
use std::thread;
use std::time::Duration;

use crossterm::event::{self, Event as CrosstermEvent};

use crate::example::ProcessHandle;

pub struct NexShell {
    app: App,
    runtime: Runtime,
}

impl NexShell {
    pub fn new(process_handle: ProcessHandle) -> Self {
        Self {
            app: App::new(),
            runtime: Runtime::new(process_handle),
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
    command_tx: Sender<NexCommand>,
}

impl Runtime {
    pub fn new(process_handle: ProcessHandle) -> Self {
        let (event_tx, event_rx) = mpsc::channel::<NexEvent>();
        let (command_tx, command_rx) = mpsc::channel::<NexCommand>();

        process_handle.spawn(event_tx.clone(), command_rx).unwrap();

        // Crossterm input listener
        thread::spawn(move || {
            loop {
                if event::poll(Duration::from_millis(200)).unwrap() {
                    if let CrosstermEvent::Key(key) = event::read().unwrap() {
                        if event_tx.send(NexEvent::Key(key)).is_err() {
                            break;
                        }
                    }
                }
                event_tx.send(NexEvent::Tick).ok();
            }
        });

        Self {
            event_rx,
            command_tx,
        }
    }

    pub fn send_command(&self, command: NexCommand) {
        self.command_tx.send(command).unwrap();
    }
}
