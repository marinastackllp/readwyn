//! `ryn-vnc`: the VNC client of the tart VMs (docs/platforms/vm-macos.md, "The VNC client"). It runs on
//! the Mac only; `cli` gives the commands.

#[cfg(unix)]
mod cli;

fn main() {
    #[cfg(unix)]
    cli::main();
    #[cfg(not(unix))]
    {
        eprintln!("ryn-vnc runs on the Mac: it drives the tart VMs");
        std::process::exit(2);
    }
}
