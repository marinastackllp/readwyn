//! The Windows VM of a lease (`READWYN_WIN_VM`): it runs what the build container built
//! (docs/platforms/vm-windows.md).
//!
//! - `fresh` makes the VM again from the image, with a sound device whose sound goes
//!   nowhere.
//! - `run` starts a command in the desktop session of the user that the image logs on: a
//!   process of the agent has no visible desktop. A scheduled task with the logon type
//!   Interactive runs it; its output goes to a file, and the driver waits for that file.
//! - `vcredist` installs the Visual C++ runtime, which the programs of the builds need.

use std::path::Path;
use std::time::{Duration, Instant};

use crate::incus::{Incus, Result};
use crate::{TREE, ps, scratch};

/// The user that the image logs on.
pub const USER: &str = "readwyn";
/// The QEMU options of the sound device: Intel HDA with a back end that plays nothing. The
/// device plays in real time, so a speech ends by itself, and no sound reaches the host.
const SOUND: &str = "-audiodev none,id=ryn-audio -device ich9-intel-hda,id=ryn-hda -device hda-output,bus=ryn-hda.0,audiodev=ryn-audio";
/// The size of a Windows VM: it runs the test binaries of the whole workspace, as the build
/// VMs did with 12 vCPU and 16 GiB. With the 12 GiB of the profile `windows` and the page file
/// of Windows (2.4 GB), a test run took all the memory of the VM and its agent stopped
/// answering (2026-12-02). `prepare-test.ps1` sets a page file of 16 GB.
pub const LIMITS: [&str; 2] = ["limits.cpu=8", "limits.memory=16GiB"];

/// The guest steps of a new test VM: no sleep, no lock screen, and no prompt of Windows on
/// the screen of a check.
const PREPARE: &str = include_str!("../guest/prepare-test.ps1");

/// The Windows VM: [`crate::win_vm`].
pub fn test_vm() -> String {
    crate::win_vm()
}

/// Makes the test VM again from the image.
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

/// How long the start time of a new VM must stay the same before `fresh` ends.
pub const STABLE: Duration = Duration::from_secs(4 * 60);

/// How long the agent of a new VM can stay silent before `fresh` restarts the VM.
pub const SILENT_FRESH: Duration = Duration::from_secs(4 * 60);

/// What [`settle`] does after a look at a new VM.
#[derive(Debug, PartialEq, Eq)]
pub enum Settle {
    Wait,
    Done,
    Restart,
}

/// The step of [`settle`]: `stable` is how long the start time stayed the same while the
/// agent answered, and `silent` how long the agent did not answer (`None` if it answers).
pub fn settle_step(stable: Duration, silent: Option<Duration>) -> Settle {
    match silent {
        Some(silent) if silent >= SILENT_FRESH => Settle::Restart,
        Some(_) => Settle::Wait,
        None if stable >= STABLE => Settle::Done,
        None => Settle::Wait,
    }
}

/// Waits until a new VM stops restarting itself. Windows ends its first start with a
/// restart of its own a minute or two after the agent first answers (the event 1074 of
/// `CloudExperienceHostBroker.exe`, "Reconfiguration"), and after it the agent can stay
/// silent (docs/platforms/vm-windows.md, "A VM after `fresh`"). A job that starts before that restart
/// never runs. So `fresh` ends only when the start time of Windows stayed the same for
/// [`STABLE`], and it restarts a VM whose agent stays silent for [`SILENT_FRESH`].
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

/// The start time of Windows in the VM, or `None` if the agent does not answer.
fn boot_time(incus: &Incus, vm: &str) -> Option<String> {
    if !incus.answers(vm, Duration::from_secs(30)) {
        return None;
    }
    let out = incus
        .output(&[
            "exec",
            &incus.name(vm),
            "--",
            "powershell",
            "-NoProfile",
            "-Command",
            "(Get-CimInstance Win32_OperatingSystem).LastBootUpTime.ToString('o')",
        ])
        .ok()?;
    let text = String::from_utf8_lossy(&out).trim().to_owned();
    (!text.is_empty()).then_some(text)
}

/// The folder of the packages in the test VM.
pub const PACKAGE_DIR: &str = r"C:\work\package";

/// The script of the test VM that trusts the test certificate of the packages, for the
/// whole machine (docs/platforms/windows.md, "The package").
pub fn trust_script() -> String {
    format!(
        r#"Import-Certificate -FilePath {PACKAGE_DIR}\readwyn-test.cer -CertStoreLocation Cert:\LocalMachine\TrustedPeople | Out-Null
exit 0"#
    )
}

/// Runs `command` (a line of `cmd.exe`) in the desktop session of the test VM, in the
/// tree, and waits for it. Prints its output. Returns its exit status.
pub fn run_in_session(incus: &Incus, vm: &str, command: &str, limit: Duration) -> Result<i32> {
    let id = run_id();
    let script = session_script(command, &id);
    let code = incus.ps(vm, &script, &scratch()?)?;
    if code != 0 {
        return Err(format!("the task did not start ({code})"));
    }
    wait_for_run(incus, vm, &id, limit)
}

/// The name of the files of a run: unique, so that a process that a run started and that
/// still holds the files of its run (an app keeps the handle of the log) does not take the
/// output of the next run.
fn run_id() -> String {
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_millis())
        .unwrap_or_default();
    format!("{}-{now}", std::process::id())
}

/// The folder of the files of the runs in the test VM.
const RUNS: &str = r"C:\work\runs";

/// The script that starts `command` in the desktop session as the task `ryn-run`, with the
/// files `C:\work\runs\<id>.cmd`, `.log`, and `.done`. A run that still goes on stops first:
/// a task that runs does not start again.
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

/// Waits for the run `id` of `run_in_session`, prints its output, and returns its status.
fn wait_for_run(incus: &Incus, vm: &str, id: &str, limit: Duration) -> Result<i32> {
    let done = scratch()?.join("run.done");
    let _ = std::fs::remove_file(&done);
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
    let log = scratch()?.join("run.log");
    if incus
        .pull(vm, &format!(r"{RUNS}\{id}.log"), &log)
        .unwrap_or(false)
    {
        print!("{}", std::fs::read_to_string(&log).unwrap_or_default());
    }
    let status = std::fs::read_to_string(&done)
        .ok()
        .and_then(|t| t.trim().parse::<i32>().ok());
    let _ = std::fs::remove_file(&done);
    status.ok_or_else(|| format!("the command did not end in {} s", limit.as_secs()))
}

/// The helper of the session in the VM: built in the container with the C runtime inside
/// (`+crt-static`), so it runs in a VM without the Visual C++ runtime, as a check of the
/// package needs (docs/platforms/vm-windows.md, "The Visual C++ runtime"). `push-test` and `capture`
/// send it.
pub fn helper() -> String {
    crate::xwin::vm_path(&format!(
        "{}/{}/debug/ryn-win-session.exe",
        crate::xwin::STATIC_TARGET_DIR,
        crate::xwin::TARGET
    ))
}

/// The installer of the Visual C++ runtime of Microsoft: the link that always gives the
/// newest version for Visual Studio 2017 to 2026.
pub const REDIST_URL: &str = "https://aka.ms/vs/17/release/vc_redist.x64.exe";

/// The PowerShell lines that end the script with 1 unless Microsoft signed `file` (a path of
/// the VM): a valid Authenticode signature whose certificate names the organisation
/// Microsoft Corporation.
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

/// The script of the VM that downloads the installer of the runtime, checks that Microsoft
/// signed it, and installs it. 3010 is a success that a restart completes; the runtime
/// works without it.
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

/// The script of the VM that exits with 0 if the runtime is installed.
pub const HAS_VCREDIST: &str = r#"$key = "HKLM:\SOFTWARE\Microsoft\VisualStudio\14.0\VC\Runtimes\x64"
if ((Get-ItemProperty -Path $key -ErrorAction SilentlyContinue).Installed -eq 1) { exit 0 }
exit 1"#;

/// `vcredist`: installs the Visual C++ runtime in the VM. The programs of the builds need
/// it; the package gets it from the framework `Microsoft.VCLibs.140.00.UWPDesktop`.
pub fn vcredist(incus: &Incus) -> Result<i32> {
    let vm = test_vm();
    crate::up(incus, &vm)?;
    incus.ps(&vm, &vcredist_script(), &scratch()?)
}

/// Installs the runtime in `vm` if it has none.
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

/// `shot PATH`: a capture of the screen of the test VM.
pub fn shot(incus: &Incus, out: &Path) -> Result<i32> {
    let code = do_and_shot(incus, &test_vm(), &[], out, Duration::from_secs(60))?;
    if code == 0 {
        println!("{}", out.display());
    }
    Ok(code)
}

/// The command line of the session that runs the actions `words` of `ryn-win-session do`
/// and then writes the screen to `file` of the VM.
pub fn do_line(words: &[String], file: &str) -> String {
    let mut line = vec![helper(), "do".to_owned()];
    line.extend(words.iter().cloned());
    line.extend(["shot".to_owned(), file.to_owned()]);
    cmd_line(&line)
}

/// Runs the actions `words` of `ryn-win-session do` in the desktop session of `vm`, then
/// takes a capture of the screen and copies it to `out` of this machine. Returns the status
/// of the helper. Each capture is a new file of the VM: a capture that fails leaves no old
/// file to pull.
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

/// A command line of `cmd.exe`: each word in double quotes if it has a space or a quote.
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
