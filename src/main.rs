mod app;
mod render;
mod nix_events;
mod state;

use app::{App, render};
use nix_events::NixEvent;

use std::sync::mpsc;
use std::thread;
use std::time::{Duration};

use chrono::Utc;
use std::process::{Command, Stdio};
use std::io::{BufRead, BufReader};

use crossterm::event::{self, Event as CrosstermEvent};

fn main() -> color_eyre::Result<()> {
    let (tx, rx) = mpsc::channel::<NixEvent>();
    let event_tx = tx.clone();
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

    let log_tx = tx.clone();
    // ping google.com via shell command
    let mut output = Command::new("ping")
        .arg("google.com")
        .stdout(Stdio::piped())
        .spawn()?;
    let stdout = output.stdout.take().unwrap();
    let reader = BufReader::new(stdout);
    thread::spawn(move || {
        thread::sleep(Duration::from_secs(2));
        // let line = format!("Fake output at {:?}", Utc::now());
        // log_tx.send(NixEvent::OutputLine(line)).ok();
        for line in reader.lines() {
            let _ = match line {
                Ok(s) => log_tx.send(NixEvent::OutputLine(s.to_string())).ok(),
                Err(e) => log_tx.send(NixEvent::OutputLine(format!("Error: {}", e))).ok(),
            };
        }
    });

    color_eyre::install()?;
    let mut terminal = ratatui::init();
    let mut app = App::new();
    while app.running {
        let event = rx.recv()?;
        app.update(event);
        terminal.draw(|frame| render(&app, frame))?;
    }
    ratatui::restore();
    Ok(())
}
