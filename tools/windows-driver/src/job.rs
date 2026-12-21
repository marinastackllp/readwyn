//! A long script in the build VM as a job: a scheduled task of `SYSTEM` runs it, writes its
//! output to `C:\work\jobs\<id>.log` and then its status to `<id>.done`, and the driver
//! waits for that file (docs/platforms/vm-windows.md, "A long exec"). An `incus exec` of hours breaks
//! when the connection to the server drops for a moment; the job goes on, and the driver
//! reads its files after the drop.

use std::io::Write;
use std::time::{Duration, Instant};

use crate::incus::{Incus, Result};
use crate::{ps, scratch};

/// The folder of the jobs in the VM.
const JOBS: &str = r"C:\work\jobs";

/// The `cmd.exe` file of the task: it runs the script of the job and writes its status.
pub fn runner_cmd(id: &str) -> String {
    format!(
        "@echo off\r\npowershell -NoProfile -NonInteractive -ExecutionPolicy Bypass -File {JOBS}\\{id}.ps1 > {JOBS}\\{id}.log 2>&1\r\necho %errorlevel% > {JOBS}\\{id}.done\r\n"
    )
}

/// The script that starts the task `id` as `SYSTEM`.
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

/// Starts a job with `start`, at most three times. A start whose answer is lost (the
/// connection to the server dropped) can still have started the job: `started` tells, after
/// `wait`, so that no job runs twice.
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

/// The status in a `.done` file.
pub fn parse_status(text: &str) -> Option<i32> {
    text.trim_start_matches('\u{feff}').trim().parse().ok()
}

/// How long the agent of the VM can stay silent during a job before [`run_resumable`]
/// restarts the VM: the agent of a Windows VM hung during long test runs and did not come
/// back by itself (docs/platforms/vm-windows.md, "A silent agent").
pub const SILENCE: Duration = Duration::from_secs(10 * 60);

/// The restarts of the VM that [`run_resumable`] makes for one job.
pub const RESTARTS: u32 = 5;

/// What the wait for a job does after `silent` of failed reads of its files.
#[derive(Debug, PartialEq, Eq)]
pub enum Silence {
    Wait,
    Restart,
    GiveUp,
}

/// [`Silence::Restart`] after [`SILENCE`], at most [`RESTARTS`] times. A job that cannot
/// go on where it stopped gives up after [`SILENCE`]: its VM restarted or hangs.
pub fn on_silence(silent: Duration, restarts: u32, resumable: bool) -> Silence {
    if silent < SILENCE {
        Silence::Wait
    } else if resumable && restarts < RESTARTS {
        Silence::Restart
    } else {
        Silence::GiveUp
    }
}

/// Runs `script` (PowerShell, without the prelude) in `vm` as a job, waits for it, prints
/// its output, and returns its status. The script must go on where it stopped, or make the
/// same result again: if the agent of the VM stays silent for [`SILENCE`], the VM restarts
/// and the same job starts again.
pub fn run_resumable(incus: &Incus, vm: &str, script: &str) -> Result<i32> {
    run_job(incus, vm, script, true)
}

fn run_job(incus: &Incus, vm: &str, script: &str, resumable: bool) -> Result<i32> {
    let id = format!("ryn-job-{}", std::process::id());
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
    let status = loop {
        std::thread::sleep(Duration::from_secs(15));
        // A pull that fails (the connection dropped) is a try that found nothing.
        if incus
            .pull(vm, &guest(&format!("{id}.done")), &done)
            .unwrap_or(false)
        {
            break std::fs::read_to_string(&done)
                .ok()
                .and_then(|t| parse_status(&t));
        }
        if incus.answers(vm, Duration::from_secs(30)) {
            heard = Instant::now();
        } else {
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
