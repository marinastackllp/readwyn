//! The Pages field of Edit details in Korean, the fault AC1 of the second review of the
//! other languages (`docs/ui/text.md`, "The check of the screens in each language"): the
//! field shows the estimate as the rest of the app does ("약 880", not "~880"), and reads it
//! back. The language of a process is set once, before its first text, so this test has a
//! binary of its own.

#[test]
fn the_pages_field_reads_back_the_estimate_of_the_language() {
    ryn_text::set_language(ryn_text::Decision {
        language: "ko".to_owned(),
        wanted: "ko".to_owned(),
    });
    assert_eq!(ryn_text::language(), "ko");
    let shown = ryn_view::format::page_count_estimated("880");
    assert_eq!(shown, "약 880");
    assert_eq!(ryn_api::details::parse_page_count(&shown), Ok(Some(880)));
    assert_eq!(ryn_api::details::parse_page_count("약880"), Ok(Some(880)));
    assert_eq!(ryn_api::details::parse_page_count("~880"), Ok(Some(880)));
    assert!(ryn_api::details::parse_page_count("약 팔백").is_err());
}
