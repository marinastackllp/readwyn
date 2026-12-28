use ryn_api::Day;

fn german() {
    ryn_text::set_language(ryn_text::Decision {
        language: "de".to_owned(),
        wanted: "de".to_owned(),
    });
    assert_eq!(ryn_text::language(), "de");
}

#[test]
fn a_percent_of_the_code_has_the_german_form() {
    ryn_test_rules::own_process!();
    german();
    assert_eq!(ryn_view::format::whole_percent(Some(22.4)), "22\u{a0}%");
    assert_eq!(ryn_view::format::percent(Some(12.5)), "12.5\u{a0}%");
    assert_eq!(ryn_view::comic::layout::zoom_label(1.5), "150\u{a0}%");
}

#[test]
fn a_quote_of_the_code_has_the_german_marks() {
    ryn_test_rules::own_process!();
    german();
    assert_eq!(ryn_text::quoted("Persuasion"), "„Persuasion“");
}

#[test]
fn a_date_joins_its_day_and_its_month_with_a_no_break_space() {
    ryn_test_rules::own_process!();
    german();
    assert_eq!(
        ryn_view::stats::day_month(Day::new(2026, 10, 20)),
        "20\u{a0}Okt."
    );
    assert_eq!(
        ryn_view::stats::day_month_year(Day::new(2026, 10, 20)),
        "20\u{a0}Okt.\u{a0}2026"
    );
}

#[test]
fn the_published_date_that_the_field_shows_reads_back() {
    ryn_test_rules::own_process!();
    german();
    let shown = ryn_api::details::pubdate_text("2003-10-29");
    assert_eq!(shown, "29 Okt. 2003");
    assert_eq!(
        ryn_api::details::parse_pubdate(&shown.replace("29", "28")),
        Ok(Some("2003-10-28".to_owned()))
    );
}
