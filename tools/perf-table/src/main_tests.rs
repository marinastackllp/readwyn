use super::*;
use serde_json::json;

#[test]
fn a_time_has_one_decimal_under_10_ms() {
    assert_eq!(ms(&json!(9.94)), "9.9");
    assert_eq!(ms(&json!(10.4)), "10");
    assert_eq!(ms(&json!(5)), "5.0");
    assert_eq!(name(10000), "10,000 books");
    assert_eq!(name(100), "100 books");
}

#[test]
fn a_value_over_its_target_is_bold_and_its_row_misses() {
    let mut results = BTreeMap::new();
    results.insert(
        10,
        json!({"switches": {"Open book": [20.0, 120.5, 30.0]}, "idle": {"Reader": {"frames": 2}}}),
    );
    results.insert(
        100,
        json!({"switches": {"Open book": []}, "idle": {"Reader": {"frames": 0}}}),
    );
    let t = make(results);
    let row = |label: &str| {
        t.rows
            .iter()
            .find(|r| r.starts_with(&format!("| {label} |")))
            .unwrap()
            .clone()
    };
    assert_eq!(
        row("Open book"),
        "| Open book | ≤ 100 | **120** | – | – | – | **miss** |"
    );
    assert_eq!(
        row("Reader: frames drawn"),
        "| Reader: frames drawn | 0 | **2** | 0 | – | – | **miss** |"
    );
    assert_eq!(
        row("Rail: Sync"),
        "| Rail: Sync | ≤ 100 | – | – | – | – | pass |"
    );
    assert_eq!(
        row("Peak RSS"),
        "| Peak RSS | ≤ 1.5 × 100-book | – | – | – | – |  |"
    );
    assert_eq!(t.misses, 2);
}

#[test]
fn a_comparison_shows_each_value_of_both_runs_and_the_change() {
    let mut a = BTreeMap::new();
    a.insert(10, json!({"switches": {"Open book": [40.0, 20.0]}}));
    a.insert(10000, json!({"switches": {"Open book": [80.0]}}));
    let mut b = BTreeMap::new();
    b.insert(10, json!({"switches": {"Open book": [20.0]}}));
    b.insert(10000, json!({"switches": {"Open book": [88.0]}}));
    let text = compare(&make(a), &make(b));
    assert!(
        text.contains("| Open book | ≤ 100 | 40 → 20 (-50 %) | – | – | 80 → 88 (+10 %) |"),
        "{text}"
    );
    assert!(!text.contains("| Rail: Sync |"), "{text}");
    assert!(text.contains("| **Screen switches"), "{text}");
}

#[test]
fn a_comparison_shows_a_row_that_only_the_second_run_has() {
    let mut a = BTreeMap::new();
    a.insert(10, json!({"queries": {"Sort: Title": [20.0]}}));
    let mut b = BTreeMap::new();
    b.insert(
        10,
        json!({
            "queries": {"Sort: Title": [20.0], "Sort: Recent": [450.0]},
            "searches": {"Find in the book: \"whale\"": [30.0]},
        }),
    );
    let text = compare(&make(a), &make(b));
    let lines: Vec<&str> = text.lines().skip(2).collect();
    assert_eq!(
        lines,
        [
            "| **Filters, sorts, and status tabs: the slowest of 3 runs (ms)** | | | | | |",
            "| Sort: Title | ≤ 100 | 20 → 20 (+0 %) | – | – | – |",
            "| Sort: Recent | ≤ 100 | – → 450 | – | – | – |",
            "| **Find in the book: the slowest of 3 runs, from the call to the frame that shows the result (ms)** | | | | | |",
            "| Find in the book: \"whale\" | ≤ 100 | – → 30 | – | – | – |",
        ],
        "{text}"
    );
}

#[test]
fn the_peak_rss_of_a_large_library_is_at_most_one_and_a_half_times_that_of_100_books() {
    let run = |large: f64| {
        let mut results = BTreeMap::new();
        results.insert(100, json!({"peak_rss_mb": 300.0}));
        results.insert(10000, json!({"peak_rss_mb": large}));
        let t = make(results);
        t.rows
            .iter()
            .find(|r| r.starts_with("| Peak RSS |"))
            .unwrap()
            .clone()
    };
    assert!(run(450.0).ends_with("| pass |"), "{}", run(450.0));
    assert!(run(451.0).ends_with("| **miss** |"), "{}", run(451.0));
}

fn prose(text: &str) -> Vec<&str> {
    text.lines()
        .filter(|line| {
            !line.starts_with('|') && !line.starts_with("The results are of the code of ")
        })
        .collect()
}

#[test]
fn the_document_is_what_the_template_makes() {
    let Some(root) = ryn_test_rules::tree::source_tree() else {
        return;
    };
    let committed = std::fs::read_to_string(root.join("docs/engine/performance.md")).unwrap();
    let made = document(&make(BTreeMap::new()), "0");
    assert_eq!(
        prose(&committed),
        prose(&made),
        "docs/engine/performance.md and the template of `document` in tools/perf-table/src/main.rs \
         differ outside the table. The next run of ryn-perf-table writes the template: change \
         the template, then the document."
    );
}

#[test]
fn the_targets_of_the_document_are_the_targets_of_the_table() {
    let Some(root) = ryn_test_rules::tree::source_tree() else {
        return;
    };
    let path = root.join("docs/information/performance.md");
    let text = std::fs::read_to_string(path).unwrap();
    let targets = text.split("\n## Targets\n").nth(1).unwrap();
    for (claim, value) in [
        ("takes {} ms or less", format!("{FRAME_BUDGET:.1}")),
        ("finishes in {} ms or less", format!("{SWITCH_BUDGET}")),
        ("Idle CPU is below {} %", format!("{IDLE_CPU}")),
        ("a value over {} times", format!("{MEMORY_RATIO}")),
        ("within {} % of RSS", format!("{}", VISIT_GROWTH * 100.0)),
    ] {
        let sentence = claim.replace("{}", &value);
        assert!(
            targets.contains(&sentence),
            "docs/information/performance.md, \"Targets\", must say \"{sentence}\": the \
             constants of tools/perf-table/src/main.rs decide a miss. Change both together."
        );
    }
}

#[test]
fn the_document_has_three_columns_measurement_target_and_result() {
    let mut results = BTreeMap::new();
    results.insert(
        10,
        json!({"switches": {"Open book": [20.0, 120.5]}, "peak_rss_mb": 300.0}),
    );
    results.insert(100, json!({"peak_rss_mb": 300.0}));
    let t = make(results);
    let text = document(&t, "0");
    let rows: Vec<&str> = text.lines().filter(|l| l.starts_with('|')).collect();
    assert!(rows.len() > 100, "{text}");
    for row in rows {
        let cells = row.trim_matches('|').split('|').count();
        assert!(cells <= 3, "a row with {cells} cells: {row}");
    }
    assert!(text.contains("| Open book | ≤ 100 | **miss** |"), "{text}");
    assert!(text.contains("| **Start** | | |"), "{text}");
    assert!(!text.contains("bold value"), "{text}");
}

fn save(results: &Path, size: u32, value: &Value) {
    std::fs::write(results.join(format!("{size}.json")), value.to_string()).unwrap();
}

fn complete_run() -> Value {
    json!({
        "switches": {"Open book": [20.0]},
        "scroll": {"grid": {"work_max_ms": 10.0}},
        "library_switches": {"10 books": 30.0},
        "peak_rss_mb": 300.0,
    })
}

#[test]
fn a_run_without_the_results_of_a_library_does_not_replace_the_document() {
    let dir = tempfile::tempdir().unwrap();
    let out = dir.path().join("performance.md");
    std::fs::write(&out, "the last document").unwrap();

    let none = dir.path().join("none");
    let first = none.join("10.json").display().to_string();
    let error = write_document(&none, &out).unwrap_err();
    assert!(error.contains(&first), "{error}");

    let some = dir.path().join("some");
    std::fs::create_dir(&some).unwrap();
    save(&some, 10, &complete_run());
    let second = some.join("100.json").display().to_string();
    let error = write_document(&some, &out).unwrap_err();
    assert!(error.contains(&second), "{error}");

    assert_eq!(std::fs::read_to_string(&out).unwrap(), "the last document");

    for size in SIZES {
        save(&some, size, &complete_run());
    }
    assert_eq!(write_document(&some, &out), Ok(0));
    let text = std::fs::read_to_string(&out).unwrap();
    assert!(
        text.contains("Every measurement meets its target."),
        "{text}"
    );
}

#[test]
fn a_comparison_needs_the_results_of_one_library_of_each_run() {
    let dir = tempfile::tempdir().unwrap();
    let none = dir.path().join("none");
    save(dir.path(), 10, &complete_run());
    let text = compare_runs(dir.path(), dir.path()).unwrap();
    assert!(text.contains("| Open book | ≤ 100 | 20 → 20"), "{text}");
    let file = none.join("10.json").display().to_string();
    for (a, b) in [(dir.path(), none.as_path()), (&none, dir.path())] {
        let error = compare_runs(a, b).unwrap_err();
        assert!(error.contains(&file), "{error}");
    }
}

#[test]
fn a_run_that_stopped_early_does_not_replace_the_document() {
    let dir = tempfile::tempdir().unwrap();
    let out = dir.path().join("performance.md");
    std::fs::write(&out, "the last document").unwrap();
    for size in SIZES {
        save(dir.path(), size, &complete_run());
    }
    let stopped = json!({
        "switches": {"Open book": [20.0]},
        "queries": {},
        "searches": {},
        "library_switches": {},
        "scroll": {},
        "page_turns": {},
        "peak_rss_mb": null,
    });
    save(dir.path(), 10000, &stopped);
    let file = dir.path().join("10000.json").display().to_string();
    let error = write_document(dir.path(), &out).unwrap_err();
    assert!(error.contains(&file), "{error}");
    assert_eq!(std::fs::read_to_string(&out).unwrap(), "the last document");
    assert!(compare_runs(dir.path(), dir.path()).is_ok());
}
