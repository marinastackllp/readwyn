// Tests of `crates/ryn-reading/src/search.rs`: the context of a match of Find in the book
// starts and ends at the edges of the paragraph of the match.

use ryn_fixtures::books::{self, BookSpec};
use ryn_reader::ReaderDoc;

use super::*;

/// The context of the one match of `query` in a book whose chapter has `paragraphs`.
fn context_in(paragraphs: &[&str], query: &str) -> MatchContext {
    let mut spec = BookSpec::new("Paragraphs", "Ann Author");
    spec.markup = true;
    spec.chapters = vec![paragraphs.iter().map(|p| (*p).to_owned()).collect()];
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("paragraphs.epub");
    std::fs::write(&path, books::epub(&spec)).unwrap();
    let images = dir.path().join("images");
    std::fs::create_dir_all(&images).unwrap();
    let doc = ReaderDoc::open(&path, &images).unwrap();
    let found = search_doc(&doc, query);
    assert_eq!(found.matches.len(), 1, "{query}");
    contexts_in_doc(&doc, &found.matches).unwrap().remove(0)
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
