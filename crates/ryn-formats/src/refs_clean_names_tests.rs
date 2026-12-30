use std::collections::HashSet;

use super::*;

#[test]
fn a_path_that_is_not_clean_gets_each_part_cleaned() {
    assert_eq!(
        clean_archive_path("OEBPS/images/Payment\u{202E}gpj.exe\u{200B}.png"),
        "OEBPS/images/Paymentgpj.exe.png"
    );
    assert_eq!(
        clean_archive_path("OEBPS/images/line\nbreak\rtab\t.png"),
        "OEBPS/images/line break tab .png"
    );
    assert_eq!(clean_archive_path("OEBPS/\u{202E}/a.png"), "OEBPS/_/a.png");
    assert_eq!(
        clean_archive_path("OEBPS/images/a.png"),
        "OEBPS/images/a.png"
    );
}

#[test]
fn two_files_never_get_one_clean_path() {
    let paths = ["a.png", "a\u{200B}.png", "A\u{200B}.png", "b\u{202E}.png"];
    let mut taken: HashSet<String> = paths.iter().map(|p| p.to_ascii_lowercase()).collect();
    let renamed = Renamed::clean(paths, &mut taken);
    assert_eq!(renamed.get_exact("a.png"), None);
    assert_eq!(
        renamed.get_exact("a\u{200B}.png").map(String::as_str),
        Some("a-1.png")
    );
    assert_eq!(
        renamed.get_exact("A\u{200B}.png").map(String::as_str),
        Some("A-2.png")
    );
    assert_eq!(
        renamed.get("B\u{202E}.PNG").map(String::as_str),
        Some("b.png")
    );
}

#[test]
fn many_files_of_one_clean_path_get_their_paths_in_linear_time() {
    const FILES: usize = 250;
    let hidden = |n: usize| -> String {
        let bits = (0..10).map(|bit| ['\u{200B}', '\u{202E}'][n >> bit & 1]);
        bits.collect()
    };
    let paths: Vec<String> = (0..4 * FILES)
        .map(|n| format!("a{}.png", hidden(n)))
        .collect();
    ryn_test_rules::cpu::assert_linear(
        "the clean paths of many files",
        FILES,
        |files| &paths[..files],
        |paths| {
            let mut taken = paths.iter().cloned().collect();
            let renamed = Renamed::clean(paths.iter().map(String::as_str), &mut taken);
            let new: HashSet<&String> = renamed.iter().map(|(_, new)| new).collect();
            assert_eq!(new.len(), paths.len());
        },
    );
}

#[test]
fn a_reference_to_a_renamed_file_gets_its_new_path() {
    let mut taken = HashSet::new();
    let renamed = Renamed::clean(["OEBPS/images/line\nbreak.png"], &mut taken);
    let html = "<p><img src=\"../images/line%0Abreak.png\" alt=\"\"/><img src=\"../images/other.png\"/></p>";
    let out = rewrite_markup(
        html,
        "OEBPS/text/c1.xhtml",
        "OEBPS/text/c1.xhtml",
        &mut |path, fragment| renamed.target(path, fragment),
    );
    assert_eq!(
        out,
        "<p><img src=\"../images/line%20break.png\" alt=\"\"/><img src=\"../images/other.png\"/></p>"
    );
}
