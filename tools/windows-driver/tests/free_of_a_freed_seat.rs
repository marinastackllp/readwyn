#![cfg(unix)]

use std::process::Command;

#[test]
fn a_second_free_of_a_seat_leaves_the_vm_and_the_lease_to_the_next_seat() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path();
    let seats = root.join(".strangers/seats");
    for folder in [seats.as_path(), &root.join("bin"), &root.join("target")] {
        std::fs::create_dir_all(folder).unwrap();
    }
    for file in ["Cargo.toml", "AGENTS.md"] {
        std::fs::write(root.join(file), "").unwrap();
    }
    let seat = |freed: &str| {
        format!(
            r#"{{"kind": "windows", "vm": "readwyn-win-1", "remote": "remote-a", "out": "/r"{freed}}}"#
        )
    };
    std::fs::write(seats.join("w-1.json"), seat(r#", "freed": true"#)).unwrap();
    std::fs::write(seats.join("w-2.json"), seat("")).unwrap();
    let driver = root.join("target/ryn-windows");
    ryn_test_rules::script::copy(env!("CARGO_BIN_EXE_ryn-windows").as_ref(), &driver);
    let calls = root.join("calls");
    ryn_test_rules::script::write(
        &root.join("bin/dc-lease"),
        &format!("#!/bin/sh\necho \"$1 $2\" >> '{}'\n", calls.display()),
    );
    let free = |code: &str| {
        let out = Command::new(&driver)
            .args(["strangers", "free", code])
            .env(
                "PATH",
                format!(
                    "{}:{}",
                    root.join("bin").display(),
                    std::env::var("PATH").unwrap()
                ),
            )
            .env_remove("DC_LEASE_READWYN_WINDOWS")
            .output()
            .unwrap();
        assert!(out.status.success(), "{out:?}");
        let calls = std::fs::read_to_string(&calls).unwrap_or_default();
        (String::from_utf8(out.stdout).unwrap(), calls)
    };
    assert_eq!(
        free("w-1"),
        ("the seat of w-1 is freed\n".to_owned(), String::new())
    );
    assert_eq!(
        free("w-2"),
        (
            String::new(),
            "run readwyn-windows\nrelease readwyn-windows\n".to_owned()
        )
    );
}
