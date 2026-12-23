//! The lookups of a long list in the index of the thumbnails, in parts at once
//! (`known_paths`).

use ryn_api::{BookId, Timestamp};

use super::*;

fn row(id: u64, cover: Option<PathBuf>) -> BookRow {
    BookRow {
        id: BookId(id),
        title: format!("Book {id}"),
        authors: Vec::new(),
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
        cover_path: cover,
        thumb_path: None,
        highlights: 0,
        notes: 0,
        reviewed: false,
        series_group: None,
    }
}

/// A list of more than `PARALLEL_LOOKUPS` rows gets, for each row in its place, the
/// thumbnail that the index knows: a file, the cover, no picture, or none for a row
/// without a cover.
#[test]
fn each_row_of_a_long_list_gets_the_thumbnail_that_the_index_knows() {
    let dir = tempfile::tempdir().unwrap();
    let thumbs = dir.path().join("thumbs");
    fs::create_dir_all(&thumbs).unwrap();
    let count = PARALLEL_LOOKUPS as u64 + 101;
    let cover = |id: u64| dir.path().join(format!("{id:016x}.jpg"));
    let thumb = |id: u64| match id % 3 {
        0 => Thumb::File(format!("{id:016x}.jpg")),
        1 => Thumb::Cover,
        _ => Thumb::NoPicture,
    };
    let known = KnownThumbs::default();
    known.0.lock().insert(
        thumbs.clone(),
        Known {
            modified: modified(&thumbs),
            thumbs: (1..=count)
                .map(|id| (format!("{id:016x}"), thumb(id)))
                .collect(),
        },
    );
    let mut rows: Vec<BookRow> = (1..=count)
        .map(|id| row(id, (id % 7 != 0).then(|| cover(id))))
        .collect();
    add_thumbnails(&thumbs, rows.iter_mut(), &known);
    for row in &rows {
        let id = row.id.0;
        let expected = if id % 7 == 0 {
            None
        } else {
            thumb(id).path(&thumbs, &cover(id))
        };
        assert_eq!(row.thumb_path, expected, "book {id}");
    }
}
