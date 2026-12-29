use ryn_api::{AddReport, BookId};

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
