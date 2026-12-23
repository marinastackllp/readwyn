//! The rules of the source files: the panic lint of the production code, the place of the
//! tests, the window binaries, the feature folders, and the languages of the tools.

use std::path::Path;

use ryn_repo_rules::{const_value, dependency_tables, members, read, root, toml_of, tracked_files};

/// The crates of `crates/` that are not production code (`docs/build-and-test.md`,
/// "Panics").
const NOT_PRODUCTION: [&str; 3] = [
    "crates/ryn-fixtures/",
    "crates/ryn-pdf-eval/",
    "crates/ryn-render3d-demo/",
];

const UNWRAP_LINT: &str = "#![cfg_attr(not(test), warn(clippy::unwrap_used))]";

fn is_production_root(path: &str) -> bool {
    if !path.starts_with("crates/") || NOT_PRODUCTION.iter().any(|p| path.starts_with(p)) {
        return false;
    }
    let Some((_, inside)) = path.split_once("/src/") else {
        return false;
    };
    matches!(inside, "lib.rs" | "main.rs")
        || inside
            .strip_prefix("bin/")
            .is_some_and(|b| (b.ends_with(".rs") && !b.contains('/')) || b.ends_with("/main.rs"))
}

#[test]
fn each_root_of_the_production_code_warns_on_unwrap() {
    let Some(root) = root() else { return };
    let missing: Vec<String> = tracked_files(&root)
        .into_iter()
        .filter(|p| is_production_root(p))
        .filter(|p| !read(&root, p).contains(UNWRAP_LINT))
        .collect();
    assert!(
        missing.is_empty(),
        "each root of the production code has `{UNWRAP_LINT}` (docs/build-and-test.md, \
         \"Panics\"). Add it to: {missing:?}"
    );
}

/// A file that may hold tests: `<stem>_tests.rs`, `<stem>_<what>_tests.rs`, or
/// `src/bin/<x>/tests.rs`.
fn is_test_file(path: &str) -> bool {
    path.ends_with("_tests.rs") || path.ends_with("/tests.rs")
}

/// The line numbers (from 1) of the tests in `source`: a `#[test]`, or a `mod` with a body
/// under a `#[cfg(test)]` or a `#[cfg(all(test, ...))]`.
fn tests_in(source: &str) -> Vec<usize> {
    let lines: Vec<&str> = source.lines().collect();
    let mut found = Vec::new();
    for (i, line) in lines.iter().enumerate() {
        let t = line.trim();
        if t == "#[test]" {
            found.push(i + 1);
        }
        if t.starts_with("#[cfg(test)]") || t.starts_with("#[cfg(all(test") {
            let next = lines[i + 1..]
                .iter()
                .map(|l| l.trim())
                .find(|l| !l.starts_with("#[") && !l.starts_with("//"));
            if let Some(item) = next {
                let item = item.strip_prefix("pub ").unwrap_or(item);
                if item.starts_with("mod ") && item.ends_with('{') {
                    found.push(i + 1);
                }
            }
        }
    }
    found
}

#[test]
fn no_test_is_in_a_production_source_file() {
    let Some(root) = root() else { return };
    let mut wrong = Vec::new();
    for path in tracked_files(&root) {
        let in_src = (path.starts_with("crates/") || path.starts_with("tools/"))
            && path.contains("/src/")
            && path.ends_with(".rs");
        if !in_src || is_test_file(&path) {
            continue;
        }
        for line in tests_in(&read(&root, &path)) {
            wrong.push(format!("{path}:{line}"));
        }
    }
    assert!(
        wrong.is_empty(),
        "a unit test is in a file beside its module, `<stem>_tests.rs` or \
         `<stem>_<what_it_checks>_tests.rs`, which the module includes with \
         `#[cfg(test)] #[path = \"<file>\"] mod <name>;`. A binary `src/bin/x.rs` has its tests \
         in `src/bin/x/tests.rs`. Tests found in production source files:\n{}",
        wrong.join("\n")
    );
}

/// Panics unless the first statement of `main` in `source` returns if `variable` is not
/// set.
fn assert_main_starts_with_the_guard(path: &str, source: &str, variable: &str) {
    let (_, main) = source
        .split_once("\nfn main() {\n")
        .unwrap_or_else(|| panic!("{path} has a function main"));
    let guard = format!("    if std::env::var_os(\"{variable}\").is_none() {{\n");
    let rest = main.strip_prefix(guard.as_str()).unwrap_or_else(|| {
        panic!(
            "{path} opens windows: main starts with `if std::env::var_os(\"{variable}\").is_none() \
             {{ ...; return; }}`, so that a run on the host opens none. Only the VM driver sets \
             {variable}."
        )
    });
    let (block, _) = rest.split_once("\n    }\n").expect("the guard has an end");
    assert!(
        block.ends_with("return;"),
        "the guard of {path} ends main:\n{block}"
    );
}

#[test]
fn each_binary_that_opens_windows_opens_none_without_its_variable() {
    let Some(root) = root() else { return };
    // The two targets of ryn-ui are checked by crates/ryn-ui/tests/boundary.rs.
    for path in [
        "crates/ryn-app/tests/perf.rs",
        "crates/ryn-app/tests/read_capture.rs",
    ] {
        assert_main_starts_with_the_guard(path, &read(&root, path), "RYN_CAPTURE");
    }
    let driver = read(&root, "tools/readwyn-vm");
    for binary in ["/tmp/ryn-perf ", "/tmp/ryn-read-capture "] {
        assert!(
            driver.contains(&format!("env RYN_CAPTURE=1 {binary}"))
                || driver.contains(&format!("RYN_CAPTURE=1 MallocLargeCache=0 {binary}"))
                || driver
                    .lines()
                    .any(|l| l.contains("RYN_CAPTURE=1") && l.contains(binary.trim_end())),
            "tools/readwyn-vm starts {binary}with RYN_CAPTURE=1"
        );
    }
}

#[test]
fn each_feature_of_the_view_crate_has_its_folder_in_the_ui_crate() {
    let Some(root) = root() else { return };
    let view = root.join("crates/ryn-view/src");
    let mut missing = Vec::new();
    for entry in std::fs::read_dir(&view)
        .expect("crates/ryn-view/src")
        .flatten()
    {
        if entry.path().is_dir() {
            let name = entry.file_name();
            if !root.join("crates/ryn-ui/src").join(&name).is_dir() {
                missing.push(name.to_string_lossy().into_owned());
            }
        }
    }
    assert!(
        missing.is_empty(),
        "a feature has a folder of the same name in crates/ryn-view/src and crates/ryn-ui/src. \
         No folder in crates/ryn-ui/src for: {missing:?}"
    );
}

/// The source files of another language that `tools/` keeps, with the reason.
const OTHER_LANGUAGES: [(&str, &str); 1] = [
    // A third writer of AZW3 is a Go library, run as a black box (docs/conversion/ebook.md).
    ("tools/leotaku-mobi/main.go", "the Go library under test"),
];

#[test]
fn a_tool_is_a_rust_program() {
    let Some(root) = root() else { return };
    const FOREIGN: [&str; 10] = [
        "py", "rb", "pl", "js", "mjs", "cjs", "ts", "go", "lua", "php",
    ];
    let wrong: Vec<String> = tracked_files(&root)
        .into_iter()
        .filter(|p| p.starts_with("tools/") || p.starts_with("crates/"))
        .filter(|p| {
            Path::new(p)
                .extension()
                .and_then(|e| e.to_str())
                .is_some_and(|e| FOREIGN.contains(&e))
        })
        .filter(|p| !OTHER_LANGUAGES.iter().any(|(kept, _)| kept == p))
        .collect();
    assert!(
        wrong.is_empty(),
        "a new tool is a Rust program: a crate of the workspace under tools/. A shell script \
         only starts such a program, and reads JSON with jq. Found: {wrong:?}"
    );
}

/// The spellings of the UTF-8 byte order mark in Rust source, in lower case.
const BYTE_ORDER_MARKS: [&str; 3] = [r"\xef\xbb\xbf", "0xef, 0xbb, 0xbf", r"\u{feff}"];

/// The places of a byte order mark in the code lines of `source` (not in a comment, not the
/// end of a range of characters).
fn byte_order_marks_in(source: &str) -> Vec<usize> {
    source
        .lines()
        .enumerate()
        .filter(|(_, line)| !line.trim_start().starts_with("//"))
        .filter(|(_, line)| {
            let line = line.to_lowercase().replace(r"..='\u{feff}'", "");
            BYTE_ORDER_MARKS.iter().any(|mark| line.contains(mark))
        })
        .map(|(i, _)| i + 1)
        .collect()
}

#[test]
fn the_byte_order_mark_has_one_home() {
    let Some(root) = root() else { return };
    let copies: Vec<String> = tracked_files(&root)
        .into_iter()
        .filter(|p| p.starts_with("crates/") && p.contains("/src/") && p.ends_with(".rs"))
        .filter(|p| !p.starts_with("crates/ryn-parse/") && !is_test_file(p))
        .filter(|p| !NOT_PRODUCTION.iter().any(|n| p.starts_with(n)))
        .flat_map(|p| {
            byte_order_marks_in(&read(&root, &p))
                .into_iter()
                .map(move |line| format!("{p}:{line}"))
        })
        .collect();
    assert!(
        copies.is_empty(),
        "the production code reads the UTF-8 byte order mark only through `ryn_parse::bytes` \
         (`without_utf8_bom`, `after_utf8_bom`, `text_without_boms`): docs/architecture.md, \
         \"One home for each helper\". Private copies: {copies:?}"
    );
}

/// The number of fields of `pub struct NAME { ... }` in `source`, or `None` without it.
/// The spellings of the invisible characters inside a word that `ryn_parse::chars` and
/// `ryn_parse::clean` own (zero width space, word joiner), in lower case.
const INVISIBLE_IN_A_WORD: [&str; 2] = [r"'\u{200b}'", r"'\u{2060}'"];

/// The files outside `ryn-parse` that may name the word joiner: the rule of line breaks of
/// `ryn-text` (a word joiner may neither start nor end a line). `ryn-text` depends on no
/// crate of the workspace (`manifests.rs`), so it cannot use `ryn_parse::chars`, and the
/// rule of line breaks is not a list of the invisible characters of a word.
const LINE_BREAK_RULE: &str = "crates/ryn-text/src/line_break.rs";

/// The invisible characters inside a word have one home: an ablation run of the soft
/// hyphens of Find wrote its own list of them in `ryn-search`. The production code of the
/// crates names them only in `ryn-parse`, and the word joiner also in the rule of line
/// breaks (`LINE_BREAK_RULE`).
#[test]
fn the_invisible_characters_of_a_word_have_one_home() {
    let Some(root) = root() else { return };
    let copies: Vec<String> = tracked_files(&root)
        .into_iter()
        .filter(|p| p.starts_with("crates/") && p.contains("/src/") && p.ends_with(".rs"))
        .filter(|p| !p.starts_with("crates/ryn-parse/") && !is_test_file(p))
        .filter(|p| !NOT_PRODUCTION.iter().any(|n| p.starts_with(n)))
        .flat_map(|p| {
            let allowed: &[&str] = match p.as_str() {
                LINE_BREAK_RULE => &[r"'\u{2060}'"],
                _ => &[],
            };
            read(&root, &p)
                .lines()
                .enumerate()
                .filter(|(_, line)| !line.trim_start().starts_with("//"))
                .filter(|(_, line)| {
                    let line = line.to_lowercase();
                    INVISIBLE_IN_A_WORD
                        .iter()
                        .any(|c| line.contains(c) && !allowed.contains(c))
                })
                .map(|(i, _)| format!("{p}:{}", i + 1))
                .collect::<Vec<_>>()
        })
        .collect();
    assert!(
        copies.is_empty(),
        "the production code knows the invisible characters inside a word only through \
         `ryn_parse::chars::is_invisible_in_word` and `ryn_parse::clean`: docs/architecture.md, \
         \"One home for each helper\". Private copies: {copies:?}"
    );
}

fn fields_of(source: &str, name: &str) -> Option<usize> {
    let start = source.find(&format!("pub struct {name} {{"))?;
    let body = &source[start..];
    let end = body.find("\n}")?;
    Some(
        body[..end]
            .lines()
            .skip(1)
            .map(str::trim_start)
            .filter(|line| !line.starts_with("//") && !line.starts_with('#'))
            .filter(|line| {
                let line = line.strip_prefix("pub(crate) ").unwrap_or(line);
                let line = line.strip_prefix("pub ").unwrap_or(line);
                line.split_once(':').is_some_and(|(name, _)| {
                    !name.is_empty()
                        && name
                            .chars()
                            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_')
                })
            })
            .count(),
    )
}

#[test]
fn the_windows_of_the_ui_hold_one_component_for_each_feature() {
    let Some(root) = root() else { return };
    for (path, name) in [
        ("crates/ryn-ui/src/reader/mod.rs", "ReaderView"),
        ("crates/ryn-ui/src/window/mod.rs", "LibraryWindow"),
    ] {
        let fields = fields_of(&read(&root, path), name);
        assert!(
            fields.is_some_and(|n| n <= 25),
            "`{name}` ({path}) holds one component for each feature, not one field for each \
             value: at most 25 fields (docs/architecture.md, \"View crate rule\"). It has {fields:?}."
        );
    }
}

#[test]
fn the_count_of_fields_reads_only_the_fields() {
    let source = "pub struct A {\n    pub one: u8,\n    // two: u8,\n    #[allow(x)]\n    pub(crate) three: Vec<(u8, u8)>,\n    four:\n        u8,\n}\n";
    assert_eq!(fields_of(source, "A"), Some(3));
    assert_eq!(fields_of(source, "B"), None);
}

/// The files of `crates/ryn-ui/src` that were longer than 2,000 lines when the limit became a
/// check, with their length then. Each one only gets shorter, and a file leaves the list when
/// it is under the limit.
const LONG_UI_FILES: [(&str, usize); 2] = [
    ("crates/ryn-ui/src/edit/sheet.rs", 2155),
    ("crates/ryn-ui/src/input.rs", 2273),
];

#[test]
fn no_source_file_of_the_ui_crate_passes_2000_lines() {
    let Some(root) = root() else { return };
    let mut faults = Vec::new();
    for path in tracked_files(&root) {
        if !path.starts_with("crates/ryn-ui/src/") || !path.ends_with(".rs") {
            continue;
        }
        let lines = read(&root, &path).lines().count();
        let limit = LONG_UI_FILES
            .iter()
            .find(|(p, _)| *p == path)
            .map_or(2000, |(_, n)| *n);
        if lines > limit {
            faults.push(format!("{path}: {lines} lines, limit {limit}"));
        }
    }
    for (path, then) in LONG_UI_FILES {
        let lines = std::fs::read_to_string(root.join(path)).map_or(0, |s| s.lines().count());
        if lines <= 2000 {
            faults.push(format!(
                "{path} is under 2,000 lines ({lines}): remove it from LONG_UI_FILES"
            ));
        } else if lines < then {
            faults.push(format!(
                "{path} has {lines} lines: lower its entry in LONG_UI_FILES from {then}"
            ));
        }
    }
    assert!(
        faults.is_empty(),
        "no source file of crates/ryn-ui/src has more than 2,000 lines: divide a larger file by \
         concern. {faults:?}"
    );
}

/// The production files that called `thread::spawn` when the rule became a check, with the
/// count of their calls then. A count only goes down, and a file leaves the list at zero.
const SPAWNS: [(&str, usize); 7] = [
    ("crates/ryn-app/src/agent.rs", 2),
    ("crates/ryn-app/src/agent_linux.rs", 4),
    ("crates/ryn-app/src/agent_windows.rs", 1),
    ("crates/ryn-headless/src/main.rs", 1),
    ("crates/ryn-speech/src/linux.rs", 1),
    ("crates/ryn-ui/src/library3d/gpu.rs", 2),
    ("crates/ryn-ui/src/library3d/pages.rs", 1),
];

/// The calls of `thread::spawn` in the code lines of `source`, not in a comment.
fn spawns_in(source: &str) -> usize {
    source
        .lines()
        .filter(|line| !line.trim_start().starts_with("//"))
        .map(|line| line.matches("thread::spawn(").count())
        .sum()
}

#[test]
fn a_thread_of_the_production_code_starts_through_the_builder() {
    let Some(root) = root() else { return };
    let mut faults = Vec::new();
    for path in tracked_files(&root) {
        if !path.starts_with("crates/")
            || !path.contains("/src/")
            || !path.ends_with(".rs")
            || is_test_file(&path)
            || NOT_PRODUCTION.iter().any(|n| path.starts_with(n))
        {
            continue;
        }
        let count = spawns_in(&read(&root, &path));
        let then = SPAWNS
            .iter()
            .find(|(p, _)| *p == path)
            .map_or(0, |(_, n)| *n);
        if count > then {
            faults.push(format!("{path}: {count} calls of thread::spawn"));
        } else if count < then {
            faults.push(format!(
                "{path}: lower its count in SPAWNS from {then} to {count}"
            ));
        }
    }
    assert!(
        faults.is_empty(),
        "a thread start of the production code uses `std::thread::Builder`, so that a refused \
         thread gives an error or the work runs on the current thread; `thread::spawn` panics. \
         {faults:?}"
    );
}

#[test]
fn a_spawn_in_a_comment_is_no_call() {
    assert_eq!(
        spawns_in("// std::thread::spawn(f)\nlet h = std::thread::spawn(f);\n"),
        1
    );
}

/// The lines of `source` that are code, not a comment.
fn code_lines(source: &str) -> impl Iterator<Item = (usize, &str)> {
    source
        .lines()
        .enumerate()
        .filter(|(_, line)| !line.trim_start().starts_with("//"))
        .map(|(i, line)| (i + 1, line))
}

/// A file of test code: a test file of `src/` ([`is_test_file`]) or a file under `tests/`,
/// in `crates/` or `tools/`.
fn is_test_code(path: &str) -> bool {
    (path.starts_with("crates/") || path.starts_with("tools/"))
        && path.ends_with(".rs")
        && (is_test_file(path) || path.contains("/tests/"))
}

/// The test files that write a stand-in program without `ryn_test_rules::script`, each with
/// its reason. A stale entry fails the rule.
const OWN_STAND_INS: [(&str, &str); 1] = [(
    "tools/repo-rules/tests/sources.rs",
    "the test of this rule holds a planted old form as text",
)];

/// True if `line` sets a mode with an execute bit in Rust: `from_mode(0o755)`,
/// `set_mode(&mut permissions, 0o700)`.
fn sets_an_execute_bit(line: &str) -> bool {
    ["from_mode(", "set_mode("].iter().any(|call| {
        line.split(call).skip(1).any(|after| {
            after.split_once("0o").is_some_and(|(_, digits)| {
                let digits: String = digits.chars().take_while(|c| c.is_digit(8)).collect();
                u32::from_str_radix(&digits, 8).is_ok_and(|mode| mode & 0o111 != 0)
            })
        })
    })
}

/// The functions of `source`: the line of each `fn` and its code lines up to the next `fn`
/// (the lines before the first `fn` are one more part).
fn functions(source: &str) -> Vec<(usize, String)> {
    let mut out: Vec<(usize, String)> = Vec::new();
    for (number, line) in code_lines(source) {
        let t = line.trim_start();
        let t = t
            .strip_prefix("pub(crate) ")
            .or_else(|| t.strip_prefix("pub "))
            .unwrap_or(t);
        if out.is_empty() || t.starts_with("fn ") {
            out.push((number, String::new()));
        }
        if let Some((_, text)) = out.last_mut() {
            text.push_str(line);
            text.push('\n');
        }
    }
    out
}

/// The first argument of each call `call` in `text`, without `&` and spaces:
/// `fs::write(\n &program, …)` gives `program`.
fn first_arguments(text: &str, call: &str) -> Vec<String> {
    text.split(call)
        .skip(1)
        .map(|after| {
            let first = after.split([',', ')']).next().unwrap_or("");
            first.trim().trim_start_matches('&').trim().to_owned()
        })
        .collect()
}

/// The line of the `fn` with the common old form of a stand-in program in the test code
/// `source`. In one function: a write of a file and an execute bit that the test sets on
/// it (`fs::write(&x, …)` and `set_permissions(&x, …)`), a rewrite of a file that the
/// function read (`read_to_string(&x)`, then `fs::write(&x, …)`) in a file with a script
/// text (`"#!/`), or a copy of a program
/// (`fs::copy` of `CARGO_BIN_EXE_…` or `current_exe()`). The rule does not see the rare
/// forms: `OpenOptions::mode`, `Command::new("chmod")`, a mode in a `const` or on another
/// line than its call, a `#[cfg(test)] fn` in a production file, a helper module, and a
/// script text in another file.
fn own_stand_in(source: &str) -> Option<usize> {
    // A rewrite counts only in a file with a script text: a test rewrites many data files.
    let scripts = code_lines(source).any(|(_, line)| line.contains("\"#!/"));
    functions(source)
        .into_iter()
        .find(|(_, text)| {
            let written = first_arguments(text, "fs::write(");
            let made_executable = text.lines().any(sets_an_execute_bit)
                && first_arguments(text, "set_permissions(")
                    .iter()
                    .any(|path| written.contains(path));
            // A read, then a write of the same path.
            let rewritten = scripts
                && text.split("read_to_string(").skip(1).any(|after| {
                    let read = first_arguments(&format!("({after}"), "(");
                    read.first()
                        .is_some_and(|path| first_arguments(after, "fs::write(").contains(path))
                });
            let copied = text.split("fs::copy(").skip(1).any(|after| {
                let from = after.split(',').next().unwrap_or("");
                from.contains("CARGO_BIN_EXE_") || from.contains("current_exe()")
            });
            made_executable || rewritten || copied
        })
        .map(|(number, _)| number)
}

#[test]
fn a_stand_in_program_of_a_test_comes_from_the_script_home() {
    let Some(root) = root() else { return };
    let found: Vec<(String, usize)> = tracked_files(&root)
        .into_iter()
        .filter(|p| is_test_code(p))
        .filter_map(|p| own_stand_in(&read(&root, &p)).map(|line| (p, line)))
        .collect();
    let copies: Vec<String> = found
        .iter()
        .filter(|(p, _)| !OWN_STAND_INS.iter().any(|(own, _)| own == p))
        .map(|(p, line)| format!("{p}:{line}"))
        .collect();
    assert!(
        copies.is_empty(),
        "a test writes a stand-in program with `ryn_test_rules::script::write`, and copies a \
         program with `ryn_test_rules::script::copy`: a test that writes the file itself and \
         sets its execute bit, rewrites it, or copies it can fail with \"Text file busy\" \
         (docs/architecture.md, \"One home for each helper\"). Use the home in: {copies:?}. A \
         place that is no stand-in program gets an entry with its reason in OWN_STAND_INS."
    );
    let stale: Vec<&str> = OWN_STAND_INS
        .iter()
        .map(|(own, _)| *own)
        .filter(|own| !found.iter().any(|(p, _)| p == own))
        .collect();
    assert!(
        stale.is_empty(),
        "OWN_STAND_INS names files without their own stand-in: {stale:?}"
    );
}

#[test]
fn the_old_form_of_a_stand_in_program_fails_and_the_home_passes() {
    let old = "fn stand_in(dir: &Path) {\n    let program = dir.join(\"dc-lease\");\n    \
               std::fs::write(&program, \"#!/bin/sh\\nexit 0\\n\").unwrap();\n    \
               std::fs::set_permissions(&program, std::fs::Permissions::from_mode(0o755)).unwrap();\n}\n";
    assert_eq!(own_stand_in(old), Some(1));
    let other_form = "fn executable(path: &Path, text: &str) {\n    std::fs::write(\n        path,\n        \
                      text,\n    )\n    .unwrap();\n    let mut p = std::fs::metadata(path).unwrap().permissions();\n    \
                      std::os::unix::fs::PermissionsExt::set_mode(&mut p, 0o700);\n    \
                      std::fs::set_permissions(path, p).unwrap();\n}\n";
    assert_eq!(own_stand_in(other_form), Some(1));
    // The old texts of tools/linux-driver/src/strangers_tests.rs (a rewrite of a stand-in)
    // and of tools/land-tool/tests/cli.rs (a copy of a program).
    let rewrite = "fn stand_in() {\n    ryn_test_rules::script::write(&program, \"#!/bin/sh\\n\");\n}\n\
                   fn a_claim() {\n    let script = std::fs::read_to_string(&program).unwrap();\n    \
                   std::fs::write(&program, claim_closed).unwrap();\n}\n";
    assert_eq!(own_stand_in(rewrite), Some(4));
    // The rewrite of a data file, in a file without a script text.
    let data = "fn a_claim() {\n    let text = std::fs::read_to_string(&settings).unwrap();\n    \
                std::fs::write(&settings, text).unwrap();\n}\n";
    assert_eq!(own_stand_in(data), None);
    // A write of a script, then a read of it to check it, is no rewrite.
    let check = "fn keeps_a_hook() {\n    std::fs::write(&hook, \"#!/bin/sh\\nexit 0\\n\").unwrap();\n    \
                 assert_eq!(std::fs::read_to_string(&hook).unwrap(), \"x\");\n}\n";
    assert_eq!(own_stand_in(check), None);
    let copy = "fn the_turn() {\n    std::fs::copy(env!(\"CARGO_BIN_EXE_ryn-land\"), &copy).unwrap();\n}\n";
    assert_eq!(own_stand_in(copy), Some(1));
    let own_binary =
        "fn no_tree() {\n    std::fs::copy(std::env::current_exe().unwrap(), &exe).unwrap();\n}\n";
    assert_eq!(own_stand_in(own_binary), Some(1));
    let home = "fn stand_in() {\n    ryn_test_rules::script::write(&program, \"#!/bin/sh\\nexit 0\\n\");\n    \
                ryn_test_rules::script::copy(&std::env::current_exe().unwrap(), &exe);\n}\n";
    assert_eq!(own_stand_in(home), None);
    // A fault test that restores a folder to 755, beside a script in another function.
    let fault = "fn script() {\n    ryn_test_rules::script::write(&p, \"#!/bin/sh\\n\");\n}\n\
                 fn fault() {\n    std::fs::write(&file, \"x\").unwrap();\n    \
                 std::fs::set_permissions(&dir, std::fs::Permissions::from_mode(0o755)).unwrap();\n}\n";
    assert_eq!(own_stand_in(fault), None);
    // A copy of a data file is no copy of a program.
    assert_eq!(
        own_stand_in("fn f() {\n    std::fs::copy(&book, &to).unwrap();\n}\n"),
        None
    );
    // A mode without an execute bit is no stand-in.
    assert!(!sets_an_execute_bit(
        "set_permissions(&f, Permissions::from_mode(0o644))"
    ));
    assert!(!is_test_code("crates/ryn-api/src/lib.rs"));
    assert!(is_test_code("tools/land-tool/tests/cli.rs"));
}

#[test]
fn each_tls_config_names_its_provider() {
    let Some(root) = root() else { return };
    let mut faults = Vec::new();
    for path in tracked_files(&root) {
        if !path.starts_with("crates/") || !path.ends_with(".rs") {
            continue;
        }
        let source = read(&root, &path);
        for (n, line) in code_lines(&source) {
            if [
                "install_default(",
                "ClientConfig::builder()",
                "ServerConfig::builder()",
            ]
            .iter()
            .any(|call| line.contains(call))
            {
                faults.push(format!("{path}:{n}"));
            }
        }
    }
    assert!(
        faults.is_empty(),
        "rustls has two providers in this build, so a config without its provider panics at run \
         time: build each config with `builder_with_provider` (crates/ryn-protocol/src/tls.rs), \
         and never call `install_default` (docs/engine/server.md, \"Two providers in one build\"): \
         {faults:?}"
    );
}

/// The name of the crate of a folder of `crates/` or of its fuzz crate in `fuzz/`, as a path
/// of Rust (`ryn_formats`).
fn crate_of(path: &str) -> Option<String> {
    let rest = path
        .strip_prefix("crates/")
        .or_else(|| path.strip_prefix("fuzz/"))?;
    let folder = rest.split('/').next()?;
    Some(folder.replace('-', "_"))
}

/// The crates whose `fuzz_api` the code lines of `source` name (`ryn_formats::fuzz_api`).
fn fuzz_apis_named(source: &str) -> Vec<String> {
    let mut named = Vec::new();
    for (_, line) in code_lines(source) {
        for (at, _) in line.match_indices("::fuzz_api") {
            let before = &line[..at];
            let start = before
                .rfind(|c: char| !(c.is_ascii_alphanumeric() || c == '_'))
                .map_or(0, |i| i + 1);
            named.push(before[start..].to_owned());
        }
    }
    named
}

#[test]
fn the_fuzz_api_of_a_crate_serves_only_its_own_fuzz_targets_and_tests() {
    let Some(root) = root() else { return };
    let mut faults = Vec::new();
    for path in tracked_files(&root) {
        if !path.ends_with(".rs") || !(path.starts_with("crates/") || path.starts_with("fuzz/")) {
            continue;
        }
        let source = read(&root, &path);
        if !source.contains("fuzz_api") {
            continue;
        }
        let own = crate_of(&path);
        let in_fuzz_or_tests = path.starts_with("fuzz/") || path.contains("/tests/");
        for named in fuzz_apis_named(&source) {
            let ours = Some(&named) == own.as_ref() || named == "crate";
            if !(ours && in_fuzz_or_tests) {
                faults.push(format!("{path} uses {named}::fuzz_api"));
            }
        }
        if path.ends_with("/src/lib.rs") {
            let start = source.find("// fuzz_api start");
            let module = source.find("pub mod fuzz_api");
            let end = source.find("// fuzz_api end");
            let between =
                matches!((start, module, end), (Some(s), Some(m), Some(e)) if s < m && m < e);
            if module.is_some() && !between {
                faults.push(format!(
                    "{path}: `pub mod fuzz_api` stands between `// fuzz_api start` and \
                     `// fuzz_api end`"
                ));
            }
        }
    }
    assert!(
        faults.is_empty(),
        "`fuzz_api` is no API: only the fuzz targets and the tests of its own crate use it \
         (docs/fuzzing.md): {faults:?}"
    );
}

#[test]
fn a_named_fuzz_api_gives_its_crate() {
    assert_eq!(
        fuzz_apis_named(
            "use ryn_formats::fuzz_api::x;\n// ryn_store::fuzz_api\nlet _ = ryn_sync::fuzz_api::y();"
        ),
        ["ryn_formats", "ryn_sync"]
    );
}

#[test]
fn each_shadow_comes_from_the_theme() {
    let Some(root) = root() else { return };
    let faults: Vec<String> = tracked_files(&root)
        .into_iter()
        .filter(|p| {
            p.starts_with("crates/")
                && p.ends_with(".rs")
                && !p.starts_with("crates/ryn-ui/src/theme/")
        })
        .filter(|p| code_lines(&read(&root, p)).any(|(_, line)| line.contains("BoxShadow {")))
        .collect();
    assert!(
        faults.is_empty(),
        "make every shadow with `theme::shadows`, not with a `BoxShadow` of its own \
         (docs/ui/gpui.md): {faults:?}"
    );
}

/// The path prompts of `ryn-ui`: each gives a start folder. A prompt without one is
/// `directory: None`.
#[test]
fn each_path_prompt_has_a_start_folder() {
    let Some(root) = root() else { return };
    let mut faults = Vec::new();
    for path in tracked_files(&root) {
        if !path.starts_with("crates/ryn-ui/src/") || !path.ends_with(".rs") || is_test_file(&path)
        {
            continue;
        }
        let count = code_lines(&read(&root, &path))
            .filter(|(_, line)| line.trim() == "directory: None,")
            .count();
        if count > 0 {
            faults.push(format!("{path}: {count} prompts without a start folder"));
        }
    }
    assert!(
        faults.is_empty(),
        "on Linux the file chooser of the portal opens in the start folder of the prompt: give \
         every path prompt a sensible start folder (`start_folder`, docs/ui/accessibility.md, \
         \"The robots\"): {faults:?}"
    );
}

/// The calls of `.truncate()` and `text_ellipsis` in `ryn-ui`, and their count in each file.
/// The count only goes down: a new text that can be too long uses `fit::fit_text`
/// (docs/ui/gpui.md, "Truncation").
const TRUNCATIONS: [(&str, usize); 14] = [
    ("crates/ryn-ui/src/edit/sheet.rs", 3),
    ("crates/ryn-ui/src/health/screen.rs", 1),
    ("crates/ryn-ui/src/import/file_drop.rs", 1),
    ("crates/ryn-ui/src/import/sheet.rs", 3),
    ("crates/ryn-ui/src/library/grid.rs", 1),
    ("crates/ryn-ui/src/library/search.rs", 2),
    ("crates/ryn-ui/src/many/sheet.rs", 4),
    ("crates/ryn-ui/src/reader/find.rs", 1),
    ("crates/ryn-ui/src/reader/listen.rs", 1),
    ("crates/ryn-ui/src/reader/paint.rs", 1),
    ("crates/ryn-ui/src/sync/review.rs", 1),
    ("crates/ryn-ui/src/ui/menu.rs", 3),
    ("crates/ryn-ui/src/ui/mod.rs", 1),
    ("crates/ryn-ui/src/window/sidebar.rs", 1),
];

/// The calls of `.truncate()` and `text_ellipsis` in the code lines of `source`.
fn truncations_in(source: &str) -> usize {
    code_lines(source)
        .map(|(_, line)| {
            line.matches(".truncate()").count() + line.matches("text_ellipsis").count()
        })
        .sum()
}

#[test]
fn a_long_text_of_the_ui_fits_with_fit_text() {
    let Some(root) = root() else { return };
    let mut faults = Vec::new();
    for path in tracked_files(&root) {
        if !path.starts_with("crates/ryn-ui/src/") || !path.ends_with(".rs") || is_test_file(&path)
        {
            continue;
        }
        let count = truncations_in(&read(&root, &path));
        let then = TRUNCATIONS
            .iter()
            .find(|(p, _)| *p == path)
            .map_or(0, |(_, n)| *n);
        if count > then {
            faults.push(format!("{path}: {count} truncations"));
        } else if count < then {
            faults.push(format!(
                "{path}: lower its count in TRUNCATIONS from {then} to {count}"
            ));
        }
    }
    assert!(
        faults.is_empty(),
        "`.truncate()` and `text_ellipsis` keep the width of the first layout, so a long text is \
         clipped without \"…\" in a flex layout: use `fit::fit_text(text, lines)` in a `min_w_0` \
         box (docs/ui/gpui.md, \"Truncation\"): {faults:?}"
    );
}

/// The names that the code of `source` joins to the app folder (`app_support.join("fonts")`).
fn app_folder_names(source: &str) -> Vec<String> {
    let mut names = Vec::new();
    for (_, line) in code_lines(source) {
        for (at, _) in line.match_indices("app_support.join(\"") {
            let rest = &line[at + "app_support.join(\"".len()..];
            if let Some(end) = rest.find('"') {
                names.push(rest[..end].to_owned());
            }
        }
    }
    names
}

#[test]
fn the_names_in_the_app_folder_differ_without_their_case() {
    let Some(root) = root() else { return };
    let mut seen = std::collections::BTreeMap::<String, std::collections::BTreeSet<String>>::new();
    for path in tracked_files(&root) {
        if !path.starts_with("crates/") || !path.ends_with(".rs") || is_test_file(&path) {
            continue;
        }
        for name in app_folder_names(&read(&root, &path)) {
            seen.entry(name.to_lowercase()).or_default().insert(name);
        }
    }
    let clashes: Vec<_> = seen.values().filter(|names| names.len() > 1).collect();
    assert!(
        clashes.is_empty(),
        "the disk of a Mac ignores case, so two names of the app folder that differ only in \
         their case are one folder (`Fonts/` is the folder `fonts/` of the added fonts; \
         docs/storage.md): {clashes:?}"
    );
}

#[test]
fn the_names_of_the_app_folder_come_from_the_joins() {
    assert_eq!(
        app_folder_names("let a = p.app_support.join(\"fonts\");\n// app_support.join(\"x\")\n"),
        ["fonts"]
    );
}

/// The `Option` fields of the serde structs of `ryn-api` without
/// `#[serde(default, skip_serializing_if = "Option::is_none")]`, and their count in each file.
/// The count only goes down: a new field of reply data has both, so that an older peer keeps
/// working (docs/engine/backend-calls.md).
const OPTION_FIELDS_WITHOUT_DEFAULT: [(&str, usize); 31] = [
    ("crates/ryn-api/src/annotation.rs", 10),
    ("crates/ryn-api/src/appearance.rs", 7),
    ("crates/ryn-api/src/book.rs", 25),
    ("crates/ryn-api/src/book_accessibility.rs", 6),
    ("crates/ryn-api/src/book_files.rs", 1),
    ("crates/ryn-api/src/comic.rs", 2),
    ("crates/ryn-api/src/covers.rs", 3),
    ("crates/ryn-api/src/details.rs", 18),
    ("crates/ryn-api/src/device_sync.rs", 5),
    ("crates/ryn-api/src/devices.rs", 22),
    ("crates/ryn-api/src/dict.rs", 15),
    ("crates/ryn-api/src/health.rs", 3),
    ("crates/ryn-api/src/jobs.rs", 4),
    ("crates/ryn-api/src/library.rs", 5),
    ("crates/ryn-api/src/library3d.rs", 14),
    ("crates/ryn-api/src/listen.rs", 7),
    ("crates/ryn-api/src/many.rs", 9),
    ("crates/ryn-api/src/omnibus.rs", 2),
    ("crates/ryn-api/src/opds.rs", 3),
    ("crates/ryn-api/src/query.rs", 6),
    ("crates/ryn-api/src/reader.rs", 5),
    ("crates/ryn-api/src/reader_settings.rs", 1),
    ("crates/ryn-api/src/reading_time.rs", 2),
    ("crates/ryn-api/src/render.rs", 9),
    ("crates/ryn-api/src/series.rs", 5),
    ("crates/ryn-api/src/server.rs", 8),
    ("crates/ryn-api/src/services.rs", 11),
    ("crates/ryn-api/src/stats.rs", 10),
    ("crates/ryn-api/src/update.rs", 1),
    ("crates/ryn-api/src/voice.rs", 3),
    ("crates/ryn-api/src/words.rs", 4),
];

/// The `Option` fields of the structs that derive `Deserialize` in `source` that lack a
/// `default` and a `skip_serializing_if` in their attributes.
fn option_fields_without_default(source: &str) -> usize {
    let (mut count, mut inside, mut serde) = (0, false, false);
    let (mut pending, mut attributes) = (String::new(), String::new());
    for line in source.lines().map(str::trim) {
        let attribute = line.starts_with("#[") || line.starts_with("///");
        if !inside {
            let opens = (line.starts_with("pub struct ") || line.starts_with("pub(crate) struct "))
                && line.ends_with('{');
            if attribute {
                pending.push_str(line);
            } else if opens {
                inside = true;
                serde = pending.contains("Deserialize");
                pending.clear();
                attributes.clear();
            } else {
                pending.clear();
            }
            continue;
        }
        if line == "}" {
            inside = false;
        } else if attribute {
            attributes.push_str(line);
        } else {
            let option = line.starts_with("pub ") && line.contains(": Option<");
            if serde
                && option
                && !(attributes.contains("default") && attributes.contains("skip_serializing_if"))
            {
                count += 1;
            }
            attributes.clear();
        }
    }
    count
}

#[test]
fn a_new_option_field_of_the_api_keeps_older_peers_working() {
    let Some(root) = root() else { return };
    let mut faults = Vec::new();
    for path in tracked_files(&root) {
        if !path.starts_with("crates/ryn-api/src/") || !path.ends_with(".rs") || is_test_file(&path)
        {
            continue;
        }
        let count = option_fields_without_default(&read(&root, &path));
        let then = OPTION_FIELDS_WITHOUT_DEFAULT
            .iter()
            .find(|(p, _)| *p == path)
            .map_or(0, |(_, n)| *n);
        if count > then {
            faults.push(format!(
                "{path}: {count} Option fields without the defaults"
            ));
        } else if count < then {
            faults.push(format!(
                "{path}: lower its count in OPTION_FIELDS_WITHOUT_DEFAULT from {then} to {count}"
            ));
        }
    }
    assert!(
        faults.is_empty(),
        "a new Option field of reply data has #[serde(default, skip_serializing_if = \
         \"Option::is_none\")], so that an older peer keeps working (docs/engine/backend-calls.md): \
         {faults:?}"
    );
}

#[test]
fn an_option_field_counts_only_in_a_serde_struct_and_without_its_defaults() {
    let source = "#[derive(Serialize, Deserialize)]\npub struct A {\n    pub a: Option<u8>,\n    #[serde(default, skip_serializing_if = \"Option::is_none\")]\n    pub b: Option<u8>,\n}\npub struct B {\n    pub c: Option<u8>,\n}\n";
    assert_eq!(option_fields_without_default(source), 1);
}

/// The direct opens of files in the device crates (`File::open`, `fs::read`), and their count
/// in each file: files that the app wrote itself, or a source that is no file of a device.
/// The count only goes down: a file of a device opens through `ryn_api::fs_open`, which
/// follows no symbolic link and waits for no writer (docs/security.md).
const DIRECT_DEVICE_OPENS: [(&str, usize); 5] = [
    ("crates/ryn-device/src/journal.rs", 2),
    ("crates/ryn-kindle/src/header.rs", 1),
    ("crates/ryn-kobo/src/kepubify.rs", 1),
    ("crates/ryn-kobo/src/lib.rs", 2),
    // The restore reads a backup on the Mac, which the app wrote itself.
    ("crates/ryn-kobo/src/write.rs", 1),
];

fn direct_opens_in(source: &str) -> usize {
    code_lines(source)
        .map(|(_, line)| {
            ["File::open(", "fs::read(", "fs::read_to_string("]
                .iter()
                .map(|call| line.matches(call).count())
                .sum::<usize>()
        })
        .sum()
}

#[test]
fn a_file_of_a_device_opens_through_fs_open() {
    let Some(root) = root() else { return };
    let mut faults = Vec::new();
    for path in tracked_files(&root) {
        let device = [
            "crates/ryn-kobo/src/",
            "crates/ryn-kindle/src/",
            "crates/ryn-device/src/",
        ]
        .iter()
        .any(|p| path.starts_with(p));
        if !device || !path.ends_with(".rs") || is_test_file(&path) {
            continue;
        }
        let count = direct_opens_in(&read(&root, &path));
        let then = DIRECT_DEVICE_OPENS
            .iter()
            .find(|(p, _)| *p == path)
            .map_or(0, |(_, n)| *n);
        if count > then {
            faults.push(format!("{path}: {count} direct opens"));
        } else if count < then {
            faults.push(format!(
                "{path}: lower its count in DIRECT_DEVICE_OPENS from {then} to {count}"
            ));
        }
    }
    assert!(
        faults.is_empty(),
        "a file that the app reads from a device opens through ryn_api::fs_open: it must be a \
         regular file, and the open follows no symbolic link and waits for no writer \
         (docs/security.md): {faults:?}"
    );
}

/// The case changes (`.to_lowercase()`, `.to_uppercase()`) of `ryn-ui` and `ryn-view`, and
/// their count in each file. Most change the case of data: a key, an extension, a name to
/// sort or to find. The count only goes down: the code does not change the case of a message,
/// because another language writes its nouns with other capitals (docs/ui/text.md).
const CASE_CHANGES: [(&str, usize); 16] = [
    ("crates/ryn-ui/src/book/default_app.rs", 2),
    ("crates/ryn-ui/src/keys.rs", 1),
    ("crates/ryn-ui/src/settings/reading_services.rs", 1),
    ("crates/ryn-ui/src/sync/screen.rs", 1),
    ("crates/ryn-ui/src/theme/mod.rs", 1),
    ("crates/ryn-view/src/edit/mod.rs", 1),
    ("crates/ryn-view/src/format.rs", 1),
    ("crates/ryn-view/src/library/state.rs", 8),
    ("crates/ryn-view/src/many/mod.rs", 3),
    ("crates/ryn-view/src/omnibus/mod.rs", 2),
    ("crates/ryn-view/src/reader/contents.rs", 2),
    ("crates/ryn-view/src/reader/layout.rs", 4),
    ("crates/ryn-view/src/reader/source.rs", 2),
    ("crates/ryn-view/src/settings/devices.rs", 1),
    ("crates/ryn-view/src/settings/fonts.rs", 1),
    ("crates/ryn-view/src/sync/mod.rs", 1),
];

fn case_changes_in(source: &str) -> usize {
    code_lines(source)
        .map(|(_, line)| {
            line.matches(".to_lowercase()").count() + line.matches(".to_uppercase()").count()
        })
        .sum()
}

#[test]
fn the_code_of_the_ui_changes_the_case_of_no_message() {
    let Some(root) = root() else { return };
    let mut faults = Vec::new();
    for path in tracked_files(&root) {
        let ui = ["crates/ryn-ui/src/", "crates/ryn-view/src/"]
            .iter()
            .any(|p| path.starts_with(p));
        if !ui || !path.ends_with(".rs") || is_test_file(&path) {
            continue;
        }
        let count = case_changes_in(&read(&root, &path));
        let then = CASE_CHANGES
            .iter()
            .find(|(p, _)| *p == path)
            .map_or(0, |(_, n)| *n);
        if count > then {
            faults.push(format!("{path}: {count} case changes"));
        } else if count < then {
            faults.push(format!(
                "{path}: lower its count in CASE_CHANGES from {then} to {count}"
            ));
        }
    }
    assert!(
        faults.is_empty(),
        "the code of the UI does not change the case of a message: another language writes \
         its nouns with other capitals, so a selector on an id chooses the form (docs/ui/text.md). \
         A case change of data (a key, an extension, a name to sort or to find) gets its entry \
         in CASE_CHANGES: {faults:?}"
    );
}

#[test]
fn only_the_run_of_the_app_turns_on_the_native_input_of_the_3d_library() {
    let Some(root) = root() else { return };
    let mut callers = Vec::new();
    for path in tracked_files(&root) {
        if !path.starts_with("crates/") || !path.ends_with(".rs") {
            continue;
        }
        for (n, line) in code_lines(&read(&root, &path)) {
            if line.contains("native::enable()") {
                callers.push(format!("{path}:{n}"));
            }
        }
    }
    let lib = read(&root, "crates/ryn-ui/src/lib.rs");
    let run = lib
        .split("\npub fn run(")
        .nth(1)
        .and_then(|rest| rest.split("\n}\n").next())
        .unwrap_or("");
    assert!(
        callers.len() == 1
            && callers[0].starts_with("crates/ryn-ui/src/lib.rs:")
            && run.contains("library3d::native::enable();"),
        "only ryn_ui::run turns on the native input of the 3D library (the pointer lock and \
         the mouse), so that no test takes the pointer of the user (docs/library/3d.md). \
         Calls: {callers:?}"
    );
}

#[test]
fn each_package_carries_the_same_licences_of_the_fonts_and_the_credits_name_noto() {
    let Some(root) = root() else { return };
    let make_app = read(&root, "tools/make-app");
    let mac: std::collections::BTreeSet<String> = make_app
        .lines()
        .find_map(|l| l.strip_prefix("font_licences=("))
        .unwrap_or("")
        .trim_end_matches(')')
        .split_whitespace()
        .map(|l| format!("{l}.txt"))
        .collect();
    let stage = read(&root, "tools/make-windows-packages/src/stage.rs");
    let windows: std::collections::BTreeSet<String> = stage
        .split("pub const FONT_LICENCES")
        .nth(1)
        .and_then(|rest| rest.split("];").next())
        .unwrap_or("")
        .split('"')
        .skip(1)
        .step_by(2)
        .map(str::to_owned)
        .collect();
    assert!(
        !mac.is_empty() && mac == windows,
        "the Windows package (FONT_LICENCES of tools/make-windows-packages/src/stage.rs) \
         carries the licences of the fonts that tools/make-app carries \
         (docs/ui/design-assets.md): macOS {mac:?}, Windows {windows:?}"
    );
    let credit = read(&root, "locales/en/about.ftl");
    let credit = credit
        .lines()
        .find(|l| l.starts_with("about-credit"))
        .unwrap_or("");
    let thanks = read(&root, "site/templates/acknowledgements.html");
    assert!(
        credit.contains("Noto") && thanks.contains("Noto"),
        "the credit of About Readwyn (about-credit) and the acknowledgements of the site \
         name Noto, whose fonts the app carries (docs/ui/design-assets.md)"
    );
}

#[test]
fn a_test_beside_the_glob_of_gpui_names_the_test_of_rust() {
    let Some(root) = root() else { return };
    let mut faults = Vec::new();
    for path in tracked_files(&root) {
        if !path.ends_with(".rs")
            || path.starts_with("vendor/")
            || path.starts_with("tools/repo-rules/")
        {
            continue;
        }
        let source = read(&root, &path);
        if !source.contains("use gpui::*;") {
            continue;
        }
        for (n, line) in code_lines(&source) {
            if line.trim() == "#[test]" {
                faults.push(format!("{path}:{n}"));
            }
        }
    }
    assert!(
        faults.is_empty(),
        "beside `use gpui::*`, the plain #[test] is the test macro of gpui: write \
         #[core::prelude::v1::test] (docs/ui/gpui.md): {faults:?}"
    );
}

/// The numbers of a shader or of Rust: each literal with a digit and a full stop.
fn number_literals(code: &str) -> std::collections::BTreeSet<String> {
    code.split(|c: char| !(c.is_ascii_digit() || c == '.'))
        .filter(|w| w.contains('.') && w.starts_with(|c: char| c.is_ascii_digit()))
        .map(|w| {
            let w = w.trim_end_matches('.');
            let w = w.trim_end_matches('0');
            w.trim_end_matches('.').to_owned()
        })
        .collect()
}

/// The text from `start` to the first line that is only `end`.
fn block<'a>(text: &'a str, start: &str, end: &str) -> &'a str {
    let Some(from) = text.find(start) else {
        return "";
    };
    let rest = &text[from..];
    let to = rest.find(&format!("\n{end}\n")).unwrap_or(rest.len());
    &rest[..to]
}

/// The scalar constants of the Metal shaders or of the WGSL shaders, by name.
fn shader_constants(
    root: &Path,
    wgsl: bool,
) -> std::collections::BTreeMap<String, Vec<(String, f64)>> {
    let mut all = std::collections::BTreeMap::<String, Vec<(String, f64)>>::new();
    for path in tracked_files(root) {
        let Some(name) = path.strip_prefix("crates/ryn-render3d/shaders/") else {
            continue;
        };
        if wgsl != name.starts_with("wgsl/") || name.ends_with(".md") {
            continue;
        }
        for line in read(root, &path).lines() {
            let line = line.trim();
            let words: Vec<&str> = line
                .trim_end_matches(';')
                .split(|c: char| c.is_whitespace() || c == '=' || c == ':')
                .filter(|w| !w.is_empty())
                .collect();
            let starts = if wgsl {
                line.starts_with("const ")
            } else {
                ["constant ", "constexpr ", "static constant ", "#define "]
                    .iter()
                    .any(|s| line.starts_with(s))
            };
            let Some(constant) = words.iter().position(|w| {
                w.len() > 1
                    && w.chars()
                        .all(|c| c.is_ascii_uppercase() || c.is_ascii_digit() || c == '_')
            }) else {
                continue;
            };
            let Some(value) = words.last().map(|v| v.trim_end_matches(['u', 'f', 'h'])) else {
                continue;
            };
            if let (true, Ok(value)) = (starts, value.parse::<f64>()) {
                all.entry(words[constant].to_owned())
                    .or_default()
                    .push((name.to_owned(), value));
            }
        }
    }
    all
}

#[test]
fn the_shaders_of_metal_and_of_wgsl_agree_on_their_numbers() {
    let Some(root) = root() else { return };
    let metal = shader_constants(&root, false);
    let wgsl = shader_constants(&root, true);
    let mut faults = Vec::new();
    let mut shared = 0;
    for (name, here) in &metal {
        let Some(there) = wgsl.get(name) else {
            continue;
        };
        shared += 1;
        let values = |list: &Vec<(String, f64)>| {
            let mut v: Vec<String> = list.iter().map(|(_, n)| n.to_string()).collect();
            v.sort();
            v.dedup();
            v
        };
        if values(here) != values(there) {
            faults.push(format!("{name}: Metal {here:?}, WGSL {there:?}"));
        }
    }
    assert!(
        shared >= 20,
        "the scan finds {shared} constants in both languages"
    );
    let rust = read(&root, "crates/ryn-render3d/src/book_mesh.rs");
    let mut of = number_literals(block(&rust, "pub fn of(style: u32", "    }"));
    of.remove("1000");
    let scene_metal = read(&root, "crates/ryn-render3d/shaders/scene.metal");
    let scene_wgsl = read(&root, "crates/ryn-render3d/shaders/wgsl/scene.wgsl");
    let in_metal = number_literals(block(&scene_metal, "inline float4 book_shape(", "}"));
    let in_wgsl = number_literals(block(&scene_wgsl, "fn book_shape(", "}"));
    if of.len() < 10 || of != in_metal || of != in_wgsl {
        faults.push(format!(
            "book_shape: BookShape::of {of:?}, Metal {in_metal:?}, WGSL {in_wgsl:?}"
        ));
    }
    assert!(
        faults.is_empty(),
        "the Metal shaders and their WGSL copies give each named constant one value, and \
         book_shape of scene.metal and scene.wgsl takes the numbers of BookShape::of \
         (docs/engine/render3d.md, \"The book mesh\" and \"Linux\"): {faults:?}"
    );
}

/// The speech checks that move with a run of at least four Tab or Shift+Tab presses in one
/// step. On 2026-12-05, 64 of the 86 checks that failed reached another control after a new
/// Tab stop. A new check moves with a seek step (`docs/platforms/vm-linux.md`, "How to write a
/// check"), so this count only goes down: lower it when a check changes to a seek step.
const COUNTED_TAB_PATHS: usize = 185;

/// The longest run of Tab or Shift+Tab presses in the keys of one step.
fn longest_tab_run(keys: &[serde_json::Value]) -> usize {
    let (mut longest, mut run) = (0, 0);
    for key in keys {
        run = if matches!(key.as_str(), Some("Tab" | "shift+Tab")) {
            run + 1
        } else {
            0
        };
        longest = longest.max(run);
    }
    longest
}

#[test]
fn a_new_speech_check_seeks_its_control() {
    let Some(root) = root() else { return };
    let checks: serde_json::Value =
        serde_json::from_str(&read(&root, "tools/linux-driver/speech/checks.json"))
            .unwrap_or_default();
    let counted = checks
        .as_array()
        .map(|all| {
            all.iter()
                .filter(|check| {
                    check["steps"].as_array().is_some_and(|steps| {
                        steps.iter().any(|step| {
                            step["key"]
                                .as_array()
                                .is_some_and(|keys| longest_tab_run(keys) >= 4)
                        })
                    })
                })
                .count()
        })
        .unwrap_or_default();
    assert!(
        counted <= COUNTED_TAB_PATHS,
        "{counted} speech checks move with four or more Tab presses in a row, more than \
         {COUNTED_TAB_PATHS}: a new Tab stop of the app breaks such a path. Reach the control \
         with a seek step ({{\"seek\": \"Tab\", \"to\": \"<its name>\"}}, docs/platforms/vm-linux.md, \
         \"How to write a check\")."
    );
    assert!(
        counted >= COUNTED_TAB_PATHS,
        "only {counted} speech checks move with four or more Tab presses in a row: lower \
         COUNTED_TAB_PATHS to {counted}, so that the count does not grow again."
    );
}

/// The Rust files under `folder` that are not test files (`<stem>_tests.rs`, `tests.rs`).
fn source_files(root: &Path, folder: &str) -> Vec<String> {
    tracked_files(root)
        .into_iter()
        .filter(|p| p.starts_with(folder) && p.ends_with(".rs") && !is_test_file(p))
        .collect()
}

/// The code lines of `source` outside its tests: not a comment, and not in an item under
/// `#[cfg(test)]` (a function, or a module with a body).
fn code_outside_tests(source: &str) -> Vec<(usize, &str)> {
    let mut lines = Vec::new();
    // In a test item: the depth of its braces, once its body opened.
    let mut in_test: Option<Option<usize>> = None;
    for (n, line) in code_lines(source) {
        if line.trim_start().starts_with("#[cfg(test)]") {
            in_test = Some(None);
            continue;
        }
        let Some(depth) = in_test else {
            lines.push((n, line));
            continue;
        };
        let opens = line.matches('{').count();
        let closes = line.matches('}').count();
        let depth = match depth {
            None if opens == 0 && line.trim_end().ends_with(';') => {
                in_test = None;
                continue;
            }
            None if opens == 0 => None,
            None => Some(opens.saturating_sub(closes)),
            Some(d) => Some((d + opens).saturating_sub(closes)),
        };
        in_test = if depth == Some(0) { None } else { Some(depth) };
    }
    lines
}

#[test]
fn a_test_item_is_no_code_outside_tests() {
    let source = "fn a() {}\n#[cfg(test)]\nfn b() {\n    if x {\n    }\n}\n#[cfg(test)]\n\
                  #[path = \"c_tests.rs\"]\nmod c;\n// d\nfn e() {}\n";
    let kept: Vec<usize> = code_outside_tests(source).iter().map(|(n, _)| *n).collect();
    assert_eq!(kept, vec![1, 11]);
}

#[test]
fn the_maths_crate_has_no_ui_and_no_io() {
    let Some(root) = root() else { return };
    const NO_DEPENDENCY: [&str; 3] = ["gpui", "ryn-ui", "ryn-view"];
    const NO_IO: [&str; 4] = ["std::fs", "std::net", "std::process", "std::io"];
    let mut faults = Vec::new();
    let manifest = toml_of(&root, "crates/ryn-math/Cargo.toml");
    for (kind, table) in dependency_tables(&manifest) {
        for name in NO_DEPENDENCY.iter().filter(|n| table.contains_key(**n)) {
            faults.push(format!("crates/ryn-math/Cargo.toml [{kind}] {name}"));
        }
    }
    for path in source_files(&root, "crates/ryn-math/src/") {
        let source = read(&root, &path);
        for (n, line) in code_outside_tests(&source) {
            let grouped = line.trim_start().starts_with("use std::{")
                && ["fs", "net", "process", "io"].iter().any(|m| {
                    line.split(|c: char| !c.is_ascii_alphanumeric() && c != '_')
                        .any(|w| w == *m)
                });
            if grouped || NO_IO.iter().any(|m| line.contains(m)) {
                faults.push(format!("{path}:{n}"));
            }
        }
    }
    assert!(
        faults.is_empty(),
        "ryn-math has no UI and no I/O (docs/engine/maths.md): the caller gives it the MathML and the \
         measures of the font (`MathMeasure`), and it gives the tree, the words, the parts, and \
         the layout of the drawing. It depends on none of {NO_DEPENDENCY:?} and uses none of \
         {NO_IO:?}: give it the text or the measures as arguments. Found: {faults:?}"
    );
}

#[test]
fn no_buffer_of_the_gpu_is_made_with_its_contents() {
    let Some(root) = root() else { return };
    let mut faults = Vec::new();
    for path in tracked_files(&root) {
        if !path.starts_with("crates/") || !path.contains("/src/") || !path.ends_with(".rs") {
            continue;
        }
        for (n, line) in code_lines(&read(&root, &path)) {
            if line.contains("create_buffer_init(") {
                faults.push(format!("{path}:{n}"));
            }
        }
    }
    assert!(
        faults.is_empty(),
        "no code makes a buffer with `create_buffer_init`: it maps the new buffer, and if the GPU \
         could not make the buffer (\"Not enough memory left\"), the map panics in wgpu \
         (docs/engine/render3d.md, \"Windows\"). Make the buffer with `create_buffer`, and write it \
         through the queue (`queue.write_buffer`): {faults:?}"
    );
}

/// The calls of the function `name` in the code lines of `code` (`//` comments).
fn calls_of(code: &str, name: &str) -> usize {
    let call = format!("{name}(");
    code.lines()
        .filter(|line| !line.trim_start().starts_with("//"))
        .map(|line| {
            line.match_indices(&call)
                .filter(|(at, _)| {
                    !line[..*at]
                        .ends_with(|c: char| c.is_ascii_alphanumeric() || c == '_' || c == '.')
                })
                .count()
        })
        .sum()
}

#[test]
fn a_call_counts_only_in_code_and_with_its_whole_name() {
    assert_eq!(
        calls_of(
            "  // trace(a)\n  let h = trace(a, retrace(b));\n  x.trace(c);\n",
            "trace"
        ),
        1
    );
}

#[test]
fn the_bake_gather_of_wgsl_calls_the_tracer_once() {
    let Some(root) = root() else { return };
    let shader = read(&root, "crates/ryn-render3d/shaders/wgsl/bake.wgsl");
    let body = block(&shader, "fn bake_gather(", "}");
    let calls = calls_of(body, "trace");
    assert!(
        !body.is_empty() && calls == 1,
        "the kernel `bake_gather` of crates/ryn-render3d/shaders/wgsl/bake.wgsl calls `trace` \
         exactly once: a second call crashed the compiled shader of lavapipe on aarch64 (a \
         segmentation fault in its JIT code), and the tests of Linux run on lavapipe \
         (docs/engine/render3d.md, \"Lavapipe\"). Trace a second ray, for example the shadow ray of a hit, \
         in the next step of the loop. Calls found: {calls}"
    );
}

#[test]
fn the_protocol_reads_no_frame_with_read_to_end() {
    let Some(root) = root() else { return };
    let mut faults = Vec::new();
    for path in source_files(&root, "crates/ryn-protocol/src/") {
        for (n, line) in code_outside_tests(&read(&root, &path)) {
            if line.contains("read_to_end(") {
                faults.push(format!("{path}:{n}"));
            }
        }
    }
    assert!(
        faults.is_empty(),
        "ryn-protocol reads the header and the body of a frame in pieces of `READ_PIECE` \
         (`read_up_to`, crates/ryn-protocol/src/wire.rs), never with `read_to_end`: through the \
         `BufReader` of a session of the server, `read_to_end` takes a time that grows with the \
         square of the length (a header of 120 MB took 12 s, docs/security.md). Use \
         `read_up_to`: {faults:?}"
    );
}

/// The spellings of the bidi controls (U+202A to U+202E, U+2066 to U+2069) in Rust source,
/// in lower case.
const BIDI_CONTROLS: [&str; 9] = [
    r"\u{202a}",
    r"\u{202b}",
    r"\u{202c}",
    r"\u{202d}",
    r"\u{202e}",
    r"\u{2066}",
    r"\u{2067}",
    r"\u{2068}",
    r"\u{2069}",
];

#[test]
fn the_bidi_controls_have_one_home() {
    let Some(root) = root() else { return };
    let mut copies = Vec::new();
    for path in source_files(&root, "crates/") {
        if !path.contains("/src/")
            || path == "crates/ryn-parse/src/clean.rs"
            || NOT_PRODUCTION.iter().any(|n| path.starts_with(n))
        {
            continue;
        }
        for (n, line) in code_outside_tests(&read(&root, &path)) {
            let lower = line.to_lowercase();
            let raw = line.contains(['\u{202a}', '\u{202b}', '\u{202c}', '\u{202d}', '\u{202e}'])
                || line.contains(['\u{2066}', '\u{2067}', '\u{2068}', '\u{2069}']);
            if raw || BIDI_CONTROLS.iter().any(|c| lower.contains(c)) {
                copies.push(format!("{path}:{n}"));
            }
        }
    }
    assert!(
        copies.is_empty(),
        "the production code removes the bidi controls (U+202A to U+202E, U+2066 to U+2069) only \
         through `ryn_parse::clean` (crates/ryn-parse/src/clean.rs): docs/security.md, \"Clean \
         text\". The rule has one home, so each name that the app shows gets the same rule. Call \
         `clean_text` or `clean_value`. Private copies: {copies:?}"
    );
}

#[test]
fn the_flush_removes_the_sent_changes_before_the_server_forgets_their_marks() {
    let Some(root) = root() else { return };
    let batch = const_value(&read(&root, "crates/ryn-client/src/offline.rs"), "BATCH");
    let kept = const_value(&read(&root, "crates/ryn-core/src/queued.rs"), "KEPT_MARKS");
    assert!(
        matches!((batch, kept), (Some(b), Some(k)) if b < k),
        "`BATCH` of crates/ryn-client/src/offline.rs ({batch:?}) is smaller than `KEPT_MARKS` of \
         crates/ryn-core/src/queued.rs ({kept:?}): the flush removes the sent changes at most \
         `BATCH` changes after it sent them, so a change that goes again after a lost answer \
         finds its mark among the marks that the server keeps, and the server does not apply it \
         twice (docs/engine/server.md, \"When the server cannot be reached\"). Lower `BATCH` or raise \
         `KEPT_MARKS`."
    );
}

#[test]
fn the_prototypes_stay_out_of_the_rust_code() {
    let Some(root) = root() else { return };
    let mut faults: Vec<String> = members(&root)
        .into_iter()
        .filter(|m| m.starts_with("prototypes/"))
        .map(|m| format!("member {m}"))
        .collect();
    for path in tracked_files(&root) {
        if !path.starts_with("crates/") {
            continue;
        }
        let source = || read(&root, &path);
        let named: Vec<usize> = if path.ends_with(".rs") {
            code_lines(&source())
                .filter(|(_, l)| l.contains("prototypes/"))
                .map(|(n, _)| n)
                .collect()
        } else if path.ends_with(".toml") {
            source()
                .lines()
                .enumerate()
                .filter(|(_, l)| !l.trim_start().starts_with('#') && l.contains("prototypes/"))
                .map(|(i, _)| i + 1)
                .collect()
        } else {
            continue;
        };
        faults.extend(named.into_iter().map(|n| format!("{path}:{n}")));
    }
    assert!(
        faults.is_empty(),
        "the web prototypes of prototypes/ stay out of the Rust code (docs/ui/prototypes.md): no \
         member of the workspace is under prototypes/, and no code or manifest of crates/ reads a \
         file of prototypes/. A prototype changes without the tests of the app; copy the data that \
         a test needs into the crate. A comment can name a prototype as its source. Found: \
         {faults:?}"
    );
}

#[test]
fn the_converter_runs_no_other_program() {
    let Some(root) = root() else { return };
    let mut faults = Vec::new();
    for path in source_files(&root, "crates/ryn-convert/src/") {
        for (n, line) in code_outside_tests(&read(&root, &path)) {
            if line.contains("Command::new") {
                faults.push(format!("{path}:{n}"));
            }
        }
    }
    assert!(
        faults.is_empty(),
        "ryn-convert runs no other program (docs/conversion/pdf.md): Readwyn needs no calibre, no \
         poppler, and no other external program at run time. Write the step in Rust: {faults:?}"
    );
}

/// The files of the limits of the protocol, the server, and the OPDS catalogue.
#[test]
fn each_limit_has_its_comment() {
    let Some(root) = root() else { return };
    let mut faults = Vec::new();
    for path in tracked_files(&root) {
        if !path.starts_with("crates/")
            || path.split('/').nth(2) != Some("src")
            || !path.ends_with(".rs")
            || is_test_file(&path)
        {
            continue;
        }
        let source = read(&root, &path);
        let lines: Vec<&str> = source.lines().collect();
        for (n, line) in code_outside_tests(&source) {
            let item = line.trim_start();
            let item = item.strip_prefix("pub(crate) ").unwrap_or(item);
            let item = item.strip_prefix("pub ").unwrap_or(item);
            if !item.starts_with("const MAX_") {
                continue;
            }
            let above = lines[..n - 1]
                .iter()
                .rev()
                .map(|l| l.trim_start())
                .find(|l| !l.starts_with("#["));
            if !above.is_some_and(|l| l.starts_with("///")) {
                faults.push(format!("{path}:{n}"));
            }
        }
    }
    assert!(
        faults.is_empty(),
        "each `const MAX_*` of the code of crates/*/src has a `///` comment directly above it that says what it limits, what happens at the limit, and the reason \
         for the value if one is known: docs/security.md has no table of the limits, so the \
         comment is the record. \
         Without a comment: {faults:?}"
    );
}

/// The names of the variables that hold an error, in the code of the UI.
const ERROR_NAMES: [&str; 6] = ["e", "err", "error", "io_error", "source", "cause"];

/// The places in the code lines of `source` that make the text of an error:
/// `e.to_string()`, and a `format!` that writes `{e}`.
fn error_texts_in(source: &str) -> Vec<usize> {
    let lines: Vec<&str> = source.lines().collect();
    // A line after the comment "Not UI text" makes words for the log or for developers.
    let marked = |number: usize| {
        number >= 2
            && lines[number - 2].trim_start().starts_with("//")
            && lines[number - 2].contains("Not UI text")
    };
    code_lines(source)
        .filter(|(number, _)| !marked(*number))
        .filter(|(_, line)| {
            ERROR_NAMES.iter().any(|e| {
                let to_string = format!("{e}.to_string()");
                let found = line.match_indices(&to_string).any(|(at, _)| {
                    !line[..at]
                        .chars()
                        .next_back()
                        .is_some_and(|c| c.is_alphanumeric() || c == '_' || c == '.')
                });
                found
                    || (line.contains("format!(")
                        && (line.contains(&format!("{{{e}}}"))
                            || line.contains(&format!("{{{e}:"))))
            })
        })
        .map(|(number, _)| number)
        .collect()
}

#[test]
fn the_ui_shows_no_text_of_an_error() {
    let Some(root) = root() else { return };
    let mut faults = Vec::new();
    for path in tracked_files(&root) {
        let ui = ["crates/ryn-ui/src/", "crates/ryn-view/src/"]
            .iter()
            .any(|p| path.starts_with(p));
        if !ui || !path.ends_with(".rs") || is_test_file(&path) {
            continue;
        }
        for number in error_texts_in(&read(&root, &path)) {
            faults.push(format!("{path}:{number}"));
        }
    }
    assert!(
        faults.is_empty(),
        "the UI shows no text of an error: the words of the system are not words of the user. \
         Show the message of its fault (Fault::message) or a message of its own, and write the \
         text of the error to the log (docs/ui/text.md, \"Messages of failure\"). If the text \
         goes only to the log, write the comment \"Not UI text\" on the line before: {faults:?}"
    );
}

#[test]
fn the_text_of_an_error_is_found_and_a_name_is_not() {
    let source = "let a = e.to_string();\n\
                  let b = format!(\"{err}\");\n\
                  let c = name.to_string();\n\
                  let d = page.to_string();\n\
                  // e.to_string() in a comment\n\
                  let f = self.e.to_string();\n\
                  // Not UI text: a line of the log.\n\
                  let g = e.to_string();\n";
    assert_eq!(error_texts_in(source), [1, 2]);
}

/// The production files that read the environment, with the count of their reads and the
/// reason. Each read is a need of the platform (the home folder, the folders of the desktop, the
/// languages of the system), a log to standard error, or a feature that a user reads about. A
/// variable for the checks and the debug runs is a knob of `ryn-knobs` instead, which a build
/// that ships does not read (`crates/ryn-knobs/src/lib.rs`).
const ENVIRONMENT_READS: [(&str, usize, &str); 19] = [
    (
        "crates/ryn-app/src/agent_linux.rs",
        1,
        "HOME: the folder of the icon of the tray",
    ),
    (
        "crates/ryn-app/src/logger.rs",
        1,
        "READWYN_LOG: the log to standard error",
    ),
    (
        "crates/ryn-app/src/login_item.rs",
        3,
        "HOME and XDG_CONFIG_HOME: the login item of the desktop",
    ),
    (
        "crates/ryn-cli/src/lib.rs",
        1,
        "READWYN_LIBRARY: the library of a command (the help of readwyn-cli)",
    ),
    (
        "crates/ryn-device/src/drives.rs",
        1,
        "SystemRoot: the drive of Windows",
    ),
    (
        "crates/ryn-host/src/config.rs",
        3,
        "HOME, USER, XDG_DATA_HOME, and XDG_CACHE_HOME: the folders of the app on Linux",
    ),
    (
        "crates/ryn-importer/src/lib.rs",
        1,
        "APPDATA: the settings of calibre on Windows",
    ),
    ("crates/ryn-knobs/src/lib.rs", 1, "the gate of the knobs"),
    (
        "crates/ryn-platform/src/access.rs",
        1,
        "APP_SANDBOX_CONTAINER_ID: macOS sets it in the App Sandbox",
    ),
    (
        "crates/ryn-platform/src/languages.rs",
        1,
        "LANGUAGE, LC_ALL, LC_MESSAGES, and LANG: the languages of the system on Linux",
    ),
    (
        "crates/ryn-render3d/src/light/baker.rs",
        1,
        "RYN_BAKE_LOG: the log of the bake to standard error",
    ),
    (
        "crates/ryn-server/src/server.rs",
        3,
        "APP_SANDBOX_CONTAINER_ID, HOME, and XDG_RUNTIME_DIR: the socket of the server",
    ),
    (
        "crates/ryn-speech/src/linux.rs",
        3,
        "USER, SPEECHD_ADDRESS, XDG_RUNTIME_DIR, HOME, LC_ALL, LC_MESSAGES, and LANG: \
         speech-dispatcher",
    ),
    (
        "crates/ryn-tts/src/espeak.rs",
        1,
        "PATH: espeak-ng of the system when no helper is beside the program",
    ),
    (
        "crates/ryn-ui/src/book/default_app.rs",
        1,
        "the XDG folders and the desktops: the default app of a book on Linux",
    ),
    (
        "crates/ryn-ui/src/import/sheet.rs",
        1,
        "HOME: the calibre library in the home folder",
    ),
    (
        "crates/ryn-ui/src/lib.rs",
        1,
        "RYN_TEST_PANIC: only in a debug build (cfg(debug_assertions))",
    ),
    (
        "crates/ryn-ui/src/library3d/native.rs",
        1,
        "READWYN_POINTER_LOG: the log of the pointer lock to standard error",
    ),
    (
        "crates/ryn-ui/src/start_folder.rs",
        1,
        "HOME, XDG_CONFIG_HOME, and the user folders: the start folder of a file prompt",
    ),
];

/// The reads of the environment in the code lines of `source`, not in a comment: each
/// `env::var`, `env::var_os`, `env::vars`, and `env::vars_os`, as a call
/// (`std::env::var_os("HOME")`) or by its name (`.and_then(std::env::var_os)`).
fn environment_reads_in(source: &str) -> usize {
    code_lines(source)
        .map(|(_, line)| line.matches("env::var").count())
        .sum()
}

/// The functions of `std::env` that read the environment.
const ENVIRONMENT_FUNCTIONS: [&str; 4] = ["var", "var_os", "vars", "vars_os"];

/// The `use` statements of `source` that import a function of [`ENVIRONMENT_FUNCTIONS`]
/// (`use std::env::var_os;`, `use std::env::{self, var};`), also over several lines. A read
/// by the bare name of such an import is not `env::var...`, so the count of
/// [`environment_reads_in`] would miss it.
fn environment_imports_in(source: &str) -> Vec<String> {
    let code: Vec<&str> = code_lines(source).map(|(_, line)| line).collect();
    let code = code.join("\n");
    let mut imports = Vec::new();
    for statement in code.split(';') {
        let words: Vec<&str> = statement.split_whitespace().collect();
        let Some(at) = words.iter().rposition(|w| *w == "use") else {
            continue;
        };
        let path = words[at + 1..].join(" ");
        let imported = |item: &str| {
            let name: String = item
                .trim()
                .chars()
                .take_while(|c| c.is_alphanumeric() || *c == '_')
                .collect();
            ENVIRONMENT_FUNCTIONS.contains(&name.as_str())
        };
        let found = path
            .split("env::")
            .skip(1)
            .any(|rest| match rest.strip_prefix('{') {
                Some(group) => group
                    .split('}')
                    .next()
                    .unwrap_or("")
                    .split(',')
                    .any(imported),
                None => imported(rest),
            });
        if found {
            imports.push(format!("use {path}"));
        }
    }
    imports
}

#[test]
fn a_shipping_build_reads_only_the_listed_environment_variables() {
    let Some(root) = root() else { return };
    let mut faults = Vec::new();
    for path in tracked_files(&root) {
        if !path.starts_with("crates/")
            || !path.contains("/src/")
            || !path.ends_with(".rs")
            || is_test_file(&path)
            || NOT_PRODUCTION.iter().any(|n| path.starts_with(n))
        {
            continue;
        }
        let source = read(&root, &path);
        for import in environment_imports_in(&source) {
            faults.push(format!(
                "{path}: `{import}`: write the path (`std::env::var_os(...)`), so that the rule \
                 counts each read"
            ));
        }
        let count = environment_reads_in(&source);
        let listed = ENVIRONMENT_READS
            .iter()
            .find(|(p, _, _)| *p == path)
            .map_or(0, |(_, n, _)| *n);
        if count != listed {
            faults.push(format!(
                "{path}: {count} reads, ENVIRONMENT_READS lists {listed}"
            ));
        }
    }
    assert!(
        faults.is_empty(),
        "a release build that testers get does not change its behavior because of an \
         environment variable. A variable for a check or a debug run is a knob of ryn-knobs \
         (`ryn_knobs::Knob::var`), which only a debug build or a build with the feature \
         `ryn-knobs/on` reads (crates/ryn-knobs/src/lib.rs). A need of the \
         platform or a log to standard error gets its count and its reason in \
         ENVIRONMENT_READS: {faults:?}"
    );
}

#[test]
fn a_read_of_the_environment_by_its_name_is_a_read() {
    assert_eq!(
        environment_reads_in(
            "let home = name.and_then(std::env::var_os);\nlet all = names.map(env::var);\n"
        ),
        2
    );
}

#[test]
fn an_import_of_a_read_of_the_environment_is_found() {
    assert_eq!(
        environment_imports_in("use std::env::var_os;\nlet a = var_os(\"A\");\n"),
        ["use std::env::var_os"]
    );
    assert_eq!(
        environment_imports_in("use std::env::{self, vars as all};\n"),
        ["use std::env::{self, vars as all}"]
    );
    assert_eq!(
        environment_imports_in("use std::{\n    env::{args,\n        var},\n    fs,\n};\n"),
        ["use std::{ env::{args, var}, fs, }"]
    );
    assert!(
        environment_imports_in(
            "use std::env;\nuse std::env::{args, current_dir};\n// use std::env::var;\n"
        )
        .is_empty()
    );
}

#[test]
fn a_read_of_the_environment_in_a_comment_is_no_read() {
    assert_eq!(
        environment_reads_in(
            "// std::env::var(\"A\")\nlet a = std::env::var_os(\"B\");\nlet c = env::var(\"C\");\n"
        ),
        2
    );
}

#[test]
fn each_knob_says_what_it_is_for() {
    let Some(root) = root() else { return };
    let source = read(&root, "crates/ryn-knobs/src/lib.rs");
    let lines: Vec<&str> = source.lines().collect();
    let missing: Vec<&str> = ryn_knobs::ALL
        .iter()
        .map(|knob| knob.name())
        .filter(|name| {
            !lines.iter().enumerate().any(|(i, line)| {
                line.contains(&format!("Knob(\"{name}\")"))
                    && i > 0
                    && lines[i - 1].starts_with("///")
            })
        })
        .collect();
    assert!(
        missing.is_empty(),
        "each knob of ryn_knobs::ALL has a doc comment in crates/ryn-knobs/src/lib.rs that says \
         what it is for: {missing:?}"
    );
}

/// The serde enums whose variants are names and not values, in snake_case as the names of
/// fields: the calls of the protocol (`Call`, tag `call`) and the records of the library log
/// (`Event`, tag `type`). Each other enum value on the wire and in a stored file is in
/// kebab-case (`docs/storage.md`, "Names in the files").
const ENUMS_OF_NAMES: [&str; 2] = ["Call", "Event"];

/// `item` without its visibility: `pub`, `pub(crate)`, `pub(super)`, or `pub(in path)`.
fn without_visibility(item: &str) -> &str {
    let Some(rest) = item.strip_prefix("pub") else {
        return item;
    };
    let rest = match rest.strip_prefix('(') {
        Some(inside) => inside.split_once(')').map_or(rest, |(_, after)| after),
        None => rest,
    };
    match rest.strip_prefix(' ') {
        Some(after) => after.trim_start(),
        None => item,
    }
}

fn is_kebab_case(value: &str) -> bool {
    !value.is_empty()
        && !value.starts_with('-')
        && !value.ends_with('-')
        && !value.contains("--")
        && value
            .chars()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-')
}

/// The faults of the enum values of `source`: the name of each enum with a derive of serde
/// that has no `rename_all = "kebab-case"` and is not untagged, each `rename` of a variant
/// that is not in kebab-case, and each name of an `open_enum!` (`ryn_api::smart`) that is not
/// in kebab-case.
fn enum_values_not_in_kebab_case(source: &str) -> Vec<String> {
    let lines: Vec<&str> = source.lines().collect();
    let mut faults = Vec::new();
    for (i, line) in lines.iter().enumerate() {
        let t = line.trim_start();
        if t.starts_with("open_enum! {") {
            for body in lines[i + 1..].iter().take_while(|b| !b.starts_with('}')) {
                let Some((name, value)) = body.trim().split_once(" = \"") else {
                    continue;
                };
                let value = value.split('"').next().unwrap_or_default();
                if !is_kebab_case(value) {
                    faults.push(format!("{name}: {value}"));
                }
            }
            continue;
        }
        let Some(rest) = without_visibility(t).strip_prefix("enum ") else {
            continue;
        };
        let name: String = rest
            .chars()
            .take_while(|c| c.is_alphanumeric() || *c == '_')
            .collect();
        let mut attributes = Vec::new();
        for before in lines[..i].iter().rev() {
            let b = before.trim();
            let attribute = b.starts_with("#[") || b.starts_with("//");
            if b.is_empty()
                || (!attribute && (b.ends_with(';') || b.ends_with('}') || b.ends_with('{')))
            {
                break;
            }
            attributes.push(b);
        }
        let attributes = attributes.join(" ");
        let serde = attributes.contains("derive(")
            && (attributes.contains("Serialize") || attributes.contains("Deserialize"));
        if !serde || attributes.contains("untagged") {
            continue;
        }
        if !ENUMS_OF_NAMES.contains(&name.as_str())
            && !attributes.contains("rename_all = \"kebab-case\"")
        {
            faults.push(name.clone());
        }
        let mut depth = 0usize;
        for body in &lines[i..] {
            if depth == 1
                && body.trim_start().starts_with("#[serde(")
                && let Some((_, value)) = body.split_once("rename = \"")
            {
                let value = value.split('"').next().unwrap_or_default();
                if !is_kebab_case(value) {
                    faults.push(format!("{name}: {value}"));
                }
            }
            depth += body.matches('{').count();
            depth = depth.saturating_sub(body.matches('}').count());
            if depth == 0 && body.contains('}') {
                break;
            }
        }
    }
    faults
}

#[test]
fn each_enum_value_on_the_wire_and_in_a_file_is_in_kebab_case() {
    let root = root().expect("the rule reads the files of a git checkout (`git ls-files`)");
    let mut faults = Vec::new();
    for path in tracked_files(&root) {
        let production = path.starts_with("crates/")
            && path.contains("/src/")
            && !NOT_PRODUCTION.iter().any(|p| path.starts_with(p));
        if !production || !path.ends_with(".rs") || is_test_file(&path) {
            continue;
        }
        for fault in enum_values_not_in_kebab_case(&read(&root, &path)) {
            faults.push(format!("{path}: {fault}"));
        }
    }
    assert!(
        faults.is_empty(),
        "each enum value on the wire and in a stored file is in kebab-case: give the enum \
         #[serde(rename_all = \"kebab-case\")] (docs/storage.md, \"Names in the files\"): \
         {faults:?}"
    );
}

#[test]
fn an_enum_value_out_of_kebab_case_is_found() {
    let source = "#[derive(Serialize)]\npub enum A {\n    One,\n}\n\n\
                  #[derive(Debug, Serialize, Deserialize)]\n#[serde(rename_all = \"kebab-case\")]\n\
                  pub enum B {\n    #[serde(rename = \"EBOK\")]\n    Ebok,\n    \
                  Two {\n        #[serde(rename = \"Field\")]\n        field: u8,\n    },\n}\n\n\
                  #[derive(Serialize)]\n#[serde(untagged)]\nenum C {\n    One(u8),\n}\n\n\
                  pub enum D {\n    One,\n}\n\n\
                  #[derive(Deserialize)]\npub(super) enum F {\n    One,\n}\n\n\
                  #[derive(Serialize)]\npub(in crate::a) enum G {\n    One,\n}\n\n\
                  open_enum! {\n    E {\n        IsOver = \"is-over\",\n        \
                  IsUnder = \"is_under\",\n    }\n}\n";
    assert_eq!(
        enum_values_not_in_kebab_case(source),
        ["A", "B: EBOK", "F", "G", "IsUnder: is_under"]
    );
}

/// The text that takes the folder of the package of the build: `env!("CARGO_MANIFEST_DIR")`.
/// The rules build it from two parts, so their own source does not hold it.
fn build_path() -> String {
    ["env!(\"CARGO_", "MANIFEST_DIR\")"].concat()
}

/// The line numbers (from 1) of `source` that take the folder of the package of the build
/// ([`build_path`]) outside a line comment: `env!`, then `(`, `[`, or `{`, then a string
/// or a raw string (`r"`, `r#"`), then the name of the variable. Spaces and line breaks
/// between them do not count, so `env! {"…"}` and a call across lines are found. The line
/// of a place is the line of its `env!`. `std::env::var` of the name is no place: it reads
/// the variable of the run.
fn build_path_lines(source: &str) -> Vec<usize> {
    let name: Vec<char> = ["CARGO_", "MANIFEST_DIR"].concat().chars().collect();
    let code: Vec<(char, usize)> = source
        .lines()
        .enumerate()
        .filter(|(_, line)| !line.trim_start().starts_with("//"))
        .flat_map(|(i, line)| {
            line.chars()
                .filter(|c| !c.is_whitespace())
                .map(move |c| (c, i + 1))
        })
        .collect();
    let chars: Vec<char> = code.iter().map(|(c, _)| *c).collect();
    let at = |i: usize| chars.get(i).copied();
    let mut lines: Vec<usize> = Vec::new();
    for start in 0..chars.len() {
        if !chars[start..].starts_with(&['e', 'n', 'v', '!']) {
            continue;
        }
        let mut i = start + 4;
        if !matches!(at(i), Some('(' | '[' | '{')) {
            continue;
        }
        i += 1;
        if at(i) == Some('r') {
            i += 1;
            while at(i) == Some('#') {
                i += 1;
            }
        }
        if at(i) != Some('"') || !chars[i + 1..].starts_with(&name) {
            continue;
        }
        let line = code[start].1;
        if lines.last() != Some(&line) {
            lines.push(line);
        }
    }
    lines
}

/// A tool of `tools/` finds the repository at run time (`ryn_test_rules::tree`), never with
/// `env!("CARGO_MANIFEST_DIR")`: a `target/` that `git cow add` cloned keeps the binaries of
/// another checkout, and cargo does not build them again. Such a binary acts on the tree of
/// the other checkout (`docs/build-and-test.md`, "Checks that ran nothing").
#[test]
fn no_tool_takes_the_repository_from_the_path_of_its_build() {
    let Some(root) = root() else { return };
    let mut wrong = Vec::new();
    let mut files = 0;
    for path in tracked_files(&root) {
        if !path.starts_with("tools/") || !path.ends_with(".rs") || is_a_test(&path) {
            continue;
        }
        files += 1;
        let source = read(&root, &path);
        wrong.extend(
            build_path_lines(&source)
                .iter()
                .map(|l| format!("{path}:{l}")),
        );
    }
    assert!(files > 0, "the rule read no source of tools/");
    assert!(
        wrong.is_empty(),
        "a tool of tools/ takes the repository from `ryn_test_rules::tree::tool_root()`, not \
         from {}: {wrong:?}",
        build_path()
    );
}

/// A file of tests: a file of [`is_test_file`], or a file in a folder `tests/` of a crate.
fn is_a_test(path: &str) -> bool {
    is_test_file(path) || path.contains("/tests/")
}

/// The tests that still read the tree of their build: the file and its count of
/// `env!("CARGO_MANIFEST_DIR")`. The reason: they were written before the rule, and each
/// moves to `ryn_test_rules::tree` in a later change, one crate group at a time. The list
/// only gets shorter: a new test, or a new place in a test of the list, fails the rule.
const TESTS_ON_THE_TREE_OF_THE_BUILD: [(&str, usize); 32] = [
    ("crates/ryn-app/tests/bundle.rs", 3),
    ("crates/ryn-cli/tests/program.rs", 1),
    (
        "crates/ryn-convert/tests/checks/pdf_page_lines_bounded_blocks.rs",
        1,
    ),
    ("crates/ryn-convert/tests/support/mod.rs", 1),
    ("crates/ryn-core/tests/checks/dictionaries.rs", 1),
    (
        "crates/ryn-core/tests/checks/dictionary_order_of_an_unknown_name.rs",
        1,
    ),
    ("crates/ryn-core/tests/checks/linux_dependencies.rs", 1),
    ("crates/ryn-dict/tests/wordnet.rs", 1),
    (
        "crates/ryn-kindle/tests/checks/kindle_device_detection_and_books.rs",
        1,
    ),
    ("crates/ryn-kindle/tests/real_krds.rs", 1),
    ("crates/ryn-library3d/tests/movement.rs", 1),
    ("crates/ryn-library3d/tests/runs.rs", 1),
    ("crates/ryn-math/tests/words.rs", 1),
    ("crates/ryn-protocol/src/keys_tests.rs", 1),
    (
        "crates/ryn-quicklook/tests/checks/preview_colours_of_the_tokens.rs",
        1,
    ),
    ("crates/ryn-render3d/src/spine_cosmic_compare_tests.rs", 2),
    ("crates/ryn-render3d/src/spine_cosmic_tests.rs", 1),
    ("crates/ryn-render3d/src/spine_tests.rs", 1),
    ("crates/ryn-render3d/tests/render.rs", 1),
    ("crates/ryn-render3d/tests/spine_images.rs", 1),
    ("crates/ryn-render3d/tests/spines.rs", 1),
    ("crates/ryn-scene3d/tests/realism.rs", 1),
    ("crates/ryn-store/tests/record_versions.rs", 26),
    ("crates/ryn-sync/tests/goodreads.rs", 1),
    ("crates/ryn-tts/src/catalog_tests.rs", 2),
    ("crates/ryn-ui-layout/tests/in_tamil_g.rs", 1),
    ("crates/ryn-ui/src/app_icon_tests.rs", 1),
    ("crates/ryn-ui/src/book/review_image_tests.rs", 1),
    ("crates/ryn-ui/src/keys_tests.rs", 1),
    ("crates/ryn-ui/src/stats/review_image_tests.rs", 1),
    ("crates/ryn-ui/tests/boundary.rs", 3),
    ("crates/ryn-ui/tests/capture_fonts.rs", 1),
];

/// A test finds the source tree at run time (`ryn_test_rules::tree::source_tree`), never
/// with `env!("CARGO_MANIFEST_DIR")`: a `target/` that `git cow add` cloned keeps the test
/// binaries of another checkout, and cargo does not build them again. Such a test reads the
/// files of the other checkout, and passes or fails falsely (`docs/build-and-test.md`,
/// "Checks that ran nothing").
#[test]
fn no_test_reads_the_tree_of_its_build() {
    let Some(root) = root() else { return };
    let mut found = std::collections::BTreeMap::new();
    let mut files = 0;
    for path in tracked_files(&root) {
        let place = path.starts_with("crates/") || path.starts_with("tools/");
        if !place || !path.ends_with(".rs") || !is_a_test(&path) {
            continue;
        }
        files += 1;
        let lines = build_path_lines(&read(&root, &path));
        if !lines.is_empty() {
            found.insert(path, lines);
        }
    }
    assert!(files > 0, "the rule read no test");
    let left: std::collections::BTreeMap<&str, usize> =
        TESTS_ON_THE_TREE_OF_THE_BUILD.into_iter().collect();
    let new: Vec<String> = found
        .iter()
        .filter(|(path, lines)| left.get(path.as_str()).is_none_or(|n| lines.len() > *n))
        .map(|(path, lines)| format!("{path}:{lines:?}"))
        .collect();
    assert!(
        new.is_empty(),
        "a test takes the source tree from `ryn_test_rules::tree::source_tree()`, not from \
         {}. If a test of TESTS_ON_THE_TREE_OF_THE_BUILD moved, move its entry to the new \
         path: {new:?}",
        build_path()
    );
    let stale: Vec<String> = left
        .iter()
        .filter(|(path, n)| found.get(**path).map_or(0, Vec::len) < **n)
        .map(|(path, n)| format!("{path}: {n}"))
        .collect();
    assert!(
        stale.is_empty(),
        "these tests of TESTS_ON_THE_TREE_OF_THE_BUILD have fewer places now: lower the count, \
         or remove the entry at 0: {stale:?}"
    );
}

#[test]
fn a_place_that_takes_the_path_of_the_build_is_found() {
    // `NAME` stands for the name of the variable, so this source holds no place.
    let source = "\
// env!(\"NAME\")
let a = 1;
    let p = env!(\"NAME\");
  /// env!(\"NAME\")
let p = concat!(env!(\"NAME\"), \"/a\");
let p = concat!(
    env!(\"NAME\"),
    \"/a\"
);
let p = option_env!(\"NAME\");
let p = std::env!(\"NAME\");
static A: &[u8] = include_bytes!(concat!(env!(\"NAME\"), \"/a\"));
let p = env!(\"NAME\", \"msg\");
let p = env!(\"NAME\",);
let p = env![\"NAME\"];
let p = env! {\"NAME\"};
let p = env!(r\"NAME\");
let p = env!(r#\"NAME\"#);
let p = env!(
    \"NAME\"
);
let p = std::env::var(\"NAME\");
let p = env!(\"OTHER\");
"
    .replace("NAME", &["CARGO_", "MANIFEST_DIR"].concat());
    assert_eq!(
        build_path_lines(&source),
        [3, 5, 7, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19]
    );
}

/// The homes of the trait `Clock` of `ryn-store`: the clock of the app and the clock of the
/// tests (`docs/architecture.md`, "One home for each helper").
const CLOCK_HOMES: [&str; 2] = [
    "crates/ryn-store/src/store.rs",
    "crates/ryn-store/src/test_clock.rs",
];

/// The other implementations of `Clock`: the file, the type, and the reason that it is not
/// `ryn_store::StepClock`.
const OTHER_CLOCKS: [(&str, &str, &str); 2] = [
    (
        "crates/ryn-core/src/hosts/reading_time_tests.rs",
        "HookClock",
        "it runs a hook of the test in the middle of a read while a session lock is held",
    ),
    (
        "tools/make-library/src/lib.rs",
        "GenClock",
        "the generator of the test libraries sets the time before each call: a tool, not a test",
    ),
];

/// The line (from 1) and the type of each `impl Clock for Type` in `source`, with the trait
/// named by a path or not (`impl ryn_store::Clock for Type`). `impl OAuthClock` and
/// `impl PaceClock` are other traits.
fn clock_impls(source: &str) -> Vec<(usize, String)> {
    let words: Vec<(usize, &str)> = source
        .lines()
        .enumerate()
        .flat_map(|(i, line)| line.split_whitespace().map(move |w| (i + 1, w)))
        .collect();
    let is_clock = |w: &str| {
        let name = w.rsplit("::").next().unwrap_or(w);
        name == "Clock"
            && w.chars()
                .all(|c| c.is_alphanumeric() || c == '_' || c == ':')
    };
    let mut found = Vec::new();
    for window in words.windows(4) {
        let [(line, "impl"), (_, trait_name), (_, "for"), (_, ty)] = window else {
            continue;
        };
        if !is_clock(trait_name) {
            continue;
        }
        let ty: String = ty
            .chars()
            .take_while(|c| c.is_alphanumeric() || *c == '_')
            .collect();
        if !ty.is_empty() {
            found.push((*line, ty));
        }
    }
    found
}

/// The faults of the rule of the clocks over `files` (the path and the text of each `.rs`
/// file): each `impl` of `Clock` outside `homes` and `others`, and each entry of `others`
/// whose file has no `impl` of `Clock` for its type.
fn clock_faults(
    files: &[(String, String)],
    homes: &[&str],
    others: &[(&str, &str, &str)],
) -> Vec<String> {
    let mut faults = Vec::new();
    let mut seen = Vec::new();
    for (path, source) in files {
        for (line, ty) in clock_impls(source) {
            if homes.contains(&path.as_str()) {
                continue;
            }
            if others.iter().any(|(p, t, _)| *p == path && *t == ty) {
                seen.push((path.clone(), ty));
                continue;
            }
            faults.push(format!(
                "{path}:{line}: `{ty}` is a clock of its own. Use `ryn_store::StepClock` \
                 (the feature `test-support` of `ryn-store` in [dev-dependencies]): \
                 `StepClock::at(start, step)` steps `step` ms at each read (0: it stands \
                 still), and `advance` and `set` move it."
            ));
        }
    }
    for (path, ty, _) in others {
        if !seen.iter().any(|(p, t)| p == path && t == ty) {
            faults.push(format!(
                "{path}: the list OTHER_CLOCKS of tools/repo-rules/tests/sources.rs names \
                 `{ty}`, and the file has no `impl` of `Clock` for it. Remove the entry."
            ));
        }
    }
    faults
}

/// The trait `Clock` has two homes: `SystemClock` and the clock of the tests,
/// `ryn_store::StepClock`. The tests of five crates held 74 copies of the clock of the tests.
#[test]
fn the_clock_of_the_tests_has_one_home() {
    let Some(root) = root() else { return };
    let files: Vec<(String, String)> = tracked_files(&root)
        .into_iter()
        .filter(|p| (p.starts_with("crates/") || p.starts_with("tools/")) && p.ends_with(".rs"))
        .map(|p| {
            let text = read(&root, &p);
            (p, text)
        })
        .collect();
    let faults = clock_faults(&files, &CLOCK_HOMES, &OTHER_CLOCKS);
    assert!(
        faults.is_empty(),
        "a test writes no clock of its own:\n{}",
        faults.join("\n")
    );
}

/// A planted clock of a test, built so that this file has no such `impl` itself.
fn planted_clock(trait_path: &str, ty: &str) -> String {
    format!("struct {ty}(i64);\n\nimpl {trait_path} for {ty} {{\n    fn now(&self) {{}}\n}}\n")
}

#[test]
fn a_private_clock_of_a_test_breaks_the_rule_of_the_clocks() {
    let planted = |trait_path: &str| {
        vec![(
            "crates/ryn-x/tests/x.rs".to_owned(),
            planted_clock(trait_path, "MyClock"),
        )]
    };
    for trait_path in ["Clock", "ryn_store::Clock"] {
        let faults = clock_faults(&planted(trait_path), &CLOCK_HOMES, &[]);
        assert_eq!(faults.len(), 1, "{trait_path}: {faults:?}");
        assert!(
            faults[0].starts_with("crates/ryn-x/tests/x.rs:3: `MyClock`"),
            "{faults:?}"
        );
    }
    for other in ["OAuthClock", "ryn_http::PaceClock"] {
        assert_eq!(
            clock_faults(&planted(other), &CLOCK_HOMES, &[]),
            Vec::<String>::new()
        );
    }
    let home = vec![(
        CLOCK_HOMES[1].to_owned(),
        planted_clock("Clock", "StepClock"),
    )];
    assert_eq!(clock_faults(&home, &CLOCK_HOMES, &[]), Vec::<String>::new());
}

#[test]
fn a_stale_exception_breaks_the_rule_of_the_clocks() {
    let files = vec![(
        "crates/ryn-x/tests/x.rs".to_owned(),
        "fn main() {}\n".to_owned(),
    )];
    let others = [("crates/ryn-x/tests/x.rs", "OldClock", "a reason")];
    let faults = clock_faults(&files, &CLOCK_HOMES, &others);
    assert_eq!(faults.len(), 1, "{faults:?}");
    assert!(faults[0].contains("names `OldClock`"), "{faults:?}");
}

/// The words that a test of the cleanup of the macOS VM (`ryn_land::macos::space`) never
/// writes: the place of the VM, which only the three runners of `orchard ssh` make
/// (`Where::vm_over_orchard_ssh`), and the temporary folders of the VM. A test runs the
/// cleanup only in a stand-in folder (`Where::StandIn`).
const NOT_IN_A_TEST_OF_THE_CLEANUP: [&str; 6] = [
    "vm_over_orchard_ssh",
    "OverOrchardSsh",
    "Where::Vm",
    "/private/tmp",
    "/private/var/folders",
    "DARWIN_USER_TEMP_DIR",
];

/// The words of a file that uses the cleanup of the macOS VM.
const USES_THE_CLEANUP: [&str; 5] = [
    "space::",
    "make_space",
    "probe_script",
    "ladder_script",
    "Where::",
];

/// The places `path:line word` of the words of `NOT_IN_A_TEST_OF_THE_CLEANUP` in `source`,
/// if `source` uses the cleanup. The first three words count in each test file.
fn vm_words_in_a_test(path: &str, source: &str) -> Vec<String> {
    let uses = USES_THE_CLEANUP.iter().any(|w| source.contains(w));
    let words = if uses {
        &NOT_IN_A_TEST_OF_THE_CLEANUP[..]
    } else {
        &NOT_IN_A_TEST_OF_THE_CLEANUP[..3]
    };
    source
        .lines()
        .enumerate()
        .flat_map(|(i, line)| {
            words
                .iter()
                .filter(move |w| line.contains(**w))
                .map(move |w| format!("{path}:{} {w}", i + 1))
        })
        .collect()
}

#[test]
fn no_test_runs_the_cleanup_of_the_macos_vm_outside_a_stand_in_folder() {
    let Some(root) = root() else { return };
    let this = "tools/repo-rules/tests/sources.rs";
    let wrong: Vec<String> = tracked_files(&root)
        .into_iter()
        .filter(|p| p.ends_with(".rs") && p != this)
        .filter(|p| is_test_file(p) || p.contains("/tests/"))
        .flat_map(|p| vm_words_in_a_test(&p, &read(&root, &p)))
        .collect();
    // The place of the VM: its home, and the three runners of `orchard ssh`.
    let makers: Vec<String> = tracked_files(&root)
        .into_iter()
        .filter(|p| p.ends_with(".rs") && p != this)
        .filter(|p| read(&root, p).contains("vm_over_orchard_ssh()"))
        .collect();
    assert_eq!(
        makers,
        [
            "tools/journeys/src/host.rs",
            "tools/land-tool/src/macos.rs",
            "tools/land-tool/src/space.rs",
            "tools/repair-tool/src/macos.rs",
        ],
        "only the three runners of `orchard ssh` make `Where::vm_over_orchard_ssh`"
    );
    assert!(
        wrong.is_empty(),
        "a test runs the cleanup of the macOS VM only in a stand-in folder \
         (`ryn_land::macos::space::Where::StandIn`): only the three runners of `orchard ssh` \
         make `Where::vm_over_orchard_ssh`, and no test names a temporary folder of the VM \
         (docs/platforms/vm-macos.md, \"The disk of the VM\"). Found: {wrong:?}"
    );
}

#[test]
fn the_rule_of_the_cleanup_finds_the_place_of_the_vm_and_its_temporary_folders() {
    let source = "let p = Where::vm_over_orchard_ssh();\nlet t = \"/private/tmp\";\n";
    assert_eq!(
        vm_words_in_a_test("a_tests.rs", source),
        [
            "a_tests.rs:1 vm_over_orchard_ssh",
            "a_tests.rs:2 /private/tmp"
        ]
    );
    // A test that does not use the cleanup may name `/private/tmp` (a socket path).
    assert!(vm_words_in_a_test("b.rs", "let t = \"/private/tmp/s\";\n").is_empty());
}

/// The functions of the cleanup of the host disk that reach the worktrees of the host: the
/// roots of the user in the passwd database (`docs/process.md`, "The disk of the host").
const HOST_ROOT_CALLS: [&str; 3] = ["user_roots", "with_host", "at_landing"];

/// The calls of [`HOST_ROOT_CALLS`] in `source`, outside comments.
fn host_root_calls_in(source: &str) -> Vec<String> {
    code_lines(source)
        .flat_map(|(_, line)| {
            HOST_ROOT_CALLS
                .iter()
                .filter(move |name| line.contains(&format!("{name}(")))
                .map(|name| (*name).to_owned())
        })
        .collect()
}

#[test]
fn no_test_reaches_the_worktrees_of_the_host() {
    let Some(root) = root() else { return };
    let faults: Vec<String> = tracked_files(&root)
        .into_iter()
        .filter(|p| p.ends_with(".rs") && (is_test_file(p) || p.contains("/tests/")))
        .filter_map(|p| {
            let calls = host_root_calls_in(&read(&root, &p));
            (!calls.is_empty()).then(|| format!("{p}: {calls:?}"))
        })
        .collect();
    assert!(
        faults.is_empty(),
        "a test of the cleanup of the host disk makes its own `Host` in a temporary folder, and \
         a test of the binary of tools/land gives --worktree-roots: no test calls {HOST_ROOT_CALLS:?}, \
         which reach the worktrees of the host: {faults:?}"
    );
}

#[test]
fn a_call_of_the_host_roots_counts_only_outside_comments() {
    // The text of the calls is built, so that this file names none of them.
    let [roots, host, _] = HOST_ROOT_CALLS;
    let source = format!("// {host}(x)\nlet r = ryn_land::host_disk::{roots}();\n");
    assert_eq!(host_root_calls_in(&source), [roots]);
    assert!(host_root_calls_in("fn on_host(x) {}\n").is_empty());
}

/// The files of the UI where each small button with a label comes from its one home,
/// `ui::small_button` (`crates/ryn-ui/src/ui/button.rs`). The owner found the buttons of
/// the highlights spelled out in full on 2026-12-18.
const SMALL_BUTTON_FILES: [&str; 1] = ["crates/ryn-ui/src/book/highlights.rs"];

/// The lines of `source` where a button spells out the small button of its helper:
/// `button(..)`, then `.size(Size::Small)`, then `.label(..)`. A button whose comment just
/// above it names `ui::small_button` draws another look, and the comment says what differs.
fn spelled_out_small_buttons(source: &str) -> Vec<usize> {
    let lines: Vec<&str> = source.lines().map(str::trim).collect();
    let explained = |i: usize| {
        lines[..i]
            .iter()
            .rev()
            .take_while(|line| line.starts_with("//"))
            .any(|line| line.contains("ui::small_button"))
    };
    (0..lines.len().saturating_sub(2))
        .filter(|&i| calls_of(lines[i], "button") > 0)
        .filter(|&i| lines[i + 1] == ".size(Size::Small)" && lines[i + 2].starts_with(".label("))
        .filter(|&i| !explained(i))
        .map(|i| i + 1)
        .collect()
}

#[test]
fn a_small_button_with_a_label_comes_from_its_helper() {
    let Some(root) = root() else { return };
    let copies: Vec<String> = SMALL_BUTTON_FILES
        .iter()
        .flat_map(|p| {
            spelled_out_small_buttons(&read(&root, p))
                .into_iter()
                .map(move |line| format!("{p}:{line}"))
        })
        .collect();
    assert!(
        copies.is_empty(),
        "make a small button with a label with `ui::small_button(id, kind, label)`, not with \
         `ui::button(..).size(Size::Small).label(..)`: docs/architecture.md, \"One home for \
         each helper\". A button with another look keeps its code under a comment that names \
         `ui::small_button` and says what differs. Private copies: {copies:?}"
    );
}

#[test]
fn the_rule_of_the_small_button_finds_a_copy_and_passes_the_helper_and_a_comment() {
    let copy = "let b = ui::button(\"a\", Kind::Normal)\n    .size(Size::Small)\n    .label(x)\n";
    assert_eq!(spelled_out_small_buttons(copy), [1]);
    let helper = "let b = ui::small_button(\"a\", Kind::Normal, x)\n    .caret()\n";
    assert!(spelled_out_small_buttons(helper).is_empty());
    let explained = format!("// Not `ui::small_button`: a 14 px icon.\n{copy}");
    assert!(spelled_out_small_buttons(&explained).is_empty());
    let icon = "ui::button(\"a\", Kind::Normal)\n    .size(Size::Small)\n    .icon(Icon::Trash)\n";
    assert!(spelled_out_small_buttons(icon).is_empty());
}
