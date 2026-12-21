use super::{dark, picture};

/// The cover of a sample book is the file of the repository, also if the folder outside git
/// holds a picture with the same ID: a board never shows the cover of a publisher for it.
#[test]
fn a_cover_of_the_repository_wins_over_a_picture_outside_git() {
    let dir = tempfile::tempdir().unwrap();
    let (drawn, cache) = (dir.path().join("drawn"), dir.path().join("cache"));
    for folder in [&drawn, &cache] {
        std::fs::create_dir(folder).unwrap();
    }
    std::fs::write(drawn.join("ab12.jpg"), b"drawn").unwrap();
    std::fs::write(cache.join("ab12.jpg"), b"other").unwrap();
    std::fs::write(cache.join("cd34.png"), b"scene").unwrap();
    let folders = [drawn, cache];
    assert_eq!(
        picture(&folders, "ab12"),
        Some(("image/jpeg", b"drawn".to_vec()))
    );
    // A picture that the repository does not hold (a view of the 3D library).
    assert_eq!(
        picture(&folders, "cd34"),
        Some(("image/png", b"scene".to_vec()))
    );
    assert_eq!(picture(&folders, "ef56"), None);
}

#[test]
fn the_dark_scheme_changes_every_light_class_and_keeps_the_links() {
    let page = r#"<div class="desk light"><div class="win light l3d"><a class="nav" href="Library.dc.html">Library</a><p class="lighter">x</p></div></div>"#;
    assert_eq!(
        dark(page),
        r#"<div class="desk dark"><div class="win dark l3d"><a class="nav" href="Library.dc.html?dark">Library</a><p class="lighter">x</p></div></div>"#
    );
}
