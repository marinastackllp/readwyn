#[test]
fn an_estimated_count_of_pages_says_about_in_korean() {
    ryn_test_rules::own_process!();
    ryn_text::set_language(ryn_text::Decision {
        language: "ko".to_owned(),
        wanted: "ko".to_owned(),
    });
    assert_eq!(ryn_text::language(), "ko");
    assert_eq!(ryn_view::format::page_count_estimated("880"), "약 880");
}
