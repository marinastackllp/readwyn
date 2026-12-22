//! `capture [--language L] [OUT]`: the captures of the screens of the app in the Windows VM, as
//! `tools/readwyn-linux capture` makes them on Linux (docs/platforms/windows.md, "Captures of the
//! screens").
//!
//! The build container builds the test binary `capture` of `ryn-ui` and the session
//! helper, and the VM gets both with the tree. The helper starts the binary for each screen
//! in the desktop session and saves the content of the window (`ryn-win-session capture`).
//! The PNGs come back in one tar file.
//!
//! The screens are those of `tools/readwyn-vm capture` and the look-up without a dictionary
//! of the system, in both themes. Compare each screen that has a Windows board
//! (`WindowsLibrary`, `WindowsReader`, `WindowsSettings`, `WindowsSettingsMacs`,
//! `WindowsAbout`) with its board. Two differences from the boards are expected: the text is
//! about 5 % wider than in Chrome, and the title "The Remains of the Day" wraps onto two
//! lines with the fonts of Windows, where macOS draws one line. `WindowsLibrary3d` is a check
//! by hand in the 3D library, and `WindowsTray` is the menu of the notification area.

use std::path::Path;
use std::time::Duration;

use crate::incus::{Incus, Result};
use crate::{ps, scratch, testvm};

/// The folder of the captures on this machine, if the command names none.
pub const DEFAULT_OUT: &str = "target/windows-captures";
/// The knob that gives the capture binary the language folder of `locales/`
/// ([`ryn_knobs::LANGUAGE`]). The capture binary is a debug build, which reads the knobs.
pub const LANGUAGE_VARIABLE: &str = ryn_knobs::LANGUAGE.name();

/// The arguments of `capture`: `--language L` (a folder of `locales/`, for example `ta` or
/// `zh-Hant`), then the folder of the captures.
#[derive(Debug, PartialEq)]
pub struct Arguments {
    pub language: Option<String>,
    pub out: String,
}

pub fn arguments(args: &[String]) -> Result<Arguments> {
    let mut language = None;
    let mut rest = args;
    if let Some(first) = rest.first() {
        if first == "--language" {
            language = Some(rest.get(1).ok_or("--language needs a value")?.clone());
            rest = &rest[2..];
        } else if let Some(value) = first.strip_prefix("--language=") {
            language = Some(value.to_owned());
            rest = &rest[1..];
        }
    }
    Ok(Arguments {
        language,
        out: rest.first().map_or(DEFAULT_OUT, String::as_str).to_owned(),
    })
}

/// The folder of the captures in the test VM.
const OUT: &str = r"C:\work\captures";
/// The screens of one run of the helper: a run is one line of `cmd.exe`, at most 8,191
/// characters.
const BATCH: usize = 40;
/// The resolution of the screen of the test VM during the captures.
const SCREEN: (u32, u32) = (1920, 1200);
/// The folder of this Mac with the comic pages (variable of the folder, name, folder of
/// the test VM), as `tools/readwyn-vm capture` takes it. The covers of the sample books are
/// in the capture binary.
const SAMPLES: [(&str, &str, &str); 1] =
    [("RYN_COMIC_PAGES", "comic-pages", r"C:\work\comic-pages")];

/// The start of a line of `cmd.exe` that sets each variable for the command after it.
pub fn env_prefix(vars: &[(&str, &str)]) -> String {
    vars.iter()
        .map(|(name, value)| format!("set \"{name}={value}\" & "))
        .collect()
}

/// Copies the folder of each variable of [`SAMPLES`] that this Mac sets into the test VM
/// `vm`, and returns the variables for the capture binary.
fn push_samples(incus: &Incus, vm: &str) -> Result<Vec<(&'static str, &'static str)>> {
    let mut vars = Vec::new();
    for (variable, name, guest) in SAMPLES {
        let Some(folder) = std::env::var_os(variable) else {
            continue;
        };
        let tar = scratch()?.join(format!("{name}.tar"));
        let status = std::process::Command::new("tar")
            .arg("-cf")
            .arg(&tar)
            .arg("-C")
            .arg(&folder)
            .arg(".")
            .status()
            .map_err(|e| format!("tar: {e}"))?;
        if !status.success() {
            return Err(format!("tar of {variable} failed"));
        }
        let guest_tar = format!(r"C:\work\{name}.tar");
        incus.push(&tar, vm, &guest_tar)?;
        let _ = std::fs::remove_file(&tar);
        let code = incus.ps(
            vm,
            &format!(
                "Remove-Item -Recurse -Force {guest} -ErrorAction SilentlyContinue\nNew-Item -ItemType Directory -Force {guest} | Out-Null\n$ErrorActionPreference = \"Continue\"\n& tar.exe -xf {tar} -C {guest}\n$code = $LASTEXITCODE\nRemove-Item {tar}\nexit $code",
                guest = ps::quote(guest),
                tar = ps::quote(&guest_tar),
            ),
            &scratch()?,
        )?;
        if code != 0 {
            return Err(format!("the unpack of {variable} failed ({code})"));
        }
        vars.push((variable, guest));
    }
    Ok(vars)
}

/// The screens of macOS (the default list of `tools/readwyn-vm capture`) and the screens of
/// Windows only: the look-up without a dictionary of the system. Windows has no update
/// card: the Store updates the app.
pub fn default_screens(readwyn_vm: &str) -> Result<Vec<String>> {
    let mut out: Vec<String> = readwyn_vm
        .lines()
        .find_map(|line| line.strip_prefix(r#"    screens="${SCREENS:-"#))
        .and_then(|rest| rest.strip_suffix(r#"}""#))
        .map(|list| list.split_whitespace().map(str::to_owned).collect())
        .ok_or("tools/readwyn-vm has no default list of SCREENS")?;
    for screen in [
        "lookup-no-dictionary",
        "lookup-downloading",
        "lookup-getting-ready",
        "lookup-download-error",
        "lookup-trying-again",
    ] {
        out.push(screen.to_owned());
    }
    Ok(out)
}

/// The `THEME:SCREEN` pairs of the runs, in batches of at most [`BATCH`].
pub fn batches(themes: &[String], screens: &[String]) -> Vec<Vec<String>> {
    let pairs: Vec<String> = themes
        .iter()
        .flat_map(|t| screens.iter().map(move |s| format!("{t}:{s}")))
        .collect();
    pairs.chunks(BATCH).map(<[String]>::to_vec).collect()
}

/// The PowerShell script before the captures. A window of the installed app (a check of the
/// package before) covers the windows of the captures: the script stops the app. The script
/// also empties the folder of the captures in the VM: the end of a run sends each PNG of
/// that folder, so a capture of an earlier run (another language, another build) would come
/// back as a capture of this run. A run that stopped on the host leaves its
/// `ryn-win-session` and its capture binary in the desktop session: the script stops them
/// too, so no two runs share the desktop. A command of the session by hand (`run`, `do`)
/// does not stop them: stop them first.
fn start_script() -> String {
    let stop = ["readwyn", "ryn-win-session", "capture-*"]
        .map(|name| {
            format!(
                "Get-Process -Name {name} -ErrorAction SilentlyContinue | Stop-Process -Force\n"
            )
        })
        .concat();
    format!(
        "{stop}Remove-Item -Recurse -Force {out} -ErrorAction SilentlyContinue\nNew-Item -ItemType Directory -Force {out} | Out-Null\nexit 0",
        out = ps::quote(OUT)
    )
}

/// Runs the captures with `binary`, the capture binary of `ryn-ui` in the VM, which
/// `main::build_capture` built and sent with the helper of the session. If `language` is
/// given, the app shows that language.
pub fn capture(
    incus: &Incus,
    repo: &Path,
    out: &Path,
    language: Option<&str>,
    binary: &str,
) -> Result<i32> {
    let binary = binary.to_owned();
    let themes: Vec<String> = std::env::var("THEMES")
        .unwrap_or_else(|_| "light dark".into())
        .split_whitespace()
        .map(str::to_owned)
        .collect();
    let screens: Vec<String> = match std::env::var("SCREENS") {
        Ok(list) => list.split_whitespace().map(str::to_owned).collect(),
        Err(_) => {
            let vm_script = std::fs::read_to_string(repo.join("tools/readwyn-vm"))
                .map_err(|e| format!("tools/readwyn-vm: {e}"))?;
            default_screens(&vm_script)?
        }
    };
    let vm = testvm::test_vm();
    incus.ps(&vm, &start_script(), &scratch()?)?;
    // A new test VM has a screen of 1280 × 800, smaller than the windows of some screens
    // (1920 × 1000) and than a window of 1280 × 800 with the taskbar.
    let (width, height) = SCREEN;
    let code = testvm::run_in_session(
        incus,
        &vm,
        &testvm::cmd_line(&[
            testvm::helper(),
            "do".to_owned(),
            "display".to_owned(),
            width.to_string(),
            height.to_string(),
        ]),
        Duration::from_secs(60),
    )?;
    if code != 0 {
        return Err(format!(
            "the screen of {vm} did not take {width} × {height}"
        ));
    }
    let mut vars = push_samples(incus, &vm)?;
    if let Some(language) = language {
        vars.push((LANGUAGE_VARIABLE, language));
    }
    let mut failed = 0;
    for batch in batches(&themes, &screens) {
        let mut words = vec![
            testvm::helper(),
            "capture".to_owned(),
            binary.clone(),
            OUT.to_owned(),
        ];
        words.extend(batch);
        let code = testvm::run_in_session(
            incus,
            &vm,
            &format!("{}{}", env_prefix(&vars), testvm::cmd_line(&words)),
            Duration::from_secs(3600),
        )?;
        if code != 0 {
            failed += 1;
        }
    }
    let code = incus.ps(
        &vm,
        &format!(
            "Set-Location {out}\n$ErrorActionPreference = \"Continue\"\n& tar.exe -cf C:\\work\\captures.tar *.png\nexit $LASTEXITCODE",
            out = ps::quote(OUT)
        ),
        &scratch()?,
    )?;
    if code != 0 {
        return Err("no captures to send".into());
    }
    std::fs::create_dir_all(out).map_err(|e| format!("{}: {e}", out.display()))?;
    let tar = scratch()?.join("captures.tar");
    if !incus.pull(&vm, r"C:\work\captures.tar", &tar)? {
        return Err("the captures did not come back".into());
    }
    let file = std::fs::File::open(&tar).map_err(|e| e.to_string())?;
    tar::Archive::new(file)
        .unpack(out)
        .map_err(|e| format!("{}: {e}", out.display()))?;
    println!("{}", out.display());
    Ok(i32::from(failed > 0))
}

#[cfg(test)]
#[path = "capture_tests.rs"]
mod tests;
