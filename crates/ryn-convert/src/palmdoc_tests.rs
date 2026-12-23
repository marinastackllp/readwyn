use super::*;

#[test]
fn a_text_that_starts_with_an_html_element_is_html() {
    assert!(is_html("\r\n <HTML><HEAD>"));
    assert!(!is_html("IVANHOE <ae> text"));
    assert!(!is_html("<p>a paragraph only</p>"));
}

#[test]
fn paragraphs_follow_blank_lines_or_lines() {
    let text: Vec<char> = "One\nline.\n\nTwo\n\n\n  Three".chars().collect();
    assert_eq!(paragraph_starts(&text), vec![0, 11, 19]);
    let text: Vec<char> = "a\nb\nc".chars().collect();
    assert_eq!(paragraph_starts(&text), vec![0, 2, 4]);
}

fn paragraphs(text: &str) -> Vec<String> {
    let chars: Vec<char> = text.chars().collect();
    let mut ends = paragraph_starts(&chars);
    ends.push(chars.len());
    ends.windows(2)
        .map(|w| chars[w[0]..w[1]].iter().collect::<String>())
        .map(|p| p.trim_end().to_owned())
        .collect()
}

fn words(count: usize) -> Vec<&'static str> {
    let some = [
        "the",
        "old",
        "station",
        "was",
        "quiet",
        "until",
        "a",
        "lantern",
        "moved",
        "between",
        "carriages",
        "and",
        "somebody",
        "called",
        "out",
    ];
    some.into_iter().cycle().take(count).collect()
}

fn wrapped(words: &[&str], width: usize) -> String {
    let mut lines = vec![String::new()];
    for word in words {
        let line = lines.last_mut().unwrap();
        if line.is_empty() {
            line.push_str(word);
        } else if line.len() + 1 + word.len() <= width {
            line.push(' ');
            line.push_str(word);
        } else {
            lines.push((*word).to_owned());
        }
    }
    lines.join("\n")
}

#[test]
fn a_book_with_a_paragraph_on_each_line_keeps_them_under_its_headings() {
    let mut expected = Vec::new();
    let mut text = String::new();
    for chapter in 1..=3 {
        let heading = format!("Chapter {chapter}");
        let lines: Vec<String> = (0..30)
            .map(|i| words(if i % 3 == 0 { 4 } else { 34 + i % 5 }).join(" "))
            .collect();
        text.push_str(&format!("{heading}\n\n{}\n\n", lines.join("\n")));
        expected.push(heading);
        expected.extend(lines);
    }
    assert_eq!(paragraphs(&text), expected);
}

#[test]
fn a_book_with_wrapped_lines_joins_them_and_keeps_the_lines_of_its_contents() {
    let contents = [
        "Contents",
        "1 The Station",
        "2 A Lantern in the Rain",
        "3 Home",
    ];
    let mut expected: Vec<String> = contents.map(str::to_owned).to_vec();
    let mut blocks = vec![contents.join("\n")];
    for i in 0..40 {
        let paragraph = wrapped(&words(15 + 7 * i), if i % 8 == 3 { 50 } else { 72 });
        expected.push(paragraph.clone());
        blocks.push(paragraph);
    }
    assert_eq!(paragraphs(&blocks.join("\n\n")), expected);
}

#[test]
fn a_book_with_a_far_reading_position_converts() {
    let text = b"Zoo text.\n\nMore text.".to_vec();
    let mut record0 = vec![0u8; 16];
    record0[..2].copy_from_slice(&1u16.to_be_bytes());
    record0[4..8].copy_from_slice(&(text.len() as u32).to_be_bytes());
    record0[8..10].copy_from_slice(&1u16.to_be_bytes());
    record0[12..16].copy_from_slice(&0x0001_2345u32.to_be_bytes());
    let data = crate::pdb::tests::pdb("Zoo Notes", b"TEXtREAd", &[record0, text]);
    let book = crate::convert(&data).expect("a conversion");
    assert_eq!(book.kind, crate::SourceKind::PalmDoc);
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("book.epub");
    std::fs::write(&path, book.epub).unwrap();
    let text = ryn_formats::extract_text(&path, ryn_api::Format::Epub).unwrap();
    assert!(text.contains("Zoo text.\nMore text."), "{text}");
}
