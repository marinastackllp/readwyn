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
    assert!(adds_a_line(&format!("{head}@@ -3 +3 @@\n-Old.\n+New.\n")));
    // A text that starts with two plus signs is a line, not the header of a file.
    assert!(adds_a_line(&format!("{head}@@ -3,0 +4 @@\n+++ b\n")));
}
