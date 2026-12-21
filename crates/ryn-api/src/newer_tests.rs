//! A reply of a newer server with a value that this version does not know still reads
//! (`docs/engine/server.md`, "Versions").

use crate::{BookRow, Format, Job, JobKind, JobState, Library3dBook, ReadingStatus};

/// A row as a server sends it, with `status` and `formats`.
fn row(status: &str, formats: &[&str]) -> serde_json::Value {
    let mut row = serde_json::to_value(BookRow {
        id: crate::BookId(1),
        title: "The House".into(),
        authors: vec!["An Author".into()],
        series: None,
        status: Some(ReadingStatus::Read),
        shelves: Vec::new(),
        rating: None,
        percent_read: None,
        last_read: None,
        date_added: crate::Timestamp(0),
        languages: Vec::new(),
        formats: vec![Format::Epub],
        readable: true,
        cover_path: None,
        thumb_path: None,
        highlights: 0,
        notes: 0,
        series_group: None,
    })
    .unwrap();
    row["status"] = status.into();
    row["formats"] = formats.to_vec().into();
    row
}

#[test]
fn a_row_with_a_status_of_a_newer_server_reads_without_a_status() {
    let row: BookRow = serde_json::from_value(row("abandoned", &["epub"])).unwrap();
    assert_eq!(row.status, None);
    let row: BookRow = serde_json::from_value(row_known()).unwrap();
    assert_eq!(row.status, Some(ReadingStatus::Read));
}

fn row_known() -> serde_json::Value {
    row("read", &["epub"])
}

#[test]
fn a_row_with_a_format_of_a_newer_server_reads_with_the_known_formats() {
    let row: BookRow = serde_json::from_value(row("read", &["djvu", "epub", "pdf"])).unwrap();
    assert_eq!(row.formats, vec![Format::Epub, Format::Pdf]);
}

#[test]
fn a_book_of_the_3d_library_with_a_status_of_a_newer_server_reads_without_a_status() {
    let mut book = serde_json::to_value(Library3dBook {
        language: None,
        spine_ratio: None,
        id: crate::BookId(1),
        title: "Dune".into(),
        authors: vec!["Frank Herbert".into()],
        surname: "Herbert".into(),
        series: None,
        year: Some(1965),
        pages: Some(412),
        genre: crate::Genre::ScienceFiction,
        genre_chosen: false,
        has_cover: true,
        cover_color: None,
        readable: true,
        status: Some(ReadingStatus::CurrentlyReading),
        percent_read: Some(45.0),
    })
    .unwrap();
    book["status"] = "abandoned".into();
    let book: Library3dBook = serde_json::from_value(book).unwrap();
    assert_eq!(book.status, None);
}

#[test]
fn a_job_of_a_newer_server_reads_with_the_kind_and_the_state_other() {
    let job = serde_json::json!({
        "id": 3,
        "kind": "translate",
        "library": "l",
        "state": "paused",
        "done": 1,
        "total": 2,
        "percent": 50,
        "current": null,
        "step": {"proofreading": 2},
        "seconds_left": null,
        "message": null,
        "warnings": []
    });
    let job: Job = serde_json::from_value(job).unwrap();
    assert_eq!(job.kind, JobKind::Other);
    assert_eq!(job.state, JobState::Other);
    assert_eq!(job.step, None);
    assert!(!job.runs(JobKind::Other));
}
