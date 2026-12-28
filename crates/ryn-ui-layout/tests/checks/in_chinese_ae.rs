use crate::common::*;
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

#[test]
fn the_review_of_add_books_puts_no_gap_after_the_closing_mark_of_the_title() {
    ryn_test_rules::own_process!();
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
