use super::*;
use crate::test_files::row;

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
        let expected = match id % 3 {
            _ if id % 7 == 0 => None,
            0 => Some(thumbs.join(format!("{id:016x}.jpg"))),
            1 => Some(cover(id)),
            _ => None,
        };
        assert_eq!(row.thumb_path, expected, "book {id}");
    }
}
