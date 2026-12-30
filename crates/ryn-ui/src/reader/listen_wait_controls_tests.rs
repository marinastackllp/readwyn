use super::before_a_page_tests::{
    Act, answers, emma, end_of, finished_book, heart, starts, state, the_page_loads,
};
use super::page_follows_tests::{LAST_CHAPTER, Listening};
use super::without_frames_tests::{Reads, path_of};
use super::*;

#[derive(Clone, Copy, Debug)]
enum Before {
    Closed,
    Failed,
    Ended,
    Stopped,
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum Sounds {
    Nothing,
    TheTop(Option<&'static str>),
    Word(u32, u32),
}

/// What a person does in the wait, the status of the player after it, what the backend gets, and
/// what sounds when the page is there.
struct Row(
    &'static str,
    &'static [Act],
    ListenStatus,
    &'static [ListenControl],
    Sounds,
);

const EMMA: Option<&str> = Some("natural-emma");
const TOP: Sounds = Sounds::TheTop(None);

const PAUSE: Act = ReaderView::play_pause;
const BACK: Act = |reader, cx| reader.listen_control(ListenControl::Back, cx);
const FORWARD: Act = |reader, cx| reader.listen_control(ListenControl::Forward, cx);
const FASTER: Act = |reader, cx| reader.listen_control(ListenControl::Speed(1.5), cx);
const PICKS_EMMA: Act = |reader, cx| {
    reader.model.listen.voices = vec![emma()];
    reader.listen_in_voice("natural-emma".into(), cx);
};
const PICKS_EMMA_AS_A_MEMBER: Act = |reader, cx| {
    reader.model.listen.read_only = true;
    PICKS_EMMA(reader, cx);
};
const NARRATION: Act = ReaderView::listen_in_narration;
const JUMP: Act = |reader, cx| reader.jump_to(1, 300, cx);
const LISTEN_FROM_A_WORD: Act = |reader, cx| reader.listen_from(1, 350, cx);
const LARGER_TEXT: Act = |reader, cx| {
    let mut settings = reader.model.doc.settings;
    settings.font_size = Some(30.0);
    reader.set_settings(settings, cx);
};

const PLAYER: &[Row] = &[
    Row("nothing", &[], ListenStatus::Preparing, &[], TOP),
    Row(
        "pause",
        &[PAUSE],
        ListenStatus::Paused,
        &[],
        Sounds::Nothing,
    ),
    Row(
        "pause, play",
        &[PAUSE, PAUSE],
        ListenStatus::Preparing,
        &[],
        TOP,
    ),
    Row(
        "back, forward",
        &[BACK, FORWARD],
        ListenStatus::Preparing,
        &[],
        TOP,
    ),
    Row(
        "speed",
        &[FASTER],
        ListenStatus::Preparing,
        &[ListenControl::Speed(1.5)],
        TOP,
    ),
];

const VOICES: &[Row] = &[
    Row(
        "a voice",
        &[PICKS_EMMA],
        ListenStatus::Preparing,
        &[],
        Sounds::TheTop(EMMA),
    ),
    Row(
        "a voice of a member",
        &[PICKS_EMMA_AS_A_MEMBER],
        ListenStatus::Preparing,
        &[],
        Sounds::TheTop(EMMA),
    ),
    Row(
        "pause, a voice",
        &[PAUSE, PICKS_EMMA],
        ListenStatus::Paused,
        &[],
        Sounds::Nothing,
    ),
    Row(
        "pause, a voice, play",
        &[PAUSE, PICKS_EMMA, PAUSE],
        ListenStatus::Preparing,
        &[],
        Sounds::TheTop(EMMA),
    ),
    Row(
        "a voice, the narration",
        &[PICKS_EMMA, NARRATION],
        ListenStatus::Preparing,
        &[],
        TOP,
    ),
];

const PLACES: &[Row] = &[
    Row(
        "listen",
        &[ReaderView::toggle_listen],
        ListenStatus::Off,
        &[ListenControl::Stop],
        Sounds::Nothing,
    ),
    Row("a jump", &[JUMP], ListenStatus::Preparing, &[], TOP),
    Row(
        "pause, a jump, a word",
        &[PAUSE, JUMP, LISTEN_FROM_A_WORD],
        ListenStatus::Preparing,
        &[],
        Sounds::Word(1, 350),
    ),
    Row(
        "page back",
        &[ReaderView::previous_page],
        ListenStatus::Preparing,
        &[],
        TOP,
    ),
    Row(
        "close",
        &[ReaderView::close_book],
        ListenStatus::Off,
        &[ListenControl::Stop],
        Sounds::Nothing,
    ),
];

/// The text of a new size needs a frame.
const NEW_LAYOUT: Row = Row(
    "larger text",
    &[LARGER_TEXT],
    ListenStatus::Preparing,
    &[],
    TOP,
);

fn finished<'a>(cx: &'a mut gpui::TestAppContext) -> Listening<'a> {
    let book = Reads::default();
    answers(&book);
    finished_book(cx, book, ReadingView::Pages, |_, _| {})
}

fn enter_the_wait(listening: &mut Listening<'_>, before: Before) {
    listening.reader.update(listening.cx, |reader, _| {
        reader.model.listen = ryn_view::listen::reader::ReaderListen::default();
        reader.tasks.listen_poll = None;
    });
    if !matches!(before, Before::Closed) {
        listening.act(JUMP);
        listening.act(ReaderView::toggle_listen);
        listening.hear(1, 70);
        match before {
            Before::Failed => listening.voice_is(ListenStatus::Failed("No sound.".into())),
            Before::Ended => listening.voice_is(ListenStatus::Ended),
            _ => listening.act(ReaderView::toggle_listen),
        }
    }
    answers(&listening.backend);
    *listening.backend.failing.lock().unwrap() = Some(LAST_CHAPTER);
    listening.act(|reader, cx| {
        let pages = &mut reader.model.pages;
        pages.chapters.remove(&LAST_CHAPTER);
        pages.layouts.remove(&LAST_CHAPTER);
        pages.paginators.remove(&LAST_CHAPTER);
        reader.go_to(LAST_CHAPTER, end_of(&Reads::default()), cx);
        reader.play_pause(cx);
    });
    listening.reader.read_with(listening.cx, |reader, _| {
        let listen = &reader.model.listen;
        assert!(listen.awaits_page(), "{before:?}");
        assert!(listen.followed.is_none(), "{before:?}: the old place");
        let left = model::player_left(&listen.state);
        assert_eq!(left.as_deref(), Some(text!("listen-preparing")));
    });
    let mut controls = listening.backend.controls.lock().unwrap();
    assert_eq!(controls.pop(), Some(ListenControl::Stop), "{before:?}");
    controls.clear();
    drop(controls);
    listening.backend.starts.lock().unwrap().clear();
}

fn each_control_is_true_and_starts_no_sound_in_the_wait(
    cx: &mut gpui::TestAppContext,
    before: Before,
    rows: &[Row],
) {
    finished(cx).without_frames(|listening| {
        for row in rows {
            enter_the_wait(listening, before);
            assert_row(listening, before, row);
        }
    });
}

fn assert_row(listening: &mut Listening<'_>, before: Before, row: &Row) {
    let Row(what, acts, status, asks, sounds) = row;
    for act in *acts {
        listening.act(act);
    }
    assert_eq!(state(listening).0, *status, "{before:?}: {what}");
    the_page_loads(listening);
    let asked = listening.backend.controls.lock().unwrap().clone();
    assert_eq!(asked, *asks, "{before:?}: {what}");
    let start = |reader: &ReaderView, _: &gpui::App| reader.model.listen_start();
    let top = listening.reader.read_with(listening.cx, start);
    let started = match *sounds {
        Sounds::Nothing => None,
        Sounds::TheTop(voice) => Some((top, voice)),
        Sounds::Word(chapter, offset) => Some(((chapter, offset), None)),
    };
    let started =
        started.map(|((chapter, at), voice)| ((path_of(chapter), at), voice.map(str::to_owned)));
    assert_eq!(
        starts(listening),
        Vec::from_iter(started),
        "{before:?}: {what}"
    );
}

macro_rules! each_control_after {
    ($($name:ident: $before:ident;)*) => {$(
        mod $name {
            use super::*;

            #[gpui::test]
            fn of_the_player(cx: &mut gpui::TestAppContext) {
                each_control_is_true_and_starts_no_sound_in_the_wait(cx, Before::$before, PLAYER);
            }

            #[gpui::test]
            fn of_the_voice_menu(cx: &mut gpui::TestAppContext) {
                each_control_is_true_and_starts_no_sound_in_the_wait(cx, Before::$before, VOICES);
            }

            #[gpui::test]
            fn of_the_text(cx: &mut gpui::TestAppContext) {
                let mut listening = finished(cx);
                enter_the_wait(&mut listening, Before::$before);
                assert_row(&mut listening, Before::$before, &NEW_LAYOUT);
            }

            #[gpui::test]
            fn of_the_place(cx: &mut gpui::TestAppContext) {
                each_control_is_true_and_starts_no_sound_in_the_wait(cx, Before::$before, PLACES);
            }
        }
    )*};
}

each_control_after! {
    each_control_in_the_wait_of_a_closed_player: Closed;
    each_control_in_the_wait_after_a_failed_voice: Failed;
    each_control_in_the_wait_after_the_end_of_a_voice: Ended;
    each_control_in_the_wait_after_a_stopped_voice: Stopped;
}

#[gpui::test]
fn a_press_in_the_wait_draws_the_player(cx: &mut gpui::TestAppContext) {
    let mut listening = finished(cx);
    enter_the_wait(&mut listening, Before::Closed);
    let draws = std::rc::Rc::new(std::cell::Cell::new(0));
    let count = draws.clone();
    let _watch = listening
        .cx
        .update(|_, cx| cx.observe(&listening.reader, move |_, _| count.set(count.get() + 1)));
    listening
        .reader
        .update(listening.cx, ReaderView::play_pause);
    listening.cx.run_until_parked();
    assert_eq!(draws.get(), 1);
}

#[gpui::test]
fn a_voice_that_the_library_cannot_store_starts_and_the_reader_says_it(
    cx: &mut gpui::TestAppContext,
) {
    let mut listening = finished(cx);
    enter_the_wait(&mut listening, Before::Closed);
    listening.act(|reader, _| reader.model.listen.next_start_voice = heart());
    listening.act(PICKS_EMMA);
    let says = |reader: &ReaderView, _: &gpui::App| reader.model.doc.notices.shown().is_some();
    assert!(listening.reader.read_with(listening.cx, says));
    the_page_loads(&mut listening);
    let voices: Vec<_> = starts(&listening).into_iter().map(|(_, v)| v).collect();
    assert_eq!(voices, [EMMA.map(str::to_owned)]);
}

#[gpui::test]
fn the_wait_polls_only_after_the_old_voice_stopped(cx: &mut gpui::TestAppContext) {
    let mut listening = finished(cx);
    let polls = |reader: &ReaderView, _: &gpui::App| reader.tasks.listen_poll.is_some();
    enter_the_wait(&mut listening, Before::Closed);
    assert!(listening.reader.read_with(listening.cx, polls));
    listening.reader.update(listening.cx, |reader, cx| {
        reader.toggle_listen(cx);
        reader.toggle_listen(cx);
        assert!(reader.tasks.listen_poll.is_none(), "the stop has no reply");
        reader.toggle_listen(cx);
    });
    listening.cx.run_until_parked();
    assert!(!listening.reader.read_with(listening.cx, polls), "closed");
}

#[gpui::test]
fn a_late_reply_to_a_choice_in_the_wait_does_not_close_the_player(cx: &mut gpui::TestAppContext) {
    for choice in [FASTER, PICKS_EMMA_AS_A_MEMBER] {
        let mut listening = finished(cx);
        enter_the_wait(&mut listening, Before::Closed);
        *listening.backend.voice.lock().unwrap() = ryn_api::ListenState::default();
        listening.reader.update(listening.cx, |reader, cx| {
            choice(reader, cx);
            reader.start_listening_at(1, 300, false, cx);
        });
        listening.cx.run_until_parked();
        let open = |reader: &ReaderView, _: &gpui::App| reader.model.listen.open;
        assert!(listening.reader.read_with(listening.cx, open));
    }
}

fn controls_just_after_listen_keep_the_player(cx: &mut gpui::TestAppContext, controls: &[Act]) {
    for control in controls {
        let mut listening = finished(cx);
        listening.act(JUMP);
        *listening.backend.voice.lock().unwrap() = ryn_api::ListenState::default();
        listening.reader.update(listening.cx, |reader, cx| {
            reader.toggle_listen(cx);
            assert!(!reader.model.listen.awaits_page());
            control(reader, cx);
        });
        listening.cx.run_until_parked();
        let listen = |reader: &ReaderView, _: &gpui::App| {
            (reader.model.listen.open, reader.model.listen.plays())
        };
        assert_eq!(
            listening.reader.read_with(listening.cx, listen),
            (true, true)
        );
        assert_eq!(starts(&listening).len(), 1);
    }
}

#[gpui::test]
fn a_choice_just_after_listen_does_not_close_the_player(cx: &mut gpui::TestAppContext) {
    controls_just_after_listen_keep_the_player(cx, &[FASTER, PICKS_EMMA_AS_A_MEMBER, BACK]);
}

#[gpui::test]
fn a_pause_just_after_listen_does_not_close_the_player(cx: &mut gpui::TestAppContext) {
    let pause: Act = |reader, cx| reader.listen_control(ListenControl::Pause, cx);
    controls_just_after_listen_keep_the_player(cx, &[pause, PAUSE]);
}

fn after_a_failed_voice<'a>(cx: &'a mut gpui::TestAppContext) -> Listening<'a> {
    let mut listening = finished(cx);
    listening.act(JUMP);
    listening.act(ReaderView::toggle_listen);
    listening.hear(1, 70);
    listening.voice_is(ListenStatus::Failed("No sound.".into()));
    listening.backend.starts.lock().unwrap().clear();
    listening
}

fn presses_play(listening: &mut Listening<'_>, waits: bool) {
    listening.reader.update(listening.cx, |reader, cx| {
        if waits {
            let pages = &mut reader.model.pages;
            pages.chapters.remove(&LAST_CHAPTER);
            pages.layouts.remove(&LAST_CHAPTER);
            pages.paginators.remove(&LAST_CHAPTER);
            reader.go_to(LAST_CHAPTER, end_of(&Reads::default()), cx);
        }
        reader.play_pause(cx);
        assert_eq!(reader.model.listen.awaits_page(), waits);
        assert!(
            reader.tasks.listen_poll.is_none(),
            "the poll of the old voice"
        );
    });
}

fn space_tries_a_refused_start_again(cx: &mut gpui::TestAppContext, waits: bool) {
    for has_failed in [false, true] {
        let mut listening = if has_failed {
            after_a_failed_voice(cx)
        } else {
            finished(cx)
        };
        *listening.backend.refuses.lock().unwrap() = true;
        presses_play(&mut listening, waits);
        the_page_loads(&mut listening);
        assert_eq!(starts(&listening), []);
        *listening.backend.refuses.lock().unwrap() = false;
        answers(&listening.backend);
        listening.act(ReaderView::play_pause);
        assert_eq!(starts(&listening).len(), 1, "failed before: {has_failed}");
        assert_eq!(state(&mut listening).0, ListenStatus::Preparing);
    }
}

#[gpui::test]
fn space_tries_again_after_a_refused_start(cx: &mut gpui::TestAppContext) {
    space_tries_a_refused_start_again(cx, false);
}

#[gpui::test]
fn space_tries_again_after_a_refused_start_of_the_wait(cx: &mut gpui::TestAppContext) {
    space_tries_a_refused_start_again(cx, true);
}

#[gpui::test]
fn listen_from_a_word_before_the_reply_of_a_start_starts_there(cx: &mut gpui::TestAppContext) {
    let mut listening = after_a_failed_voice(cx);
    listening.voice_is(ListenStatus::Ended);
    listening.backend.controls.lock().unwrap().clear();
    listening.reader.update(listening.cx, |reader, cx| {
        reader.play_pause(cx);
        reader.listen_from(1, 350, cx);
    });
    listening.cx.run_until_parked();
    assert_eq!(*listening.backend.controls.lock().unwrap(), []);
    let last = starts(&listening).pop();
    assert_eq!(last, Some(((path_of(1), 350), None)));
}
