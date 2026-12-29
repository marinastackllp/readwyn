use super::*;
use crate::test_tree::{any_link, resolver, texts};

fn labels(body: &str) -> Vec<String> {
    let built = build_chapter(
        &format!("<html xmlns:epub=\"http://www.idpf.org/2007/ops\"><body>{body}</body></html>"),
        &Resolver {
            link: &any_link,
            ..resolver()
        },
    );
    texts(&built.blocks)
        .into_iter()
        .filter_map(|block| block.marker.clone())
        .collect()
}

#[test]
fn sec_the_labels_of_many_notes_look_at_each_link_a_bounded_number_of_times() {
    const NOTES: usize = 200;
    let label = |n: usize| (n % 70).to_string();
    let links: String = (0..NOTES)
        .map(|n| {
            format!(
                " word<a epub:type=\"noteref\" href=\"#n{n}\">{}</a>",
                label(n)
            )
        })
        .collect();
    let notes: String = (0..NOTES)
        .map(|n| format!("<aside epub:type=\"footnote\" id=\"n{n}\"><p>Note {n}.</p></aside>"))
        .collect();
    LABEL_LOOKS.set(0);
    let labels = labels(&format!("<p>The text{links}</p>{notes}"));
    let looks = LABEL_LOOKS.get();
    assert_eq!(labels, (0..NOTES).map(label).collect::<Vec<_>>());
    assert!(
        looks <= 2 * NOTES,
        "the labels of {NOTES} notes looked at {looks} links: each note searches the links \
         before it"
    );
}

#[test]
fn the_label_of_a_note_is_the_text_of_the_first_link_to_it() {
    let labels = labels(
        "<p>One<a epub:type=\"noteref\" href=\"#a%20b\">*</a> two\
         <a epub:type=\"noteref\" href=\"#a%20b\">see the note</a></p>\
         <aside epub:type=\"footnote\" id=\"a b\"><p>The note.</p></aside>",
    );
    assert_eq!(labels, ["*"]);
}
