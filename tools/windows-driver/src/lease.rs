//! The lease of a Windows VM (`docs/platforms/vm-linux.md`, "The build server: the connection and the leases"; `docs/platforms/vm-windows.md`, "The
//! pools"). The Windows VMs are a pool: a checkout (a holder) leases one of them, and
//! `tools/readwyn-windows` runs the driver under the lease. The lease tool names the VM in
//! `READWYN_WIN_VM`, the holder in `DC_LEASE_HOLDER`, and sets `DC_LEASE_NEW` to `1` when
//! the holder got the VM with this command. A command that also builds runs under a lease
//! of a Linux work container too, around the lease of the VM: the inner lease sets
//! `DC_LEASE_POOL` and `DC_LEASE_NEW`.
//!
//! The VM keeps the tree and the programs that the holders sent: a copy makes the tree of
//! the VM equal to the tree of the holder ([`crate::send`]). Each holder has its own output
//! folder, `C:\work\out\<holder>`.

use crate::incus::{Incus, Result};
use crate::{ps, scratch, win_vm};
use std::time::Duration;

/// The pool of the Windows VMs.
pub const POOL: &str = "readwyn-windows";

/// The holder of the lease: `DC_LEASE_HOLDER` with only letters, digits, `-`, `_`, and `.`;
/// `local` without a lease.
pub fn holder() -> String {
    let name: String = std::env::var("DC_LEASE_HOLDER")
        .unwrap_or_default()
        .chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() || c == '-' || c == '_' || c == '.' {
                c
            } else {
                '-'
            }
        })
        .collect();
    let name = name.trim_matches('.').to_string();
    if name.is_empty() {
        "local".into()
    } else {
        name
    }
}

/// The output folder of the holder in the VM.
pub fn out_dir() -> String {
    format!(r"C:\work\out\{}", holder())
}

/// True if the holder got the VM with this command: the lease of the pool of the VMs is
/// the inner lease, and it is new.
pub fn is_new(pool: Option<&str>, new: Option<&str>) -> bool {
    pool == Some(POOL) && new == Some("1")
}

/// The script that clears what the last holder left in the VM: its running jobs and runs,
/// every process whose program is under `C:\work\` or `C:\var\` (a running program locks
/// its file, and a copy cannot replace it), and the output folders of the other holders.
pub fn prepare_script(holder: &str) -> String {
    format!(
        r#"$ErrorActionPreference = "Continue"
Get-ScheduledTask -TaskName "ryn-job-*", "ryn-run" -ErrorAction SilentlyContinue | Where-Object {{ $_.State -eq "Running" }} | Stop-ScheduledTask -ErrorAction SilentlyContinue
Get-Process | Where-Object {{ $_.Path -and ($_.Path.StartsWith("C:\work\", [StringComparison]::OrdinalIgnoreCase) -or $_.Path.StartsWith("C:\var\", [StringComparison]::OrdinalIgnoreCase)) }} | Stop-Process -Force -ErrorAction SilentlyContinue
New-Item -ItemType Directory -Force -Path C:\work\out | Out-Null
Get-ChildItem C:\work\out -Directory | Where-Object {{ $_.Name -ne {keep} }} | Remove-Item -Recurse -Force -ErrorAction SilentlyContinue
New-Item -ItemType Directory -Force -Path (Join-Path C:\work\out {keep}) | Out-Null
exit 0"#,
        keep = ps::quote(holder)
    )
}

/// When the holder got the VM with this command: starts the VM if it stopped, and clears
/// what the last holder left ([`prepare_script`]).
pub fn prepare(incus: &Incus) -> Result<()> {
    let pool = std::env::var("DC_LEASE_POOL").ok();
    let new = std::env::var("DC_LEASE_NEW").ok();
    if !is_new(pool.as_deref(), new.as_deref()) {
        return Ok(());
    }
    let vm = win_vm();
    if incus.state(&vm).as_deref() != Some("Running") {
        incus.run(&["start", &incus.name(&vm)])?;
    }
    incus.wait_agent(&vm, Duration::from_secs(600))?;
    eprintln!(
        "lease: {vm} for {}: clearing what the last holder left",
        holder()
    );
    let code = incus.ps(&vm, &prepare_script(&holder()), &scratch()?)?;
    if code != 0 {
        return Err(format!("the preparation of {vm} ended with {code}"));
    }
    Ok(())
}

/// Ends the lease of the pool of the VMs of the checkout `repo` at once (`dc-lease
/// release`), after a command that leaves the VM to the next holder (`strangers free`).
pub fn release(repo: &std::path::Path) {
    let status = std::process::Command::new("dc-lease")
        .args(["release", POOL])
        .current_dir(repo)
        .stdin(std::process::Stdio::null())
        .status();
    if !status.is_ok_and(|s| s.success()) {
        eprintln!(
            "lease: the release of {POOL} failed; the lease ends 10 minutes after the last command"
        );
    }
}

#[cfg(test)]
#[path = "lease_tests.rs"]
mod tests;
