mod app;
mod example;
mod nexshell;
mod nexevents;
mod render;
mod state;
mod session;
mod input;
mod results;

use nexshell::NexShell;

fn main() {
    _ = color_eyre::install();
    let mut nexshell = NexShell::new();
    nexshell.run();
}
