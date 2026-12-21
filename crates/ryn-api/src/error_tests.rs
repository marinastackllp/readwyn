use super::*;

/// The mark goes on the wire only when it is set, and a mark of a newer version reads as
/// `Unknown`: the reply still reads (`docs/engine/server.md`, "The drain").
#[test]
fn a_mark_is_optional_on_the_wire_and_an_unknown_one_still_reads() {
    let plain = ApiError::other("no");
    let text = serde_json::to_string(&plain).unwrap();
    assert!(!text.contains("mark"), "{text}");
    let old: ApiError = serde_json::from_str(r#"{"kind":"Network","message":"x"}"#).unwrap();
    assert_eq!(old.mark, None);
    let marked = ApiError::new(ErrorKind::Network, "x").marked(ErrorMark::NotRun);
    let back: ApiError = serde_json::from_str(&serde_json::to_string(&marked).unwrap()).unwrap();
    assert_eq!(back.mark, Some(ErrorMark::NotRun));
    let newer: ApiError =
        serde_json::from_str(r#"{"kind":"Network","message":"x","mark":"later-mark"}"#).unwrap();
    assert_eq!(newer.mark, Some(ErrorMark::Unknown));
}

/// A kind of error of a newer version reads as `Other`: the reply of a newer server still
/// reads, and the connection goes on (`docs/engine/server.md`, "Versions").
#[test]
fn an_unknown_kind_of_a_newer_version_reads_as_other() {
    let newer: ApiError = serde_json::from_str(r#"{"kind":"OnTheMoon","message":"x"}"#).unwrap();
    assert_eq!(newer.kind, ErrorKind::Other);
    assert_eq!(newer.message, "x");
    let marked = ApiError::invalid("x").marked(ErrorMark::UnknownCall);
    let text = serde_json::to_string(&marked).unwrap();
    assert!(text.contains(r#""mark":"unknown-call""#), "{text}");
}
