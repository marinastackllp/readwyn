use ryn_repo_rules::crates::workspace;
use ryn_repo_rules::daily::{self, ELSEWHERE, Entry};
use ryn_repo_rules::modules::Package;
use ryn_repo_rules::{members, read, root, toml_of, tracked_files};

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

#[test]
fn each_crate_of_vendor_with_tests_of_readwyn_is_in_the_gate() {
    let Some(root) = root() else { return };
    let land = read(&root, "tools/land-tool/src/land.rs");
    let mut with_tests: Vec<String> = tracked_files(&root)
        .iter()
        .filter(|f| f.starts_with("vendor/") && f.ends_with(".rs"))
        .filter(|f| read(&root, f).contains("\nmod readwyn_"))
        .filter_map(|f| f.split('/').nth(1).map(str::to_owned))
        .collect();
    with_tests.dedup();
    assert!(with_tests.contains(&"gpui".to_owned()), "{with_tests:?}");
    for name in with_tests {
        assert!(
            land.contains(&format!("\"--package={name}\"")),
            "vendor/{name} has a module `readwyn_...` of tests, and `--workspace` leaves it out: name \
             it in the step `nextest` of GATE (tools/land-tool/src/land.rs) and in DAILY_STEP \
             (tools/land-tool/src/daily.rs)"
        );
    }
}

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

#[test]
fn each_test_that_checks_for_the_superuser_runs_as_a_normal_user() {
    let Some(root) = root() else { return };
    let nextest = toml_of(&root, ".config/nextest.toml");
    let command = nextest
        .get("scripts")
        .and_then(|s| s.get("wrapper"))
        .and_then(|w| w.get("normal-user"))
        .and_then(|n| n.get("command"))
        .and_then(|c| c.get("command-line"))
        .and_then(|c| c.as_str())
        .expect("the wrapper `normal-user` of .config/nextest.toml has a `command-line`");
    assert!(
        command.starts_with("tools/test-cpu setpriv --reuid=65534 --regid=65534 "),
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
    let files = tracked_files(&root);
    let tests: Vec<Entry> = workspace(&root)
        .iter()
        .filter(|member| member.name != "ryn-repo-rules")
        .flat_map(|member| {
            let folder = format!("{}/", member.folder);
            let files: Vec<String> = files
                .iter()
                .filter(|f| f.starts_with(&folder) && f.ends_with(".rs"))
                .cloned()
                .collect();
            daily::superuser_entries(&Package {
                name: &member.name,
                folder: &member.folder,
                manifest: &toml_of(&root, &format!("{}/Cargo.toml", member.folder)),
                files: &files,
                read: &|file| read(&root, file),
            })
        })
        .collect();
    assert!(
        !tests.is_empty(),
        "no test of crates/ or tools/ checks for the superuser: daily::superuser_tests finds none"
    );
    let names: Vec<String> = tests.iter().map(|test| test.name().to_owned()).collect();
    let mut faults = daily::superuser_faults(&container_parts(&root), &names);
    faults.extend(daily::wrapper_faults(filter, &tests));
    assert!(faults.is_empty(), "{}", faults.join("\n"));
}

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
        if !source.contains("#[ignore") && !source.contains("cfg_attr(") {
            continue;
        }
        let (ignored, found) = daily::ignore_faults(f, &source);
        count += ignored.len();
        faults.extend(found);
    }
    assert!(count > 0, "daily::ignore_faults finds no ignored test");
    assert!(faults.is_empty(), "{}", faults.join("\n"));
}
