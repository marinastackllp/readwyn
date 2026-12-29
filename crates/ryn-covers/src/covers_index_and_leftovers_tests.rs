use super::*;
use crate::test_files::{grey_png, row};

#[test]
fn the_list_after_a_start_takes_each_thumbnail_from_the_index_file() {
    let dir = tempfile::tempdir().unwrap();
    let thumbs = dir.path().join("thumbs");
    fs::create_dir(&thumbs).unwrap();
    let write = |name: &str, bytes: Vec<u8>| {
        let cover = dir.path().join(name);
        fs::write(&cover, bytes).unwrap();
        cover
    };
    let profile = write("a.png", grey_png(30, 45, Some(vec![0; 1 << 10]), 0));
    let small = write("b.png", grey_png(30, 45, None, 0));
    let broken = write("c.png", b"no picture".to_vec());
    let list = || {
        let mut rows = [&profile, &small, &broken].map(|cover| row(1, Some(cover.clone())));
        add_thumbnails(&thumbs, rows.iter_mut(), &KnownThumbs::default());
        rows.map(|row| row.thumb_path)
    };
    let expected = [Some(thumbs.join("a.jpg")), Some(small.clone()), None];
    assert_eq!(list(), expected);

    for cover in [&profile, &small] {
        fs::remove_file(cover).unwrap();
    }
    fs::write(&broken, grey_png(30, 45, None, 0)).unwrap();
    assert_eq!(list(), expected);
}

#[test]
fn a_sweep_removes_the_temporary_files_of_a_stopped_process() {
    let cache = tempfile::tempdir().unwrap();
    let covers = cache.path().join("home").join("covers");
    let grid = covers.join("grid");
    fs::create_dir_all(&grid).unwrap();
    let stopped = ".a.999999999-1f.tmp";
    let running = format!(".a.{}-1f.tmp", std::process::id());
    for folder in [&covers, &grid] {
        for name in [stopped, running.as_str(), "a.jpg"] {
            fs::write(folder.join(name), b"x").unwrap();
        }
    }
    sweep(cache.path(), &ryn_api::LibraryId("home".into()));
    for folder in [&covers, &grid] {
        assert!(!folder.join(stopped).exists(), "{}", folder.display());
        assert!(folder.join(&running).exists(), "{}", folder.display());
        assert!(folder.join("a.jpg").exists(), "{}", folder.display());
    }
}

#[test]
fn a_thumbnail_that_does_not_save_leaves_no_temporary_file() {
    let dir = tempfile::tempdir().unwrap();
    let cover = dir.path().join("a.png");
    fs::write(&cover, grey_png(60, 90, None, 0)).unwrap();
    let thumbs = dir.path().join("thumbs");
    fs::create_dir_all(thumbs.join("a.jpg").join("full")).unwrap();
    let small_box = ThumbBox {
        width: 32,
        height: 48,
    };
    assert_eq!(
        checked_thumbnail(&thumbs, &cover, small_box),
        Some(cover.clone())
    );
    let left: Vec<_> = fs::read_dir(&thumbs)
        .unwrap()
        .map(|entry| entry.unwrap().file_name())
        .collect();
    assert_eq!(left, ["a.jpg"]);
}
