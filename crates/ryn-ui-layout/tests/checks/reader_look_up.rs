//! Look Up in the reader: the dialog and its focus, Save to My Words, the download of a
//! dictionary, and the entry in reading order.

use crate::common;

use std::collections::HashMap;

use common::*;
use gpui::accesskit::{Node, NodeId, Role, Toggled};
use gpui::{Entity, TestAppContext, VisualTestContext};
use ryn_api::*;
use ryn_ui::LibraryWindow;

/// The reader with a lookup of "discouragement" that is not in My Words.
fn open_with_lookup(cx: &mut TestAppContext) -> (Entity<LibraryWindow>, &mut VisualTestContext) {
    let mut backend = two_books();
    backend.lookup = Some(Lookup {
        source: "Open English WordNet".into(),
        sources: vec!["Open English WordNet".into()],
        readings: vec![Reading {
            text: "discouragement".into(),
            start: 5,
            end: 19,
            entry: Some(Entry {
                headword: "discouragement".into(),
                source: "Open English WordNet".into(),
                ..Entry::default()
            }),
            saved: false,
        }],
    });
    open_with_highlights(cx, backend, Vec::new())
}

/// Look up in the menu of the text closes the menu only in the frame where the dialog
/// shows. Otherwise the page takes the focus in between, and Orca reads its line before the
/// dialog.
#[test]
fn look_up_in_the_menu_gives_the_focus_to_the_dialog_without_the_page_between() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = open_with_lookup(&mut cx);
    update_reader(&view, vcx, |r, _, cx| {
        r.model.place.a11y_caret = Some((0, 5));
        cx.notify();
    });
    settle(vcx);
    let page = vcx
        .update(|window, _| window.a11y_focus())
        .expect("the focus on the page");
    press(vcx, "shift-f10");
    assert!(
        read_reader(&view, vcx, |r| r.popovers.word_menu.is_some()),
        "the menu of the word opens"
    );
    vcx.update(|window, _| window.a11y_take_focus_moves());
    update_reader(&view, vcx, |r, window, cx| {
        r.choose_menu_item(ryn_ui::reader::MenuItem::LookUp(0), window, cx)
    });
    settle(vcx);
    settle(vcx);
    let moves = vcx.update(|window, _| window.a11y_take_focus_moves());
    let nodes = tree(vcx);
    assert!(
        !moves.contains(&page),
        "the page took the focus on the way: {moves:?}"
    );
    assert!(
        !moves
            .iter()
            .any(|id| nodes.get(id).is_some_and(|n| n.role() == Role::Document)),
        "the page took the focus on the way: {moves:?}"
    );
    let dialog = ryn_view::reader::selection::look_up_label("discouragement");
    assert!(focus_in_dialog(vcx, &dialog), "{:?}", focused(vcx));
    assert!(
        read_reader(&view, vcx, |r| r.popovers.word_menu.is_none()),
        "the menu closed"
    );
}

#[test]
fn look_up_is_a_dialog_that_takes_the_focus() {
    let mut cx = TestAppContext::single();
    let chapter = chapter(PROSE, 40, vec![]);
    let book = reader_book("Middlemarch", &chapter, 3);
    let mut backend = two_books();
    backend.lookup = Some(Lookup {
        source: "Open English WordNet".into(),
        sources: vec!["Open English WordNet".into()],
        readings: vec![Reading {
            text: "discouragement".into(),
            start: 5,
            end: 19,
            entry: Some(Entry {
                headword: "discouragement".into(),
                source: "Open English WordNet".into(),
                ..Entry::default()
            }),
            saved: false,
        }],
    });
    let (view, vcx) = open_reader(&mut cx, backend, book, chapter, 1280., 800.);
    vcx.update(|window, _| window.set_a11y_forced(true));
    settle(vcx);
    update_reader(&view, vcx, |r, _, cx| r.look_up_at(5, cx));
    settle(vcx);
    let nodes = tree(vcx);
    let focus = vcx
        .update(|window, _| window.a11y_focus())
        .expect("a focus");
    let in_dialog = ancestors(&nodes, focus).into_iter().any(|id| {
        nodes.get(&id).is_some_and(|n| {
            n.role() == Role::Dialog && n.label() == Some("Look up “discouragement”")
        })
    });
    assert!(in_dialog, "the focus is in the lookup: {:?}", focused(vcx));
    press(vcx, "escape");
    let open = read_reader(&view, vcx, |r| r.model.marks.lookup.is_some());
    assert!(!open, "Escape closes the lookup");
    assert_eq!(focused(vcx).map(|(role, _)| role), Some(Role::Document));
}

/// The name stays "Save to My Words", and only its state says that the word is saved. A new
/// name without a role says nothing, and a new name with the state makes a save say "Saved
/// to My Words", "pressed", and "In My Words".
#[test]
fn save_to_my_words_is_a_toggle_and_says_that_the_word_is_saved() {
    let mut cx = TestAppContext::single();
    let chapter = chapter(PROSE, 40, vec![]);
    let book = reader_book("Middlemarch", &chapter, 3);
    let mut backend = two_books();
    backend.lookup = Some(Lookup {
        source: "Open English WordNet".into(),
        sources: vec!["Open English WordNet".into()],
        readings: vec![Reading {
            text: "discouragement".into(),
            start: 5,
            end: 19,
            entry: Some(Entry {
                headword: "discouragement".into(),
                source: "Open English WordNet".into(),
                ..Entry::default()
            }),
            saved: false,
        }],
    });
    let (view, vcx) = open_reader(&mut cx, backend, book, chapter, 1280., 800.);
    vcx.update(|window, _| window.set_a11y_forced(true));
    settle(vcx);
    update_reader(&view, vcx, |r, _, cx| r.look_up_at(5, cx));
    settle(vcx);
    let nodes = tree(vcx);
    let save = labeled(&nodes, Role::Button, "Save to My Words").and_then(|n| n.toggled());
    assert_eq!(save, Some(Toggled::False), "the button says its state");
    update_reader(&view, vcx, |r, _, cx| r.toggle_saved_word(cx));
    settle(vcx);
    let nodes = tree(vcx);
    let save = labeled(&nodes, Role::Button, "Save to My Words").and_then(|n| n.toggled());
    assert_eq!(
        save,
        Some(Toggled::True),
        "the state says that the word is saved"
    );
    assert!(
        !live_statuses(vcx).iter().any(|s| s.contains("My Words")),
        "a live status says the save again: {:?}",
        live_statuses(vcx)
    );
}

/// Space on a button of the Look up dialog presses the button and saves the word: it does
/// not turn the page behind the dialog. The button keeps its name, and its state alone says
/// the change.
#[test]
fn space_saves_the_word_in_the_look_up_dialog_and_only_the_state_changes() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = open_with_lookup(&mut cx);
    let spread = read_reader(&view, vcx, |r| r.model.place.spread);
    update_reader(&view, vcx, |r, _, cx| r.look_up_at(5, cx));
    settle(vcx);
    assert!(
        tab_to_node(vcx, (Role::Button, "Save to My Words"), 12),
        "{:?}",
        focused(vcx)
    );
    press(vcx, "space");
    assert_eq!(
        read_reader(&view, vcx, |r| r.model.place.spread),
        spread,
        "Space did not turn the page"
    );
    let nodes = tree(vcx);
    let save = nodes
        .values()
        .find(|n| n.role() == Role::Button && n.label() == Some("Save to My Words"));
    assert_eq!(
        save.and_then(|n| n.toggled()),
        Some(Toggled::True),
        "Space saved the word, and the button keeps its name"
    );
    let said = live_statuses(vcx);
    assert!(
        !said.iter().any(|s| s.contains("My Words")),
        "no live status says the change again: {said:?}"
    );
}

/// True if node `id` is in the dialog named `dialog`.
fn is_in_dialog(nodes: &HashMap<NodeId, Node>, id: NodeId, dialog: &str) -> bool {
    ancestors(nodes, id).into_iter().any(|a| {
        nodes
            .get(&a)
            .is_some_and(|n| n.role() == Role::Dialog && n.label() == Some(dialog))
    })
}

/// True if the focus is in the dialog named `dialog`.
fn focus_in_named_dialog(vcx: &mut VisualTestContext, dialog: &str) -> bool {
    let nodes = tree(vcx);
    let Some(focus) = vcx.update(|window, _| window.a11y_focus()) else {
        return false;
    };
    is_in_dialog(&nodes, focus, dialog)
}

fn wordnet(state: DictionaryState) -> DictionaryInfo {
    DictionaryInfo {
        name: "Open English WordNet".into(),
        state,
        downloadable: true,
        download_size: Some(11_400_000),
        disk_size: Some(900_000_000),
        kept: 0,
        installed_at: None,
        language: Some("English".into()),
        attribution: None,
    }
}

/// A lookup of "discouragement" with the entry `entry`, or without a ready dictionary.
fn lookup(entry: Option<Entry>) -> Lookup {
    let source = if entry.is_some() {
        "Open English WordNet"
    } else {
        ""
    };
    Lookup {
        source: source.into(),
        sources: entry
            .as_ref()
            .map(|_| vec!["Open English WordNet".into()])
            .unwrap_or_default(),
        readings: vec![Reading {
            text: "discouragement".into(),
            start: 5,
            end: 19,
            entry,
            saved: false,
        }],
    }
}

fn discouragement_entry() -> Entry {
    Entry {
        headword: "discouragement".into(),
        parts: vec![PartOfSpeech {
            name: "noun".into(),
            label: None,
            senses: vec![
                Sense {
                    number: Some(1),
                    label: Some("countable, uncountable".into()),
                    text: "The act of discouraging".into(),
                    ..Sense::default()
                },
                Sense {
                    number: Some(2),
                    label: Some("countable, uncountable".into()),
                    text: "A loss of confidence".into(),
                    ..Sense::default()
                },
            ],
        }],
        origin: Some("From discourage + -ment".into()),
        source: "Open English WordNet".into(),
        ..Entry::default()
    }
}

/// Draws the frames until the popover is measured and shows.
fn settle_popover(vcx: &mut VisualTestContext) {
    for _ in 0..3 {
        settle(vcx);
    }
}

/// The button of the download says what it stops, each run of the bar has its name, and the
/// dialog keeps the focus until the entry shows, without the page between. Otherwise the
/// focus falls to the page when the Stop button goes, and the bar of the index says only a
/// percentage.
#[test]
fn the_download_says_each_state_and_the_dialog_keeps_the_focus_to_the_entry() {
    let mut cx = TestAppContext::single();
    let mut backend = two_books();
    backend.lookup = Some(lookup(None));
    backend.dictionaries = vec![wordnet(DictionaryState::Downloading {
        done: 10_000_000,
        total: Some(11_400_000),
        seconds_left: None,
    })];
    let (view, vcx) = open_with_highlights(&mut cx, backend, Vec::new());
    update_reader(&view, vcx, |r, _, cx| r.look_up_at(5, cx));
    settle_popover(vcx);
    let dialog = ryn_view::reader::selection::look_up_label("discouragement");
    assert!(focus_in_named_dialog(vcx, &dialog), "{:?}", focused(vcx));
    assert_eq!(
        focused(vcx),
        Some((
            Role::Button,
            "Stop downloading Open English WordNet".to_owned()
        ))
    );
    let nodes = tree(vcx);
    assert!(
        labeled(
            &nodes,
            Role::ProgressIndicator,
            "Downloading Open English WordNet"
        )
        .is_some(),
        "the bar of the download has its name"
    );
    vcx.update(|window, _| window.a11y_take_focus_moves());
    // The download ends: the app makes the index, and no button shows.
    update_reader(&view, vcx, |r, _, cx| {
        r.model.doc.dictionaries = vec![wordnet(DictionaryState::Finishing {
            done: 250_000_000,
            total: 11_400_000,
        })];
        cx.notify();
    });
    settle(vcx);
    assert!(focus_in_named_dialog(vcx, &dialog), "{:?}", focused(vcx));
    assert_eq!(
        focused(vcx),
        Some((
            Role::ProgressIndicator,
            "Getting Open English WordNet ready".to_owned()
        ))
    );
    // The dictionary is ready.
    update_reader(&view, vcx, |r, _, cx| {
        r.model.doc.dictionaries = vec![wordnet(DictionaryState::Ready)];
        cx.notify();
    });
    settle(vcx);
    assert!(focus_in_named_dialog(vcx, &dialog), "{:?}", focused(vcx));
    // The new lookup shows the entry: the focus goes to its first control.
    update_reader(&view, vcx, |r, _, cx| {
        let context = r
            .model
            .marks
            .lookup
            .as_ref()
            .map(|l| l.context.clone())
            .expect("the popover is open");
        r.show_looked_up_again(Some(lookup(Some(discouragement_entry()))), context, cx);
    });
    settle_popover(vcx);
    let moves = vcx.update(|window, _| window.a11y_take_focus_moves());
    let nodes = tree(vcx);
    assert!(
        !moves
            .iter()
            .any(|id| nodes.get(id).is_some_and(|n| n.role() == Role::Document)),
        "the page took the focus on the way: {moves:?}"
    );
    assert!(focus_in_named_dialog(vcx, &dialog), "{:?}", focused(vcx));
    assert_eq!(focused(vcx).map(|(role, _)| role), Some(Role::Button));
    // Orca says no ancestor of the new focus there: a live status says the entry.
    let spoken = ryn_view::reader::lookup::spoken_entry(&discouragement_entry());
    assert!(
        status_id(vcx, &spoken).is_some(),
        "a live status says the entry"
    );
}

/// The entry is one text in reading order, and its drawn lines are not nodes. Otherwise
/// Orca reads the entry as loose lines ordered by their place, without the lines below the
/// scroll, without the parts of speech, and with the labels before each sense.
#[test]
fn the_entry_of_look_up_is_one_text_in_reading_order() {
    let mut cx = TestAppContext::single();
    let mut backend = two_books();
    backend.lookup = Some(lookup(Some(discouragement_entry())));
    let (view, vcx) = open_with_highlights(&mut cx, backend, Vec::new());
    update_reader(&view, vcx, |r, _, cx| r.look_up_at(5, cx));
    settle_popover(vcx);
    let nodes = tree(vcx);
    let spoken = ryn_view::reader::lookup::spoken_entry(&discouragement_entry());
    assert!(spoken.starts_with("noun: 1. countable, uncountable: The act of discouraging."));
    assert!(spoken.contains("2. A loss of confidence."), "{spoken}");
    let dialog = ryn_view::reader::selection::look_up_label("discouragement");
    let texts: Vec<(NodeId, String)> = nodes
        .iter()
        .filter(|(id, n)| n.role() == Role::Label && is_in_dialog(&nodes, **id, &dialog))
        .map(|(id, n)| (*id, name(&nodes, n)))
        .collect();
    assert!(
        texts.iter().any(|(_, t)| *t == spoken),
        "the entry is one text: {texts:?}"
    );
    let lines: Vec<&String> = texts
        .iter()
        .map(|(_, t)| t)
        .filter(|t| **t != spoken && t.contains("loss of confidence"))
        .collect();
    assert!(lines.is_empty(), "a drawn line is a node: {lines:?}");
}
