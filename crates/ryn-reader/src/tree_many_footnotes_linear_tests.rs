//! Many printed footnotes do not make the build of a chapter quadratic
//! (`docs/security.md`). The label of a printed note is the text of the first link that
//! points to it. Before the fix, each note searched every link of the chapter before it:
//! a chapter of 20,000 references and 20,000 notes took 400 million compares. The test
//! counts the links that the labels look at, so the load of the machine does not count.

use super::*;

fn no_style_sheet(_: &str) -> Option<String> {
    None
}

fn any_link(_: &str) -> Option<LinkTarget> {
    Some(LinkTarget::default())
}

fn no_footnote(_: &str, _: Option<&str>) -> Option<String> {
    None
}

fn no_image(_: &str) -> Option<ImageInfo> {
    None
}

fn chapter(notes: usize) -> Built {
    let mut html =
        String::from("<html xmlns:epub=\"http://www.idpf.org/2007/ops\"><body><p>The text");
    for n in 0..notes {
        html.push_str(&format!(
            " word<a epub:type=\"noteref\" href=\"#n{n}\">{}</a>",
            n % 1000
        ));
    }
    html.push_str("</p>");
    for n in 0..notes {
        html.push_str(&format!(
            "<aside epub:type=\"footnote\" id=\"n{n}\"><p>Note {n}.</p></aside>"
        ));
    }
    html.push_str("</body></html>");
    let resolver = Resolver {
        style_sheet: &no_style_sheet,
        link: &any_link,
        footnote: &no_footnote,
        image: &no_image,
    };
    build_chapter(&html, &resolver)
}

/// The markers of the printed notes, in order.
fn labels(built: &Built) -> Vec<String> {
    built
        .blocks
        .iter()
        .filter_map(|b| match b {
            RenderBlock::Text(t) => t.marker.clone(),
            _ => None,
        })
        .collect()
}

#[test]
fn sec_the_labels_of_many_notes_look_at_each_link_a_bounded_number_of_times() {
    const NOTES: usize = 4_000;
    LABEL_LOOKS.set(0);
    let built = chapter(NOTES);
    let looks = LABEL_LOOKS.get();
    // Each note keeps the text of its own reference as its label.
    let labels = labels(&built);
    assert_eq!(labels.len(), NOTES);
    assert_eq!(labels[0], "0");
    assert_eq!(labels[1234], "234");
    assert_eq!(labels[NOTES - 1], ((NOTES - 1) % 1000).to_string());
    assert!(
        looks <= 2 * NOTES,
        "the labels of {NOTES} notes looked at {looks} links: each note searches the links \
         before it"
    );
}

#[test]
fn the_label_of_a_note_is_the_text_of_the_first_link_to_it() {
    let resolver = Resolver {
        style_sheet: &no_style_sheet,
        link: &any_link,
        footnote: &no_footnote,
        image: &no_image,
    };
    let built = build_chapter(
        "<html xmlns:epub=\"http://www.idpf.org/2007/ops\"><body>\
         <p>One<a epub:type=\"noteref\" href=\"#a%20b\">*</a> two\
         <a epub:type=\"noteref\" href=\"#a%20b\">see the note</a></p>\
         <aside epub:type=\"footnote\" id=\"a b\"><p>The note.</p></aside></body></html>",
        &resolver,
    );
    assert_eq!(labels(&built), ["*"]);
}
