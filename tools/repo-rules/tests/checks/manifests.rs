use std::collections::BTreeMap;

use ryn_repo_rules::crates::TEST_SUPPORT;
use ryn_repo_rules::{dependency_tables, members, read, root, toml_of, tracked_files};

#[test]
fn each_member_takes_the_lints_of_the_workspace() {
    let Some(root) = root() else { return };
    let mut missing = Vec::new();
    for member in members(&root) {
        let manifest = toml_of(&root, &format!("{member}/Cargo.toml"));
        let workspace = manifest
            .get("lints")
            .and_then(|l| l.get("workspace"))
            .and_then(|w| w.as_bool());
        if workspace != Some(true) {
            missing.push(member);
        }
    }
    assert!(
        missing.is_empty(),
        "each member takes the shared rules of [workspace.lints] with `[lints] workspace = true`. \
         Add it to: {missing:?}"
    );
}

#[test]
fn a_dependency_of_two_members_comes_from_the_workspace() {
    let Some(root) = root() else { return };
    let mut uses: BTreeMap<String, Vec<(String, String, bool)>> = BTreeMap::new();
    for member in members(&root) {
        let manifest = toml_of(&root, &format!("{member}/Cargo.toml"));
        for (kind, table) in dependency_tables(&manifest) {
            for (name, spec) in table {
                let from_workspace = spec
                    .get("workspace")
                    .and_then(|w| w.as_bool())
                    .unwrap_or(false);
                uses.entry(name.clone()).or_default().push((
                    member.clone(),
                    kind.clone(),
                    from_workspace,
                ));
            }
        }
    }
    let mut wrong = Vec::new();
    for (name, sites) in &uses {
        let members: std::collections::BTreeSet<&String> = sites.iter().map(|s| &s.0).collect();
        if members.len() < 2 {
            continue;
        }
        for (member, kind, from_workspace) in sites {
            if !from_workspace {
                wrong.push(format!("{member} [{kind}] {name}"));
            }
        }
    }
    assert!(
        wrong.is_empty(),
        "a dependency that two or more members use is declared once, in [workspace.dependencies] \
         of the root Cargo.toml, and each member takes it with `{{ workspace = true }}` (a member \
         adds features with `features = [...]`). Declared outside the workspace:\n{}",
        wrong.join("\n")
    );
}

const BELOW: [(&str, &[&str]); 10] = [
    ("crates/ryn-parse", &["*"]),
    ("crates/ryn-hash", &["ryn-*"]),
    ("crates/ryn-knobs", &["*"]),
    ("crates/ryn-text", &["ryn-*"]),
    ("crates/ryn-protocol", &["ryn-server", "ryn-client"]),
    ("crates/ryn-device", &["ryn-kobo", "ryn-kindle"]),
    ("crates/ryn-kindle", &["ryn-kobo"]),
    ("crates/ryn-kobo", &["ryn-kindle"]),
    ("crates/ryn-fixtures", &["ryn-kobo"]),
    (
        "crates/ryn-formats",
        &["gpui", "ryn-ui", "ryn-view", "ryn-store", "ryn-core"],
    ),
];

const ALLOWED_BELOW: [(&str, &[&str]); 1] = [("crates/ryn-text", &["ryn-knobs"])];

#[test]
fn the_crates_of_the_shared_helpers_depend_on_no_crate_above_them() {
    let Some(root) = root() else { return };
    let mut wrong = Vec::new();
    for (member, forbidden) in BELOW {
        let manifest = toml_of(&root, &format!("{member}/Cargo.toml"));
        for (kind, table) in dependency_tables(&manifest) {
            if kind.contains("dev-dependencies") {
                continue;
            }
            let allowed = ALLOWED_BELOW
                .iter()
                .find(|(m, _)| *m == member)
                .map_or(&[][..], |(_, names)| *names);
            for name in table.keys().filter(|n| !allowed.contains(&n.as_str())) {
                let hit = forbidden.iter().any(|f| match f.strip_suffix('*') {
                    Some(prefix) => name.starts_with(prefix),
                    None => name == f,
                });
                if hit {
                    wrong.push(format!("{member} [{kind}] {name}"));
                }
            }
        }
    }
    assert!(
        wrong.is_empty(),
        "one home for each helper: ryn-parse and ryn-knobs depend on no crate, ryn-hash and ryn-text on no \
         crate of the workspace (ryn-text but ryn-knobs, ALLOWED_BELOW), ryn-protocol not on its users, and ryn-device, ryn-kobo, and ryn-kindle \
         not on each other (what Kobo and Kindle share goes to ryn-device), ryn-fixtures not on \
         ryn-kobo (the fixtures describe the Kobo layouts apart from the code, so that a mistake \
         in one of them shows in the tests), and ryn-formats on no UI and no storage. Found:\n{}",
        wrong.join("\n")
    );
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Part {
    Base,
    Area,
}

const CORE_SPLIT: &[(&str, Part)] = &[
    ("ryn-add", Part::Area),
    ("ryn-assets", Part::Area),
    ("ryn-book-sources", Part::Area),
    ("ryn-covers", Part::Base),
    ("ryn-details", Part::Area),
    ("ryn-device-sync", Part::Area),
    ("ryn-health", Part::Area),
    ("ryn-host", Part::Base),
    ("ryn-library-list", Part::Area),
    ("ryn-listening", Part::Area),
    ("ryn-match", Part::Base),
    ("ryn-omnibus", Part::Area),
    ("ryn-platform", Part::Area),
    ("ryn-reading", Part::Area),
    ("ryn-secrets", Part::Base),
    ("ryn-spines", Part::Area),
    ("ryn-stats", Part::Area),
    ("ryn-sync-services", Part::Area),
    ("ryn-words", Part::Area),
];

#[test]
fn an_area_crate_depends_on_no_other_area_crate_and_not_on_ryn_core() {
    let Some(root) = root() else { return };
    let mut wrong = Vec::new();
    for (name, part) in CORE_SPLIT {
        let path = format!("crates/{name}/Cargo.toml");
        if !root.join(&path).is_file() {
            wrong.push(format!(
                "{path}: no such crate. Remove its line from CORE_SPLIT."
            ));
            continue;
        }
        let manifest = toml_of(&root, &path);
        for (kind, table) in dependency_tables(&manifest) {
            for dependency in table.keys() {
                let area = CORE_SPLIT
                    .iter()
                    .any(|(other, p)| other == dependency && *p == Part::Area);
                if dependency == "ryn-core" || area {
                    wrong.push(format!("{path} [{kind}] {dependency} ({part:?})"));
                }
            }
        }
    }
    assert!(
        wrong.is_empty(),
        "an area crate of ryn-core (CORE_SPLIT) depends on no other area crate and not on \
         ryn-core, and a base crate depends on no area crate and not on ryn-core. \
         An area crate takes what it needs from the core through ryn_host::Host, and a type that \
         two areas share goes to a base crate. Found:\n{}",
        wrong.join("\n")
    );
}

const HOST_USERS_OUTSIDE_THE_SPLIT: &[(&str, &str)] = &[(
    "ryn-core",
    "it implements Host for Core and joins the crates of the split",
)];

#[test]
fn each_crate_that_depends_on_ryn_host_is_in_the_split() {
    let Some(root) = root() else { return };
    let mut missing = Vec::new();
    for member in members(&root) {
        let manifest = toml_of(&root, &format!("{member}/Cargo.toml"));
        let Some(name) = manifest
            .get("package")
            .and_then(|p| p.get("name"))
            .and_then(|n| n.as_str())
        else {
            continue;
        };
        let listed = CORE_SPLIT.iter().any(|(crate_name, _)| *crate_name == name)
            || HOST_USERS_OUTSIDE_THE_SPLIT
                .iter()
                .any(|(crate_name, _)| *crate_name == name);
        let uses_host = dependency_tables(&manifest)
            .iter()
            .any(|(_, table)| table.contains_key("ryn-host"));
        if uses_host && !listed {
            missing.push(name.to_owned());
        }
    }
    assert!(
        missing.is_empty(),
        "a crate that depends on ryn-host is a crate of the split of ryn-core: add its line to \
         CORE_SPLIT of tools/repo-rules/tests/checks/manifests.rs (Part::Area for the crate of an area, \
         Part::Base for a crate that two or more areas share). Missing: {missing:?}"
    );
}

const UI_REACHES: [&str; 7] = [
    "ryn-api",
    "ryn-knobs",
    "ryn-view",
    "ryn-text",
    "ryn-library3d",
    "ryn-scene3d",
    "ryn-render3d",
];

#[test]
fn the_ui_crate_reaches_the_logic_only_through_the_api() {
    let Some(root) = root() else { return };
    let manifest = toml_of(&root, "crates/ryn-ui/Cargo.toml");
    let mut wrong = Vec::new();
    for (kind, table) in dependency_tables(&manifest) {
        if kind.contains("dev-dependencies") {
            continue;
        }
        for name in table.keys() {
            if name.starts_with("ryn-") && !UI_REACHES.contains(&name.as_str()) {
                wrong.push(format!("[{kind}] {name}"));
            }
        }
    }
    assert!(
        wrong.is_empty(),
        "ryn-ui only draws, handles input, and runs the actions of ryn-view; it reaches business \
         logic only through ryn-api (docs/information/architecture.md, \"Where new code goes\"). It may \
         depend on {UI_REACHES:?}. \
         Found: {wrong:?}"
    );
}

#[test]
fn each_equivalent_mutant_has_its_reason() {
    let Some(root) = root() else { return };
    let text = ryn_repo_rules::read(&root, ".cargo/mutants.toml");
    let lines: Vec<&str> = text.lines().collect();
    let Some(start) = lines.iter().position(|l| l.starts_with("exclude_re")) else {
        return;
    };
    let mut faults = Vec::new();
    for i in start + 1..lines.len() {
        let line = lines[i].trim();
        if line.starts_with(']') {
            break;
        }
        if line.starts_with('\'') || line.starts_with('"') {
            let above = lines[i - 1].trim();
            if !above.starts_with('#') {
                faults.push(format!(".cargo/mutants.toml:{}: {line}", i + 1));
            }
        }
    }
    assert!(
        faults.is_empty(),
        "a comment above each exclusion of `exclude_re` gives its reason: {faults:?}"
    );
}

const FUZZ_PATCHES: [&str; 2] = ["misaki-rs", "xattr"];

fn patch_path<'a>(manifest: &'a toml::Table, name: &str) -> Option<&'a str> {
    manifest
        .get("patch")
        .and_then(|p| p.get("crates-io"))
        .and_then(|p| p.get(name))
        .and_then(|x| x.get("path"))
        .and_then(|p| p.as_str())
}

#[test]
fn the_fuzz_crates_are_one_workspace_with_the_patches_of_the_root() {
    let Some(root) = root() else { return };
    let root_manifest = toml_of(&root, "Cargo.toml");
    let fuzz = toml_of(&root, "fuzz/Cargo.toml");
    let mut faults = Vec::new();
    for name in FUZZ_PATCHES {
        let expected = patch_path(&root_manifest, name).map(|p| format!("../{p}"));
        if patch_path(&fuzz, name).map(str::to_owned) != expected {
            faults.push(format!(
                "fuzz/Cargo.toml: [patch.crates-io] {name} = {{ path = {expected:?} }}"
            ));
        }
    }
    for entry in std::fs::read_dir(root.join("fuzz"))
        .into_iter()
        .flatten()
        .flatten()
    {
        let folder = entry.file_name().to_string_lossy().into_owned();
        if !entry.path().join("Cargo.toml").is_file() {
            continue;
        }
        let name = format!("fuzz/{folder}/Cargo.toml");
        if toml_of(&root, &name).contains_key("workspace") {
            faults.push(format!("{name}: no [workspace] of its own"));
        }
        if !root.join("crates").join(&folder).is_dir() {
            faults.push(format!("{name}: no crate crates/{folder}"));
        }
    }
    let locks: Vec<String> = tracked_files(&root)
        .into_iter()
        .filter(|f| f.ends_with("Cargo.lock") && !f.starts_with("vendor/"))
        .collect();
    if locks != ["Cargo.lock", "fuzz/Cargo.lock"] {
        faults.push(format!(
            "the lock files are Cargo.lock and fuzz/Cargo.lock: {locks:?}"
        ));
    }
    assert!(
        faults.is_empty(),
        "the fuzz crates are fuzz/<crate>/, the members of one workspace fuzz/Cargo.toml with \
         one Cargo.lock and the patches {FUZZ_PATCHES:?} of the root: {faults:?}"
    );
}

#[test]
fn the_tls_library_is_at_least_the_version_without_the_known_faults() {
    let Some(root) = root() else { return };
    let lock = toml_of(&root, "Cargo.lock");
    let versions: Vec<Vec<u64>> = lock
        .get("package")
        .and_then(|p| p.as_array())
        .into_iter()
        .flatten()
        .filter(|p| p.get("name").and_then(|n| n.as_str()) == Some("aws-lc-sys"))
        .filter_map(|p| p.get("version").and_then(|v| v.as_str()))
        .map(|v| v.split('.').filter_map(|n| n.parse().ok()).collect())
        .collect();
    let old: Vec<&Vec<u64>> = versions.iter().filter(|v| **v < vec![0, 38, 0]).collect();
    assert!(
        !versions.is_empty() && old.is_empty(),
        "aws-lc-sys is 0.38.0 or newer: Cargo.lock has {versions:?}"
    );
}

fn shell_value(script: &str, name: &str) -> Option<String> {
    script
        .lines()
        .find_map(|l| l.trim().strip_prefix(&format!("{name}=")))
        .map(|v| v.trim_matches('"').to_owned())
}

#[test]
fn the_linux_builds_and_the_packages_link_against_one_c_library() {
    let Some(root) = root() else { return };
    let build = shell_value(&ryn_repo_rules::read(&root, "tools/readwyn-linux"), "GLIBC");
    let packages = shell_value(
        &ryn_repo_rules::read(&root, "tools/make-linux-packages"),
        "GLIBC",
    );
    assert!(
        build.is_some() && build == packages,
        "tools/readwyn-linux and tools/make-linux-packages set the same GLIBC: {build:?}, {packages:?}"
    );
}

#[test]
fn the_linux_packages_recommend_a_program_that_shows_the_file_chooser() {
    const CHOOSER: &str = "xdg-desktop-portal-gtk";
    let Some(root) = root() else { return };
    let message = ryn_repo_rules::read(&root, "locales/en/window.ftl");
    assert!(
        message.contains(&format!("Install {CHOOSER}")),
        "the message window-chooser-failed names the package of the recommends"
    );
    let manifest = toml_of(&root, "crates/ryn-app/Cargo.toml");
    let metadata = &manifest["package"]["metadata"];
    let deb = metadata["deb"]["recommends"].as_str().unwrap_or_default();
    assert!(
        deb.split(',').any(|package| package.trim() == CHOOSER),
        "the deb: {deb:?}"
    );
    let rpm = &metadata["generate-rpm"]["recommends"];
    assert!(rpm.get(CHOOSER).is_some(), "the rpm: {rpm:?}");
}

#[test]
fn only_a_dev_dependency_turns_on_the_test_support() {
    let Some(root) = root() else { return };
    let mut wrong = Vec::new();
    let mut with_test_support = Vec::new();
    for member in members(&root) {
        let manifest = toml_of(&root, &format!("{member}/Cargo.toml"));
        if manifest
            .get("features")
            .is_some_and(|f| f.get("test-support").is_some())
        {
            with_test_support.push(manifest["package"]["name"].as_str().unwrap().to_owned());
        }
        for (kind, table) in dependency_tables(&manifest) {
            if kind.ends_with("dev-dependencies") {
                continue;
            }
            for name in TEST_SUPPORT {
                let on = table
                    .get(name)
                    .and_then(|spec| spec.get("features"))
                    .and_then(|f| f.as_array())
                    .is_some_and(|f| f.iter().any(|f| f.as_str() == Some("test-support")));
                if on {
                    wrong.push(format!("{member} [{kind}] {name}"));
                }
            }
        }
        let features = manifest.get("features").and_then(|f| f.as_table());
        for (feature, list) in features.into_iter().flatten() {
            for name in TEST_SUPPORT {
                let turns_on = format!("{name}/test-support");
                if list
                    .as_array()
                    .is_some_and(|l| l.iter().any(|v| v.as_str() == Some(turns_on.as_str())))
                {
                    wrong.push(format!("{member} [features] {feature}: {turns_on}"));
                }
            }
        }
    }
    with_test_support.sort();
    assert_eq!(
        with_test_support, TEST_SUPPORT,
        "TEST_SUPPORT of tools/repo-rules/src/crates.rs names each crate with the feature \
         `test-support` (left: the crates, right: the list)"
    );
    assert!(
        wrong.is_empty(),
        "only a [dev-dependencies] table turns on the feature `test-support` of {TEST_SUPPORT:?}: \
         the feature gives the fakes of the tests, and a normal dependency or a feature would put \
         them into the release build. Move the feature to [dev-dependencies]: {wrong:?}"
    );
}

const KNOB_FEATURES: [&str; 2] = ["crates/ryn-app", "crates/ryn-ui"];

#[test]
fn only_a_check_build_turns_on_the_knobs() {
    let Some(root) = root() else { return };
    let mut wrong = Vec::new();
    for member in members(&root) {
        let manifest = toml_of(&root, &format!("{member}/Cargo.toml"));
        for (kind, table) in dependency_tables(&manifest) {
            if kind.ends_with("dev-dependencies") {
                continue;
            }
            let features = table
                .get("ryn-knobs")
                .and_then(|spec| spec.get("features"))
                .and_then(|f| f.as_array())
                .is_some_and(|f| !f.is_empty());
            if features {
                wrong.push(format!("{member} [{kind}] ryn-knobs"));
            }
        }
        let features = manifest.get("features").and_then(|f| f.as_table());
        for (feature, list) in features.into_iter().flatten() {
            let names: Vec<&str> = list
                .as_array()
                .map(|l| l.iter().filter_map(|v| v.as_str()).collect())
                .unwrap_or_default();
            let turns_on = names.iter().any(|n| n.starts_with("ryn-knobs/"));
            let allowed = feature == "knobs" && KNOB_FEATURES.contains(&member.as_str());
            if turns_on && !allowed {
                wrong.push(format!("{member} [features] {feature}"));
            }
            if feature == "default" && names.iter().any(|n| n.contains("knobs")) {
                wrong.push(format!("{member} [features] default"));
            }
        }
    }
    let make_app = read(&root, "tools/make-app");
    if !make_app.contains("--store takes no --knobs") {
        wrong.push("tools/make-app: `--store` must refuse `--knobs`".to_owned());
    }
    let packages = read(&root, "tools/make-linux-packages");
    if packages.contains("knobs") && !packages.contains("PACKAGE_KNOBS") {
        wrong.push("tools/make-linux-packages: the knobs come only with PACKAGE_KNOBS".to_owned());
    }
    assert!(
        wrong.is_empty(),
        "a build that ships reads no developer knob: only the feature `knobs` of {KNOB_FEATURES:?} \
         turns on `ryn-knobs/on`, no default feature and no normal dependency turns it on, and \
         the store build of tools/make-app refuses the knobs: {wrong:?}"
    );
}

const HTTP_CLIENTS: [&str; 3] = ["ureq", "reqwest", "hyper"];

#[test]
fn the_app_makes_its_http_calls_only_through_the_http_crate() {
    let Some(root) = root() else { return };
    let mut wrong = Vec::new();
    for member in members(&root) {
        if !member.starts_with("crates/") || member == "crates/ryn-http" {
            continue;
        }
        let manifest = toml_of(&root, &format!("{member}/Cargo.toml"));
        for (kind, table) in dependency_tables(&manifest) {
            if kind.ends_with("dev-dependencies") {
                continue;
            }
            for name in HTTP_CLIENTS {
                if table.contains_key(name) {
                    wrong.push(format!("{member} [{kind}] {name}"));
                }
            }
        }
    }
    assert!(
        wrong.is_empty(),
        "only crates/ryn-http depends on an HTTP client ({HTTP_CLIENTS:?}): the app makes its HTTP \
         calls through `ryn_http::HttpClient`, which checks each redirect (`redirect_allowed`), \
         ends a stalled read (`DOWNLOAD_STALL`), and gives rustls its provider, and no test makes a \
         live network call because the tests use `ryn_http::FakeHttp`. Call \
         `ryn_http::HttpClient` instead: {wrong:?}"
    );
}

#[test]
fn the_app_never_links_espeak_ng() {
    let Some(root) = root() else { return };
    let mut wrong = Vec::new();
    for member in members(&root) {
        let manifest = toml_of(&root, &format!("{member}/Cargo.toml"));
        for (kind, table) in dependency_tables(&manifest) {
            for (name, spec) in table {
                if name.contains("espeak") {
                    wrong.push(format!("{member} [{kind}] {name}"));
                }
                if name != "misaki-rs" {
                    continue;
                }
                let espeak = spec
                    .get("features")
                    .and_then(|f| f.as_array())
                    .is_some_and(|f| f.iter().any(|f| f.as_str() == Some("espeak")));
                let defaults = spec
                    .get("default-features")
                    .and_then(|d| d.as_bool())
                    .unwrap_or(true);
                if espeak || defaults {
                    wrong.push(format!(
                        "{member} [{kind}] misaki-rs: `default-features = false`, without the \
                         feature `espeak`"
                    ));
                }
            }
        }
        let features = manifest.get("features").and_then(|f| f.as_table());
        for (feature, list) in features.into_iter().flatten() {
            let on = list.as_array().is_some_and(|l| {
                l.iter()
                    .filter_map(|v| v.as_str())
                    .any(|v| v.contains("espeak"))
            });
            if on {
                wrong.push(format!("{member} [features] {feature}"));
            }
        }
    }
    assert!(
        wrong.is_empty(),
        "no crate links espeak-ng: espeak-ng is a project of its own, with its own licence \
         (GPL-3.0), and stays a separate program (README.md, \"Licence\"). The \
         app runs the program `espeak-ng` and reads its output (docs/information/listening.md, \
         \"Downloads, licences, and the clean room\"). Remove the dependency or the feature: {wrong:?}"
    );
}

fn excluded_crates(root: &std::path::Path) -> Vec<String> {
    toml_of(root, "Cargo.toml")
        .get("workspace")
        .and_then(|w| w.get("exclude"))
        .and_then(|e| e.as_array())
        .expect("the root Cargo.toml keeps the crates of vendor/ out of the workspace")
        .iter()
        .filter_map(|e| e.as_str().map(str::to_owned))
        .collect()
}

fn names_crate(source: &str, name: &str) -> bool {
    let is_ident = |c: char| c.is_alphanumeric() || c == '_' || c == ':';
    source
        .lines()
        .map(str::trim_start)
        .filter(|line| !line.starts_with("//"))
        .any(|line| {
            line.starts_with(&format!("use {name}"))
                || line.starts_with(&format!("extern crate {name}"))
                || line
                    .match_indices(&format!("{name}::"))
                    .any(|(at, _)| !line[..at].chars().next_back().is_some_and(is_ident))
        })
}

#[test]
fn names_crate_finds_a_path_a_use_and_an_extern_crate_but_not_a_longer_name() {
    assert!(names_crate("    env_logger::init();", "env_logger"));
    assert!(names_crate("use env_logger;", "env_logger"));
    assert!(names_crate("extern crate env_logger;", "env_logger"));
    assert!(names_crate("let x = (env_logger::init)();", "env_logger"));
    assert!(!names_crate("my_env_logger::init();", "env_logger"));
    assert!(!names_crate("gpui::env_logger::init();", "env_logger"));
    assert!(!names_crate("// env_logger::init();", "env_logger"));
}

#[test]
fn an_example_of_a_vendored_crate_takes_no_dev_dependency() {
    let Some(root) = root() else { return };
    let mut wrong = Vec::new();
    for folder in excluded_crates(&root) {
        let manifest = toml_of(&root, &format!("{folder}/Cargo.toml"));
        let mut normal: BTreeMap<String, Vec<String>> = BTreeMap::new();
        let mut dev: BTreeMap<String, Vec<String>> = BTreeMap::new();
        for (kind, table) in dependency_tables(&manifest) {
            let side = if kind.ends_with("dev-dependencies") {
                &mut dev
            } else {
                &mut normal
            };
            for (name, spec) in table {
                let features = spec.get("features").and_then(|f| f.as_array());
                side.entry(name.replace('-', "_")).or_default().extend(
                    features
                        .into_iter()
                        .flatten()
                        .filter_map(|f| f.as_str().map(str::to_owned)),
                );
            }
        }
        let dev_only: Vec<&String> = dev
            .iter()
            .filter(|(name, features)| {
                normal
                    .get(*name)
                    .is_none_or(|on| features.iter().any(|f| !on.contains(f)))
            })
            .map(|(name, _)| name)
            .collect();
        let examples = manifest
            .get("example")
            .and_then(|e| e.as_array())
            .into_iter()
            .flatten()
            .filter_map(|e| e.get("path").and_then(|p| p.as_str()));
        let auto = manifest
            .get("package")
            .and_then(|p| p.get("autoexamples"))
            .and_then(|a| a.as_bool())
            .unwrap_or(true);
        let mut paths: Vec<String> = examples.map(str::to_owned).collect();
        if auto && let Ok(dir) = std::fs::read_dir(root.join(&folder).join("examples")) {
            for entry in dir.filter_map(|d| d.ok()) {
                let name = entry.file_name().to_string_lossy().into_owned();
                if name.ends_with(".rs") {
                    paths.push(format!("examples/{name}"));
                } else if entry.path().join("main.rs").is_file() {
                    paths.push(format!("examples/{name}/main.rs"));
                }
            }
        }
        for path in paths {
            let source = read(&root, &format!("{folder}/{path}"));
            for name in &dev_only {
                if names_crate(&source, name) {
                    wrong.push(format!("{folder}/{path}: {name}"));
                }
            }
        }
    }
    assert!(
        wrong.is_empty(),
        "an example of a crate of vendor/ takes no dev-dependency: cargo gives the \
         dev-dependencies to a member of the workspace only, so `cargo clippy -p <crate> \
         --all-targets` fails. Remove the example from the crate (READWYN.md of its folder): \
         {wrong:?}"
    );
}

#[test]
fn each_crate_has_one_test_program() {
    let Some(root) = root() else { return };
    let files = tracked_files(&root);
    let mut faults = Vec::new();
    for member in members(&root) {
        let manifest = toml_of(&root, &format!("{member}/Cargo.toml"));
        let harness = |name: &str| {
            !manifest
                .get("test")
                .and_then(|t| t.as_array())
                .into_iter()
                .flatten()
                .any(|t| {
                    t.get("name").and_then(|n| n.as_str()) == Some(name)
                        && t.get("harness").and_then(|h| h.as_bool()) == Some(false)
                })
        };
        let folder = format!("{member}/");
        let own: Vec<String> = files
            .iter()
            .filter_map(|f| f.strip_prefix(folder.as_str()))
            .map(str::to_owned)
            .collect();
        faults.extend(ryn_repo_rules::programs::faults(
            &member,
            &own,
            &harness,
            &|f| read(&root, &format!("{member}/{f}")),
        ));
    }
    assert!(faults.is_empty(), "{}", faults.join("\n"));
}
