use gpui::TestAppContext;
use ryn_api::{
    Inline, ListenControl, ListenState, ListenStatus, Lookup, PartialBackend, RenderBlock,
    StyledRun, VoiceOption, WordBook,
};
use ryn_view::reader::find::Find;
use ryn_view::reader::lookup::Offer;

use super::*;

const FULL: &str = "The connection is down.";

#[derive(Default)]
struct Refuses;

fn refuse<T>() -> ApiResult<T> {
    Err(ryn_api::ApiError::other(FULL))
}

impl PartialBackend for Refuses {
    fn reader_chapter(&self, _: &LibraryId, _: BookId, index: u32) -> ApiResult<RenderChapter> {
        if index > 0 {
            return refuse();
        }
        let run = StyledRun {
            text: "word ".repeat(40),
            ..Default::default()
        };
        Ok(RenderChapter {
            path: "c0.xhtml".into(),
            blocks: vec![RenderBlock::Text(ryn_api::TextBlock {
                scale: 1.0,
                inlines: vec![Inline::Text(run)],
                ..Default::default()
            })],
            length: 200,
            ..Default::default()
        })
    }
    fn look_up(&self, _: &str, _: u32) -> ApiResult<Option<Lookup>> {
        refuse()
    }
    fn speak(&self, _: &str, _: Option<&WordBook>) -> ApiResult<()> {
        refuse()
    }
    fn ready_voices(&self, _: &str) -> ApiResult<Vec<VoiceOption>> {
        refuse()
    }
    fn listen(&self, _: &ryn_api::ListenRequest) -> ApiResult<ryn_api::ListenStart> {
        refuse()
    }
    fn listen_state(&self) -> ApiResult<ListenState> {
        refuse()
    }
    fn listen_control(&self, _: ryn_api::ListenTurn, _: &ListenControl) -> ApiResult<()> {
        refuse()
    }
    fn download_dictionary(&self, _: &str) -> ApiResult<()> {
        refuse()
    }
    fn stop_dictionary_download(&self, _: &str) -> ApiResult<()> {
        refuse()
    }
    fn search_book(&self, _: &LibraryId, _: BookId, _: &str) -> ApiResult<ryn_api::BookSearch> {
        refuse()
    }
}

type Step = fn(&mut ReaderView, &mut Context<ReaderView>);

fn listens(view: &mut ReaderView) {
    view.model.listen.begin_open();
    view.model.listen.open = true;
    view.model.listen.state.status = ListenStatus::Playing;
}

#[track_caller]
fn each_says(steps: &[(Step, &str)]) {
    let mut cx = TestAppContext::single();
    cx.update(|cx| {
        crate::install(cx);
        theme::apply(ryn_api::Appearance::default(), cx);
    });
    let book = ReaderBook {
        opened_from_device: None,
        book: BookId(7),
        title: "A book".into(),
        chapters: vec!["c0.xhtml".into(), "c1.xhtml".into()],
        chapter_lengths: vec![200, 200],
        toc: vec![],
        position: None,
        language: Some("en".into()),
        bookmarks: vec![],
    };
    let (view, vcx) = cx.add_window_view(move |_, cx| {
        let library = LibraryId("a".into());
        ReaderView::new(Arc::new(Refuses), library, book, Default::default(), cx)
    });
    vcx.run_until_parked();
    for (step, not_done) in steps {
        view.update(vcx, |view, cx| {
            view.model.doc.notices = Default::default();
            step(view, cx);
        });
        vcx.run_until_parked();
        let shown = view.read_with(vcx, |view, _| {
            view.model.doc.notices.shown().map(|n| n.text.clone())
        });
        assert_eq!(shown, Some(format!("{not_done} {FULL}")));
        view.update(vcx, |view, _| view.tasks.listen_poll = None);
    }
}

#[test]
fn a_step_of_the_text_that_fails_says_what_was_not_done() {
    each_says(&[
        (|v, cx| v.visit_chapter(1, cx), "The chapter did not load."),
        (|v, cx| v.look_up(6, cx), "The word was not looked up."),
        (
            |v, cx| v.act_on_offer(Offer::Download, "a".into(), cx),
            "The download did not start.",
        ),
        (
            |v, cx| v.act_on_offer(Offer::Stop, "a".into(), cx),
            "The download was not stopped.",
        ),
        (
            |v, cx| {
                v.model.find = Some(Find::default());
                v.find_changed("word", cx);
            },
            "The search stopped.",
        ),
    ]);
}

#[test]
fn a_step_of_listen_that_fails_says_what_was_not_done() {
    each_says(&[
        (|v, cx| v.refresh_voices(cx), "The voices did not load."),
        (|v, cx| v.start_listening(cx), "Listening did not start."),
        (
            |v, cx| {
                listens(v);
                v.listen_control(ListenControl::Pause, cx);
            },
            "Listening did not stop.",
        ),
        (
            |v, cx| {
                listens(v);
                v.listen_control(ListenControl::Forward, cx);
            },
            "Listening did not move to the other place.",
        ),
        (
            |v, cx| {
                listens(v);
                v.listen_from(1, 0, cx);
            },
            "Listening did not move to the other place.",
        ),
        (
            |v, cx| {
                listens(v);
                let turn = v.model.listen.begin_call();
                v.apply_voice_choice(Some(turn), refuse(), cx);
                cx.notify();
            },
            "The voice was not changed.",
        ),
        (
            |v, cx| {
                listens(v);
                v.listen_tick(cx);
            },
            "The page did not follow the voice.",
        ),
        (
            |v, cx| {
                listens(v);
                v.stop_listening(cx);
            },
            "Listening did not stop.",
        ),
    ]);
}
