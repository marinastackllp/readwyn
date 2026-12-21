//! The estimate of a count of pages in Korean, the fault Y5 of the review of Korean
//! (`docs/ui/text.md`, "The check of the screens in each language"): "~" before a number
//! reads as "up to" in Korean, so the estimate is a message ("약 880"). The language of a
//! process is set once, before its first text, so this test has a binary of its own.

#[test]
fn an_estimated_count_of_pages_says_about_in_korean() {
    ryn_text::set_language(ryn_text::Decision {
        language: "ko".to_owned(),
        wanted: "ko".to_owned(),
    });
    assert_eq!(ryn_text::language(), "ko");
    assert_eq!(ryn_view::format::page_count_estimated("880"), "약 880");
}
