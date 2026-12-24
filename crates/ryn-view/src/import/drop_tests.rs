use super::*;

fn check(name: &str, format: Option<Format>) -> FileCheck {
    FileCheck {
        path: PathBuf::from("/Users/me/Downloads").join(name),
        format,
        folder: false,
    }
}

fn row(name: &str, kind: &str, skipped: bool) -> DropRow {
    DropRow {
        name: name.into(),
        kind: kind.into(),
        skipped,
    }
}

#[test]
fn every_file_can_be_added() {
    let checks = [
        check("Persuasion.epub", Some(Format::Epub)),
        check("Great Expectations.mobi", Some(Format::Mobi)),
        check("The Count of Monte Cristo.azw3", Some(Format::Mobi)),
    ];
    let view = drop_view(&checks, Some("Fiction"), false);
    assert_eq!(
        view,
        DropView {
            refused: false,
            title: "Drop to add 3 books to Fiction".into(),
            note: Some(
                "Readwyn reads their details and converts MOBI and AZW3 to EPUB\u{a0}3.".into()
            ),
            rows: vec![
                row("Persuasion.epub", "EPUB", false),
                row("Great Expectations.mobi", "MOBI", false),
                row("The Count of Monte Cristo.azw3", "AZW3", false),
            ],
            more: None,
        }
    );
}

#[test]
fn the_note_leaves_out_the_conversion_of_epub() {
    let checks = [
        check("Piranesi.epub", Some(Format::Epub)),
        check("Watchmen.cbz", Some(Format::Cbz)),
    ];
    let view = drop_view(&checks, Some("Fiction"), false);
    assert_eq!(view.note.as_deref(), Some("Readwyn reads their details."));
    let one = drop_view(&checks[..1], Some("Fiction"), false);
    assert_eq!(one.title, "Drop to add 1 book to Fiction");
    assert_eq!(one.note.as_deref(), Some("Readwyn reads its details."));
}

#[test]
fn the_note_names_the_conversion_of_a_pdf() {
    let checks = [
        check("Station Eleven.pdf", Some(Format::Pdf)),
        check("Emma.mobi", Some(Format::Mobi)),
    ];
    let one = drop_view(&checks[..1], Some("Fiction"), false);
    assert_eq!(
        one.note.as_deref(),
        Some("Readwyn reads its details and converts PDF to EPUB\u{a0}3.")
    );
    let two = drop_view(&checks, Some("Fiction"), false);
    assert_eq!(
        two.note.as_deref(),
        Some("Readwyn reads their details and converts PDF and MOBI to EPUB\u{a0}3.")
    );
}

#[test]
fn the_conversion_names_each_kind_once_in_the_order_of_the_files() {
    let checks = [
        check("a.azw3", Some(Format::Mobi)),
        check("b.mobi", Some(Format::Mobi)),
        check("c.azw3", Some(Format::Mobi)),
        check("d.zip", Some(Format::Oeb)),
    ];
    let view = drop_view(&checks, Some("Fiction"), false);
    assert_eq!(
        view.note.as_deref(),
        Some("Readwyn reads their details and converts AZW3, MOBI and OEB to EPUB\u{a0}3.")
    );
    assert_eq!(view.rows[3].kind, "OEB");
}

#[test]
fn a_file_in_a_format_under_another_name_shows_its_format() {
    let checks = [
        check("odd.pdf", Some(Format::Mobi)),
        check("bare", Some(Format::Epub)),
    ];
    let view = drop_view(&checks, Some("Fiction"), false);
    assert_eq!(view.rows[0].kind, "MOBI");
    assert_eq!(view.rows[1].kind, "EPUB");
}

#[test]
fn some_files_can_be_added() {
    let checks = [
        check("Piranesi.epub", Some(Format::Epub)),
        check("Station Eleven.pdf", Some(Format::Pdf)),
        check("Reading notes.docx", None),
    ];
    let view = drop_view(&checks, Some("Fiction"), false);
    assert!(!view.refused);
    assert_eq!(view.title, "Drop to add 2 books to Fiction");
    assert_eq!(
        view.note.as_deref(),
        Some(
            "1 file is skipped. Readwyn adds EPUB, MOBI, AZW3, PDF and OEB files and CBZ, CB7 and CBT comics, and converts MOBI, AZW3, PDF and OEB to EPUB\u{a0}3."
        )
    );
    assert_eq!(view.rows[2], row("Reading notes.docx", "Skipped", true));
    let mut two = checks.to_vec();
    two.push(check("Cover photo.heic", None));
    let view = drop_view(&two, Some("Fiction"), false);
    assert!(view.note.unwrap().starts_with("2 files are skipped. "));
    assert_eq!(
        addable(&two),
        [checks[0].path.clone(), checks[1].path.clone()]
    );
}

#[test]
fn no_file_can_be_added() {
    let mut folder = check("Scans", None);
    folder.folder = true;
    let checks = [
        check("Reading notes.docx", None),
        check("Cover photo.heic", None),
        check("README", None),
        folder,
    ];
    let view = drop_view(&checks, Some("Fiction"), false);
    assert_eq!(
        view,
        DropView {
            refused: true,
            title: "Readwyn can’t add these files".into(),
            note: Some(accepted().into()),
            rows: vec![
                row("Reading notes.docx", "DOCX", true),
                row("Cover photo.heic", "HEIC", true),
                row("README", "File", true),
                row("Scans", "Folder", true),
            ],
            more: None,
        }
    );
    assert!(addable(&checks).is_empty());
}

#[test]
fn no_library_is_open() {
    let checks = [check("Persuasion.epub", Some(Format::Epub))];
    let view = drop_view(&checks, None, false);
    assert_eq!(
        view,
        DropView {
            refused: true,
            title: "Open a library to add books".into(),
            note: Some("Create a library or import one from calibre first.".into()),
            rows: vec![],
            more: None,
        }
    );
}

#[test]
fn unsaved_details_refuse_the_drop() {
    let checks = [check("Persuasion.epub", Some(Format::Epub))];
    let view = drop_view(&checks, Some("Fiction"), true);
    assert!(view.refused);
    assert_eq!(view.title, "Save or cancel your changes first");
    assert!(view.rows.is_empty());
}

#[test]
fn the_list_shows_five_files_and_counts_the_rest() {
    let checks: Vec<_> = (0..12)
        .map(|i| check(&format!("{i}.epub"), Some(Format::Epub)))
        .collect();
    let view = drop_view(&checks, Some("Fiction"), false);
    assert_eq!(view.title, "Drop to add 12 books to Fiction");
    assert_eq!(view.rows.len(), MAX_ROWS);
    assert_eq!(view.more.as_deref(), Some("and 7 more"));
}

fn report(added: &[u64], duplicates: &[u64]) -> AddReport {
    AddReport {
        added: added.iter().map(|&b| BookId(b)).collect(),
        duplicates: duplicates
            .iter()
            .map(|&b| (PathBuf::from(format!("{b}.epub")), BookId(b)))
            .collect(),
        failed: vec![(PathBuf::from("bad.epub"), "broken".into())],
        skipped: vec![],
        ..AddReport::default()
    }
}

#[test]
fn the_library_scrolls_to_the_first_added_book_in_the_grid() {
    let rows = [2, 5, 1, 7].map(|id| {
        let mut row = crate::book::tests::middlemarch().row;
        row.id = BookId(id);
        row
    });
    let shown = rows.each_ref();
    assert_eq!(
        first_dropped(&shown, &report(&[7, 5], &[2])),
        Some(BookId(5))
    );
    assert_eq!(
        first_dropped(&shown, &report(&[], &[7, 2])),
        Some(BookId(2))
    );
    assert_eq!(first_dropped(&shown, &report(&[], &[])), None);
}

#[test]
fn a_dropped_book_pulses_three_times_then_the_ring_is_gone() {
    let at = |ms| pulse_ring(Duration::from_millis(ms), false);
    assert_eq!(at(0), Some((0., 1.)));
    let (out, opacity) = at(600).unwrap();
    assert!(
        out > 4. && out < 8. && opacity > 0. && opacity < 0.5,
        "{out} {opacity}"
    );
    assert_eq!(at(1200), Some((0., 1.)));
    assert!(at(3590).unwrap().1 < 0.05);
    assert_eq!(at(3600), None);
}

#[test]
fn with_reduce_motion_the_ring_stays_still_then_fades() {
    let at = |ms| pulse_ring(Duration::from_millis(ms), true);
    assert_eq!(at(0), Some((4., 1.)));
    assert_eq!(at(1999), Some((4., 1.)));
    let (out, opacity) = at(2150).unwrap();
    assert_eq!(out, 4.);
    assert!((opacity - 0.5).abs() < 0.01, "{opacity}");
    assert_eq!(at(2300), None);
}
