//! The rules of the crates (`north-star.md`, rule 3): each crate of the workspace has one
//! row in the table of `docs/architecture.md`, "The crates", with its job and the crates of
//! the workspace that it may depend on, and the dependencies point in one direction. The
//! ratchets of `ryn-core` keep it from growing while the split moves its areas out, and the
//! lists `CORE_JOIN` and `CORE_AREAS_STILL_INSIDE` name each of its modules (`ryn-core` only
//! joins the areas).

use std::collections::{BTreeMap, BTreeSet};

use ryn_repo_rules::crates::{
    self, HEADER, HEADING, Member, NONE, PATH, Row, crate_doc, first_sentence,
};
use ryn_repo_rules::functions::functions;
use ryn_repo_rules::{read, root, toml_of};

/// Where an agent adds, changes, or removes a row.
const WHERE: &str = "docs/architecture.md, \"The crates\"";

/// The rows of the table and the members of the workspace.
fn table_and_members() -> Option<(Vec<Row>, Vec<Member>)> {
    let root = root()?;
    let rows = crates::rows(&read(&root, PATH)).unwrap_or_else(|e| {
        panic!("{e}. The part `{HEADING}` of {PATH} has one table, with the header `{HEADER}`")
    });
    Some((rows, crates::workspace(&root)))
}

/// A cell of crates as the table writes it.
fn cell(names: &BTreeSet<String>) -> String {
    if names.is_empty() {
        NONE.to_owned()
    } else {
        let names: Vec<String> = names.iter().map(|n| format!("`{n}`")).collect();
        names.join(", ")
    }
}

#[test]
fn each_crate_of_the_workspace_has_one_row_and_each_row_one_crate() {
    let Some((rows, members)) = table_and_members() else {
        return;
    };
    let Some(root) = root() else { return };
    let mut faults = Vec::new();
    let mut seen = BTreeSet::new();
    for row in &rows {
        if !seen.insert(&row.name) {
            faults.push(format!(
                "{PATH}:{}: a second row of `{}`. Keep one row for each crate.",
                row.line, row.name
            ));
        }
        if !members.iter().any(|m| m.name == row.name) {
            faults.push(format!(
                "{PATH}:{}: the row of `{}` names no crate of the workspace. If the crate is \
                 gone, remove the row. If it has a new name, change the row.",
                row.line, row.name
            ));
        }
    }
    for member in &members {
        if !rows.iter().any(|r| r.name == member.name) {
            let job = first_sentence(&crate_doc(&root, &member.folder));
            faults.push(format!(
                "`{}` ({}) has no row. Add this row to the table of {WHERE}, in the order of \
                 the names, and make the job one sentence that says what the crate is for:\n\
                 | `{}` | {job} | {} | {} |",
                member.name,
                member.folder,
                member.name,
                cell(&member.uses),
                cell(&member.tests_use)
            ));
        }
    }
    assert!(
        faults.is_empty(),
        "each crate of the workspace has one row in the table of {WHERE}: its job and the \
         crates of the workspace that it depends on. Faults:\n{}",
        faults.join("\n")
    );
}

#[test]
fn the_job_of_each_crate_is_its_row_and_the_first_sentence_of_its_documentation() {
    let Some((rows, members)) = table_and_members() else {
        return;
    };
    let Some(root) = root() else { return };
    let mut faults = Vec::new();
    for member in &members {
        if member.has_description {
            faults.push(format!(
                "{}/Cargo.toml: remove `description` from [package]. The job of the crate is \
                 in its row.",
                member.folder
            ));
        }
        let Some(row) = rows.iter().find(|r| r.name == member.name) else {
            continue;
        };
        let doc = first_sentence(&crate_doc(&root, &member.folder));
        if doc != row.job {
            faults.push(format!(
                "`{}`: the job of the row ({PATH}:{}) and the first sentence of the `//!` \
                 documentation of {}/src/lib.rs (or src/main.rs) differ. Make them the same \
                 sentence.\n  row: {}\n  doc: {doc}",
                member.name, row.line, member.folder, row.job
            ));
        }
    }
    assert!(
        faults.is_empty(),
        "the job of a crate has one home: its row in {WHERE}. The first sentence of the `//!` \
         documentation of the crate is the same sentence, and the manifest has no \
         `description`. Faults:\n{}",
        faults.join("\n")
    );
}

#[test]
fn each_crate_depends_only_on_the_crates_of_its_row() {
    let Some((rows, members)) = table_and_members() else {
        return;
    };
    let names: BTreeSet<&String> = members.iter().map(|m| &m.name).collect();
    let mut faults = Vec::new();
    for member in &members {
        let Some(row) = rows.iter().find(|r| r.name == member.name) else {
            continue;
        };
        let manifest = format!("{}/Cargo.toml", member.folder);
        let columns = [
            (
                "Depends on",
                "[dependencies] or [build-dependencies]",
                &member.uses,
                &row.uses,
            ),
            (
                "Tests also use",
                "[dev-dependencies]",
                &member.tests_use,
                &row.tests_use,
            ),
        ];
        for (column, tables, used, allowed) in columns {
            for name in used.difference(allowed) {
                faults.push(format!(
                    "{manifest}: `{}` has `{name}` in {tables}, and its row ({PATH}:{}) does \
                     not allow it in \"{column}\". If the crate needs it, and the dependency \
                     keeps the rules of {PATH} and of tools/repo-rules/tests/manifests.rs, \
                     add `{name}` to \"{column}\" of the row. Else remove the dependency.",
                    member.name, row.line
                ));
            }
            for name in allowed.difference(used) {
                let fault = if names.contains(name) {
                    format!(
                        "{PATH}:{}: the row of `{}` names `{name}` in \"{column}\", and \
                         {manifest} has no such dependency in {tables}. The table gives the \
                         dependencies of today: remove `{name}` from the row.",
                        row.line, member.name
                    )
                } else {
                    format!(
                        "{PATH}:{}: the row of `{}` names `{name}`, which is no crate of the \
                         workspace. Remove it from the row.",
                        row.line, member.name
                    )
                };
                faults.push(fault);
            }
        }
    }
    assert!(
        faults.is_empty(),
        "each crate depends only on the crates of the workspace that its row in {WHERE} \
         names, and the row names only the dependencies of today. Faults:\n{}",
        faults.join("\n")
    );
}

#[test]
fn the_allowed_dependencies_point_in_one_direction() {
    let Some((rows, members)) = table_and_members() else {
        return;
    };
    let Some(root) = root() else { return };
    let edges: BTreeMap<String, BTreeSet<String>> = rows
        .iter()
        .map(|r| (r.name.clone(), &r.uses | &r.tests_use))
        .collect();
    let manifests: BTreeMap<String, toml::Table> = members
        .iter()
        .map(|m| {
            (
                m.name.clone(),
                toml_of(&root, &format!("{}/Cargo.toml", m.folder)),
            )
        })
        .collect();
    // The one edge of a crate to itself that the rules allow: a dev-dependency with the
    // features `["test-support"]` of a crate of `TEST_SUPPORT` (`allowed_own_dependency`).
    let edges = crates::without_allowed_own_edges(edges, &manifests);
    if let Some(found) = crates::cycle(&edges) {
        panic!(
            "the crates of \"Depends on\" and \"Tests also use\" in {WHERE} have a cycle: {}. \
             The dependencies point in one direction (north-star.md, rule 3). Move what the \
             crates share to a crate below both, or join the crates, and then remove one edge of \
             the cycle.",
            found.join(" -> ")
        );
    }
}

/// The most production lines of `crates/ryn-core/src`: the lines of each `.rs` file whose
/// name does not end in `_tests.rs`. `ryn-core` only joins the areas (rule 3 of
/// `north-star.md`; `docs/architecture.md`, "The area crates of `ryn-core`"). The test fails
/// only above the constant, so that two branches that change `ryn-core` do not change the same
/// line. A change that lowers the count lowers the constant to it, rounded up to the next 500.
const CORE_PRODUCTION_LINES: usize = 6_000;

/// The most fields of the struct `Core` of `ryn-core`. The split of `ryn-core` moves the
/// fields of each area to its crate. The test fails only above the constant. A step of the
/// split that removes fields lowers the constant to the new count.
const CORE_FIELDS: usize = 26;

/// The modules of `crates/ryn-core/src` outside `calls/` and `hosts/` that join the areas,
/// each with its reason. A module of the join orders the calls of two or more area crates,
/// or holds what every area needs (`docs/architecture.md`, "The area crates of
/// `ryn-core`"). The paths are relative to `crates/ryn-core/src`.
const CORE_JOIN: &[(&str, &str)] = &[
    (
        "lib.rs",
        "`Core`, its start, the stores of the libraries, and `Core::detail`, which is \
         `Host::detail` of every area.",
    ),
    (
        "config.rs",
        "The registry of the libraries, the device ID, and the owner ID: each area reads a \
         library through `Host`.",
    ),
    (
        "libraries.rs",
        "The life of a library: a delete closes the store, stops the jobs, and closes the \
         open books of `ryn-reading`.",
    ),
    (
        "jobs.rs",
        "The job list, the hold of the jobs for the tests, the hand-over of the jobs to the \
         process that takes the libraries, and the compaction: the jobs of `ryn-add` and \
         `ryn-details` run in it. One rule of the import stays with the hand-over: \
         `show_unread_hand_over` shows a failed import for each library of the registry \
         that `import_stopped` names.",
    ),
    (
        "many.rs",
        "The changes to many books: one write joins `ryn-details`, `ryn_host::reading`, the \
         smart shelves of `ryn-library-list`, and the voice.",
    ),
    (
        "queued.rs",
        "The queued changes of another Mac: it calls the `Backend` traits of four areas.",
    ),
    (
        "speech.rs",
        "The speech of a term: the choice between the system speech of `ryn-speech` and the \
         voices of `ryn-listening`.",
    ),
];

/// The modules of `crates/ryn-core/src` that hold an area that is still inside `ryn-core`,
/// each with the step that moves it out. This list must be empty when step 8 of the split
/// of `ryn-core` ends: then each module outside `calls/` and `hosts/` is in `CORE_JOIN`.
const CORE_AREAS_STILL_INSIDE: &[(&str, &str)] = &[];

/// The count of the entries of `CORE_AREAS_STILL_INSIDE`. The test fails above and below
/// the constant: a new entry is never the answer, and a step that empties an entry lowers
/// the constant to the new count. It is 0 when step 8 of the split of `ryn-core` ends.
const CORE_AREAS_STILL_INSIDE_ENTRIES: usize = 0;

/// The production lines of the modules of `crates/ryn-core/src` outside `calls/`, `hosts/`,
/// and `lib.rs` (`crates::join_lines`). The test fails above and below the constant: a step
/// that moves an area out of these modules writes its count here.
const CORE_JOIN_LINES: usize = 1_978;

/// The most lines of a function of the glue (`calls/`, `hosts/`) and of `lib.rs` that is
/// not long: from the line of `fn` to the line of its closing brace, the unit of
/// `docs/architecture.md`, "The length of a function" (`ryn_repo_rules::functions`). 12
/// lines are one line of signature, 10 lines of body, and the closing brace.
const LONG_FUNCTION_LINES: usize = 12;

/// The functions with more than `LONG_FUNCTION_LINES` lines in each place of `ryn-core`
/// that only joins: `calls/`, `hosts/`, and `lib.rs`. One constant for each place, so that
/// an area that moves from one place to another raises a count. The test fails above and
/// below each constant: a step that moves the rules of a function to its area writes the
/// new count of the place here.
const CALLS_LONG_BODIES: usize = 16;
const HOSTS_LONG_BODIES: usize = 3;
const LIB_LONG_BODIES: usize = 13;

/// The message of a ratchet that `count` broke: `count` is above `limit`.
fn ratchet(what: &str, constant: &str, limit: usize, count: usize, grows: &str) -> String {
    format!(
        "{what}: {count}, more than {constant} ({limit}) of tools/repo-rules/tests/crates.rs. \
         {grows} Do not raise the constant. After a step of the split of ryn-core, lower the \
         constant as its doc comment says."
    )
}

/// The fault of a ratchet that holds the count exactly: `count` above `limit` (the
/// message of [`ratchet`]), or below it (a step lowered the count: the message gives the
/// number to write).
fn exact_ratchet(
    what: &str,
    constant: &str,
    limit: usize,
    count: usize,
    grows: &str,
) -> Option<String> {
    match count.cmp(&limit) {
        std::cmp::Ordering::Equal => None,
        std::cmp::Ordering::Greater => Some(ratchet(what, constant, limit, count, grows)),
        std::cmp::Ordering::Less => Some(format!(
            "{what}: {count}, less than {constant} ({limit}) of tools/repo-rules/tests/crates.rs. \
             Write {count} in {constant}: the ratchet keeps the lowest count."
        )),
    }
}

#[test]
fn ryn_core_keeps_its_production_lines_at_the_ratchet() {
    let Some(root) = root() else { return };
    let count = crates::production_lines(&root.join("crates/ryn-core/src"));
    assert!(
        count <= CORE_PRODUCTION_LINES,
        "{}",
        ratchet(
            "the production lines of crates/ryn-core/src (each .rs file that is not *_tests.rs)",
            "CORE_PRODUCTION_LINES",
            CORE_PRODUCTION_LINES,
            count,
            "ryn-core only joins the areas (north-star.md, rule 3; docs/architecture.md): put the \
             new code in the crate of its area, or move code of the same size out of ryn-core.",
        )
    );
}

#[test]
fn core_keeps_its_fields_at_the_ratchet() {
    let Some(root) = root() else { return };
    let source = read(&root, "crates/ryn-core/src/lib.rs");
    let fields = crates::struct_fields(&source, "Core")
        .expect("crates/ryn-core/src/lib.rs declares `pub struct Core {`");
    assert!(
        fields.len() <= CORE_FIELDS,
        "{}",
        ratchet(
            "the fields of the struct `Core` of crates/ryn-core/src/lib.rs",
            "CORE_FIELDS",
            CORE_FIELDS,
            fields.len(),
            "Keep the state of an area in a field of the area (one field of `Core` for the \
             area, or a field in the crate of the area).",
        )
    );
}

#[test]
fn ryn_core_has_only_the_modules_of_the_join() {
    let Some(root) = root() else { return };
    let files: Vec<String> = crates::production_files(&root.join("crates/ryn-core/src"))
        .into_iter()
        .map(|(file, _)| file)
        .collect();
    let faults = crates::join_faults(&files, CORE_JOIN, CORE_AREAS_STILL_INSIDE);
    assert!(
        faults.is_empty(),
        "ryn-core only joins the areas (north-star.md, rule 3; docs/architecture.md): each \
         production file of crates/ryn-core/src is in calls/, in hosts/, or in one list of \
         tools/repo-rules/tests/crates.rs: CORE_JOIN, or CORE_AREAS_STILL_INSIDE. Faults:\n{}",
        faults.join("\n")
    );
}

#[test]
fn ryn_core_keeps_its_areas_still_inside_at_the_ratchet() {
    let fault = exact_ratchet(
        "the entries of CORE_AREAS_STILL_INSIDE",
        "CORE_AREAS_STILL_INSIDE_ENTRIES",
        CORE_AREAS_STILL_INSIDE_ENTRIES,
        CORE_AREAS_STILL_INSIDE.len(),
        "The list is empty when step 8 of the split of ryn-core ends, and a new entry is \
         never the answer: put the new module of an area in the crate of its area.",
    );
    assert!(fault.is_none(), "{}", fault.unwrap_or_default());
}

#[test]
fn ryn_core_keeps_its_join_lines_at_the_ratchet() {
    let Some(root) = root() else { return };
    let count = crates::join_lines(&crates::production_files(&root.join("crates/ryn-core/src")));
    let fault = exact_ratchet(
        "the production lines of crates/ryn-core/src outside calls/, hosts/, and lib.rs",
        "CORE_JOIN_LINES",
        CORE_JOIN_LINES,
        count,
        "A module of the join orders the calls of the areas: put the rules of a feature in \
         the crate of its area, or move code of the same size out of these modules.",
    );
    assert!(fault.is_none(), "{}", fault.unwrap_or_default());
}

/// The functions of the production files of `calls/`, of `hosts/`, and of `lib.rs` of
/// `crates/ryn-core/src` with more than `LONG_FUNCTION_LINES` lines, counted by
/// `ryn_repo_rules::functions`: each `fn` with a body (a method of an `impl` or a trait, a
/// free function, a function inside a body or in a macro), from the line of `fn` to the line
/// of its closing brace, without the items that only a test build has. Three holes stay: an
/// area cut into functions of 12 lines or less (only `CORE_PRODUCTION_LINES` bounds their
/// sum), a long closure in a `const` or a `static` (no `fn`), and a body that
/// `#[rustfmt::skip]` keeps on few lines.
#[test]
fn the_functions_of_the_glue_and_of_lib_rs_delegate() {
    let Some(root) = root() else { return };
    let src = root.join("crates/ryn-core/src");
    let places = [
        ("calls/", "CALLS_LONG_BODIES", CALLS_LONG_BODIES),
        ("hosts/", "HOSTS_LONG_BODIES", HOSTS_LONG_BODIES),
        ("lib.rs", "LIB_LONG_BODIES", LIB_LONG_BODIES),
    ];
    let mut faults = Vec::new();
    for (place, constant, limit) in places {
        let mut long = Vec::new();
        for (file, _) in crates::production_files(&src) {
            if !file.starts_with(place) {
                continue;
            }
            let path = format!("crates/ryn-core/src/{file}");
            for f in functions(&path, &read(&root, &path)) {
                if f.lines > LONG_FUNCTION_LINES {
                    long.push(format!(
                        "  {path}:{} {} ({} lines)",
                        f.line, f.name, f.lines
                    ));
                }
            }
        }
        let fault = exact_ratchet(
            &format!(
                "the functions of crates/ryn-core/src/{place} with more than \
                 {LONG_FUNCTION_LINES} lines"
            ),
            constant,
            limit,
            long.len(),
            "This place delegates to the areas or orders their calls, and a long function \
             holds rules: put the rules in the crate of the area (a function of the area, or a \
             method of `impl dyn <Area>Host`), and make the function here delegate.",
        );
        if let Some(fault) = fault {
            faults.push(format!("{fault}\n{}", long.join("\n")));
        }
    }
    assert!(faults.is_empty(), "{}", faults.join("\n"));
}
