//! The calls of the `incus` client that the drivers of the build server share: the Linux
//! driver (`tools/linux-driver`) and the Windows driver (`tools/windows-driver`). Each driver
//! wraps [`Incus`] and adds the calls of its own guests (bash in a Linux instance,
//! PowerShell in a Windows VM).
//!
//! [`drive`] plugs an e-reader: a clone of an image volume as a USB disk of a VM, for the
//! speech checks, the strangers, and the journeys.
//!
//! The client names each instance with the remote of `READWYN_INCUS_REMOTE`, which the lease
//! of a pool sets (`docs/platforms/vm-linux.md`,
//! "The build server: the connection and the leases"), else with the default remote of the
//! client (`incus remote get-default`), so it holds no detail of the server.

pub mod drive;

use std::process::{Command, Stdio};
use std::time::Duration;

pub use drive::{Drive, again, not_found};

pub type Result<T> = std::result::Result<T, String>;

/// The `incus` client for one remote.
pub struct Incus {
    remote: String,
}

impl Incus {
    /// The client for the remote `remote`.
    pub fn named(remote: &str) -> Self {
        Self {
            remote: remote.to_owned(),
        }
    }

    /// The client for the remote of `READWYN_INCUS_REMOTE`, else for the default remote.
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

    /// The name of the remote of the server.
    pub fn remote(&self) -> &str {
        &self.remote
    }

    /// `<remote>:<instance>`.
    pub fn name(&self, instance: &str) -> String {
        format!("{}:{instance}", self.remote)
    }

    /// The command `incus ARGS`.
    pub fn command(&self, args: &[&str]) -> Command {
        let mut c = Command::new("incus");
        c.args(args);
        c
    }

    /// Runs `incus ARGS` with no input, and fails on a status other than 0.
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

    /// True if `incus ARGS` succeeds. Its output and its errors go nowhere: for a question
    /// whose answer can be no.
    pub fn succeeds(&self, args: &[&str]) -> bool {
        self.command(args)
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .status()
            .is_ok_and(|s| s.success())
    }

    /// The standard output of `incus ARGS`. Its errors go to this terminal.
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

    /// The instance as `incus list` gives it in JSON, or `None` if it does not exist or
    /// Incus does not answer. The API can drop a call, and a loaded server can reset the
    /// connection: a failed `incus list` is tried again, up to five times.
    pub fn instance(&self, instance: &str) -> Option<serde_json::Value> {
        let remote = format!("{}:", self.remote);
        for attempt in 0..5 {
            if attempt > 0 {
                std::thread::sleep(Duration::from_secs(3));
            }
            // The remote and the filter are two arguments: `incus list <remote>:<vm>` takes
            // the whole text as a filter of the remote and lists nothing useful.
            if let Ok(out) = self.output(&["list", &remote, instance, "--format", "json"]) {
                let list = serde_json::from_slice(&out).ok()?;
                return find(&list, instance).cloned();
            }
        }
        None
    }

    /// The state of an instance (`Running`, `Stopped`), or `None` if it does not exist.
    pub fn state(&self, instance: &str) -> Option<String> {
        self.instance(instance)?["status"]
            .as_str()
            .map(str::to_string)
    }

    /// The IPv4 address of the instance on its network ([`ipv4`]).
    pub fn ipv4(&self, instance: &str) -> Option<String> {
        ipv4(&self.instance(instance)?)
    }

    /// False if Incus says that the agent of the instance does not run: the state of a VM
    /// without an agent has `processes` -1. `None` if Incus does not answer. The call does
    /// not go through the agent, so it never hangs on it.
    pub fn agent_running(&self, instance: &str) -> Option<bool> {
        let info = self.instance(instance)?;
        Some(info["state"]["processes"].as_i64() != Some(-1))
    }
}

/// The instance `name` in the JSON list of `incus list`.
pub fn find<'a>(list: &'a serde_json::Value, name: &str) -> Option<&'a serde_json::Value> {
    list.as_array()?.iter().find(|i| i["name"] == name)
}

/// The first global IPv4 address of an instance of `incus list`, not of a loopback
/// interface (`lo` of Linux, `Loopback Pseudo-Interface 1` of Windows).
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
