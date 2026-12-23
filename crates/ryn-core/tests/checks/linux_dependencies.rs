use std::collections::{HashMap, HashSet};
use std::path::Path;
use std::process::Command;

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
