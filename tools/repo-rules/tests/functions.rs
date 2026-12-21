//! The rule of the length of a function: no function of the production code of a crate in
//! `FUNCTION_LIMITS` has more lines than the limit of its crate (`docs/architecture.md`,
//! "The length of a function").

use std::path::Path;

use ryn_repo_rules::functions::{functions, is_production_source};
use ryn_repo_rules::{read, root, tracked_files};

/// The source folders whose functions have a limit, and the limit in lines. A function counts
/// from the line of `fn` to the line of its closing brace.
const FUNCTION_LIMITS: [(&str, usize); 1] = [("crates/ryn-ui/src/", 250)];

/// Each function of the production code under `folder` with more than `limit` lines, as
/// `path:line name (lines)`.
fn too_long(root: &Path, folder: &str, limit: usize) -> Vec<String> {
    let mut faults = Vec::new();
    for path in tracked_files(root) {
        if !path.starts_with(folder) || !is_production_source(&path) {
            continue;
        }
        for f in functions(&path, &read(root, &path)) {
            if f.lines > limit {
                faults.push(format!("{path}:{} {} ({} lines)", f.line, f.name, f.lines));
            }
        }
    }
    faults
}

#[test]
fn no_function_of_a_limited_crate_passes_its_limit() {
    let Some(root) = root() else { return };
    let mut faults = Vec::new();
    for (folder, limit) in FUNCTION_LIMITS {
        for fault in too_long(&root, folder, limit) {
            faults.push(format!("{fault}: limit {limit}"));
        }
    }
    assert!(
        faults.is_empty(),
        "a function has one job: no function of the production code of a crate in \
         FUNCTION_LIMITS passes the limit of its crate (docs/architecture.md, \"The length of a \
         function\"). Divide each into named parts:\n{}",
        faults.join("\n")
    );
}
