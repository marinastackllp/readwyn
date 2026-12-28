//! The test programs of a crate. Each program compiles and links on its own.

/// The faults of the test files directly in `tests/` of one member. `files` holds the path of each
/// Rust file of the member, relative to its folder. `harness` tells if a target of that name has
/// the harness of Rust.
pub fn faults(
    member: &str,
    files: &[String],
    harness: &dyn Fn(&str) -> bool,
    read: &dyn Fn(&str) -> String,
) -> Vec<String> {
    let mut modules = files
        .iter()
        .filter(|f| f.starts_with("tests/") && f.ends_with("/main.rs"))
        .count();
    let mut faults = Vec::new();
    for file in files {
        let Some(name) = file
            .strip_prefix("tests/")
            .and_then(|f| f.strip_suffix(".rs"))
            .filter(|name| !name.contains('/'))
        else {
            continue;
        };
        if !harness(name) || read(file).contains("#[global_allocator]") {
            continue;
        }
        modules += 1;
        if modules > 1 {
            faults.push(format!(
                "{member}/tests/{name}.rs is one more test program of its crate: make it a module \
                 of tests/checks/main.rs (docs/information/build-and-test.md, \"Write a test: its \
                 file and its name\")"
            ));
        }
    }
    faults
}

#[cfg(test)]
#[path = "programs_tests.rs"]
mod programs_tests;
