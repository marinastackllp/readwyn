use super::*;

#[test]
fn the_parts_of_a_path_join_with_a_slash() {
    let path: std::path::PathBuf = ["documents", "Dune.sdr", "Dune.mbp"].iter().collect();
    assert_eq!(slash_path(&path), "documents/Dune.sdr/Dune.mbp");
    assert_eq!(slash_path(Path::new("one")), "one");
    assert_eq!(slash_path(Path::new("")), "");
}

#[cfg(windows)]
#[test]
fn a_backslash_of_windows_is_a_separator() {
    assert_eq!(
        slash_path(Path::new(r"documents\My Clippings.txt")),
        "documents/My Clippings.txt"
    );
}
