//! The rule of the two sets of tests (`ryn_repo_rules::daily`, `docs/process.md`, "Landing
//! on main"): each test of the workspace is in the gate or in the daily set, and no test is
//! in neither.

use ryn_repo_rules::daily::{self, ELSEWHERE};
use ryn_repo_rules::{members, read, root, toml_of, tracked_files};

/// The step `nextest` of the gate runs the profile `container` without the daily set, the
/// detector `gate` of `tools/repair` runs the daily set (the test
/// `the_gate_and_the_daily_set_split_the_tests_of_the_container` of `ryn-land` checks that
/// the two filters are a set and its complement), and each test that the profile leaves out
/// has its place in `ELSEWHERE`.
#[test]
fn each_test_is_in_the_gate_or_in_the_daily_set() {
    let Some(root) = root() else { return };
    let land = read(&root, "tools/land-tool/src/land.rs");
    assert!(
        land.contains("crate::daily::NOT_DAILY"),
        "the step `nextest` of GATE in tools/land-tool/src/land.rs leaves out the daily set \
         with `-E crate::daily::NOT_DAILY`"
    );
    let detectors = read(&root, "tools/repair-tool/src/detectors.rs");
    assert!(
        detectors.contains("ryn_land::daily::DAILY_STEP"),
        "the detector `gate` of tools/repair runs the daily set (`ryn_land::daily::DAILY_STEP`)"
    );
    let faults = daily::left_out_faults(&container_parts(&root), &ELSEWHERE);
    assert!(faults.is_empty(), "{}", faults.join("\n"));
}

/// The parts of the filter that the profile `container` of `.config/nextest.toml` leaves out.
fn container_parts(root: &std::path::Path) -> Vec<String> {
    let nextest = toml_of(root, ".config/nextest.toml");
    let filter = nextest
        .get("profile")
        .and_then(|p| p.get("container"))
        .and_then(|c| c.get("default-filter"))
        .and_then(|f| f.as_str())
        .expect("the default-filter of the profile `container` of .config/nextest.toml");
    daily::left_out(filter).expect("the default-filter has the form `not ( ... )`")
}

/// Each test that checks whether it runs as the superuser runs in the gate or in the daily
/// set as a normal user. Root reads and writes a file without permission, so such a test
/// skips or checks less as root, and a set that runs it as root runs it in name only: the
/// test is in neither set. The profile `container` starts each such test through the
/// wrapper `normal-user` (`setpriv` to the user `nobody`) and leaves out none of them
/// (`daily::superuser_faults`). The tests of this package name the superuser as data, and
/// the profile leaves the package out, so the scan skips `tools/repo-rules/`.
#[test]
fn each_test_that_checks_for_the_superuser_runs_as_a_normal_user() {
    let Some(root) = root() else { return };
    let nextest = toml_of(&root, ".config/nextest.toml");
    let command = nextest
        .get("scripts")
        .and_then(|s| s.get("wrapper"))
        .and_then(|w| w.get("normal-user"))
        .and_then(|n| n.get("command"))
        .and_then(|c| c.as_str())
        .expect("the wrapper `normal-user` of .config/nextest.toml has a `command`");
    assert!(
        command.starts_with("setpriv --reuid=65534 --regid=65534 "),
        "the wrapper `normal-user` starts the test as the user `nobody`: {command}"
    );
    let filters: Vec<&str> = nextest
        .get("profile")
        .and_then(|p| p.get("container"))
        .and_then(|c| c.get("scripts"))
        .and_then(|s| s.as_array())
        .into_iter()
        .flatten()
        .filter(|s| s.get("run-wrapper").and_then(|w| w.as_str()) == Some("normal-user"))
        .filter_map(|s| s.get("filter").and_then(|f| f.as_str()))
        .collect();
    let [filter] = filters[..] else {
        panic!("one script of the profile `container` runs the wrapper `normal-user`: {filters:?}")
    };
    let names: Vec<String> = tracked_files(&root)
        .iter()
        .filter(|f| f.ends_with(".rs") && (f.starts_with("crates/") || f.starts_with("tools/")))
        .filter(|f| !f.starts_with("tools/repo-rules/"))
        .filter_map(|f| {
            let source = read(&root, f);
            let marked = source.contains("#[test]")
                && daily::SUPERUSER_WORDS.iter().any(|w| source.contains(w));
            marked.then(|| daily::superuser_tests(f, &source))
        })
        .flatten()
        .collect();
    assert!(
        !names.is_empty(),
        "no test of crates/ or tools/ checks for the superuser: daily::superuser_tests finds none"
    );
    let mut faults = daily::superuser_faults(&container_parts(&root), &names);
    faults.extend(daily::wrapper_faults(filter, &names));
    assert!(faults.is_empty(), "{}", faults.join("\n"));
}

/// Each entry of the daily set names a test or a module that the sources of its package
/// have: an entry of a test that is gone matches nothing, and the test that took its place
/// would stay in the gate unseen. No entry is a test of the data of a user (`daily::USER_DATA`) without a reason in
/// `daily::USER_DATA_EXCEPTIONS`.
#[test]
fn the_daily_set_names_only_tests_that_exist() {
    let Some(root) = root() else { return };
    let source = read(&root, "tools/land-tool/src/daily.rs");
    let filter = daily::daily_filter(&source).expect("the macro `daily!` of daily.rs");
    let files = tracked_files(&root);
    let folders: Vec<(String, String)> = members(&root)
        .into_iter()
        .filter_map(|member| {
            let manifest = toml_of(&root, &format!("{member}/Cargo.toml"));
            let name = manifest.get("package")?.get("name")?.as_str()?.to_owned();
            Some((name, format!("{member}/")))
        })
        .collect();
    let sources = |package: &str| -> Vec<String> {
        let Some((_, folder)) = folders.iter().find(|(name, _)| name == package) else {
            return Vec::new();
        };
        files
            .iter()
            .filter(|f| f.starts_with(folder.as_str()) && f.ends_with(".rs"))
            .map(|f| read(&root, f))
            .collect()
    };
    let mut faults = daily::entry_faults(&filter, &sources);
    faults.extend(daily::user_data_faults(&filter));
    assert!(faults.is_empty(), "{}", faults.join("\n"));
}

/// Each ignored test says where it runs: an ignored test runs in no set of the gate, so it
/// is in neither set unless its reason names a place of `daily::IGNORE_PLACES`. A test that
/// can run in the gate or in the daily set has no `#[ignore]`. The vendored code of
/// `vendor/` and the data of this package are not scanned.
#[test]
fn each_ignored_test_names_where_it_runs() {
    let Some(root) = root() else { return };
    let mut faults = Vec::new();
    let mut count = 0;
    for f in tracked_files(&root)
        .iter()
        .filter(|f| f.ends_with(".rs") && (f.starts_with("crates/") || f.starts_with("tools/")))
        .filter(|f| !f.starts_with("tools/repo-rules/"))
    {
        let source = read(&root, f);
        if !source.contains("ignore") || !source.contains("#[test]") {
            continue;
        }
        let (ignored, found) = daily::ignore_faults(f, &source);
        count += ignored.len();
        faults.extend(found);
    }
    assert!(count > 0, "daily::ignore_faults finds no ignored test");
    assert!(faults.is_empty(), "{}", faults.join("\n"));
}
