use super::*;

#[test]
fn each_name_of_a_step_is_bold() {
    let line = "On goodreads.com, open My Books, then Import and export.";
    let ranges = bold_ranges(line, &["Import and export", "My Books"]);
    let bold: Vec<&str> = ranges.iter().map(|r| &line[r.clone()]).collect();
    assert_eq!(bold, vec!["My Books", "Import and export"]);
}
