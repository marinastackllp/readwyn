//! `ryn-journeys`: the journey tests of `docs/journeys.md`.
//!
//! - `ryn-journeys run linux|macos [ID...] [--fault NAME] [--repeat N] [--language L]`
//!   runs on the build server: it builds the app that ships, takes a desktop VM, installs,
//!   and runs the guest for each journey. Each run writes
//!   `target/journeys/<run>/<os>/<id>[-<fault>][-<language>]-<round>/`.
//! - `ryn-journeys guest FILE --record DIR [--fault NAME] [--language L]` runs one journey
//!   in the VM as the desktop user.
//! - `ryn-journeys leftovers` checks in the VM, after a run with a fault, that the run left
//!   nothing: a mount, a cut of the network, the other computer, a stopped app. It removes
//!   what it finds and checks again. Its one line is `clean`, `removed: …`, or `left: …`
//!   (what stays), with the exit status 0; another exit status is an error of the check.
//! - `ryn-journeys screen` checks in the Linux VM that the screen of the session draws
//!   something: exit status 0 if it does, 2 if the screen is black.
//! - `ryn-journeys list` reads every journey file, resolves its names in each language of
//!   `locales/`, and prints its steps and faults.
//!
//! The exit status is 0 if each run passed, 1 if a run failed (the app is wrong), and 2 if
//! a run did not run (the machine is wrong) and none failed (`docs/journeys.md`, "The three
//! results").

mod batch;
mod books;
mod desktop;
mod device;
mod faults;
mod files;
mod guest;
mod home;
mod host;
mod journey;
mod record;
mod server;
mod text;
mod vm;
mod wait;

use std::path::{Path, PathBuf};
use std::process::ExitCode;

use guest::Verdict;
use journey::{Journey, Result};

const USAGE: &str = "usage:
  ryn-journeys run linux|macos [ID...] [--fault NAME] [--repeat N] [--language L]
      [--save-home DIR] [--homes DIR]
  ryn-journeys guest FILE --record DIR [--fault NAME] [--language L] [--home DIR]
      [--save-home DIR]
  ryn-journeys screen
  ryn-journeys leftovers
  ryn-journeys list";

/// The folder of the journey files.
pub fn journeys_folder() -> PathBuf {
    ryn_test_rules::tree::tool_root().join("tools/journeys/journeys")
}

/// Every journey file, in the order of their names.
pub fn journey_files() -> Result<Vec<PathBuf>> {
    let folder = journeys_folder();
    let mut files: Vec<PathBuf> = std::fs::read_dir(&folder)
        .map_err(|e| format!("{}: {e}", folder.display()))?
        .flatten()
        .map(|e| e.path())
        .filter(|p| p.extension().is_some_and(|e| e == "json"))
        .collect();
    files.sort();
    Ok(files)
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let result = match args.first().map(String::as_str) {
        Some("guest") => guest_command(&args[1..]),
        Some("run") => host::run_command(&args[1..]),
        Some("screen") => screen(),
        Some("leftovers") => leftovers_command(),
        Some("list") => list(),
        _ => Err(USAGE.to_owned()),
    };
    match result {
        Ok(verdict) => ExitCode::from(verdict.exit_status()),
        Err(e) => {
            eprintln!("ryn-journeys: {e}");
            ExitCode::from(Verdict::NotRun.exit_status())
        }
    }
}

/// The value of the option `name` in `args`, and `args` without it.
pub fn take_option(args: &mut Vec<String>, name: &str) -> Result<Option<String>> {
    let Some(at) = args.iter().position(|a| a == name) else {
        return Ok(None);
    };
    if at + 1 >= args.len() {
        return Err(format!("{name} needs a value"));
    }
    let value = args.remove(at + 1);
    args.remove(at);
    Ok(Some(value))
}

fn guest_command(args: &[String]) -> Result<Verdict> {
    guest_command_with(args, Path::new(vm::MARKER))
}

/// The guest, if `marker` says that this machine is a journeys VM (`vm`): it checks the
/// marker before it reads, deletes, or changes anything.
fn guest_command_with(args: &[String], marker: &Path) -> Result<Verdict> {
    vm::guard_at(marker)?;
    let mut args = args.to_vec();
    let record = take_option(&mut args, "--record")?.ok_or("guest needs --record DIR")?;
    let fault = take_option(&mut args, "--fault")?;
    let language = take_option(&mut args, "--language")?;
    let homes = guest::Homes {
        load: take_option(&mut args, "--home")?.map(PathBuf::from),
        save: take_option(&mut args, "--save-home")?.map(PathBuf::from),
    };
    let [file] = args.as_slice() else {
        return Err(USAGE.to_owned());
    };
    let journey = Journey::read(Path::new(file))?;
    let language = language.unwrap_or_else(|| journey.language.clone());
    let mut record = record::Record::new(Path::new(&record))?;
    let mut desktop = system_desktop(&language)?;
    let outcome = guest::run(
        desktop.as_mut(),
        &journey,
        &language,
        fault.as_deref(),
        &mut record,
        guest::Limits::default(),
        &homes,
    );
    println!("{}", outcome.summary(&journey.id, fault.as_deref()));
    Ok(outcome.verdict)
}

/// The time that the sentries of the guest have to remove its state.
const SENTRY_LIMIT: std::time::Duration = std::time::Duration::from_secs(10);

/// The check of the leftovers of a run in the VM (`faults::leftovers`).
fn leftovers_command() -> Result<Verdict> {
    vm::guard()?;
    let desktop = system_desktop("en")?;
    let folders = desktop.folders().clone();
    // The sentries of the guest remove its state after its end: the server sentry waits
    // 2 s before it kills.
    let mut found = faults::leftovers(&folders)?;
    let _ = wait::until(SENTRY_LIMIT, wait::POLL, || {
        found = faults::leftovers(&folders)?;
        if found.is_empty() {
            Ok(())
        } else {
            Err(found.join("; "))
        }
    });
    if found.is_empty() {
        println!("clean");
        return Ok(Verdict::Pass);
    }
    faults::as_root(&faults::teardown_all(&folders))?;
    let left = faults::leftovers(&folders)?;
    if left.is_empty() {
        println!("removed: {}", found.join("; "));
    } else {
        println!("left: {}", left.join("; "));
    }
    Ok(Verdict::Pass)
}

#[cfg(any(target_os = "linux", target_os = "macos"))]
fn system_desktop(language: &str) -> Result<Box<dyn desktop::Desktop>> {
    Ok(Box::new(desktop::System::new(language)?))
}

#[cfg(not(any(target_os = "linux", target_os = "macos")))]
fn system_desktop(_language: &str) -> Result<Box<dyn desktop::Desktop>> {
    Err("the guest runs on Linux and macOS".to_owned())
}

/// The check of the host before the runs: a black session is a wrong machine.
#[cfg(target_os = "linux")]
fn screen() -> Result<Verdict> {
    desktop::session_draws().map(|()| Verdict::Pass)
}

#[cfg(not(target_os = "linux"))]
fn screen() -> Result<Verdict> {
    Err("the check of the screen is for the Linux VM".to_owned())
}

fn list() -> Result<Verdict> {
    for path in journey_files()? {
        let journey = Journey::read(&path)?;
        for language in ryn_text::languages() {
            text::check_names(&journey, language)?;
        }
        println!("{}: {}", journey.id, journey.about);
        for (n, step) in journey.steps.iter().enumerate() {
            println!("  {}. {}", n + 1, step.name);
        }
        for (name, fault) in &journey.faults {
            match (&fault.after, &fault.during) {
                (Some(step), _) => println!("  fault {name}: {:?} after {step:?}", fault.kind),
                (None, Some(step)) => println!("  fault {name}: {:?} during {step:?}", fault.kind),
                (None, None) => {}
            }
        }
    }
    Ok(Verdict::Pass)
}

#[cfg(test)]
#[path = "main_tests.rs"]
mod tests;
