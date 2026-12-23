//! `ryn-land`: lands the branch of a checkout on `main`. `tools/land` starts it from the
//! root of the checkout.
#![cfg_attr(not(test), warn(clippy::unwrap_used))]

use std::process::ExitCode;

#[cfg(unix)]
use ryn_land::record::Outcome;
#[cfg(unix)]
use ryn_land::{Command, check, docs_review, hook, land, parse, usage};

#[cfg(not(unix))]
fn main() -> ExitCode {
    eprintln!("tools/land runs on Linux and macOS only");
    ExitCode::from(2)
}

#[cfg(unix)]
fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let command = match parse(&args) {
        Ok(command) => command,
        Err(e) => {
            eprintln!("{e}\n\n{}", usage());
            return ExitCode::from(2);
        }
    };
    let result = match command {
        Command::Help => {
            println!("{}", usage());
            Ok(true)
        }
        Command::Land(options) => {
            // The roots of the cleanup of the host disk: those of a test, or of the user.
            let roots = options
                .worktree_roots
                .clone()
                .map_or_else(ryn_land::host_disk::user_roots, Ok);
            land::land(&options, &roots).map(|()| true)
        }
        Command::Check { range, options } => check::check(range.as_deref(), &options),
        Command::CheckMacos(options) => match land::check_macos(&options) {
            Ok(Outcome::Pass) => Ok(true),
            Ok(Outcome::NotChecked) => return ExitCode::from(3),
            Ok(_) => Ok(false),
            Err(e) => Err(e),
        },
        Command::MacosSpace { limit_gib } => match ryn_land::macos::space_command(limit_gib) {
            Ok(0) => Ok(true),
            Ok(code) => return ExitCode::from(code),
            Err(e) => Err(e),
        },
        Command::DocsReview { action, options } => {
            docs_review::run(&action, &options).map(|text| {
                println!("{text}");
                true
            })
        }
        Command::Install => hook::install().map(|path| {
            println!(
                "installed {}: a push to main that tools/land did not start fails in every \
                 worktree of this clone",
                path.display()
            );
            true
        }),
    };
    match result {
        Ok(true) => ExitCode::SUCCESS,
        Ok(false) => ExitCode::FAILURE,
        Err(e) => {
            eprintln!("tools/land: {e}");
            ExitCode::FAILURE
        }
    }
}
