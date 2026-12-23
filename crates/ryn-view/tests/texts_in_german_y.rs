//! The forms of German that the code makes, the faults Y1, Y3, and Y6 of the review of
//! German: a percent has a no-break space before "%" (`ryn_text::percent`), a quote takes
//! the German marks „…“ (`ryn_text::quoted`), and a date never breaks between its day and
//! its month. The language of a process is set once, before its first text, so these tests
//! have a binary of their own.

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
    german();
    assert_eq!(ryn_view::format::whole_percent(Some(22.4)), "22\u{a0}%");
    assert_eq!(ryn_view::format::percent(Some(12.5)), "12.5\u{a0}%");
    assert_eq!(ryn_view::comic::layout::zoom_label(1.5), "150\u{a0}%");
}

#[test]
fn a_quote_of_the_code_has_the_german_marks() {
    german();
    assert_eq!(ryn_text::quoted("Persuasion"), "„Persuasion“");
}

#[test]
fn a_date_joins_its_day_and_its_month_with_a_no_break_space() {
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
    german();
    let shown = ryn_api::details::pubdate_text("2003-10-29");
    assert_eq!(shown, "29 Okt. 2003");
    assert_eq!(
        ryn_api::details::parse_pubdate(&shown.replace("29", "28")),
        Ok(Some("2003-10-28".to_owned()))
    );
}
