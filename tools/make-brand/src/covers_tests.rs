use super::*;

/// The largest and the mean difference of a colour between the drawing and the committed file, both
/// 48 x 72 px.
fn difference(cover: &Cover, faces: &Faces<'_>, folder: &Path) -> (u8, f64) {
    let (width, height) = (PX.0 / 10, PX.1 / 10);
    let drawing = raster::render_size(&cover_svg(cover, faces), width, height).unwrap();
    let file = std::fs::read(folder.join(format!("{}.jpg", cover.id))).unwrap();
    let committed = image::load_from_memory(&file).unwrap();
    assert_eq!((committed.width(), committed.height()), PX, "{}", cover.id);
    let committed = committed.thumbnail_exact(width, height).into_rgba8();
    let colours = drawing.iter().zip(committed.iter());
    let differences: Vec<u8> = colours.map(|(a, b)| a.abs_diff(*b)).collect();
    let sum: f64 = differences.iter().copied().map(f64::from).sum();
    let largest = differences.iter().copied().max().unwrap();
    (largest, sum / differences.len() as f64)
}

#[test]
fn each_committed_cover_shows_its_drawing() {
    let Some(root) = ryn_test_rules::tree::source_tree() else {
        return;
    };
    let mut ids = std::collections::BTreeSet::new();
    for cover in &COVERS {
        assert!(ids.insert(cover.id), "two covers have the id {}", cover.id);
    }
    let data = FONTS.map(|name| std::fs::read(root.join(FONT_FOLDER).join(name)).unwrap());
    let faces = Faces::new(&data).unwrap();
    for cover in &COVERS {
        let (largest, mean) = difference(cover, &faces, &root.join(FOLDER));
        assert!(
            largest < 64 && mean < 5.0,
            "{} differs from what the program draws: run cargo run --release -p \
             ryn-make-brand -- covers",
            cover.id
        );
    }
}

/// Runs each day: the encoder of the JPEG files takes seconds.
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
