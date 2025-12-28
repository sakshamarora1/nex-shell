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
use example::ProcessHandle;

fn main() {
    _ = color_eyre::install();
    let process_handle = ProcessHandle::new();
    let mut nexshell = NexShell::new(process_handle);
    nexshell.run();
}
