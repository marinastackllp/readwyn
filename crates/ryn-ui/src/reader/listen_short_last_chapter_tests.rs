use super::finished_book_tests::place_stored_at_quit;
use super::page_follows_tests::{LAST, LAST_CHAPTER, Listening, in_view, listening_to};
use super::without_frames_tests::{Reads, WORDS, opened_at, path_of};
use super::*;
use ryn_api::ReadingPosition;

const LAST_WORD: u32 = 2 * WORDS - 1;

fn book() -> Reads {
    Reads {
        short: Some((LAST_CHAPTER, 2)),
        ..Reads::default()
    }
}

fn top_chapter(listening: &mut Listening<'_>) -> u32 {
    listening.scroll_place().0
}

#[gpui::test]
fn the_voice_in_a_short_last_chapter_stores_its_place_in_the_view_scroll(
    cx: &mut gpui::TestAppContext,
) {
    let settings = in_view(ReadingView::Scroll);
    for start in [(1, 100), (LAST_CHAPTER - 1, LAST - 60)] {
        listening_to(cx, book(), settings, start, |listening| {
            listening.hear(LAST_CHAPTER - 1, LAST);
            for word in [0, 40, 70] {
                listening.hear(LAST_CHAPTER, word);
                assert!(top_chapter(listening) < LAST_CHAPTER, "a short chapter");
                let (chapter, _) = listening.stored().expect("a stored place");
                assert_eq!(chapter, path_of(LAST_CHAPTER), "{start:?}: {word}");
                let quit = place_stored_at_quit(listening);
                let (chapter, offset) = quit.expect("a stored place");
                assert_eq!(chapter, path_of(LAST_CHAPTER), "{start:?}: {word}");
                assert!(
                    (word * 5..=word * 5 + 4).contains(&offset),
                    "{start:?}: the voice is at {}, the place is {offset}",
                    word * 5
                );
            }
            listening.hear(LAST_CHAPTER, LAST_WORD);
            assert_eq!(listening.percent(), 100, "{start:?}: the last word");
        });
    }
}

#[gpui::test]
fn a_jump_into_a_short_last_chapter_stores_its_line_and_opens_there(cx: &mut gpui::TestAppContext) {
    for start in [(1, 100), (LAST_CHAPTER - 1, LAST - 60)] {
        for word in [0, 40, LAST_WORD] {
            let settings = in_view(ReadingView::Scroll);
            listening_to(cx, book(), settings, start, |listening| {
                listening.act(ReaderView::stop_listening);
                listening.act(|reader, cx| reader.go_to(LAST_CHAPTER, word * 5, cx));
                assert!(top_chapter(listening) < LAST_CHAPTER, "a short chapter");
                let line = Some((path_of(LAST_CHAPTER), word * 5));
                assert_eq!(listening.stored(), line, "{start:?}");
                assert_eq!(place_stored_at_quit(listening), line, "{start:?}");
            });
            for view in [ReadingView::Scroll, ReadingView::Pages] {
                let place = ReadingPosition::new(path_of(LAST_CHAPTER), word * 5);
                let (screen, cx) = opened_at(cx, Arc::new(book()), in_view(view), Some(place));
                let reader = screen.read_with(cx, |screen, _| screen.reader.clone());
                reader.read_with(cx, |reader, _| {
                    let sentence = word * 5..word * 5 + 4;
                    assert!(reader.shows_sentence(LAST_CHAPTER, &sentence), "{view:?}");
                });
            }
        }
    }
}
