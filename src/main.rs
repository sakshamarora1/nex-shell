mod app;
mod example;
mod nexshell;
mod nexevents;
mod render;
mod state;

use nexshell::NexShell;

fn main() {
    _ = color_eyre::install();
    let mut nexshell = NexShell::new();
    nexshell.run();
}
