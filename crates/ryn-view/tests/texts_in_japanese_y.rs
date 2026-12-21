//! The forms of Japanese that the code makes, the faults Y2, Y5, and Y6 of the review of
//! Japanese (`docs/ui/text.md`, "The check of the screens in each language"): two sentences
//! join without a space after "。" (`ryn_text::join_sentences`), an estimated count of pages
//! takes the word of the language, not "~", and a date never breaks between its day and its
//! month. The language of a process is set once, before its first text, so these tests have
//! a binary of their own.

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
    japanese();
    assert_eq!(ryn_view::format::page_count_estimated("880"), "約880");
}

#[test]
fn a_date_joins_its_day_and_its_month_with_a_no_break_space_and_keeps_its_month_whole() {
    japanese();
    let date = ryn_view::stats::day_month(Day::new(2026, 12, 12));
    assert_eq!(date, "12\u{a0}12\u{2060}月");
}
