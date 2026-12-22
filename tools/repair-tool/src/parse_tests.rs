use super::*;

#[test]
fn journey_ids_read_the_list() {
    let list = "read-continue: Open a book.\n  1. start\n  fault K: K after \"x\"\nnavigate: Go.\n  1. start\n";
    assert_eq!(journey_ids(list), ["read-continue", "navigate"]);
}

#[test]
fn journey_ids_skip_the_messages_of_the_compiler() {
    // `cargo run -q` still prints the warnings of the build before the list.
    let list = "\
warning: use of deprecated method `fetch_update`: renamed to `try_update` for consistency
   --> crates/ryn-formats/src/pdf/content.rs:207:14
    |
    = note: `#[warn(deprecated)]` on by default
help: replace the use of the deprecated method
    |
207 +             .try_update(Ordering::Relaxed, Ordering::Relaxed, |held| {

comic-pdf: Read a CBZ comic and a PDF.
  1. add Lanterns
  fault K: K during \"turn\"
";
    assert_eq!(journey_ids(list), ["comic-pdf"]);
}

#[test]
fn land_check_faults_name_the_commits_without_a_good_record() {
    let output = "\
28c1988681 landed  Land sid/x: y
610459caa1 landed (macOS not checked)  Land sid/z: w
0123456789 no record  a direct push
abcdef0123 wrong record: a landing commit has two parents, this one 1  Land q
macOS not checked: 610459caa1  Land sid/z: w
read 4 commits of the first-parent line; not each has a record of a landing
";
    let faults = land_check_faults(output);
    assert_eq!(faults.len(), 2);
    assert_eq!(faults[0].0, "0123456789");
    assert!(faults[1].1.contains("two parents"));
}

#[test]
fn a_landing_line_reads_its_fields() {
    let line = "2026-12-18T10:00:00Z\tsid/x\tabc\tfail\tnextest\tryn-a::checks t1;ryn-b t2\tnot-checked: the VM did not answer";
    let landing = landing_line(line).expect("line");
    assert_eq!(landing.failed_checks, ["nextest"]);
    assert_eq!(landing.failed_tests, ["ryn-a::checks t1", "ryn-b t2"]);
    assert_eq!(landing.macos, "not-checked: the VM did not answer");
    let passed = landing_line("t\tb\tc\tpass\t-\t-\tpass").expect("line");
    assert!(passed.failed_tests.is_empty());
    // A line before the journey step has no journey.
    assert_eq!(passed.journey, "-");
    let with_journey =
        landing_line("t\tb\tc\tpass\t-\t-\tpass\tnot-checked: no free slot").expect("line");
    assert_eq!(with_journey.journey, "not-checked: no free slot");
    assert!(landing_line("t\tb").is_none());
}

#[test]
fn test_output_takes_the_block_of_the_test_under_its_line_of_nextest() {
    let log = "\
        FAIL [   0.029s] ( 3526/10867) ryn-hash tests::known
  stdout ───

    running 1 test
    test tests::known ... FAILED

  stderr ───

    thread 'tests::known' (114725) panicked at crates/ryn-hash/src/lib_tests.rs:42:5:
    assertion `left == right` failed

        FAIL [   0.020s] ( 3528/10867) ryn-hash tests::parts
  stdout ───
    other output
────────────
        FAIL [   0.029s] ( 3526/10867) ryn-hash tests::known
";
    let out = test_output(log, "ryn-hash tests::known");
    assert_eq!(
        out[0],
        "FAIL [   0.029s] ( 3526/10867) ryn-hash tests::known"
    );
    assert!(out.iter().any(|l| l.contains("panicked at")), "{out:?}");
    assert!(!out.iter().any(|l| l.contains("other output")), "{out:?}");
    assert_eq!(
        out.last().map(String::as_str),
        Some("    assertion `left == right` failed")
    );
}

#[test]
fn test_output_takes_the_block_of_cargo_test() {
    let log = "\
test books::adds ... FAILED

failures:

---- books::adds stdout ----
thread 'books::adds' panicked at src/books.rs:3:5:
assertion failed

---- books::other stdout ----
other output

failures:
";
    let out = test_output(log, "checks books::adds");
    assert_eq!(out[0], "---- books::adds stdout ----");
    assert!(out.iter().any(|l| l.contains("assertion failed")));
    assert!(!out.iter().any(|l| l.contains("other output")));
}

#[test]
fn diagnostics_keep_each_message_and_its_place() {
    let log = "   Compiling x\nwarning: unused variable: `a`\n  --> src/lib.rs:3:9\n  |\nerror: could not compile `x`\n";
    assert_eq!(
        diagnostics(log),
        [
            "warning: unused variable: `a`",
            "  --> src/lib.rs:3:9",
            "error: could not compile `x`"
        ]
    );
}

#[test]
fn status_reads_its_line() {
    assert_eq!(status("a\nryn-repair: status 101\n"), Some(101));
    assert_eq!(status("a\n"), None);
}

#[test]
fn the_newest_landings_in_a_row_that_did_not_reach_the_macos_vm() {
    let answer = "macos not-checked 600 s (the macOS VM did not answer: it passed its time limit)";
    let closed = "macos not-checked 0 s (the owner closed the macOS VM)";
    let output = format!(
        "d5884eb768 landed (macOS not checked)  Land a\n\
         dfdc7be824 landed (macOS not checked)  Land b\n\
         8175ac46c3 landed  Land c\n\
         00a78b62cc landed (macOS not checked)  Land d\n\
         macOS not checked: d5884eb768  Land a  2026-12-18T22:02:58+00:00: {answer}\n\
         macOS not checked: dfdc7be824  Land b  2026-12-18T21:33:18+00:00: {answer}\n\
         macOS not checked: 00a78b62cc  Land d  2026-12-18T21:04:10+00:00: {answer}\n"
    );
    // A landing with a macOS check ends the row.
    let row = vm_not_answering(&output);
    assert_eq!(row.len(), 2, "{row:?}");
    assert!(
        row[0].starts_with("macOS not checked: d5884eb768"),
        "{row:?}"
    );
    // Another reason ends the row too.
    let output = output.replacen(answer, closed, 1);
    assert_eq!(vm_not_answering(&output), Vec::<String>::new());
}

#[test]
fn the_row_of_a_vm_that_did_not_answer_reads_the_records_before_and_after_the_waits() {
    use ryn_land::macos::{WAIT, WAITS, came_in, waits_note};
    // The record of `tools/land` before the waits of 10 minutes (2026-12-20), and after them.
    let old = "macos not-checked 600 s (the macOS VM did not answer: it passed its time limit)";
    let waits = format!("macos not-checked 6000 s ({})", waits_note(WAITS, WAIT));
    let claims = format!(
        "macos not-checked 12 s (the macOS VM did not answer: exit status 1; wait {WAITS} of \
         {WAITS})"
    );
    let output = format!(
        "a000000001 landed (macOS not checked)  Land a\n\
         a000000002 landed (macOS not checked)  Land b\n\
         a000000003 landed (macOS not checked)  Land c\n\
         a000000004 landed  Land d\n\
         macOS not checked: a000000001  Land a  2026-12-21T10:00:00+00:00: {waits}\n\
         macOS not checked: a000000002  Land b  2026-12-21T08:00:00+00:00: {claims}\n\
         macOS not checked: a000000003  Land c  2026-12-19T22:00:00+00:00: {old}\n"
    );
    let row = vm_not_answering(&output);
    assert_eq!(row.len(), 3, "{row:?}");
    assert!(row[0].ends_with(&waits), "{row:?}");
    // A check whose VM came, and that did not run for another reason, ends the row.
    let came = format!(
        "macos not-checked 3000 s (the build in the macOS VM passed its time limit of 45 min; {})",
        came_in(2, WAITS)
    );
    let output = output.replacen(&claims, &came, 1);
    assert_eq!(vm_not_answering(&output).len(), 1);
}

#[test]
fn not_compiled_names_each_package_of_cargo_once() {
    let log = "    Checking ryn-a v0.1.0\nerror: unused import: `x`\n\
               error: could not compile `ryn-a` (lib) due to 1 previous error\n\
               error: could not compile `ryn-a` (lib test) due to 1 previous error\n\
               error: could not compile `ryn-b` (bin \"b\") due to 2 previous errors\n";
    assert_eq!(not_compiled(log), ["ryn-a", "ryn-b"]);
    assert!(not_compiled("error: unused import\n").is_empty());
}

#[test]
fn a_fault_of_the_machine_is_a_line_that_is_not_a_warning() {
    let log = "warning: spurious network error (2 tries remaining): [6] Could not resolve host\n\
               error: failed to write x: No space left on device (os error 28)\n";
    assert_eq!(
        machine_fault(log),
        Some("error: failed to write x: No space left on device (os error 28)")
    );
    assert_eq!(
        machine_fault("warning: spurious network error: Could not resolve host"),
        None
    );
}

#[test]
fn the_members_come_from_cargo_metadata() {
    let json = r#"{"workspace_root":"/t","packages":[
        {"name":"ryn-a","manifest_path":"/t/crates/ryn-a/Cargo.toml",
         "targets":[{"name":"ryn_a"},{"name":"ryn-a"},{"name":"checks"}]},
        {"name":"ryn-b","manifest_path":"/t/tools/b/Cargo.toml"}]}"#;
    let member = |name: &str, folder: &str, targets: &[&str]| Member {
        name: name.into(),
        folder: folder.into(),
        targets: targets.iter().map(|t| (*t).to_owned()).collect(),
    };
    assert_eq!(
        members(json),
        Ok(vec![
            member("ryn-a", "crates/ryn-a", &["ryn_a", "ryn_a", "checks"]),
            member("ryn-b", "tools/b", &[])
        ])
    );
    assert!(members("not json").is_err());
}

#[test]
fn the_diagnostics_of_a_member_come_first() {
    let log = "error: b\n  --> crates/ryn-ab/src/lib.rs:1:1\nwarning: a\n  --> crates/ryn-a/src/x.rs:2:2\n\
               error: could not compile `ryn-a` (lib)\n";
    let a = Member {
        name: "ryn-a".into(),
        folder: "crates/ryn-a".into(),
        targets: Vec::new(),
    };
    assert_eq!(
        diagnostics_of(log, &a),
        [
            "warning: a",
            "  --> crates/ryn-a/src/x.rs:2:2",
            "error: could not compile `ryn-a` (lib)",
            "error: b",
            "  --> crates/ryn-ab/src/lib.rs:1:1",
        ]
    );
    assert_eq!(diagnostics(log).len(), 5);
}
