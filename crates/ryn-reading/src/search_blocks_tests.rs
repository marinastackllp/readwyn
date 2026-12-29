use ryn_fixtures::books::{self, BookSpec};
use ryn_reader::ReaderDoc;

use super::*;

pub(super) fn open(chapters: &[&[&str]]) -> (tempfile::TempDir, ReaderDoc) {
    let mut spec = BookSpec::new("Paragraphs", "Ann Author");
    spec.markup = true;
    spec.chapters = chapters
        .iter()
        .map(|paragraphs| paragraphs.iter().map(|p| (*p).to_owned()).collect())
        .collect();
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("paragraphs.epub");
    std::fs::write(&path, books::epub(&spec)).unwrap();
    let images = dir.path().join("images");
    std::fs::create_dir_all(&images).unwrap();
    let doc = ReaderDoc::open(&path, &images).unwrap();
    (dir, doc)
}

pub(super) fn context_of(doc: &ReaderDoc, query: &str) -> MatchContext {
    let found = search_doc(doc, query);
    assert_eq!(found.matches.len(), 1, "{query}");
    contexts_in_doc(doc, &found.matches).unwrap().remove(0)
}

fn context_in(paragraphs: &[&str], query: &str) -> MatchContext {
    context_of(&open(&[paragraphs]).1, query)
}

#[test]
fn text_that_the_user_copied_from_two_paragraphs_is_found() {
    let paragraphs = ["one two", "three&#160;four &#160; five"];
    assert_eq!(context_in(&paragraphs, "two  three").text, "two three");
    assert_eq!(context_in(&paragraphs, "two\n\nthree").text, "two three");
    assert_eq!(
        context_in(&paragraphs, "three\u{a0}four  five").text,
        "three four five"
    );
}

#[test]
fn the_context_after_a_match_ends_with_its_paragraph_in_a_chapter_with_ruby() {
    let context = context_in(
        &[
            "朝、私は<ruby>東京<rt>とうきょう</rt></ruby>へ<ruby>行<rt>い</rt></ruby>きました。",
            "次の段落です。",
        ],
        "へ行",
    );
    assert_eq!(context.before, "朝、私は東京");
    assert_eq!(context.text, "へ行");
    assert_eq!(context.after, "きました。");
}

#[test]
fn the_context_after_a_match_is_whole_after_a_paragraph_with_many_readings() {
    let readings = "<ruby>字<rt>よみかた</rt></ruby>".repeat(40);
    let rest = "本".repeat(60);
    let context = context_in(&[&readings, &format!("目的地{rest}")], "目的地");
    assert_eq!(context.before, "");
    assert_eq!(context.after, format!("{}…", "本".repeat(CONTEXT)));
}

const NOTE: &str = "<a epub:type=\"noteref\" href=\"#n\">[12]</a>";

#[test]
fn a_footnote_reference_before_a_match_does_not_cut_the_start_of_the_paragraph() {
    let queen = format!("The queen{NOTE} went away.");
    let context = context_in(&["First.", &queen], "away");
    assert_eq!(context.before, "The queen[12] went ");
    assert_eq!(context.after, ".");

    let ruby = "<ruby>東京<rt>とうきょう</rt></ruby>";
    let context = context_in(&[ruby, &format!("{ruby}{NOTE} went away.")], "away");
    assert_eq!(context.before, "東京[12] went ");
    assert_eq!(context.after, ".");
}

#[test]
fn a_footnote_reference_after_a_match_does_not_cut_the_end_of_the_paragraph() {
    let queen = format!("The queen{NOTE} left.");
    let context = context_in(&[&queen, "Next."], "queen");
    assert_eq!(context.before, "The ");
    assert_eq!(context.after, "[12] left.");
}

#[test]
fn the_context_stays_in_its_paragraph_beside_a_long_paragraph_without_spaces() {
    let long = "前".repeat(800);
    let context = context_in(&[&long, "これは対象です。", &long], "対象");
    assert_eq!(context.before, "これは");
    assert_eq!(context.after, "です。");
}

#[test]
fn the_context_does_not_cross_a_hidden_block() {
    let hidden = "<span hidden=\"hidden\">One.<br/>Two.</span>";
    let context = context_in(
        &["Before.", hidden, "The queen left.", hidden, "After."],
        "queen",
    );
    assert_eq!(context.before, "The ");
    assert_eq!(context.after, " left.");

    let inline = format!("The {hidden} queen {hidden} left.");
    let context = context_in(&["Before.", &inline, "After."], "queen");
    assert_eq!(context.before, "The ");
    assert_eq!(context.after, " left.");
}
