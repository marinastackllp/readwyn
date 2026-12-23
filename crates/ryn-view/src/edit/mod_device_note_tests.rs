//! The footer says that the e-reader keeps the old details only for a change that a send of
//! the book gives that e-reader.

use super::tests::middlemarch;
use super::*;
use ryn_api::{DeviceContents, DeviceInfo, DeviceKind, FileInfo, Format};

fn sheet_on(kind: DeviceKind, detail: &BookDetail) -> EditForm {
    let mut state = ViewState::default();
    state.library.current = Some(LibraryId("books".into()));
    state.sync.set_devices(vec![DeviceInfo {
        name: "E-reader".into(),
        model: Some(format!("{} Model", kind.maker())),
        kind,
        ..DeviceInfo::default()
    }]);
    state.sync.device_contents = Some(DeviceContents {
        in_library: vec![detail.row.id],
        ..DeviceContents::default()
    });
    state.edit_form(detail).unwrap()
}

/// True if the footer has the note after `change` alone.
fn noted(kind: DeviceKind, detail: &BookDetail, change: impl Fn(&mut EditForm)) -> bool {
    let mut form = sheet_on(kind, detail);
    change(&mut form);
    assert_eq!(form.changes(), 1);
    let note = form.summary_parts().1;
    assert_eq!(form.summary().contains(kind.maker()), note.is_some());
    note.is_some()
}

#[test]
fn a_change_that_no_send_carries_has_no_note() {
    let detail = middlemarch();
    for kind in [
        DeviceKind::Kobo,
        DeviceKind::AndroidTolino,
        DeviceKind::Kindle,
    ] {
        assert!(!noted(kind, &detail, |f| f.set_cover(None, None)));
        assert!(!noted(kind, &detail, |f| f.set_voice(Some("en-AU".into()))));
        assert!(!noted(kind, &detail, |f| f.values.published = "1871".into()));
        assert!(!noted(kind, &detail, |f| f.values.pages = "904".into()));
        assert!(!noted(kind, &detail, |f| f.values.tags = vec!["x".into()]));
        assert!(noted(kind, &detail, |f| f.values.title = "Emma".into()));
        assert!(noted(kind, &detail, |f| f.values.authors = vec!["A".into()]));
        assert!(noted(kind, &detail, |f| {
            f.values.language = Some("deu".into())
        }));
    }
}

#[test]
fn a_kindle_gets_no_series_publisher_or_description() {
    let detail = middlemarch();
    let changes: [fn(&mut EditForm); 3] = [
        |f| f.values.series = "Classics".into(),
        |f| f.values.publisher = "Norton".into(),
        |f| f.values.description = "A town.".into(),
    ];
    for change in changes {
        assert!(!noted(DeviceKind::Kindle, &detail, change));
        assert!(noted(DeviceKind::Kobo, &detail, change));
        assert!(noted(DeviceKind::AndroidTolino, &detail, change));
    }
}

#[test]
fn a_comic_goes_to_the_device_without_its_details() {
    let mut comic = middlemarch();
    comic.row.formats = vec![Format::Cbz];
    comic.files = vec![FileInfo {
        format: Format::Cbz,
        path: "/books/c.cbz".into(),
        content_hash: "c".into(),
        size: 1,
        original_name: None,
        converted_from: None,
        added: None,
    }];
    assert!(!noted(DeviceKind::Kobo, &comic, |f| {
        f.values.title = "Emma".into()
    }));
}
