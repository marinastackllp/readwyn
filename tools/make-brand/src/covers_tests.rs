use super::*;

/// Each file of `design/quire/covers/` is a cover that this program draws: nobody puts a
/// picture of the cover of a publisher there, and nobody edits a cover by hand.
#[test]
fn the_covers_are_the_committed_files() {
    let Some(root) = ryn_test_rules::tree::source_tree() else {
        return;
    };
    let folder = root.join(FOLDER);
    let drawings = drawings(&root.join(FONT_FOLDER)).expect("the covers");
    let committed = std::fs::read_dir(&folder).unwrap().count();
    assert_eq!(drawings.len(), committed);
    for (name, content) in drawings {
        let file = std::fs::read(folder.join(&name)).unwrap();
        assert!(
            content == file,
            "{name} differs from what the program draws: run cargo run --release -p \
             ryn-make-brand -- covers"
        );
    }
}

#[test]
fn each_cover_has_its_own_id() {
    let mut ids: Vec<&str> = COVERS.iter().map(|cover| cover.id).collect();
    ids.sort_unstable();
    ids.dedup();
    assert_eq!(ids.len(), COVERS.len());
}

/// A line of a title or of an author never leaves the margins of the cover: a line that is
/// too wide for its room gets a smaller size.
#[test]
fn a_long_line_gets_a_smaller_size() {
    let Some(root) = ryn_test_rules::tree::source_tree() else {
        return;
    };
    let data = FONTS.map(|name| std::fs::read(root.join(FONT_FOLDER).join(name)).unwrap());
    let faces = Faces::new(&data).unwrap();
    let wide = Text::new(
        &faces.title,
        &["A title of many words on one line".to_owned()],
        TITLE,
        82.0,
        0.0,
        1.08,
    );
    assert!(wide.width() <= 82.0 + 1e-6, "{}", wide.width());
    let short = Text::new(&faces.title, &["Emma".to_owned()], TITLE, 82.0, 0.0, 1.08);
    assert!(short.width() < 60.0);
    assert!(short.cap > wide.cap);
}
