use super::*;

const SENTENCE: &str = "It was the best of times, it was the worst of times, it was the age of wisdom, and it was the age of foolishness.";

#[test]
fn the_lines_start_after_the_short_lines_of_the_front() {
    let text = format!("A TALE OF TWO CITIES\nChapter I\nContents\n{SENTENCE}\n");
    assert_eq!(first_lines(&text).as_deref(), Some(SENTENCE));
}

#[test]
fn a_licence_and_a_copyright_are_no_first_lines() {
    let licence = "This ebook is for the use of anyone anywhere in the United States and most other parts of the world at no cost.";
    let rights = "All rights reserved. No part of this book may be reproduced in any form without the written permission of the owner.";
    let text = format!("{licence}\n{rights}\n{SENTENCE}");
    assert_eq!(first_lines(&text).as_deref(), Some(SENTENCE));
}

#[test]
fn the_lines_go_on_over_the_next_blocks_to_the_end_of_a_sentence() {
    let text = format!("{SENTENCE}\n{SENTENCE}\n\n{SENTENCE}\n{SENTENCE}\n{SENTENCE}");
    let lines = first_lines(&text).unwrap();
    assert_eq!(lines, [SENTENCE; 3].join(" "));
}

#[test]
fn a_heading_in_capitals_and_a_list_of_numerals_are_no_prose() {
    let heading = "CHAPTER IV. WHY THE KINGDOM OF DARIUS, CONQUERED BY ALEXANDER, DID NOT REBEL AGAINST THE SUCCESSORS OF ALEXANDER AT HIS DEATH";
    let numerals = "-XII-, -XIII-, -XIV-, -XV-, -XVI-, -XVII-, -XVIII-, -XIX-, -XX-, -XXI-, -XXII-, -XXIII-, -XXIV-, -XXV-, -XXVI-, -XXVII-";
    let text = format!("{heading}\n{numerals}\n{SENTENCE}");
    assert_eq!(first_lines(&text).as_deref(), Some(SENTENCE));
}

#[test]
fn the_lines_stop_before_a_licence_line() {
    let text = format!("{SENTENCE}\n*** START OF THE PROJECT GUTENBERG EBOOK ***\n{SENTENCE}");
    assert_eq!(first_lines(&text).as_deref(), Some(SENTENCE));
}

#[test]
fn a_verse_starts_at_its_first_run_of_lines() {
    let text = "Paradise Lost\nBook I\nOf Mans First Disobedience, and the Fruit\nOf that Forbidden Tree, whose mortal tast\nBrought Death into the World, and all our woe,\n";
    assert_eq!(
        first_lines(text).as_deref(),
        Some(
            "Of Mans First Disobedience, and the Fruit Of that Forbidden Tree, whose mortal tast Brought Death into the World, and all our woe,"
        )
    );
}

#[test]
fn the_licence_after_the_book_gives_no_first_lines() {
    let verse = "Of Mans First Disobedience, and the Fruit\nOf that Forbidden Tree, whose mortal tast\nBrought Death into the World, and all our woe,";
    let refund = "• You provide, in accordance with paragraph 1.F.3, a full refund of any money paid for a work or a replacement copy, if a defect in the electronic work is discovered and reported to you within 90 days of receipt of the work.";
    for marker in [
        "*** END OF THE PROJECT GUTENBERG EBOOK PARADISE LOST ***",
        "***END OF THIS PROJECT GUTENBERG EBOOK PARADISE LOST***",
        "End of Project Gutenberg's Paradise Lost, by John Milton",
    ] {
        let book = format!("Book I\n{verse}\n{marker}\n{refund}");
        assert_eq!(first_lines(&book), Some(verse.replace('\n', " ")));
        let credits = format!("Produced by a volunteer\n{marker}\n{refund}");
        assert_eq!(first_lines(&credits), None);
    }
}

#[test]
fn a_tamil_line_is_running_text() {
    let line = "பொன்னியின் செல்வன் என்னும் புதினம்";
    assert!(is_running_text(line));
    let long = [line; 4].join(" ");
    assert_eq!(first_lines(&long).as_deref(), Some(long.as_str()));
}

#[test]
fn a_book_on_one_line_is_judged_by_its_start_and_ends_after_a_sentence() {
    let sentences = [SENTENCE; 10].join(" ");
    let text = format!("{sentences} the Gutenberg licence");
    assert_eq!(first_lines(&text), Some([SENTENCE; 3].join(" ")));
}

#[test]
fn a_text_without_prose_has_no_first_lines() {
    assert_eq!(first_lines(""), None);
    assert_eq!(first_lines("Title\nAuthor\n1\n2\n"), None);
}

#[test]
fn a_long_sentence_ends_at_a_word_with_an_ellipsis() {
    let line = "word ".repeat(200);
    let lines = first_lines(&line).unwrap();
    assert!(lines.ends_with("word…"), "{lines}");
    assert!(lines.chars().count() <= MOST + 1);
}

#[test]
fn a_text_without_spaces_is_cut_at_the_limit() {
    let line = "字".repeat(2000);
    let lines = first_lines(&line).unwrap();
    assert_eq!(lines.chars().count(), MOST + 1);
}

#[test]
fn a_stop_inside_a_word_ends_no_sentence() {
    let line = format!("{}3.14 and then {}.", "a ".repeat(155), "b ".repeat(10));
    let lines = first_lines(&line).unwrap();
    assert!(lines.ends_with("b ."), "{lines}");
}

const JAPANESE: &str = "吾輩は猫である。名前はまだ無い。どこで生れたかとんと見当がつかぬ。";

#[test]
fn a_japanese_sentence_ends_at_its_full_stop_without_a_space() {
    let text = JAPANESE.repeat(12);
    let lines = first_lines(&text).unwrap();
    assert_eq!(lines, format!("{}吾輩は猫である。", JAPANESE.repeat(9)));
    assert!(is_sentence_end(&['。', 'あ'], 0));
    assert!(!is_sentence_end(&['。', '」'], 0));
}

#[test]
fn a_japanese_text_without_a_full_stop_is_cut_where_a_line_may_break() {
    let text = format!("{}「い」{}", "あ".repeat(478), "う".repeat(30));
    let lines = first_lines(&text).unwrap();
    assert_eq!(lines, format!("{}…", "あ".repeat(478)));
}
