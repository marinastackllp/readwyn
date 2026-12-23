use crate::incus::{Incus, Result};
use crate::{ps, scratch, win_vm};
use std::time::Duration;

pub const POOL: &str = "readwyn-windows";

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

pub fn out_dir() -> String {
    format!(r"C:\work\out\{}", holder())
}

pub fn is_new(pool: Option<&str>, new: Option<&str>) -> bool {
    pool == Some(POOL) && new == Some("1")
}

/// A running program locks its file, and a copy cannot replace it.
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
