//! `ryn-windows` under the leases of `dc-lease` when the owner closed a pool: the driver
//! passes the exit status 69 and the message of `dc-lease` through, and claims no more.
#![cfg(unix)]

use std::process::Command;
use std::time::{Duration, Instant};

#[test]
fn a_closed_pool_of_the_windows_vms_ends_the_driver_with_69_and_the_message_at_once() {
    let dir = tempfile::tempdir().unwrap();
    let calls = dir.path().join("calls");
    // The work container is open; the pool of the Windows VMs is closed.
    let program = dir.path().join("dc-lease");
    ryn_test_rules::script::write(
        &program,
        &format!(
            "#!/bin/sh\necho \"$1 $2\" >> '{}'\n\
             if [ \"$2\" = readwyn-windows ]; then\n\
             \x20 echo 'readwyn-windows is closed by the owner: a test. Do not retry.' >&2; exit 69\n\
             fi\n\
             while [ \"$1\" != -- ]; do shift; done\nshift\n\
             DC_LEASE_READWYN_LINUX=readwyn-work-1 exec \"$@\"\n",
            calls.display()
        ),
    );
    let start = Instant::now();
    let out = Command::new(env!("CARGO_BIN_EXE_ryn-windows"))
        .arg("test")
        .env(
            "PATH",
            format!(
                "{}:{}",
                dir.path().display(),
                std::env::var("PATH").unwrap()
            ),
        )
        .env_remove("DC_LEASE_READWYN_LINUX")
        .env_remove("DC_LEASE_READWYN_WINDOWS")
        .output()
        .unwrap();
    assert!(
        start.elapsed() < Duration::from_secs(5),
        "{:?}",
        start.elapsed()
    );
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert_eq!(out.status.code(), Some(ryn_land::lease::CLOSED), "{stderr}");
    assert!(
        stderr.contains("readwyn-windows is closed by the owner: a test. Do not retry."),
        "{stderr}"
    );
    let calls = std::fs::read_to_string(&calls).unwrap();
    assert_eq!(
        calls.lines().collect::<Vec<_>>(),
        ["run readwyn-linux", "run readwyn-windows"]
    );
}
