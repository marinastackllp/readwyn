use super::*;
use ryn_fixtures::books::{self, BookSpec};

pub(super) fn details(title: &str) -> PackageDetails {
    PackageDetails {
        title: title.into(),
        authors: vec!["Susanna Clarke".into()],
        ..PackageDetails::default()
    }
}

/// Writes the EPUB of `spec` and the KEPUB that a send makes of it with `title`.
pub(super) fn sent(dir: &Path, spec: &BookSpec, title: &str) -> (std::path::PathBuf, Vec<u8>) {
    let epub = dir.join(format!("{}.epub", spec.title));
    fs::write(&epub, books::epub(spec)).unwrap();
    let kepub = crate::kepubify::device_book(&epub, true, &details(title)).unwrap();
    (epub, kepub)
}

#[test]
fn a_new_title_changes_only_the_package_document() {
    let dir = tempfile::tempdir().unwrap();
    let spec = BookSpec::new("Piranesi", "Susanna Clarke");
    let (_, first) = sent(dir.path(), &spec, "Piranesi");
    let (_, second) = sent(dir.path(), &spec, "Piranesi: A Novel");
    assert_ne!(first, second);
    let on_device = dir.path().join("on-device.kepub.epub");
    fs::write(&on_device, &first).unwrap();
    assert!(only_package_differs(&on_device, &second).unwrap());
}

#[test]
fn a_changed_chapter_is_more_than_the_package_document() {
    let dir = tempfile::tempdir().unwrap();
    let spec = BookSpec::new("Piranesi", "Susanna Clarke");
    let mut changed = spec.clone();
    changed.chapters = vec![vec!["Another first line.".into()]];
    let (_, first) = sent(dir.path(), &spec, "Piranesi");
    let (_, second) = sent(dir.path(), &changed, "Piranesi");
    let on_device = dir.path().join("on-device.kepub.epub");
    fs::write(&on_device, &first).unwrap();
    assert!(!only_package_differs(&on_device, &second).unwrap());
    // A file that is no EPUB is not the same book either.
    fs::write(&on_device, b"not a zip").unwrap();
    assert!(!only_package_differs(&on_device, &first).unwrap());
}

#[test]
fn the_details_go_into_the_columns_that_the_layout_has() {
    let change = DetailsChange {
        content_id: "file:///mnt/onboard/Books/A.kepub.epub".into(),
        details: PackageDetails {
            series: Some(ryn_api::SeriesRef {
                name: "House".into(),
                index: 2.0,
            }),
            ..details("Piranesi")
        },
        file_size: 1234,
    };
    let names = |version: u32| {
        let conn = Connection::open_in_memory().unwrap();
        ryn_fixtures::kobo::KoboLayout::new(version).create_tables(&conn);
        let layout = Layout::read(&conn).unwrap();
        values(&layout, &change)
            .into_iter()
            .map(|(column, _)| column)
            .collect::<Vec<_>>()
    };
    // Database version 126 (firmware 3.19) has no `SeriesNumberFloat`; no details give a
    // language, so `Language` stays.
    assert_eq!(
        names(126),
        [
            "Title",
            "Attribution",
            "Description",
            "Publisher",
            "Series",
            "SeriesNumber",
            "___FileSize"
        ]
    );
    assert!(names(176).contains(&"SeriesNumberFloat"));
}
