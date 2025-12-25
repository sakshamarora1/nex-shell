use crate::app::{App, render};
use crate::nix_events::{NixCommand, NixEvent};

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
    event_rx: Receiver<NixEvent>,
    command_tx: Sender<NixCommand>,
}

impl Runtime {
    pub fn new() -> Self {
        let (event_tx, event_rx) = mpsc::channel::<NixEvent>();
        let (command_tx, command_rx) = mpsc::channel::<NixCommand>();

        ProcessHandle::spawn(event_tx.clone(), command_rx).unwrap();

        // Crossterm input listener
        thread::spawn(move || {
            loop {
                if event::poll(Duration::from_millis(200)).unwrap() {
                    if let CrosstermEvent::Key(key) = event::read().unwrap() {
                        if event_tx.send(NixEvent::Key(key)).is_err() {
                            break;
                        }
                    }
                }
                event_tx.send(NixEvent::Tick).ok();
            }
        });

        Self {
            event_rx,
            command_tx,
        }
    }

    pub fn send_command(&self, command: NixCommand) {
        self.command_tx.send(command).unwrap();
    }
}
