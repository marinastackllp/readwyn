//! What `tools/linux-driver` and `tools/windows-driver` share: the calls of the `incus` client,
//! the cargo commands of a work container, and the seat files of the strangers.

pub mod container;
pub mod drive;
pub mod seat;

use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;

pub use drive::{Drive, again, not_found};

pub type Result<T> = std::result::Result<T, String>;

pub const ANSWER_LIMIT: Duration = Duration::from_secs(30);

pub struct Incus {
    remote: String,
}

impl Incus {
    pub fn named(remote: &str) -> Self {
        Self {
            remote: remote.to_owned(),
        }
    }

    pub fn new() -> Result<Self> {
        if let Some(remote) = std::env::var("READWYN_INCUS_REMOTE")
            .ok()
            .filter(|r| !r.is_empty())
        {
            return Ok(Self { remote });
        }
        let out = Command::new("incus")
            .args(["remote", "get-default"])
            .stdin(Stdio::null())
            .output()
            .map_err(|e| format!("incus: {e}"))?;
        if !out.status.success() {
            return Err("incus remote get-default failed".into());
        }
        let remote = String::from_utf8_lossy(&out.stdout).trim().to_string();
        if remote.is_empty() {
            return Err("the incus client has no default remote".into());
        }
        Ok(Self { remote })
    }

    pub fn remote(&self) -> &str {
        &self.remote
    }

    pub fn name(&self, instance: &str) -> String {
        format!("{}:{instance}", self.remote)
    }

    pub fn command(&self, args: &[&str]) -> Command {
        let mut c = Command::new("incus");
        c.args(args);
        c
    }

    pub fn run(&self, args: &[&str]) -> Result<()> {
        let status = self
            .command(args)
            .stdin(Stdio::null())
            .status()
            .map_err(|e| format!("incus: {e}"))?;
        if status.success() {
            Ok(())
        } else {
            Err(format!("incus {} failed: {status}", args.join(" ")))
        }
    }

    pub fn succeeds(&self, args: &[&str]) -> bool {
        self.command(args)
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .status()
            .is_ok_and(|s| s.success())
    }

    pub fn output(&self, args: &[&str]) -> Result<Vec<u8>> {
        let out = self
            .command(args)
            .stdin(Stdio::null())
            .stderr(Stdio::inherit())
            .output()
            .map_err(|e| format!("incus: {e}"))?;
        if out.status.success() {
            Ok(out.stdout)
        } else {
            Err(format!("incus {} failed: {}", args.join(" "), out.status))
        }
    }

    pub fn instance(&self, instance: &str) -> Result<Option<serde_json::Value>> {
        let remote = format!("{}:", self.remote);
        let mut last = String::new();
        for attempt in 0..5 {
            if attempt > 0 {
                pause(Duration::from_secs(3));
            }
            // Two arguments: `incus list <remote>:<vm>` takes the whole text as a filter of the
            // remote.
            let list = self
                .output(&["list", &remote, instance, "--format", "json"])
                .and_then(|out| {
                    serde_json::from_slice(&out).map_err(|e| format!("incus list: {e}"))
                });
            match list {
                Ok(list) => return Ok(find(&list, instance).cloned()),
                Err(e) => last = e,
            }
        }
        Err(format!("Incus gave no answer about {instance}: {last}"))
    }

    /// None: the server has no such instance.
    pub fn state(&self, instance: &str) -> Result<Option<String>> {
        let info = self.instance(instance)?;
        Ok(info.and_then(|info| info["status"].as_str().map(str::to_string)))
    }

    pub fn ipv4(&self, instance: &str) -> Option<String> {
        ipv4(&self.instance(instance).ok()??)
    }

    /// A VM without a running agent has `processes` -1. This call does not go through the agent, so
    /// it never hangs on it.
    pub fn agent_running(&self, instance: &str) -> Option<bool> {
        let info = self.instance(instance).ok()??;
        Some(info["state"]["processes"].as_i64() != Some(-1))
    }
}

static PAUSES: AtomicBool = AtomicBool::new(true);

/// Each wait for the server or for an instance, before the next look or the next try.
pub fn pause(time: Duration) {
    if PAUSES.load(Ordering::Relaxed) {
        std::thread::sleep(time);
    }
}

/// For a test with a fake `incus`, which needs no time: each later [`pause`] of this process ends
/// at once.
pub fn skip_pauses() {
    PAUSES.store(false, Ordering::Relaxed);
}

pub fn output_within(command: &mut Command, limit: Duration) -> Option<Vec<u8>> {
    let done = ryn_api::child::run(command, None, limit).ok()?;
    done.status.success().then_some(done.stdout)
}

pub fn find<'a>(list: &'a serde_json::Value, name: &str) -> Option<&'a serde_json::Value> {
    list.as_array()?.iter().find(|i| i["name"] == name)
}

pub fn ipv4(instance: &serde_json::Value) -> Option<String> {
    let nets = instance["state"]["network"].as_object()?;
    nets.iter()
        .filter(|(name, _)| *name != "lo" && !name.starts_with("Loopback"))
        .flat_map(|(_, n)| n["addresses"].as_array().cloned().unwrap_or_default())
        .find(|a| a["family"] == "inet" && a["scope"] == "global")
        .and_then(|a| a["address"].as_str().map(str::to_string))
}

#[cfg(test)]
#[path = "lib_tests.rs"]
mod tests;
