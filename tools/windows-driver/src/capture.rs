use std::path::Path;
use std::time::Duration;

use crate::incus::{Incus, Result};
use crate::{instance_scratch, ps, scratch, testvm};

pub const DEFAULT_OUT: &str = "target/windows-captures";
pub const LANGUAGE_VARIABLE: &str = ryn_knobs::LANGUAGE.name();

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
    let out = match rest {
        [] => DEFAULT_OUT,
        [out] if !out.starts_with('-') => out,
        _ => return Err("usage: readwyn-windows capture [--language L] [OUT]".into()),
    };
    Ok(Arguments {
        language,
        out: out.to_owned(),
    })
}

const OUT: &str = r"C:\work\captures";
/// A run is one line of `cmd.exe`, at most 8,191 characters.
const BATCH: usize = 40;
const SCREEN: (u32, u32) = (1920, 1200);
const SAMPLES: [(&str, &str, &str); 1] =
    [("RYN_COMIC_PAGES", "comic-pages", r"C:\work\comic-pages")];

pub fn env_prefix(vars: &[(&str, &str)]) -> String {
    vars.iter()
        .map(|(name, value)| format!("set \"{name}={value}\" & "))
        .collect()
}

fn push_samples(incus: &Incus, vm: &str) -> Result<Vec<(&'static str, &'static str)>> {
    let mut vars = Vec::new();
    for (variable, name, guest) in SAMPLES {
        let Some(folder) = std::env::var_os(variable) else {
            continue;
        };
        let tar = instance_scratch(vm)?.join(format!("{name}.tar"));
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

/// The materials of these screens are those of macOS (`tools/readwyn-vm`, `push_l3d_assets`).
const LIBRARY_3D: &str = "library-3d-";

pub fn default_screens(readwyn_vm: &str) -> Result<Vec<String>> {
    let mut out: Vec<String> = readwyn_vm
        .lines()
        .find_map(|line| line.strip_prefix(r#"    screens="${SCREENS:-"#))
        .and_then(|rest| rest.strip_suffix(r#"}""#))
        .map(|list| {
            list.split_whitespace()
                .filter(|s| !s.starts_with(LIBRARY_3D))
                .map(str::to_owned)
                .collect()
        })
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

pub fn batches(themes: &[String], screens: &[String]) -> Vec<Vec<String>> {
    let pairs: Vec<String> = themes
        .iter()
        .flat_map(|t| screens.iter().map(move |s| format!("{t}:{s}")))
        .collect();
    pairs.chunks(BATCH).map(<[String]>::to_vec).collect()
}

/// A window of the installed app covers the windows of the captures.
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
    // A new test VM has a screen of 1280 × 800, smaller than the windows of some screens (1920 ×
    // 1000).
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
    pull_captures(incus, &vm, out)?;
    println!("{}", out.display());
    Ok(i32::from(failed > 0))
}

pub fn pull_captures(incus: &Incus, vm: &str, out: &Path) -> Result<()> {
    std::fs::create_dir_all(out).map_err(|e| format!("{}: {e}", out.display()))?;
    let tar = instance_scratch(vm)?.join("captures.tar");
    if !incus.pull(vm, r"C:\work\captures.tar", &tar)? {
        return Err("the captures did not come back".into());
    }
    let file = std::fs::File::open(&tar).map_err(|e| e.to_string())?;
    tar::Archive::new(file)
        .unpack(out)
        .map_err(|e| format!("{}: {e}", out.display()))
}

#[cfg(test)]
#[path = "capture_tests.rs"]
mod tests;
