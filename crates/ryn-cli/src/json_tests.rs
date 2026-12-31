use ryn_api::{ReadingPosition, Timestamp};

use super::*;

#[test]
fn a_bookmark_gives_its_whole_place() {
    let position = ReadingPosition {
        block: 3,
        ..ReadingPosition::new("one.xhtml".into(), 7)
    };
    let given = bookmark(&Bookmark {
        id: "one".into(),
        position,
        title: None,
        text: String::new(),
        created: Timestamp(1),
    });
    assert_eq!(given["chapter"], "one.xhtml");
    assert_eq!((&given["offset"], &given["block"]), (&json!(7), &json!(3)));
}
