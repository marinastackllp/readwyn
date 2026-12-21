use super::*;

fn table(body: &str) -> String {
    format!(
        "# Architecture\n\n{HEADING}\n\nText.\n\n{HEADER}\n|---|---|---|---|\n{body}\n## Next\n"
    )
}

#[test]
fn a_row_gives_the_name_the_job_and_the_two_lists_of_crates() {
    let doc = table(
        "| `ryn-a` | Does a. | `ryn-b`, `ryn-c` | – |\n| `ryn-b` | Does b. | – | `ryn-a` |\n",
    );
    let rows = rows(&doc).unwrap();
    assert_eq!(rows.len(), 2);
    assert_eq!(rows[0].name, "ryn-a");
    assert_eq!(rows[0].job, "Does a.");
    assert_eq!(rows[0].line, 9);
    assert_eq!(
        rows[0].uses,
        BTreeSet::from(["ryn-b".to_owned(), "ryn-c".to_owned()])
    );
    assert!(rows[0].tests_use.is_empty());
    assert!(rows[1].uses.is_empty());
    assert_eq!(rows[1].tests_use, BTreeSet::from(["ryn-a".to_owned()]));
}

#[test]
fn a_faulty_table_names_its_line() {
    assert!(rows("# Architecture\n").unwrap_err().contains("no heading"));
    let wrong_header = format!("{HEADING}\n\n| Crate | Job |\n|---|---|\n");
    assert!(rows(&wrong_header).unwrap_err().contains(":3:"));
    let three_cells = table("| `ryn-a` | Does a. | – |\n");
    assert!(rows(&three_cells).unwrap_err().contains("4 cells"));
    let bare_name = table("| `ryn-a` | Does a. | ryn-b | – |\n");
    assert!(rows(&bare_name).unwrap_err().contains(":9:"));
    let twice = table("| `ryn-a` | Does a. | `ryn-b`, `ryn-b` | – |\n");
    assert!(rows(&twice).unwrap_err().contains("twice"));
    let no_job = table("| `ryn-a` |  | – | – |\n");
    assert!(rows(&no_job).unwrap_err().contains("no job"));
}

#[test]
fn the_first_sentence_ends_at_the_first_full_stop_of_the_first_paragraph() {
    assert_eq!(
        first_sentence("The reader. It has no UI.\n\nMore text."),
        "The reader."
    );
    assert_eq!(
        first_sentence("Maths: a tree ([`parse`]) and\nits words. More."),
        "Maths: a tree (`parse`) and its words."
    );
    assert_eq!(
        first_sentence("Measures the books:\n\n- one"),
        "Measures the books."
    );
    assert_eq!(
        first_sentence("A version 1.2 of it"),
        "A version 1.2 of it."
    );
    assert_eq!(first_sentence(""), "(no documentation)");
}

fn edges(list: &[(&str, &[&str])]) -> BTreeMap<String, BTreeSet<String>> {
    list.iter()
        .map(|(from, to)| {
            (
                (*from).to_owned(),
                to.iter().map(|t| (*t).to_owned()).collect(),
            )
        })
        .collect()
}

#[test]
fn a_cycle_is_its_crates_with_the_first_again_at_the_end() {
    let open = edges(&[("a", &["b", "c"]), ("b", &["c"]), ("c", &[])]);
    assert_eq!(cycle(&open), None);
    let closed = edges(&[("a", &["b"]), ("b", &["c"]), ("c", &["a"])]);
    assert_eq!(
        cycle(&closed),
        Some(vec!["a".into(), "b".into(), "c".into(), "a".into()])
    );
    let own = edges(&[("a", &["a"])]);
    assert_eq!(cycle(&own), Some(vec!["a".into(), "a".into()]));
}

/// The manifest of each crate of `list`, from its text.
fn manifests(list: &[(&str, &str)]) -> BTreeMap<String, toml::Table> {
    list.iter()
        .map(|(name, text)| ((*name).to_owned(), text.parse().unwrap()))
        .collect()
}

#[test]
fn a_crate_of_the_test_support_takes_its_test_support_as_a_dev_dependency_with_no_cycle() {
    let own = edges(&[("ryn-store", &["ryn-api", "ryn-store"]), ("ryn-api", &[])]);
    let allowed = manifests(&[(
        "ryn-store",
        "[dev-dependencies]\nryn-store = { workspace = true, features = [\"test-support\"] }\n",
    )]);
    assert_eq!(cycle(&without_allowed_own_edges(own, &allowed)), None);
}

#[test]
fn each_other_dependency_of_a_crate_on_itself_is_a_cycle() {
    let cases = [
        // A crate that is not in `TEST_SUPPORT`.
        (
            "ryn-other",
            "[dev-dependencies]\nryn-other = { workspace = true, features = [\"test-support\"] }\n",
        ),
        // A normal dependency.
        (
            "ryn-store",
            "[dependencies]\nryn-store = { workspace = true, features = [\"test-support\"] }\n",
        ),
        // A dev-dependency and a normal dependency.
        (
            "ryn-store",
            "[dependencies]\nryn-store.workspace = true\n\n[dev-dependencies]\n\
             ryn-store = { workspace = true, features = [\"test-support\"] }\n",
        ),
        // Another feature.
        (
            "ryn-store",
            "[dev-dependencies]\nryn-store = { workspace = true, features = [\"other\"] }\n",
        ),
        // Another feature beside `test-support`.
        (
            "ryn-store",
            "[dev-dependencies]\n\
             ryn-store = { workspace = true, features = [\"test-support\", \"other\"] }\n",
        ),
        // No feature.
        (
            "ryn-store",
            "[dev-dependencies]\nryn-store.workspace = true\n",
        ),
    ];
    for (name, text) in cases {
        let own = edges(&[(name, &[name])]);
        let found = cycle(&without_allowed_own_edges(own, &manifests(&[(name, text)])));
        assert_eq!(found, Some(vec![name.into(), name.into()]), "{text}");
    }
}

#[test]
fn the_fields_of_a_struct_are_its_top_level_names() {
    let source = "\
/// The core.
pub struct Core {
    paths: Paths,
    /// A comment: not a field.
    pub(crate) stores: Mutex<HashMap<LibraryId,
        Arc<LibrarySlot>>>,
    #[cfg(test)]
    pause: Mutex<Option<Arc<dyn Fn(&Id) -> bool>>>,
    pub words: std::sync::Mutex<Option<Store>>,
}

struct Other {
    x: u8,
}
";
    assert_eq!(
        struct_fields(source, "Core"),
        Some(vec![
            "paths".to_owned(),
            "stores".to_owned(),
            "pause".to_owned(),
            "words".to_owned()
        ])
    );
    assert_eq!(struct_fields(source, "Missing"), None);
}

#[test]
fn the_production_files_are_the_files_that_are_not_tests_with_their_lines() {
    let dir = tempfile::tempdir().unwrap();
    std::fs::create_dir(dir.path().join("calls")).unwrap();
    std::fs::write(dir.path().join("lib.rs"), "a\nb\n").unwrap();
    std::fs::write(dir.path().join("lib_tests.rs"), "t\n").unwrap();
    std::fs::write(dir.path().join("calls/book.rs"), "c\n").unwrap();
    std::fs::write(dir.path().join("notes.md"), "n\n").unwrap();
    assert_eq!(
        production_files(dir.path()),
        vec![("calls/book.rs".to_owned(), 1), ("lib.rs".to_owned(), 2)]
    );
    assert_eq!(production_lines(dir.path()), 3);
}

#[test]
fn the_join_lines_leave_out_the_glue_and_the_root() {
    let files = |jobs: usize| {
        vec![
            ("calls/book.rs".to_owned(), 100),
            ("hosts/health.rs".to_owned(), 50),
            ("jobs.rs".to_owned(), jobs),
            ("lib.rs".to_owned(), 30),
            ("many.rs".to_owned(), 7),
        ]
    };
    assert_eq!(join_lines(&files(20)), 27);
    // One line more in a module of the join is one line more of the count.
    assert_eq!(join_lines(&files(21)), 28);
}

#[test]
fn each_module_outside_the_glue_is_in_exactly_one_list() {
    let files: Vec<String> = ["calls/book.rs", "hosts/health.rs", "jobs.rs", "lib.rs"]
        .map(str::to_owned)
        .to_vec();
    let join = [("lib.rs", "The root."), ("jobs.rs", "The job list.")];
    assert!(join_faults(&files, &join, &[]).is_empty());

    // A new production file outside the lists.
    let mut with_new = files.clone();
    with_new.push("new_area.rs".to_owned());
    let faults = join_faults(&with_new, &join, &[]);
    assert_eq!(faults.len(), 1);
    assert!(faults[0].starts_with("crates/ryn-core/src/new_area.rs is in no list"));

    // A file in both lists.
    let faults = join_faults(&files, &join, &[("jobs.rs", "The import.")]);
    assert_eq!(faults.len(), 1);
    assert!(faults[0].contains("jobs.rs is in CORE_JOIN and in CORE_AREAS_STILL_INSIDE"));

    // An entry without its file, and an entry without a reason.
    let faults = join_faults(&files, &join, &[("gone.rs", " ")]);
    assert_eq!(faults.len(), 2);
    assert!(faults[0].contains("names gone.rs"));
    assert!(faults[1].contains("no reason for gone.rs"));
}
