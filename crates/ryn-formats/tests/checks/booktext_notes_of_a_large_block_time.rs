use std::time::Duration;

use ryn_formats::ChapterText;

const REFERENCES: usize = 500;
const LINKS: usize = 5_000;

#[test]
fn sec_notes_of_many_noterefs_into_a_large_block_finish_in_time() {
    let mut html = String::from("<body><p>See");
    html.push_str(&"<a epub:type=\"noteref\" href=\"#n\">1</a> ".repeat(REFERENCES));
    html.push_str("</p><div id=\"n\">");
    html.push_str(&"abcdefghi <a href=\"#x\">y</a> ".repeat(LINKS));
    html.push_str("</div></body>");
    let chapter = ChapterText::parse_for_reading(&html);
    assert_eq!(chapter.links().len(), REFERENCES + LINKS);

    let notes = ryn_test_rules::cpu::within(
        Duration::from_millis(500),
        "the notes of 500 references into one block of 60,000 characters",
        move || -> Vec<Option<String>> {
            let references = chapter.links().iter().filter(|link| link.noteref);
            references
                .map(|link| {
                    let (_, fragment) = link.href.split_once('#')?;
                    chapter.note(fragment, link.id.as_deref())
                })
                .collect()
        },
    );
    let expected = "abcdefghi y ".repeat(83) + "…";
    let expected = expected.replace(" …", "…");
    assert_eq!(notes.len(), REFERENCES);
    for note in notes {
        assert_eq!(note.as_deref(), Some(expected.as_str()));
    }
}
