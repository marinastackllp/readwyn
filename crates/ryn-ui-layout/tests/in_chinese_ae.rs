//! The review of added books in Simplified Chinese, the fault AE2 of the fourth review of
//! the other languages (`docs/ui/text.md`, "The check of the screens in each language").
//! The language of a process is set once, before its first text, so these tests have a
//! binary of their own. Each test sets Simplified Chinese at its start: the call is a no-op
//! after the first.

mod common;

use common::*;
use gpui::TestAppContext;
use ryn_api::health::*;
use ryn_api::*;

fn in_chinese() {
    ryn_text::set_language(ryn_text::Decision {
        language: "zh-Hans".to_owned(),
        wanted: "zh-Hans".to_owned(),
    });
    assert_eq!(
        ryn_text::language(),
        "zh-Hans",
        "the texts of this process are Simplified Chinese"
    );
}

/// AE2: the title of a file of the review ends with "》", whose blank right half is the
/// space before "· EPUB". The line adds no gap after it: "《Persuasion》· EPUB", not
/// "《Persuasion》    · EPUB".
#[test]
fn the_review_of_add_books_puts_no_gap_after_the_closing_mark_of_the_title() {
    in_chinese();
    let mut cx = TestAppContext::single();
    let book = row(1, "Persuasion", &["Jane Austen"]);
    let fake = Fake::new(vec![detail(book.clone())]);
    let (view, vcx) = open(&mut cx, fake, Appearance::default(), 1280., 800.);
    let report = AddReport {
        review: vec![AddMatch {
            path: "/in/Persuasion.epub".into(),
            title: "Persuasion".into(),
            authors: vec!["Jane Austen".into()],
            format: Format::Epub,
            book,
            strength: MatchStrength::SameEdition,
            can_add_to: true,
        }],
        ..AddReport::default()
    };
    update(&view, vcx, |v, _, cx| v.open_add_review(&report, cx));
    let title = bounds(vcx, "add-review-title 0");
    let format = bounds(vcx, "add-review-format 0");
    assert_eq!(
        f(format.top()),
        f(title.top()),
        "one line: {title:?} {format:?}"
    );
    assert!(
        (f(format.left()) - f(title.right())).abs() < 0.5,
        "no gap after 》: {title:?} {format:?}"
    );
}
