mod app;
mod example;
mod nexshell;
mod nix_events;
mod render;
mod state;

use nexshell::NexShell;

fn main() {
    _ = color_eyre::install();
    let mut nexshell = NexShell::new();
    nexshell.run();
}
