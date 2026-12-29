use std::path::PathBuf;

use super::*;

fn library() -> LibraryId {
    LibraryId("main".to_owned())
}

fn reply(id: u64) -> SyncPreviewReply {
    let row = |row: u32, book: u64, title: &str| SyncRow {
        id: row,
        book: BookId(book),
        book_title: title.into(),
        item: SyncItem::AddWord {
            word: "perfunctory".into(),
        },
        target_newer: false,
        target_modified: None,
        moves_back: false,
        device_ahead: false,
    };
    SyncPreviewReply {
        preview: SyncPreview {
            id,
            direction: SyncDirection::FromDevice,
            device_name: "Kobo Clara 2E".into(),
            rows: vec![row(1, 1, "Emma"), row(2, 2, "Persuasion")],
            notes: Vec::new(),
            left_out: Vec::new(),
            left_out_rows: Vec::new(),
            unread_highlights: Vec::new(),
            placed_highlights: 0,
            notice: None,
        },
        rows: Vec::new(),
        options: DeviceOptions::default(),
    }
}

fn reading_keep_finished() -> (ViewState, SyncPreviewRequest) {
    let mut state = ViewState::default();
    state.library.current = Some(library());
    state.sync.apply_preview(reply(1), PathBuf::from("/reader"));
    state.sync.dialog.as_mut().expect("a review").toggle_row(2);
    let asked = state
        .sync
        .keep_finished_preview_request(Some(library()))
        .expect("the review is open");
    (state, asked)
}

fn apply(state: &mut ViewState) -> Option<(u64, Vec<u32>, usize)> {
    let (request, summary) = state.sync.apply_sync_request(Some(library()))?;
    Some((request.preview, request.choices.unchecked, summary.unticked))
}

#[test]
fn apply_waits_for_the_read_of_keep_finished_books() {
    let (mut state, asked) = reading_keep_finished();
    assert_eq!(apply(&mut state), None, "the read replaces this preview");
    let dialog = state.sync.dialog.as_ref().expect("the review stays open");
    assert!(!dialog.is_checked(2));
    assert!(!dialog.can_apply(), "the button takes no click");

    state.apply_sync_preview_reply(&asked, Ok(reply(2)));
    let dialog = state.sync.dialog.as_ref().expect("the review stays open");
    assert!(dialog.can_apply());
    assert_eq!(apply(&mut state), Some((2, vec![2], 1)));
}

#[test]
fn a_failed_read_of_keep_finished_books_lets_apply_go_on() {
    let (mut state, asked) = reading_keep_finished();
    let lost = ApiError::new(ErrorKind::Network, "The other Mac does not answer.");
    state.apply_sync_preview_reply(&asked, Err(lost));
    assert_eq!(apply(&mut state), Some((1, vec![2], 1)));
}
