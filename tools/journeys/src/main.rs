//! `ryn-journeys`: the journey tests of the app that ships, in a desktop VM.
//!
//! `ryn-journeys leftovers` ends with status 0 also if something stays (`left: …`): another exit
//! status is an error of the check.

mod batch;
mod book_source;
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

pub fn journeys_folder() -> PathBuf {
    ryn_test_rules::tree::tool_root().join("tools/journeys/journeys")
}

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

const SENTRY_LIMIT: std::time::Duration = std::time::Duration::from_secs(10);

fn leftovers_command() -> Result<Verdict> {
    vm::guard()?;
    let desktop = system_desktop("en")?;
    let folders = desktop.folders().clone();
    // The sentries remove the state of the guest after its end: the server sentry waits 2 s before
    // it kills.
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

#[cfg(target_os = "linux")]
fn screen() -> Result<Verdict> {
    desktop::session_draws().map(|()| Verdict::Pass)
}

#[cfg(not(target_os = "linux"))]
fn screen() -> Result<Verdict> {
    Err("the check of the screen is for the Linux VM".to_owned())
}

fn list() -> Result<Verdict> {
    let files = journey_files()?;
    let journeys = files
        .iter()
        .map(|path| Journey::read(path))
        .collect::<Result<Vec<_>>>()?;
    for language in ryn_text::languages() {
        text::check_names(&journeys, language)?;
    }
    for journey in journeys {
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
