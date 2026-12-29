use ryn_api::{AddReport, BookId, Day};

fn japanese() {
    ryn_text::set_language(ryn_text::Decision {
        language: "ja".to_owned(),
        wanted: "ja".to_owned(),
    });
    assert_eq!(ryn_text::language(), "ja");
}

#[test]
fn the_sentences_of_a_toast_join_without_a_space() {
    ryn_test_rules::own_process!();
    japanese();
    let report = AddReport {
        added: vec![BookId(1), BookId(2)],
        ..AddReport::default()
    };
    let (message, _) = ryn_view::import::add_message(&report, Some("Home library"), 1);
    assert_eq!(
        message,
        "Home libraryに2冊の本を追加しました。1個のファイルをスキップしました。"
    );
}

#[test]
fn an_estimated_count_of_pages_says_about_in_japanese() {
    ryn_test_rules::own_process!();
    japanese();
    assert_eq!(ryn_view::format::page_count_estimated("880"), "約880");
}

#[test]
fn a_date_joins_its_day_and_its_month_with_a_no_break_space_and_keeps_its_month_whole() {
    ryn_test_rules::own_process!();
    japanese();
    let date = ryn_view::stats::day_month(Day::new(2026, 12, 12));
    assert_eq!(date, "12\u{a0}12\u{2060}月");
}
