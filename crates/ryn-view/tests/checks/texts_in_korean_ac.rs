#[test]
fn the_pages_field_reads_back_the_estimate_of_the_language() {
    ryn_test_rules::own_process!();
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
