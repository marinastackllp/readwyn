use super::*;
use crate::test_files::{grey_png, row};

fn assert_clean_thumbnail(picture: Option<PathBuf>, cover: &Path, case: &str) {
    let picture = picture.expect(case);
    assert_ne!(picture, cover, "{case}");
    let bytes = fs::read(&picture).unwrap();
    assert!(raster::window_decodes_as_is(&bytes), "{case}");
    let header = raster::header(&bytes).unwrap();
    assert_eq!((header.width, header.height), (30, 45), "{case}");
}

fn profile() -> Option<Vec<u8>> {
    Some(vec![0; 64 << 10])
}

#[test]
fn a_small_png_cover_with_a_colour_profile_or_many_text_chunks_gets_a_thumbnail_of_its_own_size() {
    let texts = raster::MAX_KEPT_PNG_CHUNKS + 1;
    for (case, png) in [
        ("a colour profile", grey_png(30, 45, profile(), 0)),
        ("many text chunks", grey_png(30, 45, None, texts)),
    ] {
        let dir = tempfile::tempdir().unwrap();
        let cover = dir.path().join("0123456789abcdef.png");
        fs::write(&cover, png).unwrap();
        for (folder, size) in [("grid", GRID), ("book", BOOK)] {
            let picture = checked_thumbnail(&dir.path().join(folder), &cover, size);
            assert_clean_thumbnail(picture, &cover, &format!("{case}, {folder}"));
        }
    }
}

#[test]
fn a_small_png_cover_that_the_window_decodes_as_it_is_stays_its_own_thumbnail() {
    let dir = tempfile::tempdir().unwrap();
    let thumbs = dir.path().join("thumbs");
    let cover = dir.path().join("0123456789abcdef.png");
    fs::write(&cover, grey_png(30, 45, None, 2)).unwrap();
    for size in [GRID, BOOK] {
        assert_eq!(
            checked_thumbnail(&thumbs, &cover, size),
            Some(cover.clone())
        );
    }
    assert!(!thumbs.exists());
    let decoded = decode_cover(&cover, 30, 45).unwrap().unwrap();
    assert_eq!((decoded.width(), decoded.height()), (30, 45));
}

#[test]
fn an_index_file_of_another_form_is_not_trusted() {
    for form in ["", "thumbs-3 "] {
        let dir = tempfile::tempdir().unwrap();
        let cover = dir.path().join("0123456789abcdef.png");
        fs::write(&cover, grey_png(30, 45, profile(), 0)).unwrap();
        let thumbs = dir.path().join("thumbs");
        fs::create_dir(&thumbs).unwrap();
        let since = modified(&thumbs)
            .unwrap()
            .duration_since(SystemTime::UNIX_EPOCH)
            .unwrap();
        let (secs, nanos) = (since.as_secs(), since.subsec_nanos());
        fs::write(
            index_file(&thumbs),
            format!("{form}{secs} {nanos}\n0123456789abcdef\t\n"),
        )
        .unwrap();
        let mut rows = [row(1, Some(cover.clone()))];
        add_thumbnails(&thumbs, rows.iter_mut(), &KnownThumbs::default());
        let [row] = rows;
        assert_clean_thumbnail(row.thumb_path, &cover, &format!("form {form:?}"));
    }
}
