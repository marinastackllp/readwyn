use crate::common;

use common::*;
use gpui::accesskit::Role;
use gpui::{Context, TestAppContext, VisualTestContext};
use ryn_api::*;
use ryn_ui::LibraryWindow;
use ryn_ui::reader::ReaderView;
use ryn_view::state::NotebookView;

use super::notebook::{open_words_of, two_saved_words};

const STOP: &str = "Stop";

fn two_words_with_entries() -> Fake {
    let mut fake = two_saved_words();
    for group in &mut fake.words.groups {
        group.entry = Some(Entry {
            headword: group.headword.clone(),
            ..Entry::default()
        });
    }
    fake
}

#[test]
fn a_word_of_my_words_speaks_until_its_end_and_its_button_says_stop_meanwhile() {
    let mut cx = TestAppContext::single();
    let fake = two_words_with_entries();
    let (spoken, stops) = (fake.spoken.clone(), fake.stops.clone());
    let (view, vcx) = open_words_of(&mut cx, fake);
    update(&view, vcx, |v, _, cx| v.toggle_word_group("melancholy", cx));
    let before = *stops.lock().unwrap();
    let says_stop =
        |vcx: &mut VisualTestContext| names_of_role(vcx, Role::Button).contains(&STOP.to_owned());
    assert!(!says_stop(vcx));

    // Until `settle`, nothing lets the background end the speech.
    view.update(vcx, |v, cx| v.toggle_word_speech(1, cx));
    vcx.update(|window, _| window.refresh());
    assert!(says_stop(vcx), "{:?}", names_of_role(vcx, Role::Button));

    settle(vcx);
    assert_eq!(*spoken.lock().unwrap(), ["melancholy"]);
    assert!(!says_stop(vcx), "the speech ended");
    update(&view, vcx, |v, _, cx| {
        v.set_notebook_view(NotebookView::Highlights, cx)
    });
    assert_eq!(*stops.lock().unwrap(), before, "no speech to stop");
}

type NotebookStep = fn(&mut LibraryWindow, &mut Context<LibraryWindow>);

#[test]
fn the_speech_of_my_words_stops_with_its_button_its_group_its_view_and_its_word() {
    let steps: [(&str, NotebookStep); 4] = [
        ("its button", |v, cx| v.toggle_word_speech(0, cx)),
        ("the close of its group", |v, cx| {
            v.toggle_word_group("forlorn", cx)
        }),
        ("the other view", |v, cx| {
            v.set_notebook_view(NotebookView::Highlights, cx)
        }),
        ("the removal of the word", |v, cx| {
            v.remove_word_group(0, cx)
        }),
    ];
    for (what, step) in steps {
        let mut cx = TestAppContext::single();
        let fake = two_words_with_entries();
        let stops = fake.stops.clone();
        let (view, vcx) = open_words_of(&mut cx, fake);
        update(&view, vcx, |v, _, cx| v.toggle_word_group("forlorn", cx));
        let before = *stops.lock().unwrap();
        update(&view, vcx, |v, _, cx| {
            v.toggle_word_speech(0, cx);
            assert!(v.word_speaks("forlorn"));
            step(v, cx);
            assert!(!v.word_speaks("forlorn"), "{what}");
        });
        assert_eq!(*stops.lock().unwrap() - before, 1, "{what}");
    }
}

pub fn with_two_readings() -> Fake {
    let reading = |text: &str| Reading {
        text: text.into(),
        start: 0,
        end: text.len() as u32,
        entry: Some(Entry {
            headword: text.into(),
            ..Entry::default()
        }),
        saved: false,
    };
    let lookup = |source: &str| Lookup {
        source: source.into(),
        sources: vec!["Open English WordNet".into(), "Webster 1913".into()],
        readings: vec![reading("Some discouragement"), reading("Some")],
    };
    let mut fake = two_books();
    fake.lookup = Some(lookup("Open English WordNet"));
    fake.picked_lookup = Some(lookup("Webster 1913"));
    fake
}

type ReaderStep = fn(&mut ReaderView, &mut Context<ReaderView>);

#[test]
fn the_speech_of_look_up_ends_by_itself_or_stops_with_what_the_user_does_next() {
    let mut cx = TestAppContext::single();
    let fake = with_two_readings();
    let (spoken, stops) = (fake.spoken.clone(), fake.stops.clone());
    let (view, vcx) = open_short_with_highlights(&mut cx, fake, Vec::new());
    let speaks = |r: &ReaderView| r.model.marks.lookup.as_ref().is_some_and(|l| l.speaking);
    update_reader(&view, vcx, |r, _, cx| r.look_up_at(0, cx));
    let before = *stops.lock().unwrap();
    update_reader(&view, vcx, |r, _, cx| r.toggle_speech(cx));
    assert_eq!(*spoken.lock().unwrap(), ["Some discouragement"]);
    assert!(!read_reader(&view, vcx, speaks), "the speech ended");
    assert_eq!(*stops.lock().unwrap(), before, "it ended by itself");

    let steps: [(&str, ReaderStep); 4] = [
        ("its button", |r, cx| r.toggle_speech(cx)),
        ("another reading", |r, cx| r.choose_reading(1, cx)),
        ("Escape", |r, cx| r.close(cx)),
        ("a jump", |r, cx| r.go_to(0, 0, cx)),
    ];
    for (what, step) in steps {
        update_reader(&view, vcx, |r, _, cx| r.look_up_at(0, cx));
        let before = *stops.lock().unwrap();
        update_reader(&view, vcx, |r, _, cx| {
            r.toggle_speech(cx);
            assert!(speaks(r), "{what}");
            step(r, cx);
        });
        assert!(!read_reader(&view, vcx, speaks), "{what}");
        assert_eq!(*stops.lock().unwrap() - before, 1, "{what}");
    }
}

#[test]
fn another_dictionary_shows_its_own_entry_and_closes_the_list_of_dictionaries() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = open_short_with_highlights(&mut cx, with_two_readings(), Vec::new());
    update_reader(&view, vcx, |r, _, cx| r.look_up_at(0, cx));
    let shown = |vcx: &mut VisualTestContext| {
        read_reader(&view, vcx, |r| {
            let popover = r.model.marks.lookup.as_ref().expect("Look Up shows");
            (popover.lookup.source.clone(), popover.picking)
        })
    };
    update_reader(&view, vcx, |r, _, cx| r.toggle_dictionaries(cx));
    assert_eq!(shown(vcx), ("Open English WordNet".to_owned(), true));
    update_reader(&view, vcx, |r, _, cx| {
        r.pick_dictionary("Webster 1913".into(), cx)
    });
    assert_eq!(shown(vcx), ("Webster 1913".to_owned(), false));
}
