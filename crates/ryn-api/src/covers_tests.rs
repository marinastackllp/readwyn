use super::*;

/// The values of the enums of the log are in kebab-case (`docs/storage.md`, "Log").
#[test]
fn an_origin_reads_and_writes_in_kebab_case() {
    let text = |o: &CoverOrigin| serde_json::to_string(o).unwrap();
    assert_eq!(text(&CoverOrigin::Chosen), r#""chosen""#);
    assert_eq!(text(&CoverOrigin::BookFile), r#""book-file""#);
    assert_eq!(
        text(&CoverOrigin::Fetched("openlibrary".into())),
        r#"{"fetched":"openlibrary"}"#
    );
    assert!(CoverOrigin::Chosen.is_chosen());
    assert!(!CoverOrigin::BookFile.is_chosen());
}
