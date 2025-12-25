mod app;
mod nix_events;
mod render;
mod state;

use app::{App, render};
use nix_events::{NixCommand, NixEvent};

use std::sync::mpsc;
use std::thread;
use std::time::Duration;

use chrono::Utc;
use std::io::{BufRead, BufReader};
use std::process::{Command, Stdio};

use crossterm::event::{self, Event as CrosstermEvent};

fn main() -> color_eyre::Result<()> {
    color_eyre::install()?;
    let mut terminal = ratatui::init();
    let mut app = App::new();

    let (event_tx, event_rx) = mpsc::channel::<NixEvent>();
    let log_tx = event_tx.clone();
    let command_log_tx = event_tx.clone();
    let (command_tx, command_rx) = mpsc::channel::<NixCommand>();

    // Handle events from the user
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

    // ping google.com via shell command
    let mut output = Command::new("stdbuf")
        .arg("-oL")
        .arg("ping")
        .arg("google.com")
        .stdout(Stdio::piped())
        .spawn()?;
    let stdout = output.stdout.take().unwrap();
    let reader = BufReader::new(stdout);
    // Handle output from the shell command
    thread::spawn(move || {
        thread::sleep(Duration::from_secs(2));
        // let line = format!("Fake output at {:?}", Utc::now());
        // log_tx.send(NixEvent::OutputLine(line)).ok();
        for line in reader.lines() {
            let _ = match line {
                Ok(s) => log_tx.send(NixEvent::OutputLine(s.to_string())).ok(),
                Err(e) => log_tx
                    .send(NixEvent::OutputLine(format!("Error: {}", e)))
                    .ok(),
            };
        }
    });
    
    // Handle commands from the user
    thread::spawn(move || {
        for command in command_rx {
            match command {
                NixCommand::WriteLine(input) => {
                    command_log_tx
                        .send(NixEvent::OutputLine(
                            input + " -> Received at " + &Utc::now().to_string(),
                        ))
                        .ok();
                }
                NixCommand::Kill => {
                    // output.suspend().ok();
                    // output.resume().ok();
                    output.kill().ok();
                    command_log_tx
                        .send(NixEvent::OutputLine("Command killed by user".to_string()))
                        .ok();
                }
            }
        }
    });

    while app.running {
        let event = event_rx.recv().unwrap();
        app.update(event, command_tx.clone());
        terminal.draw(|frame| render(&app, frame))?;
    }
    ratatui::restore();
    Ok(())
}
