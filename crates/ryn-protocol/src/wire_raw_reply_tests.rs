//! An answer whose value stays JSON text (`RawReply`) has the bytes of a [`Reply`] on the
//! wire, both ways (`docs/security.md`). The answer of the books of a Kindle of 100,000
//! books became a tree of `serde_json::Value` on each side, and the step took more than
//! 1 GiB.

use super::*;
use serde_json::json;

fn frame(header: &impl Serialize) -> Vec<u8> {
    let mut bytes = Vec::new();
    write_frame(&mut bytes, header, &[]).unwrap();
    bytes
}

#[test]
fn sec_a_raw_answer_has_the_bytes_of_a_reply() {
    let value = json!({ "books": [{ "title": "Dune", "pages": 412 }], "free": null });
    let raw = serde_json::value::to_raw_value(&value).unwrap();
    assert_eq!(frame(&RawReply::Ok(raw)), frame(&Reply::Ok(value.clone())));
    let error = ApiError::other("refused");
    assert_eq!(
        frame(&RawReply::Err(error.clone())),
        frame(&Reply::Err(error.clone()))
    );
    // A Reply reads as a RawReply, with the JSON of its value.
    let (read, _) = read_frame::<RawReply>(&mut &frame(&Reply::Ok(value.clone()))[..]).unwrap();
    let RawReply::Ok(raw) = read else {
        panic!("not an answer: {read:?}")
    };
    assert_eq!(
        serde_json::from_str::<serde_json::Value>(raw.get()).unwrap(),
        value
    );
    let (read, _) = read_frame::<RawReply>(&mut &frame(&Reply::Err(error.clone()))[..]).unwrap();
    assert!(matches!(read, RawReply::Err(e) if e == error));
}
