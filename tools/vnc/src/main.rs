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
