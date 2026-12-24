#![cfg(unix)]

use std::path::{Path, PathBuf};
use std::process::Command;

fn checkout(folder: &Path, tools: &Path) {
    for sub in ["tools", "site/content/blog"] {
        std::fs::create_dir_all(folder.join(sub)).unwrap();
    }
    for (file, text) in [
        ("Cargo.toml", "[workspace.package]\nversion = \"1.2.3\"\n"),
        ("AGENTS.md", ""),
        (
            "site/content/blog/_index.md",
            "+++\n[extra]\ntags = []\n+++\n",
        ),
    ] {
        std::fs::write(folder.join(file), text).unwrap();
    }
    ryn_test_rules::script::copy(&tools.join("site"), &folder.join("tools/site"));
}

fn output_of_seo(checkout: &Path, target: &Path, programs: &Path) -> String {
    std::fs::create_dir_all(target.join("release")).unwrap();
    ryn_test_rules::script::copy(
        Path::new(env!("CARGO_BIN_EXE_ryn-site")),
        &target.join("release/ryn-site"),
    );
    let path = std::env::var("PATH").unwrap();
    let output = Command::new(checkout.join("tools/site"))
        .arg("seo")
        .env("PATH", format!("{}:{path}", programs.display()))
        .env("CARGO_TARGET_DIR", target)
        .env_remove(ryn_test_rules::tree::PACKAGE_VARIABLE)
        .output()
        .unwrap();
    format!(
        "{}{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    )
}

#[test]
fn the_checks_read_the_checkout_of_the_script_with_each_target_folder() {
    let Some(root) = ryn_test_rules::tree::source_tree() else {
        return;
    };
    let dir = tempfile::tempdir().unwrap();
    let folder = |name: &str| -> PathBuf { dir.path().join(name) };
    let (main, worktree, programs) = (folder("main"), folder("worktree"), folder("programs"));
    checkout(&main, &root.join("tools"));
    checkout(&worktree, &root.join("tools"));
    std::fs::write(
        worktree.join("site/content/blog/new-post.md"),
        "+++\ntitle = \"A title!\"\n+++\nText.\n",
    )
    .unwrap();
    std::fs::create_dir(&programs).unwrap();
    for name in ["cargo", "zola"] {
        ryn_test_rules::script::write(&programs.join(name), "#!/bin/sh\n");
    }
    for target in [main.join("target"), folder("elsewhere")] {
        let printed = output_of_seo(&worktree, &target, &programs);
        assert!(
            printed.contains("new-post.md: title: an exclamation mark"),
            "{}: {printed}",
            target.display()
        );
    }
}
