use ryn_api::toc::MAX_TOC_DEPTH;
use ryn_protocol::wire::Reply;

use super::*;
use crate::conn::fake;

fn reader_book() -> serde_json::Value {
    serde_json::json!({
        "book": 1,
        "title": "Zoo Book",
        "chapters": ["OEBPS/text/ch1.xhtml"],
        "chapter_lengths": [16],
        "toc": [
            {"title": "Part One", "depth": 0, "chapter": 0, "offset": 0},
            {"title": "Deepest", "depth": u32::MAX, "chapter": 0, "offset": 4},
            {"title": "Jump", "depth": 100_000, "chapter": 0, "offset": 8},
            {"title": "Back", "depth": 1, "chapter": 0, "offset": 12}
        ],
        "position": null
    })
}

#[test]
fn sec_the_contents_of_a_server_stay_within_the_levels_of_the_reader() {
    let pool = fake::serve(|call, _| {
        assert!(matches!(call, Call::OpenReader { .. }), "{call:?}");
        (Reply::Ok(reader_book()), Vec::new())
    });
    let cache = tempfile::tempdir().unwrap();
    let wired = Wired::remote(pool, cache.path().to_owned());
    let reader = wired
        .open_reader(&LibraryId("l".into()), BookId(1))
        .expect("the book opens");
    let depths: Vec<u32> = reader.toc.iter().map(|entry| entry.depth).collect();
    assert_eq!(depths, vec![0, MAX_TOC_DEPTH - 1, MAX_TOC_DEPTH - 1, 1]);
    let titles: Vec<&str> = reader.toc.iter().map(|e| e.title.as_str()).collect();
    assert_eq!(titles, vec!["Part One", "Deepest", "Jump", "Back"]);
}
