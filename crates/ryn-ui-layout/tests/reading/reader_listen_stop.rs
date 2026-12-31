use crate::common;

use common::*;
use gpui::{Context, Entity, TestAppContext, VisualTestContext};
use ryn_api::*;
use ryn_ui::LibraryWindow;
use ryn_ui::reader::ReaderView;

struct Voice {
    slow: SlowCall,
    reads: std::sync::Arc<std::sync::Mutex<bool>>,
}

impl Voice {
    fn reads(&self) -> bool {
        *self.reads.lock().unwrap()
    }
}

fn open_narrated(
    cx: &mut TestAppContext,
) -> (Entity<LibraryWindow>, &mut VisualTestContext, Voice) {
    let chapter = chapter(PROSE, 2, vec![]);
    let fake = middlemarch();
    *fake.listening.lock().unwrap() = Some(ListenState {
        status: ListenStatus::Playing,
        end: 10,
        ..ListenState::default()
    });
    let voice = Voice {
        slow: fake.slow_listen.clone(),
        reads: fake.voice_reads.clone(),
    };
    let book = reader_book("Middlemarch", &chapter, 0);
    let (view, vcx) = open_reader(cx, fake, book, chapter, WIDTH, HEIGHT);
    (view, vcx, voice)
}

fn stop_while_listening_starts(stop: fn(&mut ReaderView, &mut Context<ReaderView>)) {
    let mut cx = TestAppContext::single();
    let (view, vcx, voice) = open_narrated(&mut cx);
    *voice.slow.lock().unwrap() = Some(vcx.executor());
    update_reader(&view, vcx, |r, _, cx| {
        r.toggle_listen(cx);
        stop(r, cx);
    });
    let_the_voice_go_on(vcx);
    assert!(!voice.reads(), "the voice reads on");
}

#[test]
fn a_second_click_on_listen_while_listening_starts_leaves_no_voice() {
    stop_while_listening_starts(|r, cx| r.toggle_listen(cx));
}

#[test]
fn a_book_that_closes_while_listening_starts_leaves_no_voice() {
    stop_while_listening_starts(|r, cx| r.close_book(cx));
}

#[test]
fn listen_after_a_stop_reads() {
    let mut cx = TestAppContext::single();
    let (view, vcx, voice) = open_narrated(&mut cx);
    for reads in [true, false, true] {
        update_reader(&view, vcx, |r, _, cx| r.toggle_listen(cx));
        let_the_voice_go_on(vcx);
        assert_eq!(voice.reads(), reads);
        assert_eq!(read_reader(&view, vcx, |r| r.model.listen.open), reads);
    }
}
