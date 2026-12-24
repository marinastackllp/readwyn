#![cfg(unix)]

use std::path::Path;
use std::process::Command;

use ryn_test_rules::{private, script, tree};

#[test]
fn the_script_names_the_private_files_of_its_own_checkout() {
    let Some(root) = tree::source_tree() else {
        return;
    };
    let dir = tempfile::tempdir().unwrap();
    let path = |name: &str| dir.path().join(name);
    let commit = "a".repeat(40);
    let files = path("data/readwyn-private").join(&commit);
    for folder in [
        path("home/.cargo/bin"),
        path("worktree/tools"),
        files.clone(),
    ] {
        std::fs::create_dir_all(folder).unwrap();
    }
    for file in ["worktree/Cargo.toml", "worktree/AGENTS.md"] {
        std::fs::write(path(file), "").unwrap();
    }
    std::fs::write(files.join("AGENTS.md"), "").unwrap();
    std::fs::write(path("worktree").join(private::COMMIT_FILE), &commit).unwrap();
    let script = path("worktree/tools/private-files");
    script::copy(&root.join("tools/private-files"), &script);
    script::write(
        &path("home/.cargo/bin/cargo"),
        &format!(
            "#!/bin/sh\nwhile [ \"$1\" != -- ]; do shift; done\nshift\nexec '{}' \"$@\"\n",
            env!("CARGO_BIN_EXE_ryn-private-files")
        ),
    );
    let output = Command::new(script)
        .arg("path")
        .env("HOME", path("home"))
        .env("XDG_DATA_HOME", path("data"))
        .env_remove(private::VARIABLE)
        .output()
        .unwrap();
    assert_eq!(
        String::from_utf8_lossy(&output.stdout).trim(),
        files.to_string_lossy(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
}

#[test]
fn a_script_that_starts_a_tool_names_its_own_checkout() {
    let Some(root) = tree::source_tree() else {
        return;
    };
    let dir = tempfile::tempdir().unwrap();
    let path = |name: &str| dir.path().canonicalize().unwrap().join(name);
    for folder in ["home/.cargo/bin", "worktree/tools"] {
        std::fs::create_dir_all(path(folder)).unwrap();
    }
    script::write(
        &path("home/.cargo/bin/cargo"),
        &format!("#!/bin/sh\necho \"${}\"\n", tree::TOOL_VARIABLE),
    );
    let programs = format!(
        "{}:{}",
        path("home/.cargo/bin").display(),
        std::env::var("PATH").unwrap()
    );
    let mut faults = Vec::new();
    for name in [
        "fetch-linux-sysroot",
        "fuzz",
        "make-comics",
        "pdf-baseline",
        "private-files",
        "view-boards",
    ] {
        let script = path("worktree/tools").join(name);
        script::copy(&root.join("tools").join(name), &script);
        let output = Command::new(script)
            .env("HOME", path("home"))
            .env("PATH", &programs)
            .env_remove(tree::TOOL_VARIABLE)
            .output()
            .unwrap();
        let named = String::from_utf8_lossy(&output.stdout);
        if Path::new(named.trim()) != path("worktree") {
            faults.push(format!(
                "{name}: {named}{}",
                String::from_utf8_lossy(&output.stderr)
            ));
        }
    }
    assert!(faults.is_empty(), "{faults:#?}");
}
