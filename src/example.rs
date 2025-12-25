use std::sync::mpsc::{Receiver, Sender};
use std::thread;

use chrono::Utc;
use std::io::{BufRead, BufReader};
use std::process::{Command, Stdio};

use crate::nix_events::{NixCommand, NixEvent};

pub struct ProcessHandle;

impl ProcessHandle {
    pub fn spawn(
        event_tx: Sender<NixEvent>,
        command_rx: Receiver<NixCommand>,
    ) -> Result<Self, Box<dyn std::error::Error>> {
        let mut child = Command::new("stdbuf")
            .arg("-oL")
            .arg("ping")
            .arg("google.com")
            .stdout(Stdio::piped())
            .spawn()?;

        let stdout = child.stdout.take().unwrap();
        let reader = BufReader::new(stdout);

        // Thread 1: stdout → events
        let log_tx = event_tx.clone();
        thread::spawn(move || {
            for line in reader.lines() {
                match line {
                    Ok(s) => {
                        log_tx.send(NixEvent::OutputLine(s)).ok();
                    }
                    Err(e) => {
                        log_tx
                            .send(NixEvent::OutputLine(format!("Error: {e}")))
                            .ok();
                        break;
                    }
                }
            }
        });

        // Thread 2: commands → process
        thread::spawn(move || {
            for command in command_rx {
                match command {
                    NixCommand::WriteLine(input) => {
                        event_tx
                            .send(NixEvent::OutputLine(
                                input + " -> Received at " + &Utc::now().to_string(),
                            ))
                            .ok();
                    }
                    NixCommand::Kill => {
                        if let Err(e) = child.kill() {
                            event_tx
                                .send(NixEvent::OutputLine(format!("Error in killing process: {e}")))
                                .ok();
                        } else {
                            event_tx
                                .send(NixEvent::OutputLine(
                                    "Command killed by user".to_string(),
                                ))
                                .ok();
                        }
                    }
                }
            }
        });

        Ok(Self)
    }
}
