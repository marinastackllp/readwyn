//! A process of the agent has no visible desktop: `run` uses a scheduled task with the logon type
//! Interactive.

use std::path::Path;
use std::time::{Duration, Instant};

use crate::incus::{ANSWER_LIMIT, Incus, Result};
use crate::{TREE, instance_scratch, ps, scratch};

pub const USER: &str = "readwyn";
/// The device plays in real time, so a speech ends by itself, and no sound reaches the host.
const SOUND: &str = "-audiodev none,id=ryn-audio -device ich9-intel-hda,id=ryn-hda -device hda-output,bus=ryn-hda.0,audiodev=ryn-audio";
/// With the 12 GiB of the profile `windows` and the page file of Windows (2.4 GB), a test run took
/// all the memory, and the agent stopped answering.
pub const LIMITS: [&str; 2] = ["limits.cpu=8", "limits.memory=16GiB"];

const PREPARE: &str = include_str!("../guest/prepare-test.ps1");

pub fn test_vm() -> String {
    crate::win_vm()
}

pub fn fresh(incus: &Incus) -> Result<i32> {
    let vm = test_vm();
    if incus.state(&vm).is_some() {
        incus.run(&["delete", "--force", &incus.name(&vm)])?;
    }
    incus.run(&[
        "launch",
        crate::IMAGE,
        &incus.name(&vm),
        "--vm",
        "-p",
        "default",
        "-p",
        "windows",
        "-c",
        &format!("raw.qemu={SOUND}"),
        "-c",
        LIMITS[0],
        "-c",
        LIMITS[1],
    ])?;
    incus.wait_agent(&vm, Duration::from_secs(600))?;
    let code = incus.ps(&vm, PREPARE, &scratch()?)?;
    if code != 0 {
        return Ok(code);
    }
    // The page file of the preparation takes effect after a start.
    incus.run(&["restart", &incus.name(&vm)])?;
    settle(incus, &vm)?;
    Ok(0)
}

pub const STABLE: Duration = Duration::from_secs(4 * 60);

pub const SILENT_FRESH: Duration = Duration::from_secs(4 * 60);

#[derive(Debug, PartialEq, Eq)]
pub enum Settle {
    Wait,
    Done,
    Restart,
}

pub fn settle_step(stable: Duration, silent: Option<Duration>) -> Settle {
    match silent {
        Some(silent) if silent >= SILENT_FRESH => Settle::Restart,
        Some(_) => Settle::Wait,
        None if stable >= STABLE => Settle::Done,
        None => Settle::Wait,
    }
}

/// Windows ends its first start with a restart of its own a minute or two after the agent first
/// answers, and after it the agent can stay silent. A job that starts before that restart never
/// runs.
fn settle(incus: &Incus, vm: &str) -> Result<()> {
    let start = Instant::now();
    let mut boot: Option<String> = None;
    let mut stable_since = Instant::now();
    let mut silent_since: Option<Instant> = None;
    while start.elapsed() < Duration::from_secs(30 * 60) {
        std::thread::sleep(Duration::from_secs(20));
        let now = boot_time(incus, vm);
        match &now {
            Some(time) => {
                silent_since = None;
                if boot.as_ref() != Some(time) {
                    boot = now.clone();
                    stable_since = Instant::now();
                }
            }
            None => {
                silent_since.get_or_insert_with(Instant::now);
            }
        }
        match settle_step(
            stable_since.elapsed(),
            silent_since.map(|since| since.elapsed()),
        ) {
            Settle::Done => return Ok(()),
            Settle::Wait => {}
            Settle::Restart => {
                eprintln!("fresh: the agent of {vm} stays silent: restart of the VM");
                incus.run(&["restart", "--force", &incus.name(vm)])?;
                silent_since = None;
                boot = None;
            }
        }
    }
    Err(format!("{vm} did not settle in 30 minutes"))
}

fn boot_time(incus: &Incus, vm: &str) -> Option<String> {
    if !incus.answers(vm, ANSWER_LIMIT) {
        return None;
    }
    let mut question = incus.command(&[
        "exec",
        &incus.name(vm),
        "--",
        "powershell",
        "-NoProfile",
        "-Command",
        "(Get-CimInstance Win32_OperatingSystem).LastBootUpTime.ToString('o')",
    ]);
    let out = ryn_incus::output_within(&mut question, Duration::from_secs(120))?;
    let text = String::from_utf8_lossy(&out).trim().to_owned();
    (!text.is_empty()).then_some(text)
}

pub const PACKAGE_DIR: &str = r"C:\work\package";

pub fn trust_script() -> String {
    format!(
        r#"Import-Certificate -FilePath {PACKAGE_DIR}\readwyn-test.cer -CertStoreLocation Cert:\LocalMachine\TrustedPeople | Out-Null
exit 0"#
    )
}

pub fn run_in_session(incus: &Incus, vm: &str, command: &str, limit: Duration) -> Result<i32> {
    let id = run_id();
    let script = session_script(command, &id);
    let code = incus.ps(vm, &script, &scratch()?)?;
    if code != 0 {
        return Err(format!("the task did not start ({code})"));
    }
    wait_for_run(incus, vm, &id, limit)
}

/// A process that an earlier run started can still hold the files of its run: the name is unique.
fn run_id() -> String {
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_millis())
        .unwrap_or_default();
    format!("{}-{now}", std::process::id())
}

const RUNS: &str = r"C:\work\runs";

/// A task that runs does not start again: stop it first.
pub fn session_script(command: &str, id: &str) -> String {
    format!(
        r#"$lines = @('@echo off', 'cd /d {tree}', ({command} + ' > {RUNS}\{id}.log 2>&1'), 'echo %errorlevel% > {RUNS}\{id}.done')
New-Item -ItemType Directory -Force -Path {RUNS} | Out-Null
Stop-ScheduledTask -TaskName ryn-run -ErrorAction SilentlyContinue
Set-Content -Path {RUNS}\{id}.cmd -Value $lines -Encoding Ascii
$action = New-ScheduledTaskAction -Execute "conhost.exe" -Argument "--headless {RUNS}\{id}.cmd"
$principal = New-ScheduledTaskPrincipal -UserId {user} -LogonType Interactive -RunLevel Highest
$settings = New-ScheduledTaskSettingsSet -ExecutionTimeLimit (New-TimeSpan -Hours 12) -AllowStartIfOnBatteries
Register-ScheduledTask -TaskName ryn-run -Action $action -Principal $principal -Settings $settings -Force | Out-Null
Start-ScheduledTask -TaskName ryn-run
exit 0"#,
        tree = TREE,
        command = ps::quote(command),
        user = USER,
    )
}

fn wait_for_run(incus: &Incus, vm: &str, id: &str, limit: Duration) -> Result<i32> {
    let done = instance_scratch(vm)?.join(format!("{id}.done"));
    let start = Instant::now();
    while start.elapsed() < limit {
        std::thread::sleep(Duration::from_secs(2));
        if incus
            .pull(vm, &format!(r"{RUNS}\{id}.done"), &done)
            .unwrap_or(false)
        {
            break;
        }
    }
    let log = instance_scratch(vm)?.join(format!("{id}.log"));
    if incus
        .pull(vm, &format!(r"{RUNS}\{id}.log"), &log)
        .unwrap_or(false)
    {
        print!("{}", std::fs::read_to_string(&log).unwrap_or_default());
    }
    let status = std::fs::read_to_string(&done)
        .ok()
        .and_then(|t| t.trim().parse::<i32>().ok());
    for file in [&done, &log] {
        let _ = std::fs::remove_file(file);
    }
    status.ok_or_else(|| format!("the command did not end in {} s", limit.as_secs()))
}

pub fn helper() -> String {
    crate::xwin::vm_path(&format!(
        "{}/{}/debug/ryn-win-session.exe",
        crate::xwin::STATIC_TARGET_DIR,
        crate::xwin::TARGET
    ))
}

/// This link always gives the newest version.
pub const REDIST_URL: &str = "https://aka.ms/vs/17/release/vc_redist.x64.exe";

pub fn microsoft_signed(file: &str) -> String {
    let name = file.rsplit(['\\', '/']).next().unwrap_or(file);
    format!(
        r#"$signature = Get-AuthenticodeSignature -FilePath {path}
if ($signature.Status -ne "Valid" -or $signature.SignerCertificate.Subject -notmatch "O=Microsoft Corporation") {{
    Write-Output ({message} + $signature.Status)
    exit 1
}}"#,
        path = ps::quote(file),
        message = ps::quote(&format!("{name} has no valid signature of Microsoft: ")),
    )
}

/// 3010 is a success that a restart completes; the runtime works without it.
pub fn vcredist_script() -> String {
    format!(
        r#"$ErrorActionPreference = "Continue"
$dir = "C:\work\redist"
New-Item -ItemType Directory -Force -Path $dir | Out-Null
$exe = Join-Path $dir "vc_redist.x64.exe"
& curl.exe -sS --fail -L -o $exe "{REDIST_URL}"
if ($LASTEXITCODE -ne 0) {{ Write-Output "the download of the runtime failed"; exit $LASTEXITCODE }}
{signed}
$p = Start-Process -Wait -PassThru $exe -ArgumentList "/install /quiet /norestart"
if ($p.ExitCode -eq 3010) {{ exit 0 }}
exit $p.ExitCode"#,
        signed = microsoft_signed(r"C:\work\redist\vc_redist.x64.exe"),
    )
}

pub const HAS_VCREDIST: &str = r#"$key = "HKLM:\SOFTWARE\Microsoft\VisualStudio\14.0\VC\Runtimes\x64"
if ((Get-ItemProperty -Path $key -ErrorAction SilentlyContinue).Installed -eq 1) { exit 0 }
exit 1"#;

pub fn vcredist(incus: &Incus) -> Result<i32> {
    let vm = test_vm();
    crate::up(incus, &vm)?;
    incus.ps(&vm, &vcredist_script(), &scratch()?)
}

pub fn ensure_vcredist(incus: &Incus, vm: &str) -> Result<()> {
    if incus.ps(vm, HAS_VCREDIST, &scratch()?)? == 0 {
        return Ok(());
    }
    eprintln!("{vm} has no Visual C++ runtime: installing it");
    match incus.ps(vm, &vcredist_script(), &scratch()?)? {
        0 => Ok(()),
        code => Err(format!("the install of the runtime ended with {code}")),
    }
}

pub fn shot(incus: &Incus, out: &Path) -> Result<i32> {
    let code = do_and_shot(incus, &test_vm(), &[], out, Duration::from_secs(60))?;
    if code == 0 {
        println!("{}", out.display());
    }
    Ok(code)
}

pub fn do_line(words: &[String], file: &str) -> String {
    let mut line = vec![helper(), "do".to_owned()];
    line.extend(words.iter().cloned());
    line.extend(["shot".to_owned(), file.to_owned()]);
    cmd_line(&line)
}

pub fn do_and_shot(
    incus: &Incus,
    vm: &str,
    words: &[String],
    out: &Path,
    limit: Duration,
) -> Result<i32> {
    let file = format!(r"{RUNS}\shot-{}.png", run_id());
    let code = run_in_session(incus, vm, &do_line(words, &file), limit)?;
    if code == 0 && !incus.pull(vm, &file, out)? {
        return Err("no capture".into());
    }
    Ok(code)
}

pub fn cmd_line(words: &[String]) -> String {
    words
        .iter()
        .map(|w| {
            if w.is_empty() || w.contains([' ', '"', '&', '|', '<', '>', '^']) {
                format!("\"{}\"", w.replace('"', "\"\""))
            } else {
                w.clone()
            }
        })
        .collect::<Vec<_>>()
        .join(" ")
}

#[cfg(test)]
#[path = "testvm_tests.rs"]
mod tests;
