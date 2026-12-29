use ryn_protocol::wire::Reply;

use super::*;
use crate::conn::fake;

fn run(text: &str, start: u32) -> TextBlock {
    TextBlock {
        inlines: vec![Inline::Text(StyledRun {
            text: text.into(),
            start,
            style: RunStyle::default(),
            link: None,
            ..Default::default()
        })],
        ..TextBlock::default()
    }
}

fn chapter(index: u32) -> RenderChapter {
    let block = match index {
        0 => RenderBlock::Text(run("abc", u32::MAX - 1)),
        1 => RenderBlock::Table {
            headers: Vec::new(),
            rows: vec![vec![vec![run("a", u32::MAX)]]],
            style: ryn_api::TableStyle::default(),
        },
        _ => RenderBlock::Text(run("ab", u32::MAX - 2)),
    };
    RenderChapter {
        index,
        path: "c.xhtml".into(),
        blocks: vec![block],
        highlights: Vec::new(),
        length: u32::MAX,
        ..Default::default()
    }
}

#[test]
fn a_chapter_with_a_run_past_the_last_offset_is_refused() {
    let pool = fake::serve(|call, _| {
        let Call::ReaderChapter { index, .. } = call else {
            panic!("{call:?}")
        };
        let chapter = serde_json::to_value(chapter(index)).unwrap();
        (Reply::Ok(chapter), Vec::new())
    });
    let cache = tempfile::tempdir().unwrap();
    let wired = Wired::remote(pool, cache.path().to_owned());
    let library = LibraryId("l".into());
    let chapters: Vec<ApiResult<RenderChapter>> = (0..3)
        .map(|index| wired.reader_chapter(&library, BookId(1), index))
        .collect();
    assert!(
        chapters[0].is_err(),
        "a text run past the last offset comes through: {:?}",
        chapters[0]
    );
    assert!(
        chapters[1].is_err(),
        "a table run past the last offset comes through: {:?}",
        chapters[1]
    );
    assert_eq!(chapters[2].as_ref().ok(), Some(&chapter(2)));
}
