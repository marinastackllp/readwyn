//! An `incus exec` of hours breaks when the connection to the server drops for a moment. A
//! scheduled task goes on.

use std::io::Write;
use std::time::{Duration, Instant};

use crate::incus::{ANSWER_LIMIT, Incus, Result};
use crate::{ps, scratch};

const JOBS: &str = r"C:\work\jobs";

fn prefix(command: &str) -> String {
    format!("ryn-job-{command}-")
}

pub fn job_id(command: &str) -> String {
    format!("{}{}", prefix(command), std::process::id())
}

/// The `.done` file ends the wait of a driver that still runs.
pub fn stop_script(command: &str) -> String {
    format!(
        r#"& {{
    $ErrorActionPreference = "Continue"
    $running = @(Get-ScheduledTask -TaskName "{prefix}*" -ErrorAction SilentlyContinue | Where-Object {{ $_.State -eq "Running" }})
    Get-CimInstance Win32_Process | Where-Object {{ $_.CommandLine -like "*{JOBS}\{prefix}*" }} | ForEach-Object {{ & taskkill.exe /T /F /PID $_.ProcessId 2>$null | Out-Null }}
    foreach ($task in $running) {{
        Stop-ScheduledTask -TaskName $task.TaskName -ErrorAction SilentlyContinue
        Set-Content -Path "{JOBS}\$($task.TaskName).done" -Value 1
        Write-Output "the earlier job $($task.TaskName) is stopped: a new run of the same command starts"
    }}
}}"#,
        prefix = prefix(command),
    )
}

pub fn runner_cmd(id: &str) -> String {
    format!(
        "@echo off\r\npowershell -NoProfile -NonInteractive -ExecutionPolicy Bypass -File {JOBS}\\{id}.ps1 > {JOBS}\\{id}.log 2>&1\r\necho %errorlevel% > {JOBS}\\{id}.done\r\n"
    )
}

pub fn start_script(id: &str) -> String {
    format!(
        r#"Remove-Item -Force -ErrorAction SilentlyContinue {JOBS}\{id}.done, {JOBS}\{id}.log
$action = New-ScheduledTaskAction -Execute "{JOBS}\{id}.cmd"
$principal = New-ScheduledTaskPrincipal -UserId SYSTEM -LogonType ServiceAccount -RunLevel Highest
$settings = New-ScheduledTaskSettingsSet -ExecutionTimeLimit (New-TimeSpan -Hours 12) -AllowStartIfOnBatteries
Register-ScheduledTask -TaskName {id} -Action $action -Principal $principal -Settings $settings -Force | Out-Null
Start-ScheduledTask -TaskName {id}
exit 0"#
    )
}

pub fn start_with_retries(
    start: impl Fn() -> Result<i32>,
    started: impl Fn() -> bool,
    wait: Duration,
) -> Result<()> {
    let mut last = String::new();
    for _ in 0..3 {
        match start() {
            Ok(0) => return Ok(()),
            Ok(code) => last = format!("the job did not start ({code})"),
            Err(e) => last = e,
        }
        std::thread::sleep(wait);
        if started() {
            return Ok(());
        }
    }
    Err(last)
}

pub fn parse_status(text: &str) -> Option<i32> {
    text.trim_start_matches('\u{feff}').trim().parse().ok()
}

pub const SILENCE: Duration = Duration::from_secs(10 * 60);

pub const RESTARTS: u32 = 5;

pub const LOOK_PAUSE: Duration = Duration::from_millis(if cfg!(test) { 1 } else { 15_000 });

#[derive(Debug, PartialEq, Eq)]
pub enum Silence {
    Wait,
    Restart,
    GiveUp,
}

pub fn on_silence(silent: Duration, restarts: u32, resumable: bool) -> Silence {
    if silent < SILENCE {
        Silence::Wait
    } else if resumable && restarts < RESTARTS {
        Silence::Restart
    } else {
        Silence::GiveUp
    }
}

/// The job can write its status between the pull and the question for its end: only the next pull
/// proves that the status is missing.
pub fn at_two_looks(ended: &mut bool, now: bool) -> bool {
    std::mem::replace(ended, now) && now
}

fn task_ended(incus: &Incus, vm: &str, id: &str) -> bool {
    let mut question = incus.command(&[
        "exec",
        &incus.name(vm),
        "--",
        "powershell",
        "-NoProfile",
        "-NonInteractive",
        "-Command",
        &format!("(Get-ScheduledTask -TaskName {id}).State"),
    ]);
    ryn_incus::output_within(&mut question, Duration::from_secs(120))
        .is_some_and(|state| String::from_utf8_lossy(&state).trim() == "Ready")
}

/// The script can start again after a restart of the VM: it must go on where it stopped, or make
/// the same result again.
pub fn run_resumable(incus: &Incus, vm: &str, command: &str, script: &str) -> Result<i32> {
    run_job(incus, vm, command, script, true)
}

fn run_job(incus: &Incus, vm: &str, command: &str, script: &str, resumable: bool) -> Result<i32> {
    let id = job_id(command);
    let dir = scratch()?.join(vm).join("jobs");
    std::fs::create_dir_all(&dir).map_err(|e| format!("{}: {e}", dir.display()))?;
    let body = dir.join(format!("{id}.ps1"));
    let mut file = std::fs::File::create(&body).map_err(|e| e.to_string())?;
    // A BOM tells Windows PowerShell 5.1 that the file is UTF-8.
    file.write_all(b"\xEF\xBB\xBF")
        .and_then(|_| file.write_all(ps::with_prelude(script).as_bytes()))
        .map_err(|e| e.to_string())?;
    drop(file);
    let runner = dir.join(format!("{id}.cmd"));
    std::fs::write(&runner, runner_cmd(&id)).map_err(|e| e.to_string())?;
    let guest = |name: &str| format!("C:/work/jobs/{name}");
    incus.ps(
        vm,
        &format!("New-Item -ItemType Directory -Force -Path {JOBS} | Out-Null\nexit 0"),
        &dir,
    )?;
    incus.push(&body, vm, &guest(&format!("{id}.ps1")))?;
    incus.push(&runner, vm, &guest(&format!("{id}.cmd")))?;
    let start_job = || {
        start_with_retries(
            || incus.ps(vm, &start_script(&id), &dir),
            || {
                let test = format!("if (Test-Path {JOBS}\\{id}.log) {{ exit 0 }}\nexit 1");
                matches!(incus.ps(vm, &test, &dir), Ok(0))
            },
            Duration::from_secs(10),
        )
    };
    start_job()?;
    let done = dir.join(format!("{id}.done"));
    let _ = std::fs::remove_file(&done);
    let start = Instant::now();
    let mut heard = Instant::now();
    let mut restarts = 0;
    let mut ended = false;
    let status = loop {
        std::thread::sleep(LOOK_PAUSE);
        let pulled = incus.pull(vm, &guest(&format!("{id}.done")), &done);
        if pulled == Ok(true) {
            break std::fs::read_to_string(&done)
                .ok()
                .and_then(|t| parse_status(&t));
        }
        if incus.answers(vm, ANSWER_LIMIT) {
            heard = Instant::now();
            let now_ended = pulled == Ok(false) && task_ended(incus, vm, &id);
            if at_two_looks(&mut ended, now_ended) {
                if !resumable || restarts >= RESTARTS {
                    break None;
                }
                restarts += 1;
                eprintln!(
                    "job {id} ended without a status: start {} of the job",
                    restarts + 1
                );
                start_job()?;
                ended = false;
            }
        } else {
            ended = false;
            match on_silence(heard.elapsed(), restarts, resumable) {
                Silence::Wait => {}
                Silence::Restart => {
                    restarts += 1;
                    eprintln!(
                        "job {id}: the agent of {vm} was silent for {} s: restart {restarts} of the VM",
                        heard.elapsed().as_secs()
                    );
                    incus.run(&["restart", "--force", &incus.name(vm)])?;
                    incus.wait_agent(vm, Duration::from_secs(600))?;
                    start_job()?;
                    heard = Instant::now();
                }
                Silence::GiveUp => {
                    return Err(format!(
                        "the agent of {vm} stayed silent after {restarts} restarts"
                    ));
                }
            }
        }
        if start.elapsed() > Duration::from_secs(12 * 3600) {
            return Err(format!("the job {id} did not end in 12 hours"));
        }
    };
    let log = dir.join(format!("{id}.log"));
    if incus
        .pull(vm, &guest(&format!("{id}.log")), &log)
        .unwrap_or(false)
    {
        print!(
            "{}",
            String::from_utf8_lossy(&std::fs::read(&log).unwrap_or_default())
        );
    }
    let _ = incus.ps(
        vm,
        &format!("Unregister-ScheduledTask -TaskName {id} -Confirm:$false -ErrorAction SilentlyContinue\nexit 0"),
        &dir,
    );
    status.ok_or_else(|| format!("the job {id} wrote no status"))
}

#[cfg(test)]
#[path = "job_tests.rs"]
mod tests;
