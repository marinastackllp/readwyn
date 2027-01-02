use super::before_a_page_tests::{
    Act, NARRATION_ONLY, answers, end_of, starts, state, the_page_loads, voice_of,
};
use super::page_follows_tests::{LAST_CHAPTER, Listening};
use super::wait_controls_tests::*;
use super::without_frames_tests::{Reads, path_of};
use super::*;
use ryn_api::ListenVoice;

#[derive(Clone, Copy)]
enum At {
    Top,
    Word(u32, u32),
}

/// What the voice of the newest listening does after all calls, in their order.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Wanted {
    voice: Option<&'static str>,
    paused: bool,
    speed: Option<f32>,
}

const PLAYS: Wanted = Wanted {
    voice: None,
    paused: false,
    speed: None,
};
const WAITS: Wanted = Wanted {
    paused: true,
    ..PLAYS
};
const FAST: Wanted = Wanted {
    speed: Some(1.5),
    ..PLAYS
};
const IN_EMMA: Wanted = Wanted {
    voice: EMMA,
    ..PLAYS
};
const NARRATES: Wanted = Wanted {
    voice: Some(NARRATION_ONLY),
    ..PLAYS
};

/// What a person does before the reply of the start, the status of the player at once, and the
/// place and the voice at the end. `None`: no voice.
struct Row(
    &'static str,
    &'static [Act],
    ListenStatus,
    Option<(At, Wanted)>,
);

const PREPARES: ListenStatus = ListenStatus::Preparing;
const PAUSED: ListenStatus = ListenStatus::Paused;

const PLAYER: &[Row] = &[
    Row("nothing", &[], PREPARES, Some((At::Top, PLAYS))),
    Row("pause", &[PAUSE], PAUSED, Some((At::Top, WAITS))),
    Row(
        "pause, play",
        &[PAUSE, PAUSE],
        PREPARES,
        Some((At::Top, PLAYS)),
    ),
    Row(
        "back, forward",
        &[BACK, FORWARD],
        PREPARES,
        Some((At::Top, PLAYS)),
    ),
    Row("speed", &[FASTER], PREPARES, Some((At::Top, FAST))),
];

const VOICES: &[Row] = &[
    Row("a voice", &[PICKS_EMMA], PREPARES, Some((At::Top, IN_EMMA))),
    Row(
        "pause, a voice",
        &[PAUSE, PICKS_EMMA],
        PAUSED,
        Some((
            At::Top,
            Wanted {
                paused: true,
                ..IN_EMMA
            },
        )),
    ),
    Row(
        "pause, a voice, play",
        &[PAUSE, PICKS_EMMA, PAUSE],
        PREPARES,
        Some((At::Top, IN_EMMA)),
    ),
    Row(
        "a voice, the narration",
        &[PICKS_EMMA, NARRATION],
        PREPARES,
        Some((At::Top, NARRATES)),
    ),
];

const PLACES: &[Row] = &[
    Row("a jump", &[JUMP], PREPARES, Some((At::Top, PLAYS))),
    Row(
        "pause, a jump",
        &[PAUSE, JUMP],
        PAUSED,
        Some((At::Top, WAITS)),
    ),
    Row(
        "a voice, a jump",
        &[PICKS_EMMA, JUMP],
        PREPARES,
        Some((At::Top, IN_EMMA)),
    ),
    Row(
        "the narration, a jump",
        &[NARRATION, JUMP],
        PREPARES,
        Some((At::Top, NARRATES)),
    ),
    Row(
        "pause, a word, a jump",
        &[PAUSE, LISTEN_FROM_A_WORD, JUMP],
        PREPARES,
        Some((At::Word(1, 350), PLAYS)),
    ),
];

const ENDS: &[Row] = &[
    Row(
        "listen",
        &[ReaderView::toggle_listen],
        ListenStatus::Off,
        None,
    ),
    Row(
        "pause, close",
        &[PAUSE, ReaderView::close_book],
        ListenStatus::Off,
        None,
    ),
    Row(
        "a voice, listen, listen",
        &[
            PICKS_EMMA,
            ReaderView::toggle_listen,
            ReaderView::toggle_listen,
        ],
        PREPARES,
        Some((At::Top, IN_EMMA)),
    ),
];

/// As the backend orders the calls: by their numbers, not by their arrival.
fn at_the_end(backend: &Reads) -> Option<((String, u32), Wanted)> {
    let newest = *backend.newest.lock().unwrap();
    let starts = backend.starts.lock().unwrap();
    let start = starts.iter().find(|start| start.listening == newest)?;
    let mut place = (start.from.chapter.clone(), start.from.offset);
    let named = |voice: &ListenVoice| match voice {
        ListenVoice::OfBook => None,
        ListenVoice::Voice(id) if Some(&**id) == EMMA => EMMA,
        ListenVoice::Voice(id) => panic!("no act picks {id}"),
        ListenVoice::Narration => Some(NARRATION_ONLY),
    };
    let mut wanted = Wanted {
        voice: named(&start.voice),
        paused: start.paused,
        speed: None,
    };
    let mut turns = backend.turns.lock().unwrap().clone();
    turns.sort_by_key(|(turn, _)| turn.order);
    for (turn, control) in turns {
        let is_newest = turn.listening == newest;
        match control {
            ListenControl::Speed(speed) => wanted.speed = Some(speed),
            ListenControl::Pause if is_newest => wanted.paused = true,
            ListenControl::Resume if is_newest => wanted.paused = false,
            ListenControl::Voice(id) if is_newest => wanted.voice = named(&ListenVoice::Voice(id)),
            ListenControl::Narration if is_newest => wanted.voice = Some(NARRATION_ONLY),
            ListenControl::Seek(to) if is_newest => place = (to.chapter, to.offset),
            ListenControl::Back | ListenControl::Forward if is_newest => panic!("a lost step"),
            ListenControl::Stop if is_newest => return None,
            _ => {}
        }
    }
    Some((place, wanted))
}

fn forget_the_calls(listening: &mut Listening<'_>) {
    listening.reader.update(listening.cx, |reader, _| {
        reader.model.listen = ryn_view::listen::reader::ReaderListen::default();
    });
    listening.backend.starts.lock().unwrap().clear();
    listening.backend.turns.lock().unwrap().clear();
    *listening.backend.stores_the_voice.lock().unwrap() = true;
}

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

fn assert_row(listening: &mut Listening<'_>, Row(what, acts, status, end): &Row) {
    listening.act(|reader, cx| reader.jump_to((LAST_CHAPTER, 0).into(), cx));
    forget_the_calls(listening);
    answers(&listening.backend);
    assert_eq!(acts_in_the_start(listening, acts), *status, "{what}");
    listening.cx.run_until_parked();
    let top = |reader: &ReaderView, _: &gpui::App| reader.model.listen_start();
    let top = listening.reader.read_with(listening.cx, top);
    let open = |reader: &ReaderView, _: &gpui::App| reader.model.listen.open;
    let is_open = listening.reader.read_with(listening.cx, open);
    assert_eq!(is_open, end.is_some(), "{what}");
    let end = end.map(|(at, wanted)| {
        let (chapter, offset) = match at {
            At::Top => top,
            At::Word(chapter, offset) => (chapter, offset),
        };
        ((path_of(chapter), offset), wanted)
    });
    assert_eq!(at_the_end(&listening.backend), end, "{what}");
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
    let choices: [(Act, Wanted); 4] = [
        (PAUSE, PLAYS),
        (FASTER, FAST),
        (PICKS_EMMA_AS_A_MEMBER, IN_EMMA),
        (NARRATION, NARRATES),
    ];
    finished(cx).without_frames(|listening| {
        for (n, (choice, wanted)) in choices.into_iter().enumerate() {
            for after_the_refusal in [false, true] {
                if after_the_refusal && n == 0 {
                    continue;
                }
                forget_the_calls(listening);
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
                let end = at_the_end(&listening.backend).expect("a start");
                assert_eq!(end.1, wanted, "{case}");
            }
        }
    });
}

/// The player closes while it is paused, and a state from before the close comes after it.
#[gpui::test]
fn a_late_state_of_a_paused_player_does_not_pause_the_next_start(cx: &mut gpui::TestAppContext) {
    let asks: [Act; 2] = [
        |reader, _| reader.model.listen.state.status = ListenStatus::Playing,
        |reader, cx| {
            assert!(reader.listen_tick(cx));
        },
    ];
    for (n, ask) in asks.into_iter().enumerate() {
        let mut listening = finished(cx);
        listening.act(ReaderView::toggle_listen);
        listening.voice_is(ListenStatus::Paused);
        listening.reader.update(listening.cx, |reader, cx| {
            ask(reader, cx);
            if n == 0 {
                reader.play_pause(cx);
            }
            reader.toggle_listen(cx);
        });
        listening.cx.run_until_parked();
        assert_eq!(state(&mut listening).0, ListenStatus::Off, "{n}");
        answers(&listening.backend);
        listening.act(ReaderView::toggle_listen);
        let end = at_the_end(&listening.backend).expect("a start");
        assert_eq!(end.1, PLAYS, "{n}");
        assert_eq!(state(&mut listening).0, ListenStatus::Preparing, "{n}");
    }
}

#[gpui::test]
fn a_window_that_lost_the_voice_to_another_window_starts_as_a_new_one(
    cx: &mut gpui::TestAppContext,
) {
    let mut listening = finished(cx);
    *listening.backend.stores_the_voice.lock().unwrap() = true;
    listening.act(ReaderView::toggle_listen);
    listening.act(PICKS_EMMA);
    let end = at_the_end(&listening.backend).expect("a start");
    assert_eq!(end.1, IN_EMMA);
    listening.act(|reader, _| reader.popovers.listen_menu = Some(ListenMenu::Speed));
    *listening.backend.newest.lock().unwrap() = ryn_api::ListenTurn::begin().listening;
    listening.act(|reader, cx| assert!(reader.listen_tick(cx)));
    let reader = listening.reader.clone();
    reader.read_with(listening.cx, |reader, _| {
        assert!(!reader.model.listen.open, "another window has the voice");
        assert_eq!(reader.popovers.listen_menu, None);
    });
    listening.act(ReaderView::toggle_listen);
    let end = at_the_end(&listening.backend).expect("a start");
    assert_eq!(end.1, PLAYS, "the voice of the book");
}

#[gpui::test]
fn a_voice_of_the_wait_stays_for_the_start_after_a_refused_one(cx: &mut gpui::TestAppContext) {
    let mut listening = finished(cx);
    *listening.backend.refuses.lock().unwrap() = true;
    listening.act(|reader, _| reader.model.listen.voice = voice_of(EMMA.map(str::to_owned)));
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
    *listening.backend.stores_the_voice.lock().unwrap() = true;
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
