#![cfg(unix)]

use std::path::{Path, PathBuf};
use std::process::{Command, Output};

fn checkout_with_two_seats(root: &Path) -> PathBuf {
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
    driver
}

fn free(driver: &Path, root: &Path, code: &[&str]) -> Output {
    Command::new(driver)
        .args(["strangers", "free"])
        .args(code)
        .env(
            "PATH",
            format!(
                "{}:{}",
                root.join("bin").display(),
                std::env::var("PATH").unwrap()
            ),
        )
        .env("READWYN_INCUS_REMOTE", "remote-a")
        .env_remove("READWYN_WIN_VM")
        .env_remove("DC_LEASE_NEW")
        .env_remove("DC_LEASE_READWYN_WINDOWS")
        .output()
        .unwrap()
}

#[test]
fn a_second_free_of_a_seat_leaves_the_vm_and_the_lease_to_the_next_seat() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path();
    let driver = checkout_with_two_seats(root);
    let calls = root.join("calls");
    ryn_test_rules::script::write(
        &root.join("bin/dc-lease"),
        &format!("#!/bin/sh\necho \"$1 $2\" >> '{}'\n", calls.display()),
    );
    let free = |code: &str| {
        let out = free(&driver, root, &[code]);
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

#[test]
fn a_free_that_fails_keeps_the_lease_of_the_vm() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path();
    let driver = checkout_with_two_seats(root);
    let calls = root.join("calls");
    ryn_test_rules::script::write(
        &root.join("bin/dc-lease"),
        &format!(
            "#!/bin/sh\necho \"$1 $2\" >> '{}'\n[ \"$1\" = run ] || exit 0\n\
             while [ \"$1\" != -- ]; do shift; done\nshift\n\
             DC_LEASE_READWYN_WINDOWS=readwyn-win-1 exec \"$@\"\n",
            calls.display()
        ),
    );
    ryn_test_rules::script::write(
        &root.join("bin/incus"),
        r#"#!/bin/sh
case "$1 $2 $3" in
list*) echo '[{"name": "readwyn-win-1", "status": "Running"}]' ;;
"storage volume delete") exit 1 ;;
esac
"#,
    );
    for (code, status) in [(&["w-2"][..], 1), (&["no-such-seat"], 1), (&[], 2)] {
        let _ = std::fs::remove_file(&calls);
        let out = free(&driver, root, code);
        assert_eq!(out.status.code(), Some(status), "{code:?}: {out:?}");
        let calls = std::fs::read_to_string(&calls).unwrap();
        assert_eq!(calls, "run readwyn-windows\n", "{code:?}");
    }
}
