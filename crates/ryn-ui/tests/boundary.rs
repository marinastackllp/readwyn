//! The UI crate depends on the public API of the business logic only. The targets that
//! open windows stay closed on the host. The view crate (`ryn-view`) has no GPUI, no
//! `Rc`, no platform code, no `unsafe`, and no thread, task, or timer (`docs/architecture.md`, "View
//! crate rule").

fn test_section(name: &str) -> &'static str {
    include_str!("../Cargo.toml")
        .split("[[test]]")
        .find(|section| section.contains(&format!("name = \"{name}\"")))
        .unwrap_or_else(|| panic!("Cargo.toml has no target {name}"))
}

/// Panics unless the first statement of `main` in `source` returns if `variable` is not
/// set. The binaries cannot run here: a test target has no `CARGO_BIN_EXE_` variable, and
/// a stale binary without the guard would open windows on the host.
fn assert_main_starts_with_the_guard(source: &str, variable: &str) {
    let (_, main) = source
        .split_once("\nfn main() {\n")
        .expect("the target has a function main");
    let guard = format!("    if std::env::var_os(\"{variable}\").is_none() {{\n");
    let rest = main
        .strip_prefix(guard.as_str())
        .unwrap_or_else(|| panic!("main does not start with the guard of {variable}"));
    let (block, _) = rest.split_once("\n    }\n").expect("the guard has an end");
    assert!(
        block.ends_with("return;"),
        "the guard of {variable} must end main with status 0:\n{block}"
    );
}

#[test]
fn cargo_compiles_the_window_targets_and_each_opens_no_window_without_its_variable() {
    for name in ["window", "capture"] {
        let section = test_section(name);
        assert!(
            section.lines().any(|l| l.trim() == "harness = false"),
            "GPUI needs the main thread: {name} has no libtest harness"
        );
        assert!(
            !section.lines().any(|l| l.trim() == "test = false"),
            "{name} must build in cargo check --all-targets"
        );
    }
    assert_main_starts_with_the_guard(include_str!("window.rs"), "RYN_WINDOW_TESTS");
    assert_main_starts_with_the_guard(include_str!("capture.rs"), "RYN_CAPTURE");
}

#[test]
fn the_vm_scripts_set_the_variable_of_each_window_target() {
    let script = include_str!("../../../tools/readwyn-vm");
    assert!(script.contains("env RYN_WINDOW_TESTS=1 "));
    let driver = include_str!("../../../tools/vnc/src/capture.rs");
    assert!(driver.contains("env RYN_CAPTURE=1 "), "the start on macOS");
    assert!(
        driver.contains("--setenv=RYN_CAPTURE=1 "),
        "the start on Linux"
    );
}

#[test]
fn the_ui_crate_has_no_storage_sync_device_or_importer_dependency() {
    // The check reads the dependencies with cargo, where the tests build. A Linux VM
    // runs the test binaries without cargo (docs/platforms/linux.md).
    if !std::path::Path::new(env!("CARGO")).exists() {
        ryn_test_rules::skip(&format!(
            "no cargo at {}: the check runs on the build machine",
            env!("CARGO")
        ));
        return;
    }
    let cargo = std::env::var("CARGO").unwrap_or_else(|_| "cargo".to_owned());
    let output = std::process::Command::new(cargo)
        .args([
            "tree",
            "-p",
            "ryn-ui",
            "--prefix",
            "none",
            "--edges",
            "normal,build,dev",
            "--offline",
        ])
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .output()
        .expect("cargo tree runs");
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let tree = String::from_utf8(output.stdout).unwrap();
    let workspace: Vec<&str> = tree
        .lines()
        .filter_map(|line| line.split_whitespace().next())
        .filter(|name| name.starts_with("ryn-"))
        .collect();
    // The 3D library: its business logic without storage (`ryn-library3d`), and the
    // renderer and the scene assembly of the UI layer. `ryn-view` holds the view state and
    // the actions of each feature. `ryn-hash` gives the hashes of bytes of the 3D library
    // (the seed of a book, the names of the packed textures). `ryn-test-rules` is a
    // dev-dependency: the skip of a test whose tool is missing (`docs/build-and-test.md`,
    // "Checks that ran nothing").
    for name in &workspace {
        assert!(
            matches!(
                *name,
                "ryn-ui"
                    | "ryn-api"
                    | "ryn-parse"
                    | "ryn-math"
                    | "ryn-search"
                    | "ryn-view"
                    | "ryn-text"
                    | "ryn-knobs"
                    | "ryn-hash"
                    | "ryn-library3d"
                    | "ryn-scene3d"
                    | "ryn-render3d"
                    | "ryn-test-rules"
            ),
            "ryn-ui depends on {name}:\n{tree}"
        );
    }
    for forbidden in ["rusqlite", "keyring", "ureq", "zip"] {
        assert!(
            !tree
                .lines()
                .any(|l| l.split_whitespace().next() == Some(forbidden)),
            "ryn-ui depends on {forbidden}"
        );
    }
}

/// The manifest of each workspace crate that `ryn-view` can depend on. The check reads
/// them at compile time, so it needs no cargo and no source tree where it runs.
const VIEW_MANIFESTS: [(&str, &str); 10] = [
    ("ryn-view", include_str!("../../ryn-view/Cargo.toml")),
    ("ryn-text", include_str!("../../ryn-text/Cargo.toml")),
    // The developer knobs (`docs/build-and-test.md`, "The developer knobs").
    ("ryn-knobs", include_str!("../../ryn-knobs/Cargo.toml")),
    ("ryn-api", include_str!("../../ryn-api/Cargo.toml")),
    (
        "ryn-library3d",
        include_str!("../../ryn-library3d/Cargo.toml"),
    ),
    ("ryn-parse", include_str!("../../ryn-parse/Cargo.toml")),
    // The maths of a book, which `ryn-api` gives as `ryn_api::math` (`docs/engine/maths.md`).
    ("ryn-math", include_str!("../../ryn-math/Cargo.toml")),
    // The fold of the matching rules, which the search of the Notebook uses
    // (`docs/reading/search.md`).
    ("ryn-search", include_str!("../../ryn-search/Cargo.toml")),
    // A dev-dependency only: the CPU time of a test with a time budget
    // (`ryn_test_rules::cpu`). It depends on no crate.
    (
        "ryn-test-rules",
        include_str!("../../../tools/test-rules/Cargo.toml"),
    ),
    // The hashes of bytes: the seed of a book in the 3D library (`docs/architecture.md`).
    ("ryn-hash", include_str!("../../ryn-hash/Cargo.toml")),
];

/// The direct dependencies of `ryn-view`, without its dev-dependencies.
const VIEW_DEPENDENCIES: [&str; 8] = [
    "ryn-api",
    // The knob of the time of a page turn (`ryn_view::reader::turn_duration`).
    "ryn-knobs",
    // The words of the system go to the log, not to a message (`docs/ui/text.md`,
    // "Messages of failure").
    "log",
    "ryn-text",
    "ryn-library3d",
    "parking_lot",
    "unicode-segmentation",
    "hyphenation",
];

/// One dependency of a manifest: its name, and true if it is a dev-dependency.
/// A renamed dependency (`package = "..."`) gives both names.
fn manifest_dependencies(manifest: &str) -> Vec<(String, bool)> {
    let mut found = Vec::new();
    // The kind of the current table: `Some(dev)` in a table of dependencies.
    let mut table: Option<bool> = None;
    for line in manifest.lines() {
        let line = line.split('#').next().unwrap_or("").trim();
        if let Some(header) = line.strip_prefix('[') {
            let header = header.trim_end_matches(']').trim();
            let parts: Vec<&str> = header.split('.').collect();
            let at = parts.iter().position(|part| {
                matches!(
                    *part,
                    "dependencies" | "dev-dependencies" | "build-dependencies"
                )
            });
            table = None;
            if let Some(at) = at {
                let dev = parts[at] == "dev-dependencies";
                match parts.get(at + 1) {
                    // `[dependencies.name]`: the table of one dependency.
                    Some(name) => found.push((name.trim_matches('"').to_owned(), dev)),
                    None => table = Some(dev),
                }
            }
            continue;
        }
        let Some(dev) = table else { continue };
        let Some((key, value)) = line.split_once('=') else {
            continue;
        };
        let name = key.split('.').next().unwrap_or("").trim().trim_matches('"');
        found.push((name.to_owned(), dev));
        if let Some((_, rest)) = value.split_once("package") {
            let rest = rest.trim_start().trim_start_matches('=').trim_start();
            if let Some(package) = rest.strip_prefix('"').and_then(|r| r.split('"').next()) {
                found.push((package.to_owned(), dev));
            }
        }
    }
    found
}

#[test]
fn the_view_crate_depends_on_no_gpui_directly_or_through_a_workspace_crate() {
    let manifest = |name: &str| {
        VIEW_MANIFESTS
            .iter()
            .find(|(crate_name, _)| *crate_name == name)
            .map(|(_, text)| *text)
            .unwrap_or_else(|| {
                panic!(
                    "ryn-view depends on {name}: docs/architecture.md, \"View crate rule\", does not allow it"
                )
            })
    };
    let direct: Vec<(String, bool)> = manifest_dependencies(manifest("ryn-view"));
    for (name, dev) in &direct {
        assert!(
            *dev || VIEW_DEPENDENCIES.contains(&name.as_str()),
            "ryn-view depends on {name}: docs/architecture.md, \"View crate rule\", does not allow it"
        );
    }
    for name in VIEW_DEPENDENCIES {
        assert!(
            direct.iter().any(|(found, dev)| !dev && found == name),
            "the dependencies of ryn-view were not found: {name} is missing"
        );
    }
    // Each workspace crate on a path from ryn-view, with the path. The dev-dependencies of
    // ryn-view count. The dev-dependencies of another crate do not enter the tree of
    // ryn-view.
    let mut queue = vec![("ryn-view".to_owned(), "ryn-view".to_owned())];
    let mut seen = vec!["ryn-view".to_owned()];
    while let Some((name, path)) = queue.pop() {
        for (dependency, dev) in manifest_dependencies(manifest(&name)) {
            if dev && name != "ryn-view" {
                continue;
            }
            let path = format!("{path} -> {dependency}");
            assert!(
                dependency != "gpui" && dependency != "ryn-ui",
                "ryn-view depends on {dependency}: {path}"
            );
            // The lookup of the manifest panics for a workspace crate that is not allowed.
            if dependency.starts_with("ryn-") && !seen.contains(&dependency) {
                seen.push(dependency.clone());
                queue.push((dependency, path));
            }
        }
    }
}

/// True if `word` occurs in `text` with no letter, digit, or underscore on either side.
fn has_word(text: &str, word: &str) -> bool {
    text.match_indices(word).any(|(at, _)| {
        let edge = |c: Option<char>| !c.is_some_and(|c| c.is_alphanumeric() || c == '_');
        edge(text[..at].chars().next_back()) && edge(text[at + word.len()..].chars().next())
    })
}

/// The index after the comment, the string literal, or the character literal that
/// starts at `at` in `chars`. `None` if no such item starts at `at`.
fn literal_or_comment_end(chars: &[char], at: usize) -> Option<usize> {
    let char_at = |i: usize| chars.get(i).copied();
    let len = chars.len();
    match (chars[at], char_at(at + 1)) {
        ('/', Some('/')) => Some((at..len).find(|i| chars[*i] == '\n').unwrap_or(len)),
        ('/', Some('*')) => {
            let mut depth = 0;
            let mut i = at;
            while i < len {
                if chars[i] == '/' && char_at(i + 1) == Some('*') {
                    depth += 1;
                    i += 2;
                } else if chars[i] == '*' && char_at(i + 1) == Some('/') {
                    depth -= 1;
                    i += 2;
                    if depth == 0 {
                        return Some(i);
                    }
                } else {
                    i += 1;
                }
            }
            Some(len)
        }
        ('"', _) => {
            let mut i = at + 1;
            while i < len {
                match chars[i] {
                    '\\' => i += 2,
                    '"' => return Some(i + 1),
                    _ => i += 1,
                }
            }
            Some(len)
        }
        ('r', _) | ('b', Some('r'))
            if !at
                .checked_sub(1)
                .is_some_and(|i| chars[i].is_alphanumeric() || chars[i] == '_') =>
        {
            let start = if chars[at] == 'b' { at + 2 } else { at + 1 };
            let hashes = chars[start..].iter().take_while(|c| **c == '#').count();
            if char_at(start + hashes) != Some('"') {
                return None;
            }
            let mut i = start + hashes + 1;
            while i < len {
                let closed = chars
                    .get(i + 1..i + 1 + hashes)
                    .is_some_and(|h| h.iter().all(|c| *c == '#'));
                if chars[i] == '"' && closed {
                    return Some(i + 1 + hashes);
                }
                i += 1;
            }
            Some(len)
        }
        // A character literal. A lifetime (`'a`) has no closing quote after one character.
        ('\'', Some('\\')) => (at + 3..len).find(|i| chars[*i] == '\'').map(|i| i + 1),
        ('\'', _) if char_at(at + 2) == Some('\'') => Some(at + 3),
        _ => None,
    }
}

/// `source` with each comment and each string or character literal replaced by spaces.
/// The line breaks stay, so a line number of the result is a line number of `source`.
fn code_only(source: &str) -> String {
    let chars: Vec<char> = source.chars().collect();
    let mut out = chars.clone();
    let mut at = 0;
    while at < chars.len() {
        match literal_or_comment_end(&chars, at) {
            Some(end) => {
                for c in &mut out[at..end] {
                    if *c != '\n' {
                        *c = ' ';
                    }
                }
                at = end;
            }
            None => at += 1,
        }
    }
    out.into_iter().collect()
}

/// True if `line` names a platform: a `target_os`, `target_family`, or `target_vendor`
/// anywhere, or `unix` or `windows` on a line with `cfg`, `cfg!`, or `cfg_attr`. The
/// method `windows` of a slice is not platform code.
fn names_a_platform(line: &str) -> bool {
    let cfg = has_word(line, "cfg") || has_word(line, "cfg_attr");
    ["target_os", "target_family", "target_vendor"]
        .iter()
        .any(|word| has_word(line, word))
        || (cfg && (has_word(line, "unix") || has_word(line, "windows")))
}

/// The rule of `docs/architecture.md`, "UI crate rule", that `line` of code breaks, if any.
fn view_rule_broken(line: &str) -> Option<&'static str> {
    if has_word(line, "gpui") {
        Some("names gpui")
    } else if has_word(line, "Rc") || has_word(line, "std::rc") || has_word(line, "alloc::rc") {
        Some("names Rc")
    } else if names_a_platform(line) {
        Some("has platform code")
    } else if has_word(line, "unsafe") {
        Some("has unsafe")
    } else if has_word(line, "std::thread") || has_word(line, "thread::spawn") {
        Some("starts a thread")
    } else if ["spawn", "Timer", "sleep"]
        .iter()
        .any(|word| has_word(line, word))
    {
        Some("starts a task or a timer")
    } else {
        None
    }
}

#[test]
fn the_view_rule_check_finds_rc_in_code_only() {
    for code in [
        "use std::rc::Rc;",
        "let x: Rc<Page> = page;",
        "let x = Rc::new(page);",
        "use std::rc;",
        "use alloc::rc::Weak;",
        "fn f(x: std::rc::Weak<u8>) {}",
    ] {
        assert_eq!(
            view_rule_broken(&code_only(code)),
            Some("names Rc"),
            "{code}"
        );
    }
    for code in [
        "// An Rc<Page> is not Send.",
        "/* Rc::new */ let x = 1;",
        "/// Uses Arc, not Rc.",
        "let x: Arc<Page> = page;",
        "let rcx = Rcx::new(); let y = ArcRc::default();",
        "let label = \"Rc<T>\";",
        "let label = r#\"a \"Rc\" b\"#;",
        "let quote = '\"'; let x: Arc<Rc_like> = y; // Rc",
        "fn f<'a>(x: &'a str) -> &'a str { x }",
    ] {
        assert_eq!(view_rule_broken(&code_only(code)), None, "{code}");
    }
    assert_eq!(
        view_rule_broken(&code_only("let s = \"a\\\"b\"; let x = Rc::new(1);")),
        Some("names Rc")
    );
    assert_eq!(
        view_rule_broken(&code_only("let c = '\\''; let x: Rc<u8> = y;")),
        Some("names Rc")
    );
    for code in [
        "#[cfg(target_os = \"macos\")]",
        "#[cfg(target_family = \"wasm\")]",
        "#[cfg(target_vendor = \"apple\")]",
        "#[cfg(unix)]",
        "#[cfg(not(windows))]",
        "#[cfg_attr(windows, path = \"win.rs\")]",
        "if cfg!(unix) { f() }",
    ] {
        assert_eq!(
            view_rule_broken(&code_only(code)),
            Some("has platform code"),
            "{code}"
        );
    }
    for code in [
        "std::thread::spawn(f);",
        "use std::thread;",
        "let handle = thread::spawn(move || f());",
    ] {
        assert_eq!(
            view_rule_broken(&code_only(code)),
            Some("starts a thread"),
            "{code}"
        );
    }
    for code in [
        "cx.spawn(async move { f().await });",
        "let t = Timer::after(d);",
        "sleep(d);",
    ] {
        assert_eq!(
            view_rule_broken(&code_only(code)),
            Some("starts a task or a timer"),
            "{code}"
        );
    }
    for code in [
        "for pair in rows.windows(2) {}",
        "#[cfg(test)] let unix_time = 1;",
        "let target_newer = true;",
        "// The front end runs it off its UI thread and spawns no timer.",
        "let label = \"std::thread::spawn\";",
        "thread_local! { static C: u8 = 0; }",
        "let spawned = 1; let sleep_timer = SleepTimer::default();",
    ] {
        assert_eq!(view_rule_broken(&code_only(code)), None, "{code}");
    }
    assert_eq!(
        view_rule_broken(&code_only("unsafe { f() }")),
        Some("has unsafe")
    );
    assert_eq!(
        view_rule_broken(&code_only("use gpui::App;")),
        Some("names gpui")
    );
}

#[test]
fn the_view_crate_source_has_no_gpui_rc_platform_code_unsafe_thread_task_or_timer() {
    // The test binaries carry `CARGO_MANIFEST_DIR`. A Linux VM shares the repository at
    // the same path (docs/platforms/vm-linux.md).
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../ryn-view/src");
    let mut paths = vec![root];
    let mut files = 0;
    while let Some(path) = paths.pop() {
        if path.is_dir() {
            let entries = std::fs::read_dir(&path).unwrap();
            paths.extend(entries.map(|entry| entry.unwrap().path()));
            continue;
        }
        if path.extension().and_then(|e| e.to_str()) != Some("rs") {
            continue;
        }
        files += 1;
        let source = std::fs::read_to_string(&path).unwrap();
        let code = code_only(&source);
        for (number, (line, original)) in code.lines().zip(source.lines()).enumerate() {
            if let Some(rule) = view_rule_broken(line) {
                panic!(
                    "{}:{}: ryn-view {rule}: {original}",
                    path.display(),
                    number + 1
                );
            }
        }
    }
    assert!(files > 0, "no source of ryn-view was found");
}

#[test]
fn a_click_or_a_scroll_reads_the_command_key_with_secondary_not_platform() {
    // `Modifiers::platform` is Command on macOS but the Super key on Linux and Windows,
    // which the desktop keeps for itself; `secondary()` is Command on macOS and Ctrl
    // elsewhere (docs/platforms/linux.md, "Shortcuts"). A stranger (docs/platforms/vm-linux.md, "The strangers")
    // found that Ctrl+click opened a book on Linux instead of selecting it.
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    let mut paths = vec![root];
    let mut found = Vec::new();
    while let Some(path) = paths.pop() {
        if path.is_dir() {
            let entries = std::fs::read_dir(&path).unwrap();
            paths.extend(entries.map(|entry| entry.unwrap().path()));
            continue;
        }
        if path.extension().and_then(|e| e.to_str()) != Some("rs") {
            continue;
        }
        let source = std::fs::read_to_string(&path).unwrap();
        for (number, line) in source.lines().enumerate() {
            if line.contains("modifiers.platform") {
                found.push(format!(
                    "{}:{}: {}",
                    path.display(),
                    number + 1,
                    line.trim()
                ));
            }
        }
    }
    assert!(found.is_empty(), "use secondary():\n{}", found.join("\n"));
}
