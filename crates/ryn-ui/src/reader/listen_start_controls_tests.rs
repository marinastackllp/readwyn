use super::before_a_page_tests::{Act, answers, end_of, starts, state, the_page_loads};
use super::page_follows_tests::{LAST_CHAPTER, Listening};
use super::wait_controls_tests::*;
use super::without_frames_tests::{Reads, path_of};
use super::*;

#[derive(Clone, Copy)]
enum At {
    Top,
    Word(u32, u32),
}

/// What a person does before the reply of the start, the status of the player at once, the place
/// and the voice of the last start, and what its voice gets.
struct Row(
    &'static str,
    &'static [Act],
    ListenStatus,
    Option<(At, Option<&'static str>)>,
    fn() -> Vec<ListenControl>,
);

const TOP: Option<(At, Option<&str>)> = Some((At::Top, None));

fn in_emma() -> ListenControl {
    ListenControl::Voice("natural-emma".into())
}

const PLAYER: &[Row] = &[
    Row("nothing", &[], ListenStatus::Preparing, TOP, Vec::new),
    Row("pause", &[PAUSE], ListenStatus::Paused, TOP, || {
        vec![ListenControl::Pause]
    }),
    Row(
        "pause, play",
        &[PAUSE, PAUSE],
        ListenStatus::Preparing,
        TOP,
        Vec::new,
    ),
    Row(
        "back, forward",
        &[BACK, FORWARD],
        ListenStatus::Preparing,
        TOP,
        Vec::new,
    ),
    Row("speed", &[FASTER], ListenStatus::Preparing, TOP, || {
        vec![ListenControl::Speed(1.5)]
    }),
];

const VOICES: &[Row] = &[
    Row(
        "a voice",
        &[PICKS_EMMA],
        ListenStatus::Preparing,
        TOP,
        || vec![in_emma()],
    ),
    Row(
        "pause, a voice",
        &[PAUSE, PICKS_EMMA],
        ListenStatus::Paused,
        TOP,
        || vec![ListenControl::Pause, in_emma()],
    ),
    Row(
        "pause, a voice, play",
        &[PAUSE, PICKS_EMMA, PAUSE],
        ListenStatus::Preparing,
        TOP,
        || vec![in_emma()],
    ),
    Row(
        "a voice, the narration",
        &[PICKS_EMMA, NARRATION],
        ListenStatus::Preparing,
        TOP,
        || vec![ListenControl::Narration],
    ),
];

const PLACES: &[Row] = &[
    Row("a jump", &[JUMP], ListenStatus::Preparing, TOP, Vec::new),
    Row(
        "pause, a jump",
        &[PAUSE, JUMP],
        ListenStatus::Paused,
        TOP,
        || vec![ListenControl::Pause],
    ),
    Row(
        "a voice, a jump",
        &[PICKS_EMMA, JUMP],
        ListenStatus::Preparing,
        Some((At::Top, EMMA)),
        Vec::new,
    ),
    Row(
        "the narration, a jump",
        &[NARRATION, JUMP],
        ListenStatus::Preparing,
        TOP,
        || vec![ListenControl::Narration],
    ),
    Row(
        "pause, a word, a jump",
        &[PAUSE, LISTEN_FROM_A_WORD, JUMP],
        ListenStatus::Preparing,
        Some((At::Word(1, 350), None)),
        Vec::new,
    ),
];

const ENDS: &[Row] = &[
    Row(
        "listen",
        &[ReaderView::toggle_listen],
        ListenStatus::Off,
        None,
        || vec![ListenControl::Stop],
    ),
    Row(
        "pause, close",
        &[PAUSE, ReaderView::close_book],
        ListenStatus::Off,
        None,
        || vec![ListenControl::Stop],
    ),
    Row(
        "a voice, listen, listen",
        &[
            PICKS_EMMA,
            ReaderView::toggle_listen,
            ReaderView::toggle_listen,
        ],
        ListenStatus::Preparing,
        TOP,
        Vec::new,
    ),
];

fn each_choice_before_the_reply_reaches_the_voice(cx: &mut gpui::TestAppContext, rows: &[Row]) {
    finished(cx).without_frames(|listening| {
        for row in rows {
            assert_row(listening, row);
        }
    });
}

fn acts_in_the_start(listening: &mut Listening<'_>, acts: &[Act]) -> ListenStatus {
    listening.reader.update(listening.cx, |reader, cx| {
        reader.play_pause(cx);
        assert!(!reader.model.listen.awaits_page());
        for act in acts {
            act(reader, cx);
        }
        reader.model.listen.state.status.clone()
    })
}

fn assert_row(listening: &mut Listening<'_>, Row(what, acts, status, start, hears): &Row) {
    listening.reader.update(listening.cx, |reader, _| {
        reader.model.listen = ryn_view::listen::reader::ReaderListen::default();
    });
    listening.act(|reader, cx| reader.jump_to(LAST_CHAPTER, 0, cx));
    answers(&listening.backend);
    listening.backend.starts.lock().unwrap().clear();
    listening.backend.heard.lock().unwrap().clear();
    assert_eq!(acts_in_the_start(listening, acts), *status, "{what}");
    listening.cx.run_until_parked();
    let top = |reader: &ReaderView, _: &gpui::App| reader.model.listen_start();
    let top = listening.reader.read_with(listening.cx, top);
    let start = start.map(|(at, voice)| {
        let (chapter, offset) = match at {
            At::Top => top,
            At::Word(chapter, offset) => (chapter, offset),
        };
        ((path_of(chapter), offset), voice.map(str::to_owned))
    });
    assert_eq!(starts(listening).pop(), start, "{what}");
    let mut heard = listening.backend.heard.lock().unwrap().clone();
    heard.dedup();
    assert_eq!(heard, hears(), "{what}");
}

#[gpui::test]
fn a_choice_of_the_player_before_the_reply_reaches_the_voice(cx: &mut gpui::TestAppContext) {
    each_choice_before_the_reply_reaches_the_voice(cx, PLAYER);
}

#[gpui::test]
fn a_choice_of_the_voice_menu_before_the_reply_reaches_the_voice(cx: &mut gpui::TestAppContext) {
    each_choice_before_the_reply_reaches_the_voice(cx, VOICES);
}

#[gpui::test]
fn a_choice_of_the_place_before_the_reply_reaches_the_voice(cx: &mut gpui::TestAppContext) {
    each_choice_before_the_reply_reaches_the_voice(cx, PLACES);
}

#[gpui::test]
fn no_voice_sounds_after_a_close_before_the_reply(cx: &mut gpui::TestAppContext) {
    each_choice_before_the_reply_reaches_the_voice(cx, ENDS);
}

#[gpui::test]
fn a_choice_around_a_refused_start_waits_for_the_next_start(cx: &mut gpui::TestAppContext) {
    let choices: [(Act, Option<&str>, &[ListenControl]); 4] = [
        (PAUSE, None, &[]),
        (FASTER, None, &[ListenControl::Speed(1.5)]),
        (PICKS_EMMA_AS_A_MEMBER, EMMA, &[]),
        (NARRATION, None, &[ListenControl::Narration]),
    ];
    finished(cx).without_frames(|listening| {
        for (n, (choice, voice, hears)) in choices.into_iter().enumerate() {
            for after_the_refusal in [false, true] {
                if after_the_refusal && n == 0 {
                    continue;
                }
                listening.reader.update(listening.cx, |reader, _| {
                    reader.model.listen = ryn_view::listen::reader::ReaderListen::default();
                });
                *listening.backend.voice.lock().unwrap() = ryn_api::ListenState::default();
                *listening.backend.refuses.lock().unwrap() = true;
                let early: &[Act] = if after_the_refusal { &[] } else { &[choice] };
                acts_in_the_start(listening, early);
                listening.cx.run_until_parked();
                if after_the_refusal {
                    listening.reader.update(listening.cx, choice);
                    listening.cx.run_until_parked();
                }
                let case = format!("choice {n}, after the refusal: {after_the_refusal}");
                let open = |reader: &ReaderView, _: &gpui::App| reader.model.listen.open;
                assert!(listening.reader.read_with(listening.cx, open), "{case}");
                assert_eq!(state(listening).0, ListenStatus::Off, "{case}");
                *listening.backend.refuses.lock().unwrap() = false;
                answers(&listening.backend);
                listening.act(PAUSE);
                let last = starts(listening).pop().expect("a start");
                assert_eq!(last.1.as_deref(), voice, "{case}");
                let mut heard = listening.backend.heard.lock().unwrap().clone();
                heard.dedup();
                let hears = if after_the_refusal && n == 1 {
                    &[]
                } else {
                    hears
                };
                assert_eq!(heard, hears, "{case}");
            }
        }
    });
}

#[gpui::test]
fn a_voice_of_the_wait_stays_for_the_start_after_a_refused_one(cx: &mut gpui::TestAppContext) {
    let mut listening = finished(cx);
    *listening.backend.refuses.lock().unwrap() = true;
    listening.act(|reader, _| reader.model.listen.next_start_voice = EMMA.map(str::to_owned));
    acts_in_the_start(&mut listening, &[]);
    listening.cx.run_until_parked();
    *listening.backend.refuses.lock().unwrap() = false;
    listening.act(PAUSE);
    let voices: Vec<_> = starts(&listening).into_iter().map(|(_, v)| v).collect();
    assert_eq!(voices, [EMMA.map(str::to_owned)]);
}

#[gpui::test]
fn a_jump_to_a_page_that_loads_keeps_the_choices_before_the_reply(cx: &mut gpui::TestAppContext) {
    let mut listening = finished(cx);
    listening.act(JUMP);
    let to_the_end: Act = |reader, cx| {
        without_the_last_chapter(reader);
        reader.go_to(LAST_CHAPTER, end_of(&Reads::default()), cx);
    };
    acts_in_the_start(&mut listening, &[PAUSE, PICKS_EMMA, to_the_end]);
    listening.cx.run_until_parked();
    let shown = |reader: &ReaderView, _: &gpui::App| {
        let listen = &reader.model.listen;
        let voice = listen.state.voice.as_ref().map(|voice| voice.id.clone());
        (listen.awaits_page(), listen.is_paused(), voice)
    };
    let shown = listening.reader.read_with(listening.cx, shown);
    assert_eq!(shown, (true, true, EMMA.map(str::to_owned)));
    listening.backend.starts.lock().unwrap().clear();
    the_page_loads(&mut listening);
    assert_eq!(starts(&listening), []);
    listening.act(PAUSE);
    let voices: Vec<_> = starts(&listening).into_iter().map(|(_, v)| v).collect();
    assert_eq!(voices, [EMMA.map(str::to_owned)]);
}
