//! Makes `docs/engine/performance.md` from the results of `tools/readwyn-vm perf`.
//! A row passes if no value of a library misses its target. A library without a value does not
//! count, so a row with a target and no value shows "pass". A dash in the column Target means that
//! the row has no target.

use serde_json::Value;
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

const SIZES: [u32; 4] = [10, 100, 1000, 10000];
const FRAME_BUDGET: f64 = 1000.0 / 60.0;
const SWITCH_BUDGET: f64 = 100.0;
const IDLE_CPU: f64 = 1.0;
const MEMORY_RATIO: f64 = 1.5;
const VISIT_GROWTH: f64 = 0.05;

const SWITCHES: [&str; 20] = [
    "Library: grid to list",
    "Library: list to grid",
    "Open book",
    "Book: Highlights tab",
    "Book: Details tab",
    "Book: Overview tab",
    "Open reader",
    "Close reader",
    "Back to library",
    "Rail: Notebook",
    "Rail: Stats",
    "Rail: Stats (new count)",
    "Stats: Week",
    "Stats: Year",
    "Stats: All time",
    "Stats: Month",
    "Rail: Sync",
    "Settings",
    "About Readwyn",
    "Rail: Library",
];

const SCREENS: [&str; 12] = [
    "Library (grid)",
    "Library (list)",
    "Book: Overview",
    "Book: Highlights",
    "Book: Details",
    "Reader",
    "Reader: find",
    "Notebook",
    "Stats",
    "Sync",
    "Settings",
    "About Readwyn",
];

const PAGE_TURNS: [&str; 5] = ["Slide", "Cover", "Fade", "Curl", "Flip"];

fn name(size: u32) -> String {
    let digits = size.to_string();
    let mut out = String::new();
    for (i, digit) in digits.chars().enumerate() {
        if i > 0 && (digits.len() - i).is_multiple_of(3) {
            out.push(',');
        }
        out.push(digit);
    }
    format!("{out} books")
}

fn ms(value: &Value) -> String {
    let v = value.as_f64().unwrap_or(f64::NAN);
    if v >= 10.0 {
        format!("{v:.0}")
    } else {
        format!("{v:.1}")
    }
}

fn plain(value: &Value) -> String {
    value.to_string()
}

type Show = fn(&Value) -> String;

type Ok<'a> = Option<&'a dyn Fn(f64) -> bool>;

type Row<'a> = (&'a str, &'a str, Vec<Option<Value>>, Ok<'a>, Show);

struct Table {
    results: BTreeMap<u32, Value>,
    rows: Vec<String>,
    misses: usize,
    raw: Vec<Section>,
}

struct Section {
    title: String,
    rows: Vec<Raw>,
}

struct Raw {
    label: String,
    target: String,
    values: Vec<Option<Value>>,
    show: Show,
}

impl Section {
    fn values(&self, label: &str) -> Vec<Option<Value>> {
        self.rows
            .iter()
            .find(|row| row.label == label)
            .map_or_else(|| vec![None; SIZES.len()], |row| row.values.clone())
    }
}

impl Table {
    fn section(&mut self, title: &str) {
        self.raw.push(Section {
            title: title.to_owned(),
            rows: Vec::new(),
        });
        self.rows.push(format!("| **{title}** | | | | | | |"));
    }

    fn row(&mut self, label: &str, target: &str, values: &[Option<Value>], ok: Ok, show: Show) {
        let section = self.raw.last_mut().expect("a section before its rows");
        section.rows.push(Raw {
            label: label.to_owned(),
            target: target.to_owned(),
            values: values.to_vec(),
            show,
        });
        let mut cells = Vec::new();
        let mut passed = true;
        for value in values {
            let Some(value) = value else {
                cells.push("–".to_owned());
                continue;
            };
            let good = ok.is_none_or(|ok| ok(value.as_f64().unwrap_or(f64::NAN)));
            passed &= good;
            cells.push(if good {
                show(value)
            } else {
                format!("**{}**", show(value))
            });
        }
        let result = match ok {
            None => "",
            Some(_) if passed => "pass",
            Some(_) => {
                self.misses += 1;
                "**miss**"
            }
        };
        self.rows.push(format!(
            "| {label} | {target} | {} | {result} |",
            cells.join(" | ")
        ));
    }

    fn get(&self, size: u32, path: &[&str]) -> Option<Value> {
        let mut value = self.results.get(&size)?;
        for key in path {
            value = value.get(key)?;
        }
        (!value.is_null()).then(|| value.clone())
    }

    fn each(&self, path: &[&str]) -> Vec<Option<Value>> {
        SIZES.iter().map(|&s| self.get(s, path)).collect()
    }

    fn slowest(&self, path: &[&str]) -> Vec<Option<Value>> {
        SIZES
            .iter()
            .map(|&s| {
                self.get(s, path)?
                    .as_array()?
                    .iter()
                    .filter(|v| v.is_number())
                    .max_by(|a, b| a.as_f64().unwrap().total_cmp(&b.as_f64().unwrap()))
                    .cloned()
            })
            .collect()
    }

    fn keys(&self, key: &str) -> Vec<String> {
        let mut keys: Vec<String> = Vec::new();
        for &s in &SIZES {
            if let Some(Value::Object(map)) = self.get(s, &[key]) {
                for k in map.keys() {
                    if !keys.contains(k) {
                        keys.push(k.clone());
                    }
                }
            }
        }
        keys
    }
}

fn make(results: BTreeMap<u32, Value>) -> Table {
    let mut t = Table {
        results,
        rows: Vec::new(),
        misses: 0,
        raw: Vec::new(),
    };
    let switch_ok = |v: f64| v <= SWITCH_BUDGET;
    let frame_ok = |v: f64| v <= FRAME_BUDGET;
    let zero = |v: f64| v == 0.0;

    t.section("Start");
    let values = t.each(&["cold_start_ms"]);
    t.row(
        "Cold start to the first drawn library frame (ms)",
        "–",
        &values,
        None,
        ms,
    );

    t.section("Screen switches: the slowest of 3 visits (ms)");
    for switch in SWITCHES {
        let values = t.slowest(&["switches", switch]);
        t.row(switch, "≤ 100", &values, Some(&switch_ok), ms);
    }

    t.section("Filters, sorts, and status tabs: the slowest of 3 runs (ms)");
    let mut queries = t.keys("queries");
    queries.sort();
    for query in &queries {
        let values = t.slowest(&["queries", query]);
        t.row(query, "≤ 100", &values, Some(&switch_ok), ms);
    }

    t.section(
        "Find in the book: the slowest of 3 runs, from the call to the frame that shows the result (ms)",
    );
    for query in &t.keys("searches") {
        let values = t.slowest(&["searches", query]);
        t.row(query, "≤ 100", &values, Some(&switch_ok), ms);
    }

    t.section("Library switches: from each library to the library of the row (ms)");
    for to in SIZES {
        let values = t.each(&["library_switches", &name(to).replace(',', "")]);
        t.row(
            &format!("To {}", name(to)),
            "≤ 100",
            &values,
            Some(&switch_ok),
            ms,
        );
    }

    t.section("Scrolling: one wheel event each frame for 5 s");
    for (layout, title) in [
        ("grid", "Grid"),
        ("list", "List"),
        ("reader", "Reader, view Scroll"),
    ] {
        let at = |key| t.each(&["scroll", layout, key]);
        let rows: [Row; 6] = [
            (
                "slowest frame (ms)",
                "≤ 16.7",
                at("work_max_ms"),
                Some(&frame_ok),
                ms,
            ),
            (
                "95th-percentile frame (ms)",
                "–",
                at("work_p95_ms"),
                None,
                ms,
            ),
            (
                "frames over 16.7 ms",
                "0",
                at("work_over_budget"),
                Some(&zero),
                plain,
            ),
            (
                "slowest frame with the drawable wait (ms)",
                "–",
                at("max_ms"),
                None,
                ms,
            ),
            (
                "slowest wait for a drawable (ms)",
                "–",
                at("wait_max_ms"),
                None,
                ms,
            ),
            ("CPU (% of one core)", "–", at("cpu_percent"), None, ms),
        ];
        for (label, target, values, ok, show) in rows {
            t.row(&format!("{title}: {label}"), target, &values, ok, show);
        }
    }

    t.section("Page turns in the reader: 12 turns with each animation");
    for kind in PAGE_TURNS {
        let at = |key| t.each(&["page_turns", kind, key]);
        let rows: [Row; 4] = [
            (
                "slowest frame (ms)",
                "≤ 16.7",
                at("work_max_ms"),
                Some(&frame_ok),
                ms,
            ),
            (
                "frames over 16.7 ms",
                "0",
                at("work_over_budget"),
                Some(&zero),
                plain,
            ),
            (
                "slowest frame with the drawable wait (ms)",
                "–",
                at("max_ms"),
                None,
                ms,
            ),
            ("CPU (% of one core)", "–", at("cpu_percent"), None, ms),
        ];
        for (label, target, values, ok, show) in rows {
            t.row(&format!("{kind}: {label}"), target, &values, ok, show);
        }
    }

    t.section("Idle: 5 s on each screen after it settles");
    let idle_ok = |v: f64| v < IDLE_CPU;
    let values = t.each(&["reader_count_ms"]);
    t.row(
        "Reader: count of the pages before the idle (ms)",
        "–",
        &values,
        None,
        ms,
    );
    for screen in SCREENS {
        let values = t.each(&["idle", screen, "cpu_percent"]);
        t.row(
            &format!("{screen}: CPU (%)"),
            "< 1",
            &values,
            Some(&idle_ok),
            |v| format!("{:.2}", v.as_f64().unwrap_or(f64::NAN)),
        );
        let values = t.each(&["idle", screen, "frames"]);
        t.row(
            &format!("{screen}: frames drawn"),
            "0",
            &values,
            Some(&zero),
            plain,
        );
    }

    t.section(&format!(
        "Memory (MB): at most {MEMORY_RATIO} × the value of the library of 100 books"
    ));
    let memory_row = |t: &mut Table, label: &str, values: Vec<Option<Value>>| {
        let base = SIZES
            .iter()
            .position(|&s| s == 100)
            .and_then(|i| values[i].as_ref())
            .and_then(Value::as_f64);
        match base {
            None => t.row(
                label,
                &format!("≤ {MEMORY_RATIO} × 100-book"),
                &values,
                None,
                ms,
            ),
            Some(base) => {
                let limit = MEMORY_RATIO * base;
                t.row(
                    label,
                    &format!("≤ {limit:.0}"),
                    &values,
                    Some(&|v| v <= limit),
                    ms,
                );
            }
        }
    };
    for screen in SCREENS {
        let values = t.each(&["idle", screen, "rss_mb"]);
        memory_row(&mut t, &format!("{screen}: RSS"), values);
    }
    let values = t.each(&["peak_rss_mb"]);
    memory_row(&mut t, "Peak RSS", values);

    t.section("Memory after visiting every screen 3 times");
    let first = t.each(&["rss_first_visit_mb"]);
    let third = t.each(&["rss_third_visit_mb"]);
    t.row("RSS after the first visit (MB)", "–", &first, None, ms);
    t.row("RSS after the third visit (MB)", "–", &third, None, ms);
    let growth: Vec<Option<Value>> = first
        .iter()
        .zip(&third)
        .map(|(first, third)| {
            let first = first.as_ref()?.as_f64()?;
            let third = third.as_ref()?.as_f64()?;
            serde_json::Number::from_f64((third - first) / first * 100.0).map(Value::Number)
        })
        .collect();
    t.row(
        "Growth from the first to the third visit (%)",
        "≤ 5",
        &growth,
        Some(&|v| v <= VISIT_GROWTH * 100.0),
        |v| format!("{:+.1}", v.as_f64().unwrap_or(f64::NAN)),
    );
    t
}

fn three_cells(row: &str) -> String {
    let cells: Vec<&str> = row.trim_matches('|').split('|').collect();
    let kept = match cells.as_slice() {
        [label, target, .., result] => [*label, *target, *result],
        _ => return row.to_owned(),
    };
    format!("|{}|", kept.join("|"))
}

fn document(t: &Table, date: &str) -> String {
    let header = "| Measurement | Target | Result |";
    let rule = "|---|---|---|";
    let verdict = if t.misses == 0 {
        "Every measurement meets its target.".to_owned()
    } else {
        format!("{} rows miss their target.", t.misses)
    };
    format!(
        r#"# Performance with large libraries

`docs/information/performance.md` gives the targets. This file holds the measurements of the latest run and the method to repeat them.

## How to measure again

`tools/readwyn-vm` gives what each command does and its settings.

1. `tools/readwyn-vm perf-libraries`
2. `tools/readwyn-vm perf OUT`
3. `cargo run --release -p ryn-perf-table -- OUT`
4. To compare two runs: `cargo run --release -p ryn-perf-table -- compare A B`

## Method

- The VM is the macOS VM `readwyn-vm` with macOS 27.2, 6 CPUs, and 12 GB of memory. The window is 1280 x 800 points. The build is the release build.
- `crates/ryn-app/tests/perf.rs` states what each row measures.
- The module doc of `tools/perf-table` states when a row passes. `tools/readwyn-vm perf` states the warm-up run, `MallocLargeCache=0`, and the deletion of the Keychain items.
- One run is not a measure. In two runs of one build, single time rows can differ by a factor of 2. The first visit of a row is the least stable. Compare a build with the older build in the same hour, on a host without other load. Do not compare a build with the table below. Make two runs of each build. A row counts as clearly changed if both runs of one build are outside both runs of the other build, by more than 10 % and 5 ms, or by more than 3 % for RSS.
- A build with another schema version of the cache deletes the cache of each library that it opens, and rebuilds the cache. After a change between two such builds, make one run with `LIBRARIES=10` and discard it. That run opens every library, because it switches to each other library.

## Results

The results are of the code of {date}. {verdict}

{header}
{rule}
{rows}

## Known misses

- The cover cache makes some status tabs and sorts at 1,000 books 6 to 8 ms slower. The owner keeps the cover cache for its memory gain.
"#,
        rows = t
            .rows
            .iter()
            .map(|row| three_cells(row))
            .collect::<Vec<_>>()
            .join("\n")
    )
}

fn compare(a: &Table, b: &Table) -> String {
    let mut lines = vec![
        format!(
            "| Measurement | Target | {} |",
            SIZES.map(|s| format!("{}: A → B", name(s))).join(" | ")
        ),
        format!("|---|---|{}", "---:|".repeat(SIZES.len())),
    ];
    for (a, b) in a.raw.iter().zip(&b.raw) {
        let mut title = Some(&a.title);
        let only_b = b
            .rows
            .iter()
            .filter(|row| a.rows.iter().all(|other| other.label != row.label));
        for Raw {
            label,
            target,
            show,
            ..
        } in a.rows.iter().chain(only_b)
        {
            let old = a.values(label);
            let new = b.values(label);
            if old.iter().chain(&new).all(Option::is_none) {
                continue;
            }
            if let Some(title) = title.take() {
                lines.push(format!("| **{title}** | |{}", " |".repeat(SIZES.len())));
            }
            let cells: Vec<String> = old
                .iter()
                .zip(&new)
                .map(|(x, y)| match (x, y) {
                    (None, None) => "–".to_owned(),
                    (Some(x), None) => format!("{} → –", show(x)),
                    (None, Some(y)) => format!("– → {}", show(y)),
                    (Some(x), Some(y)) => {
                        let (xf, yf) = (
                            x.as_f64().unwrap_or(f64::NAN),
                            y.as_f64().unwrap_or(f64::NAN),
                        );
                        let change = if xf == 0.0 {
                            String::new()
                        } else {
                            format!(" ({:+.0} %)", (yf - xf) / xf * 100.0)
                        };
                        format!("{} → {}{change}", show(x), show(y))
                    }
                })
                .collect();
            lines.push(format!("| {label} | {target} | {} |", cells.join(" | ")));
        }
    }
    lines.join("\n") + "\n"
}

fn result_file(results_dir: &Path, size: u32) -> PathBuf {
    results_dir.join(format!("{size}.json"))
}

fn load(results_dir: &Path, sizes: &[u32]) -> Result<BTreeMap<u32, Value>, String> {
    let mut results = BTreeMap::new();
    for &size in sizes {
        let path = result_file(results_dir, size);
        let text = std::fs::read_to_string(&path)
            .map_err(|error| format!("{}: {error}", path.display()))?;
        let value =
            serde_json::from_str(&text).map_err(|error| format!("{}: {error}", path.display()))?;
        results.insert(size, value);
    }
    Ok(results)
}

fn load_present(results_dir: &Path) -> Result<BTreeMap<u32, Value>, String> {
    let mut sizes = SIZES.to_vec();
    sizes.retain(|&size| result_file(results_dir, size).exists());
    if sizes.is_empty() {
        return load(results_dir, &SIZES);
    }
    load(results_dir, &sizes)
}

fn compare_runs(a: &Path, b: &Path) -> Result<String, String> {
    Ok(compare(&make(load_present(a)?), &make(load_present(b)?)))
}

fn write_document(results_dir: &Path, out: &Path) -> Result<usize, String> {
    let results = load(results_dir, &SIZES)?;
    for (&size, result) in &results {
        // `crates/ryn-app/tests/perf.rs` saves the library switches last.
        let switches = result["library_switches"].as_object();
        if switches.is_none_or(|switches| switches.is_empty()) {
            let path = result_file(results_dir, size);
            return Err(format!("{}: the run stopped early", path.display()));
        }
    }
    let table = make(results);
    // Not the hash of the commit: the document must not depend on the history.
    let date = std::process::Command::new("git")
        .args(["log", "-1", "--format=%cs"])
        .output()
        .ok()
        .and_then(|o| String::from_utf8(o.stdout).ok())
        .unwrap_or_default();
    std::fs::write(out, document(&table, date.trim()))
        .map_err(|error| format!("{}: {error}", out.display()))?;
    Ok(table.misses)
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.first().map(String::as_str) == Some("compare") {
        let (Some(a), Some(b)) = (args.get(1), args.get(2)) else {
            eprintln!("usage: ryn-perf-table compare RESULTS_A RESULTS_B");
            std::process::exit(2);
        };
        match compare_runs(Path::new(a), Path::new(b)) {
            Ok(text) => print!("{text}"),
            Err(error) => {
                eprintln!("{error}");
                std::process::exit(1);
            }
        }
        return;
    }
    let Some(results_dir) = args.first().map(PathBuf::from) else {
        eprintln!(
            "usage: ryn-perf-table RESULTS [OUT] | ryn-perf-table compare RESULTS_A RESULTS_B"
        );
        std::process::exit(2);
    };
    let out = args
        .get(1)
        .map(PathBuf::from)
        .unwrap_or_else(|| ryn_test_rules::tree::tool_root().join("docs/engine/performance.md"));
    match write_document(&results_dir, &out) {
        Ok(misses) => println!("{}: {misses} rows miss their target", out.display()),
        Err(error) => {
            eprintln!("{error}");
            std::process::exit(1);
        }
    }
}

#[cfg(test)]
#[path = "main_tests.rs"]
mod tests;
