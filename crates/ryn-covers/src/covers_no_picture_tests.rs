//! A cover that the core cannot make a thumbnail of gives the UI no picture: the UI decodes
//! a picture in full, without the limits of the core, and a GIF header before other bytes
//! can claim gigapixels.

use ryn_api::{BookId, Timestamp};

use super::*;

/// A GIF header of 20,517 x 17,988 pixels (the size that the bytes `%PDF` give), over
/// `MAX_COVER_PIXELS`, then the end of the GIF.
fn huge_gif() -> Vec<u8> {
    let mut gif = b"GIF89a".to_vec();
    gif.extend(20_517u16.to_le_bytes());
    gif.extend(17_988u16.to_le_bytes());
    gif.extend([0, 0, 0, 0x3b]);
    gif
}

fn row(cover: &Path) -> BookRow {
    BookRow {
        id: BookId(1),
        title: "The Left Hand of Darkness".into(),
        authors: vec!["Ursula K. Le Guin".into()],
        series: None,
        status: None,
        shelves: Vec::new(),
        rating: None,
        percent_read: None,
        last_read: None,
        date_added: Timestamp(1),
        languages: Vec::new(),
        formats: Vec::new(),
        readable: true,
        cover_path: Some(cover.to_owned()),
        thumb_path: None,
        highlights: 0,
        notes: 0,
        reviewed: false,
        series_group: None,
    }
}

#[test]
fn a_cover_over_the_pixel_limit_has_no_thumbnail() {
    let dir = tempfile::tempdir().unwrap();
    let cover = dir.path().join("0123456789abcdef.gif");
    fs::write(&cover, huge_gif()).unwrap();
    let thumbs = dir.path().join("thumbs");
    assert_eq!(checked_thumbnail(&thumbs, &cover, GRID), None);
    assert_eq!(checked_thumbnail(&thumbs, &cover, BOOK), None);
}

#[test]
fn a_row_with_a_cover_over_the_pixel_limit_gets_no_thumbnail() {
    let dir = tempfile::tempdir().unwrap();
    let cover = dir.path().join("0123456789abcdef.gif");
    fs::write(&cover, huge_gif()).unwrap();
    let thumbs = dir.path().join("thumbs");
    fs::create_dir_all(&thumbs).unwrap();
    let known = KnownThumbs::default();
    // The first list checks the cover; the second takes what the core knows.
    for _ in 0..2 {
        let mut rows = [row(&cover)];
        add_thumbnails(&thumbs, rows.iter_mut(), &known);
        assert_eq!(rows[0].thumb_path, None);
    }
    // A new process reads what the core knows from the index file.
    let mut rows = [row(&cover)];
    add_thumbnails(&thumbs, rows.iter_mut(), &KnownThumbs::default());
    assert_eq!(rows[0].thumb_path, None);
}

#[test]
fn an_index_file_of_the_old_form_is_not_trusted() {
    let dir = tempfile::tempdir().unwrap();
    let cover = dir.path().join("0123456789abcdef.gif");
    fs::write(&cover, huge_gif()).unwrap();
    let thumbs = dir.path().join("thumbs");
    fs::create_dir_all(&thumbs).unwrap();
    // The old form: the time of the folder without `INDEX_FORM`, and the cover as its own
    // thumbnail.
    let since = modified(&thumbs)
        .unwrap()
        .duration_since(SystemTime::UNIX_EPOCH)
        .unwrap();
    fs::write(
        index_file(&thumbs),
        format!(
            "{} {}\n0123456789abcdef\t\n",
            since.as_secs(),
            since.subsec_nanos()
        ),
    )
    .unwrap();
    let mut rows = [row(&cover)];
    add_thumbnails(&thumbs, rows.iter_mut(), &KnownThumbs::default());
    assert_eq!(rows[0].thumb_path, None);
}

/// The open of a library reads the index file on a thread of its own
/// (`KnownThumbs::load`): the first list then finds what the core knows, and reads no file.
/// A second load keeps what the core knows.
#[test]
fn a_load_reads_the_index_file_once() {
    let dir = tempfile::tempdir().unwrap();
    let cover = dir.path().join("0123456789abcdef.gif");
    fs::write(&cover, huge_gif()).unwrap();
    let thumbs = dir.path().join("thumbs");
    fs::create_dir_all(&thumbs).unwrap();
    let mut rows = [row(&cover)];
    add_thumbnails(&thumbs, rows.iter_mut(), &KnownThumbs::default());
    let known_stem = |known: &KnownThumbs| {
        known
            .0
            .lock()
            .get(&thumbs)
            .is_some_and(|k| k.thumbs.contains_key("0123456789abcdef"))
    };

    let known = KnownThumbs::default();
    known.load(&thumbs);
    assert!(known_stem(&known), "the load read the index file");
    fs::write(index_file(&thumbs), "").unwrap();
    known.load(&thumbs);
    assert!(known_stem(&known), "a second load reads no file");
}
