use super::*;

fn entry(branch: &str, verdict: Verdict, id: &str, text: &str) -> Entry {
    Entry {
        branch: branch.to_owned(),
        verdict,
        id: id.to_owned(),
        text: text.to_owned(),
    }
}

#[test]
fn an_entry_reads_back_and_stays_on_one_line() {
    let written = entry(
        "sid/x",
        Verdict::Rejected,
        "0123",
        "Merge it\n\twith the rule.",
    );
    assert_eq!(
        Entry::parse(&written.line()),
        Some(entry(
            "sid/x",
            Verdict::Rejected,
            "0123",
            "Merge it with the rule."
        ))
    );
    let approved = entry("sid/x", Verdict::Approved, "0123", "");
    assert_eq!(Entry::parse(&approved.line()), Some(approved));
    assert_eq!(Entry::parse("sid/x\tperhaps\t0123\t"), None);
}

#[test]
fn the_newest_verdict_on_the_same_text_decides() {
    let mut entries = vec![entry("a", Verdict::Approved, "1", "")];
    assert!(approval(&entries, "a", "1").is_some());
    assert!(approval(&entries, "a", "2").is_none());
    assert!(approval(&entries, "b", "1").is_none());
    entries.push(entry("a", Verdict::Rejected, "1", "Too long"));
    assert!(approval(&entries, "a", "1").is_none());
    entries.push(entry("a", Verdict::Owner, "1", "Keep it"));
    assert!(approval(&entries, "a", "1").is_some());
}

#[test]
fn the_passes_count_from_the_last_approval_of_the_branch() {
    let entries = [
        entry("a", Verdict::Rejected, "1", "one"),
        entry("a", Verdict::Approved, "2", ""),
        entry("a", Verdict::Rejected, "3", "two"),
        entry("b", Verdict::Rejected, "4", "other"),
        entry("a", Verdict::Rejected, "5", "three"),
    ];
    assert_eq!(rejections(&entries, "a"), ["two", "three"]);
}

#[test]
fn only_a_line_with_text_is_an_addition() {
    let head = "diff --git a/docs/x.md b/docs/x.md\n--- a/docs/x.md\n+++ b/docs/x.md\n";
    assert!(!adds_a_line(&format!("{head}@@ -3,2 +2,0 @@\n-Old.\n-\n")));
    assert!(!adds_a_line(&format!("{head}@@ -3 +3 @@\n-Old.\n+\n")));
    let deletion = format!("{head}@@ -3 +2,0 @@\n-Old.\n");
    assert!(!adds_a_line(&deletion.repeat(2)));
    assert!(adds_a_line(&format!("{head}@@ -3 +3 @@\n-Old.\n+New.\n")));
    assert!(adds_a_line(&format!("{head}@@ -3,0 +4 @@\n+++ b\n")));
}

#[test]
fn a_comment_line_has_the_mark_of_its_language() {
    for (path, line) in [
        ("crates/a/src/lib.rs", "    /// Doc."),
        ("tools/a/src/main.rs", "//! Top."),
        ("fuzz/a/x.rs", "/* Old. */"),
        ("crates/ryn-render3d/shaders/ao.metal", "// Note."),
        ("site/static/css/site.css", "/* Note. */"),
        ("tools/land", "# Note."),
        ("Cargo.toml", "# Note."),
        ("tools/windows-driver/guest/prepare-test.ps1", "# Note."),
    ] {
        assert!(is_comment(path, line), "{path}: {line}");
    }
    for (path, line) in [
        ("crates/a/src/lib.rs", "let a = 1; // Beside."),
        ("crates/a/src/lib.rs", "#[test]"),
        ("crates/a/src/lib.rs", ""),
        ("tools/land", "#!/usr/bin/env bash"),
        ("vendor/gpui/src/lib.rs", "// Note."),
        ("locales/en/about.ftl", "# Note."),
        ("docs/information/text.md", "# Text"),
        ("site/templates/base.html", "// Note."),
        ("crates/a/tests/fixtures/a.js", "// Note."),
    ] {
        assert!(!is_comment(path, line), "{path}: {line}");
    }
}

#[test]
fn the_comment_lines_of_a_diff_keep_their_file() {
    let diff = "diff --git a/crates/a/src/x.rs b/crates/a/src/x.rs\n\
                --- a/crates/a/src/x.rs\n+++ b/crates/a/src/x.rs\n\
                @@ -1,2 +1,2 @@\n-// Old.\n+    // New.\n+fn a() {}\n\
                diff --git a/crates/a/src/y.rs b/crates/a/src/y.rs\n\
                --- a/crates/a/src/y.rs\n+++ /dev/null\n@@ -1 +0,0 @@\n-/// Gone.\n\
                diff --git a/tools/start b/tools/start\n\
                --- a/tools/start\n+++ b/tools/start\n@@ -1,0 +2 @@\n+# Starts.\n";
    assert_eq!(
        comment_changes(diff),
        CommentChanges {
            added: vec![
                ("crates/a/src/x.rs".to_owned(), "// New.".to_owned()),
                ("tools/start".to_owned(), "# Starts.".to_owned()),
            ],
            removed: 2,
        }
    );
}

#[test]
fn the_text_of_the_branch_and_of_a_reviewer_reaches_the_task_unchanged() {
    let git = Git {
        dir: "/checkout".into(),
    };
    let changes = Changes {
        base: "main".into(),
        id: "0123".into(),
        files: vec!["docs/{list}.md".into()],
        comments: vec![("a.rs".into(), "// {base} {earlier} {id}".into())],
    };
    let text = task(&git, "branch", &changes, &["write {parts} and {pass}"]);
    assert!(text.contains("docs/{list}.md"), "{text}");
    assert!(text.contains("// {base} {earlier} {id}"), "{text}");
    assert!(text.contains("write {parts} and {pass}"), "{text}");
}
