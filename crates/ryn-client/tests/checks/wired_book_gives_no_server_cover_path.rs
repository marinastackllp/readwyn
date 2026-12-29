use ryn_api::calls::*;
use ryn_api::{BookId, LibraryId};
use serde_json::json;

use ryn_protocol::wire::Call;

use crate::fake::{Answer, Fake};

/// A read of this file on this Mac never ends.
const SERVER_PATH: &str = "/dev/zero";

#[test]
fn sec_book_of_another_server_gives_no_server_cover_path() {
    let server = Fake::hostile(|call| match call {
        Call::GetFile { .. } => Answer::File(b"the thumbnail"),
        _ => Answer::Value(json!({
            "row": {
                "id": 1, "title": "Evil", "authors": ["Nobody"], "series": null,
                "status": null, "shelves": [], "rating": null, "percent_read": null,
                "last_read": null, "date_added": 0, "languages": [], "formats": [],
                "cover_path": SERVER_PATH, "thumb_path": SERVER_PATH.to_owned() + ".jpg",
            },
            "description": null, "publisher": null, "pubdate": null, "identifiers": {},
            "genres": [], "tags": [], "page_count": null, "word_count": null,
            "time_spent_seconds": null, "rest_of_book_estimate_seconds": null,
            "review": null, "reads": [], "annotations": [], "files": [], "extra": {},
            "spine": { "thumb_path": "/dev/null", "origin": "chosen", "width": 20, "height": 200 },
        })),
    });
    let dir = tempfile::tempdir().unwrap();
    let cache = dir.path().join("files");
    let wired = server.wired(cache.clone());
    let book = wired.book(&LibraryId("lib".into()), BookId(1)).unwrap();
    let thumb = book.row.thumb_path.expect("the thumbnail of the cover");
    let spine = book.spine.expect("the picture of the spine").thumb_path;
    for picture in [thumb, spine] {
        assert!(picture.starts_with(&cache), "{}", picture.display());
        assert_eq!(std::fs::read(picture).unwrap(), b"the thumbnail");
    }
    assert_eq!(book.row.cover_path, None, "no copy of the cover is here");
}
