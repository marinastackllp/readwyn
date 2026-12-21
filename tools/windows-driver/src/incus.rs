//! The calls of the `incus` client for the Windows VMs and the Linux check container: the
//! shared client of `ryn-incus` (`tools/incus`, the remote, the state, the address) and the
//! exec, the copies, and the PowerShell scripts of this driver.

use std::io::{Read, Write};
use std::path::Path;
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};

pub use ryn_incus::Result;

/// The size of a part of a large push.
pub const PART: u64 = 64 << 20;
/// The tries of each push of a part.
const TRIES: usize = 3;

/// How long an exec waits for an agent that Incus reports as not running before it ends.
pub const SILENT_EXEC: Duration = Duration::from_secs(5 * 60);

/// How often the watchdog of an exec asks Incus about the agent.
const WATCH: Duration = Duration::from_secs(60);

/// The silence of the agent after one more look of the watchdog: it grows while Incus says
/// that the agent does not run, and starts again when the agent runs or Incus does not
/// answer.
pub fn next_silence(silent: Duration, running: Option<bool>) -> Duration {
    match running {
        Some(false) => silent + WATCH,
        _ => Duration::ZERO,
    }
}

/// The guest path of part `index` of `guest`.
pub fn part_name(guest: &str, index: u64) -> String {
    format!("{guest}.part{index}")
}

/// The PowerShell script that joins the `count` parts of `guest` into `guest` and removes
/// them.
pub fn join_script(guest: &str, count: u64) -> String {
    let path = guest.replace('/', "\\");
    format!(
        r#"$out = [IO.File]::Create({out})
for ($i = 0; $i -lt {count}; $i++) {{
    $part = {out} + ".part$i"
    $in = [IO.File]::OpenRead($part)
    $in.CopyTo($out)
    $in.Close()
    Remove-Item $part
}}
$out.Close()
exit 0"#,
        out = crate::ps::quote(&path),
    )
}

/// The bash command that joins the `count` parts of `guest` (a Linux path) into `guest`
/// and removes them.
pub fn join_bash(guest: &str, count: u64) -> String {
    let parts: Vec<String> = (0..count)
        .map(|i| format!("'{}'", part_name(guest, i)))
        .collect();
    format!(
        "set -e; cat {parts} > '{guest}'; rm -f {parts}",
        parts = parts.join(" ")
    )
}

/// The bash command that succeeds only if `guest` (a Linux path) has `size` bytes.
pub fn size_check_bash(guest: &str, size: u64) -> String {
    format!("test \"$(stat -c %s '{guest}')\" = {size}")
}

/// The PowerShell script that ends with 3 unless `guest` has `size` bytes.
pub fn size_check_script(guest: &str, size: u64) -> String {
    format!(
        "if ((Get-Item -LiteralPath {}).Length -ne {size}) {{ exit 3 }}\nexit 0",
        crate::ps::quote(&guest.replace('/', "\\"))
    )
}

/// True if `stderr` of the incus client holds an error of the connection to the server, not
/// an error of the command in the instance: the command may not have run, or may still run.
pub fn is_connection_error(stderr: &str) -> bool {
    stderr.lines().any(|line| {
        line.strip_prefix("Error: ").is_some_and(|rest| {
            rest.starts_with("Post \"https://")
                || rest.starts_with("Get \"https://")
                || rest.starts_with("Lost connection")
                || rest.starts_with("unexpected EOF")
                || rest.starts_with("read tcp")
                || rest.starts_with("Unable to connect")
                // The agent of the VM does not answer: it comes back, or a restart of the
                // VM brings it back (docs/platforms/vm-windows.md, "A silent agent").
                || rest.starts_with("dial vsock")
                || rest.starts_with("VM agent isn't currently running")
                || rest.starts_with("Failed to connect to the agent")
                || rest.starts_with("Failed getting instance SFTP connection")
        })
    })
}

/// The client of `ryn-incus` with the calls of the Windows VMs and of the Linux check
/// container.
pub struct Incus(ryn_incus::Incus);

impl std::ops::Deref for Incus {
    type Target = ryn_incus::Incus;

    fn deref(&self) -> &ryn_incus::Incus {
        &self.0
    }
}

impl Incus {
    /// The client for the remote of `READWYN_INCUS_REMOTE`, else for the default remote.
    pub fn new() -> Result<Self> {
        ryn_incus::Incus::new().map(Self)
    }

    /// Runs a program in the VM through the agent, with the output on this terminal.
    /// Returns the exit status of the program.
    pub fn exec(
        &self,
        vm: &str,
        cwd: Option<&str>,
        env: &[(&str, &str)],
        cmd: &[&str],
    ) -> Result<i32> {
        let name = self.name(vm);
        let mut c = self.command(&["exec", &name]);
        if let Some(cwd) = cwd {
            c.args(["--cwd", cwd]);
        }
        for (k, v) in env {
            c.args(["--env", &format!("{k}={v}")]);
        }
        c.arg("--").args(cmd);
        let mut child = c
            .stdin(Stdio::null())
            .stderr(Stdio::piped())
            .spawn()
            .map_err(|e| format!("incus exec: {e}"))?;
        let pid = child.id();
        let finished = AtomicBool::new(false);
        let ended = AtomicBool::new(false);
        let (errors, status) = std::thread::scope(|scope| {
            // The watchdog: an exec whose agent stops answering never ends by itself
            // (docs/platforms/vm-windows.md, "A silent agent").
            scope.spawn(|| {
                let mut silent = Duration::ZERO;
                while silent < SILENT_EXEC {
                    for _ in 0..WATCH.as_secs() {
                        if finished.load(Ordering::SeqCst) {
                            return;
                        }
                        std::thread::sleep(Duration::from_secs(1));
                    }
                    silent = next_silence(silent, self.agent_running(vm));
                }
                ended.store(true, Ordering::SeqCst);
                let _ = Command::new("kill").arg(pid.to_string()).status();
            });
            // The errors pass through, and the driver keeps them to tell an error of the
            // connection from an error of the command.
            let mut errors = String::new();
            if let Some(stderr) = child.stderr.take() {
                for line in std::io::BufRead::lines(std::io::BufReader::new(stderr))
                    .map_while(std::result::Result::ok)
                {
                    eprintln!("{line}");
                    errors.push_str(&line);
                    errors.push('\n');
                }
            }
            let status = child.wait();
            finished.store(true, Ordering::SeqCst);
            (errors, status)
        });
        let status = status.map_err(|e| format!("incus exec: {e}"))?;
        if ended.load(Ordering::SeqCst) {
            return Err(format!(
                "the agent of {vm} did not answer for {} s: the exec ended",
                SILENT_EXEC.as_secs()
            ));
        }
        let code = status.code().unwrap_or(-1);
        if code != 0 && is_connection_error(&errors) {
            return Err(format!(
                "the connection to the server dropped: {}",
                errors.trim()
            ));
        }
        Ok(code)
    }

    /// Copies a file of this Mac into the VM. `guest` is a Windows path with `/`. A file
    /// larger than [`PART`] goes in parts, each with [`TRIES`] tries, and the VM joins
    /// them: a long push breaks when the connection to the server drops for a moment.
    pub fn push(&self, local: &Path, vm: &str, guest: &str) -> Result<()> {
        let guest = guest.replace('\\', "/");
        let size = std::fs::metadata(local)
            .map_err(|e| format!("{}: {e}", local.display()))?
            .len();
        if size <= PART {
            return self.push_whole(local, vm, &guest);
        }
        // The parts of a large file join in the guest: the size of the result decides
        // (docs/platforms/vm-windows.md, "The memory of the server").
        let mut last = String::new();
        for _ in 0..TRIES {
            match self.push_once(local, vm, &guest, size) {
                Ok(()) => {}
                Err(e) => {
                    last = e;
                    continue;
                }
            }
            let code = if guest.starts_with('/') {
                self.exec(
                    vm,
                    None,
                    &[],
                    &["bash", "-c", &size_check_bash(&guest, size)],
                )
            } else {
                self.ps(vm, &size_check_script(&guest, size), &std::env::temp_dir())
            };
            match code {
                Ok(0) => return Ok(()),
                Ok(code) => last = format!("{guest} is not {size} bytes in {vm} ({code})"),
                Err(e) => last = e,
            }
        }
        Err(last)
    }

    fn push_once(&self, local: &Path, vm: &str, guest: &str, size: u64) -> Result<()> {
        // A folder of this process: two runs of the driver at one time do not share parts.
        let dir = std::env::temp_dir().join(format!("ryn-windows-parts-{}", std::process::id()));
        std::fs::create_dir_all(&dir).map_err(|e| format!("{}: {e}", dir.display()))?;
        let mut input = std::fs::File::open(local).map_err(|e| e.to_string())?;
        let count = size.div_ceil(PART);
        for index in 0..count {
            let part = dir.join(format!("part-{index}"));
            {
                let mut out = std::fs::File::create(&part).map_err(|e| e.to_string())?;
                std::io::copy(&mut (&mut input).take(PART), &mut out).map_err(|e| e.to_string())?;
            }
            let pushed = self.push_whole(&part, vm, &part_name(guest, index));
            let _ = std::fs::remove_file(&part);
            pushed?;
        }
        // A guest path from `/` is of a Linux container; another one is of Windows.
        let code = if guest.starts_with('/') {
            self.exec(vm, None, &[], &["bash", "-c", &join_bash(guest, count)])?
        } else {
            self.ps(vm, &join_script(guest, count), &dir)?
        };
        if code == 0 {
            Ok(())
        } else {
            Err(format!("the parts of {guest} did not join ({code})"))
        }
    }

    fn push_whole(&self, local: &Path, vm: &str, guest: &str) -> Result<()> {
        let target = format!("{}/{guest}", self.name(vm));
        let local = local.to_str().ok_or("a local path that is not UTF-8")?;
        let mut last = String::new();
        for _ in 0..TRIES {
            match self.run(&["file", "push", "--quiet", local, &target]) {
                Ok(()) => return Ok(()),
                Err(e) => {
                    last = e;
                    // The connection to the server can drop, and the VM can restart: wait
                    // for its agent before the next try.
                    std::thread::sleep(Duration::from_secs(5));
                    let _ = self.wait_agent(vm, Duration::from_secs(600));
                }
            }
        }
        Err(last)
    }

    /// Copies a file of the VM to this Mac. Returns false if the VM has no such file.
    pub fn pull(&self, vm: &str, guest: &str, local: &Path) -> Result<bool> {
        let source = format!("{}/{}", self.name(vm), guest.replace('\\', "/"));
        let local = local.to_str().ok_or("a local path that is not UTF-8")?;
        let out = self
            .command(&["file", "pull", "--quiet", &source, local])
            .stdin(Stdio::null())
            .output()
            .map_err(|e| format!("incus: {e}"))?;
        Ok(out.status.success())
    }

    /// Runs a PowerShell script in the VM as SYSTEM. The script goes in as a file, so a
    /// statement can span lines. The environment of the machine is read again first:
    /// the agent keeps the environment of its own start. Returns the exit status. A short
    /// script runs again after an error of the connection, so each script of the driver must
    /// be safe to run twice.
    pub fn ps(&self, vm: &str, script: &str, scratch: &Path) -> Result<i32> {
        // A name of this process: two runs of the driver at one time do not share a script.
        let name = format!("ryn-windows-{}.ps1", std::process::id());
        let file = scratch.join(&name);
        let mut f = std::fs::File::create(&file).map_err(|e| format!("{}: {e}", file.display()))?;
        // A BOM tells Windows PowerShell 5.1 that the file is UTF-8.
        f.write_all(b"\xEF\xBB\xBF")
            .and_then(|_| f.write_all(crate::ps::with_prelude(script).as_bytes()))
            .map_err(|e| format!("{}: {e}", file.display()))?;
        drop(f);
        let guest = format!("C:/Windows/Temp/{name}");
        self.push(&file, vm, &guest)?;
        let windows_path = guest.replace('/', "\\");
        let command = [
            "powershell",
            "-NoProfile",
            "-NonInteractive",
            "-ExecutionPolicy",
            "Bypass",
            "-File",
            &windows_path,
        ];
        // A script runs again after an error of the connection: the scripts of the driver
        // can run twice (a long command runs as a job, `job.rs`).
        let mut last = String::new();
        for _ in 0..TRIES {
            match self.exec(vm, None, &[], &command) {
                Ok(code) => return Ok(code),
                Err(e) => last = e,
            }
            std::thread::sleep(Duration::from_secs(5));
            if self.wait_agent(vm, Duration::from_secs(600)).is_err() {
                // An agent that stays silent comes back only with a new start of the VM
                // (docs/platforms/vm-windows.md, "A silent agent").
                eprintln!("the agent of {vm} stays silent: restart of the VM");
                let _ = self.run(&["restart", "--force", &self.name(vm)]);
                let _ = self.wait_agent(vm, Duration::from_secs(600));
            }
        }
        Err(last)
    }

    /// True if the agent of the VM answers `cmd /c ver` within `limit`. A hung agent never
    /// answers: the exec is ended after `limit`.
    pub fn answers(&self, vm: &str, limit: Duration) -> bool {
        let name = self.name(vm);
        let Ok(mut child) = self
            .command(&["exec", &name, "--", "cmd", "/c", "ver"])
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()
        else {
            return false;
        };
        let start = Instant::now();
        loop {
            match child.try_wait() {
                Ok(Some(status)) => return status.success(),
                Ok(None) if start.elapsed() < limit => {
                    std::thread::sleep(Duration::from_millis(250));
                }
                _ => {
                    let _ = child.kill();
                    let _ = child.wait();
                    return false;
                }
            }
        }
    }

    /// Waits until the agent of the VM answers.
    pub fn wait_agent(&self, vm: &str, limit: Duration) -> Result<()> {
        let start = Instant::now();
        let name = self.name(vm);
        loop {
            let ok = self
                .command(&["exec", &name, "--", "cmd", "/c", "ver"])
                .stdin(Stdio::null())
                .stdout(Stdio::null())
                .stderr(Stdio::null())
                .status()
                .map(|s| s.success())
                .unwrap_or(false);
            if ok {
                return Ok(());
            }
            if start.elapsed() > limit {
                return Err(format!(
                    "the agent of {vm} did not answer in {} s",
                    limit.as_secs()
                ));
            }
            std::thread::sleep(Duration::from_secs(10));
        }
    }
}

#[cfg(test)]
#[path = "incus_tests.rs"]
mod tests;
