use super::*;
use ryn_api::{BookId, LeftOutRow};

fn review() -> SyncPreview {
    SyncPreview {
        id: 1,
        direction: SyncDirection::FromDevice,
        device_name: "Kobo Clara 2E".into(),
        rows: Vec::new(),
        notes: Vec::new(),
        left_out: Vec::new(),
        left_out_rows: Vec::new(),
        unread_highlights: Vec::new(),
        placed_highlights: 0,
        notice: None,
    }
}

fn left_out(kind: LeftOutKind) -> LeftOutRow {
    LeftOutRow {
        kind,
        device_path: None,
        book: None,
        book_title: "Middlemarch".into(),
        text: None,
        reason: "The reason.".into(),
    }
}

#[test]
fn a_review_without_a_change_says_that_both_sides_agree_only_if_no_part_is_left_out() {
    let book = || left_out(LeftOutKind::Book);
    let with = |rows: Vec<LeftOutRow>| SyncPreview {
        left_out_rows: rows,
        ..review()
    };
    let of_the_library = LeftOutRow {
        book: Some(BookId(1)),
        ..book()
    };
    let with_a_file = LeftOutRow {
        device_path: Some("Books/Middlemarch.epub".into()),
        ..book()
    };
    let note = SyncPreview {
        notes: vec!["A highlight is too long.".into()],
        ..review()
    };
    let places = SyncPreview {
        placed_highlights: 3,
        ..review()
    };
    for (case, preview, agree) in [
        ("nothing", review(), true),
        (
            "a book that is not in the library",
            with(vec![book()]),
            true,
        ),
        ("a book of the library", with(vec![of_the_library]), false),
        (
            "a file that can be of a book",
            with(vec![with_a_file]),
            false,
        ),
        (
            "all highlights",
            with(vec![left_out(LeftOutKind::AllHighlights)]),
            false,
        ),
        (
            "all highlights after another book",
            with(vec![book(), left_out(LeftOutKind::AllHighlights)]),
            false,
        ),
        ("a note", note, false),
        ("places of highlights", places, false),
    ] {
        assert_eq!(sides_agree(&preview), agree, "{case}");
    }
}
