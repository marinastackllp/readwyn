use std::sync::mpsc;
use std::thread;
use std::time::Duration;

use ryn_formats::ChapterText;

#[test]
fn sec_notes_of_many_noterefs_into_a_large_block_finish_in_time() {
    let count = 4_000;
    let mut html = String::with_capacity(count * 52 + 128);
    html.push_str("<body><p>See<a epub:type=\"noteref\" href=\"#n\">1</a></p><div id=\"n\">");
    for _ in 0..count {
        html.push_str("abcdefghi <a epub:type=\"noteref\" href=\"#n\">1</a>");
    }
    html.push_str("</div></body>");
    let chapter = ChapterText::parse_for_reading(&html);
    let noterefs = chapter.links().iter().filter(|l| l.noteref).count();
    assert_eq!(noterefs, count + 1);

    let (sender, receiver) = mpsc::channel();
    thread::spawn(move || {
        let notes: Vec<Option<String>> = chapter
            .links()
            .iter()
            .filter(|link| link.noteref)
            .map(|link| {
                let fragment = link.href.split_once('#').map(|(_, f)| f.to_owned())?;
                chapter.note(&fragment, link.id.as_deref())
            })
            .collect();
        let _ = sender.send(notes);
    });
    let notes = receiver
        .recv_timeout(Duration::from_secs(10))
        .expect("the notes of the footnote references did not finish within 10 s");
    assert_eq!(notes.len(), count + 1);
    for note in notes {
        let note = note.expect("a footnote reference has no note");
        assert!(
            note.ends_with('…'),
            "a long note is not cut: {} characters",
            note.len()
        );
        assert!(note.chars().count() <= 1001);
    }
}
