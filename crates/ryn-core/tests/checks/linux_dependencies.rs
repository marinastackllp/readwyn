//! The business-logic crates build on Linux (`docs/platforms/linux.md`): no crate of macOS enters
//! their dependencies on a Linux target. A macOS crate belongs under
//! `[target.'cfg(target_os = "macos")'.dependencies]`. `tools/readwyn-linux test` builds
//! and runs the tests of these crates on Linux.
//!
//! The test reads the dependencies with `cargo metadata --filter-platform` for both Linux
//! targets, so it runs where cargo runs (the build machine). Without cargo, it skips with
//! `ryn_test_rules::skip`, and it fails under `RYN_REQUIRE_ALL` (`docs/build-and-test.md`,
//! "Checks that ran nothing"). A Linux VM has no cargo, so `tools/readwyn-linux test`
//! leaves it out with `--skip`.

use std::collections::{HashMap, HashSet};
use std::path::Path;
use std::process::Command;

/// The workspace crates that do not run on Linux without the UI: the UI, the app, and
/// the 3D crates, and `tts-check`, a tool of the Mac that runs Whisper on Metal
/// (`docs/reading/listening-checks.md`). Every other crate must build on Linux.
const NOT_ON_LINUX: [&str; 8] = [
    "tts-check",
    "ryn-ui",
    "ryn-ui-layout",
    "ryn-app",
    "ryn-render3d",
    "ryn-render3d-demo",
    "ryn-scene3d",
    "ryn-library3d",
];

fn apple_only(name: &str) -> bool {
    [
        "objc",
        "objc2",
        "objc_exception",
        "block2",
        "dispatch2",
        "cocoa",
        "metal",
        "core-foundation",
        "core-graphics",
        "core-text",
        "core-video",
        "security-framework",
        "system-configuration",
    ]
    .iter()
    .any(|apple| name == *apple || name.starts_with(&format!("{apple}-")))
        || name.starts_with("objc2-")
}

#[test]
fn the_business_logic_has_no_macos_dependency_on_linux() {
    // The check reads the dependencies with cargo, where the tests build. A Linux VM
    // runs the test binaries without cargo.
    if !Path::new(env!("CARGO")).exists() {
        ryn_test_rules::skip(&format!(
            "no cargo at {}: the check runs on the build machine",
            env!("CARGO")
        ));
        return;
    }
    let workspace = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    for target in ["x86_64-unknown-linux-gnu", "aarch64-unknown-linux-gnu"] {
        let output = Command::new(env!("CARGO"))
            .current_dir(&workspace)
            .args(["metadata", "--format-version", "1", "--offline"])
            .args(["--filter-platform", target])
            .output()
            .unwrap();
        assert!(
            output.status.success(),
            "{}",
            String::from_utf8_lossy(&output.stderr)
        );
        let metadata: serde_json::Value = serde_json::from_slice(&output.stdout).unwrap();
        let names: HashMap<&str, &str> = metadata["packages"]
            .as_array()
            .unwrap()
            .iter()
            .map(|p| (p["id"].as_str().unwrap(), p["name"].as_str().unwrap()))
            .collect();
        let deps: HashMap<&str, Vec<&str>> = metadata["resolve"]["nodes"]
            .as_array()
            .unwrap()
            .iter()
            .map(|node| {
                let deps = node["deps"]
                    .as_array()
                    .unwrap()
                    .iter()
                    .map(|d| d["pkg"].as_str().unwrap())
                    .collect();
                (node["id"].as_str().unwrap(), deps)
            })
            .collect();
        for member in metadata["workspace_members"].as_array().unwrap() {
            let member = member.as_str().unwrap();
            if NOT_ON_LINUX.contains(&names[member]) {
                continue;
            }
            let mut seen = HashSet::from([member]);
            let mut todo = vec![(member, member)];
            while let Some((id, from)) = todo.pop() {
                assert!(
                    !apple_only(names[id]),
                    "{} reaches {} (through {}) on {target}",
                    names[member],
                    names[id],
                    names[from]
                );
                for dep in &deps[id] {
                    if seen.insert(dep) {
                        todo.push((dep, id));
                    }
                }
            }
        }
    }
}
