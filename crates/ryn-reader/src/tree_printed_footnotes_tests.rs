use super::*;
use ryn_api::StyledRun;

fn no_style_sheet(_: &str) -> Option<String> {
    None
}

fn sheet_that_hides_notes(_: &str) -> Option<String> {
    Some("aside { display: none }".to_owned())
}

fn any_link(_: &str) -> Option<LinkTarget> {
    Some(LinkTarget::default())
}

fn no_footnote(_: &str, _: Option<&str>) -> Option<ryn_formats::NoteText> {
    None
}

fn no_image(_: &str) -> Option<ImageInfo> {
    None
}

fn build(body: &str, style_sheet: &dyn Fn(&str) -> Option<String>) -> Built {
    let resolver = Resolver {
        style_sheet,
        link: &any_link,
        footnote: &no_footnote,
        image: &no_image,
    };
    let html = format!(
        "<html xmlns:epub=\"http://www.idpf.org/2007/ops\"><head>\
         <link rel=\"stylesheet\" href=\"book.css\"/></head><body>{body}</body></html>"
    );
    build_chapter(&html, &resolver)
}

fn chapter(body: &str) -> Built {
    build(body, &no_style_sheet)
}

fn text_of(block: &TextBlock) -> String {
    block
        .inlines
        .iter()
        .filter_map(|i| match i {
            Inline::Text(StyledRun { text, .. }) => Some(text.as_str()),
            Inline::LineBreak => None,
        })
        .collect()
}

fn block_with<'a>(built: &'a Built, words: &str) -> &'a TextBlock {
    built
        .blocks
        .iter()
        .find_map(|b| match b {
            RenderBlock::Text(t) if text_of(t).contains(words) => Some(t),
            _ => None,
        })
        .unwrap_or_else(|| panic!("no block with {words:?}: {:?}", built.blocks))
}

fn rules(built: &Built) -> usize {
    built
        .blocks
        .iter()
        .filter(|b| matches!(b, RenderBlock::Rule { .. }))
        .count()
}

const TIDES: &str = "<p>The keeper checked them every morning\
     <a epub:type=\"noteref\" href=\"#note-1\" id=\"ref-1\">1</a>.</p>\
     <aside epub:type=\"footnote\" id=\"note-1\">\
     <p>The tide tables came from the harbour office twice a year.</p></aside>";

#[test]
fn a_footnote_aside_prints_as_a_small_note_under_a_rule() {
    let built = chapter(TIDES);
    let note = block_with(&built, "harbour office");
    assert_eq!(
        text_of(note),
        "The tide tables came from the harbour office twice a year."
    );
    assert_eq!(note.marker.as_deref(), Some("1"), "the label of the note");
    assert_eq!(note.align, TextAlignment::Start);
    assert_eq!(note.text_indent, 0.0);
    assert!(
        (note.scale - NOTE_SCALE).abs() < 0.001,
        "the small text of a note: {}",
        note.scale
    );
    assert!(note.margin_left >= NOTE_LABEL_ROOM, "room for the label");
    let at = |pred: &dyn Fn(&RenderBlock) -> bool| built.blocks.iter().position(pred);
    let rule = at(&|b| matches!(b, RenderBlock::Rule { .. })).expect("a rule");
    let paragraph = at(&|b| matches!(b, RenderBlock::Text(t) if text_of(t).contains("keeper")));
    let printed = at(&|b| matches!(b, RenderBlock::Text(t) if text_of(t).contains("harbour")));
    assert!(
        paragraph < Some(rule) && Some(rule) < printed,
        "{:?}",
        built.blocks
    );
}

#[test]
fn only_the_rule_before_the_printed_notes_is_theirs() {
    let built = chapter(&format!("<p>Text.</p><hr/><h2 id=\"s2\">2</h2>{TIDES}"));
    let notes: Vec<bool> = built
        .blocks
        .iter()
        .filter_map(|b| match b {
            RenderBlock::Rule { before_notes, .. } => Some(*before_notes),
            _ => None,
        })
        .collect();
    assert_eq!(notes, [false, true]);
}

#[test]
fn the_text_of_a_printed_note_has_its_place_in_the_chapter() {
    let built = chapter(TIDES);
    let paragraph = block_with(&built, "keeper");
    let note = block_with(&built, "harbour office");
    let end_of_paragraph = paragraph
        .inlines
        .iter()
        .filter_map(|i| match i {
            Inline::Text(run) => Some(run.start + run.text.chars().count() as u32),
            Inline::LineBreak => None,
        })
        .max()
        .expect("the paragraph has text");
    let start = note.start().expect("the note has text");
    assert!(
        start >= end_of_paragraph,
        "{start} after {end_of_paragraph}"
    );
}

#[test]
fn a_style_sheet_that_hides_the_notes_for_a_popup_does_not_hide_them() {
    let built = build(TIDES, &sheet_that_hides_notes);
    let note = block_with(&built, "harbour office");
    assert_eq!(note.marker.as_deref(), Some("1"));
}

#[test]
fn the_notes_of_a_group_share_one_rule_and_keep_their_labels() {
    let built = chapter(
        "<p>A storm<a epub:type=\"noteref\" href=\"#n1\">1</a> and a wreck\
         <a epub:type=\"noteref\" href=\"#n2\">2</a>.</p>\
         <aside epub:type=\"footnote\" id=\"n1\"><p>Force ten.</p></aside>\n\
         <aside epub:type=\"footnote\" id=\"n2\"><p>The brig Alder.</p></aside>",
    );
    assert_eq!(rules(&built), 1, "{:?}", built.blocks);
    assert_eq!(block_with(&built, "Force ten").marker.as_deref(), Some("1"));
    assert_eq!(
        block_with(&built, "brig Alder").marker.as_deref(),
        Some("2")
    );
}

#[test]
fn a_note_whose_reference_is_a_long_text_is_labelled_with_its_number() {
    let built = chapter(
        "<p>The keeper wrote it down \
         (<a epub:type=\"noteref\" href=\"#n1\">see the note</a>).</p>\
         <aside epub:type=\"footnote\" id=\"n1\"><p>In the log of the lamp room.</p></aside>",
    );
    assert_eq!(
        block_with(&built, "log of the lamp room").marker.as_deref(),
        Some("1")
    );
}

#[test]
fn a_file_of_notes_alone_starts_without_a_rule() {
    let built = chapter(
        "<aside epub:type=\"footnote\" id=\"fn1\"><p>The first note.</p></aside>\
         <aside epub:type=\"footnote\" id=\"fn2\"><p>The second note.</p></aside>",
    );
    assert_eq!(rules(&built), 0, "{:?}", built.blocks);
    assert_eq!(
        block_with(&built, "first note").marker.as_deref(),
        Some("1")
    );
    assert_eq!(
        block_with(&built, "second note").marker.as_deref(),
        Some("2")
    );
}

#[test]
fn an_aside_that_is_not_a_footnote_stays_an_aside() {
    let built = chapter("<p>The lamp.</p><aside><p>A sidebar of the keeper.</p></aside>");
    let aside = block_with(&built, "sidebar");
    assert_eq!(aside.marker, None);
    assert_eq!(rules(&built), 0);
    assert_eq!(aside.scale, 1.0);
}

#[test]
fn a_note_with_the_attribute_hidden_prints_no_rule_and_takes_no_number() {
    let built = chapter(
        "<p>Text<a epub:type=\"noteref\" href=\"#n1\">1</a>.</p>\
         <aside epub:type=\"footnote\" id=\"n1\" hidden=\"hidden\"><p>Note one.</p></aside>\
         <p>More<a epub:type=\"noteref\" href=\"#n2\">2</a>.</p>\
         <aside epub:type=\"footnote\" id=\"n2\" hidden=\"hidden\"><p>Note two.</p></aside>",
    );
    assert_eq!(rules(&built), 0, "{:?}", built.blocks);
    assert_eq!(built.blocks.len(), 2, "{:?}", built.blocks);

    let built = chapter(
        "<aside epub:type=\"footnote\" hidden=\"hidden\"><p>Note one.</p></aside>\
         <p>Text.</p><aside epub:type=\"footnote\"><p>Note two.</p></aside>",
    );
    assert_eq!(rules(&built), 1, "{:?}", built.blocks);
    assert_eq!(block_with(&built, "Note two").marker.as_deref(), Some("1"));
}
