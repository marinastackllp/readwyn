//! `readwyn-cli.exe`: runs `readwyn --cli ARGS` with the terminal of this program
//! (`docs/engine/cli.md`, "The program").
//!
//! The program `readwyn.exe` of Windows is a program of the desktop (`windows_subsystem =
//! "windows"`): the command prompt does not wait for it and gives it no console. This console
//! program starts it with the standard input, output, and error of the terminal, waits for
//! it, and exits with its exit status. `readwyn.exe` is in the folder of this program.
//!
//! Linux uses the launcher too, as `/usr/bin/readwyn-cli`, so that the deb and the rpm need
//! no symbolic link. It uses only the standard library, so it adds a few hundred KB.

#![cfg_attr(not(test), warn(clippy::unwrap_used))]

use std::path::{Path, PathBuf};
use std::process::Command;

fn main() {
    let launcher = match std::env::current_exe() {
        Ok(path) => path,
        Err(error) => fail(&format!("cannot find this program: {error}")),
    };
    let app = app_next_to(&launcher);
    let status = command(&app, std::env::args_os().skip(1)).status();
    match status {
        // A program that a signal ended has no code: 1, as for another error.
        Ok(status) => std::process::exit(status.code().unwrap_or(1)),
        Err(error) => fail(&format!("cannot start {}: {error}", app.display())),
    }
}

/// The program `readwyn` in the folder of `launcher`, with the extension of `launcher`.
fn app_next_to(launcher: &Path) -> PathBuf {
    let name = match launcher.extension() {
        Some(extension) => format!("readwyn.{}", extension.to_string_lossy()),
        None => "readwyn".to_owned(),
    };
    launcher.with_file_name(name)
}

/// `app --cli ARGS`, with the standard streams of this program.
fn command(app: &Path, args: impl Iterator<Item = std::ffi::OsString>) -> Command {
    let mut command = Command::new(app);
    command.arg("--cli").args(args);
    command
}

/// Prints the error as `readwyn-cli` prints it, and exits with status 1.
fn fail(message: &str) -> ! {
    let json = format!("{{\"error\":{{\"kind\":\"other\",\"message\":{message:?}}}}}");
    eprintln!("{json}");
    std::process::exit(1);
}

#[cfg(test)]
#[path = "main_tests.rs"]
mod tests;
