use crate::common;

use std::collections::HashMap;

use common::*;
use gpui::accesskit::{Node, NodeId, Role, Toggled};
use gpui::{Entity, TestAppContext, VisualTestContext};
use ryn_api::*;
use ryn_ui::LibraryWindow;
use ryn_ui::reader::{HOLD, ReaderView};

fn with_lookup() -> Fake {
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
    backend
}

fn open_with_lookup(cx: &mut TestAppContext) -> (Entity<LibraryWindow>, &mut VisualTestContext) {
    open_with_highlights(cx, with_lookup(), Vec::new())
}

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
fn the_menu_key_looks_up_the_first_word_of_a_selection_that_starts_at_a_space() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = open_with_lookup(&mut cx);
    update_reader(&view, vcx, |r, _, cx| {
        r.model.marks.selection = Some(4..19);
        cx.notify();
    });
    press(vcx, "shift-f10");
    let asked = read_reader(&view, vcx, |r| {
        let menu = r.popovers.word_menu.as_ref().expect("the menu opens");
        let context = &menu.menu.context;
        context
            .paragraph
            .chars()
            .skip(context.position as usize)
            .take(14)
            .collect::<String>()
    });
    assert_eq!(asked, "discouragement");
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

fn is_in_dialog(nodes: &HashMap<NodeId, Node>, id: NodeId, dialog: &str) -> bool {
    ancestors(nodes, id).into_iter().any(|a| {
        nodes
            .get(&a)
            .is_some_and(|n| n.role() == Role::Dialog && n.label() == Some(dialog))
    })
}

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

fn settle_popover(vcx: &mut VisualTestContext) {
    for _ in 0..3 {
        settle(vcx);
    }
}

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
    update_reader(&view, vcx, |r, _, cx| {
        r.model.doc.dictionaries = vec![wordnet(DictionaryState::Ready)];
        cx.notify();
    });
    settle(vcx);
    assert!(focus_in_named_dialog(vcx, &dialog), "{:?}", focused(vcx));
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
    let spoken = ryn_view::reader::lookup::spoken_entry(&discouragement_entry());
    assert!(
        status_id(vcx, &spoken).is_some(),
        "a live status says the entry"
    );
}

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

fn open_two_chapters_with_lookup(
    cx: &mut TestAppContext,
    settings: ReaderSettings,
) -> (Entity<LibraryWindow>, &mut VisualTestContext) {
    let chapter = chapter(PROSE, 12, vec![]);
    let mut book = reader_book("Middlemarch", &chapter, 1);
    book.chapters = vec!["c0.xhtml".into(), "c1.xhtml".into()];
    book.chapter_lengths = vec![chapter.length; 2];
    let mut backend = with_lookup();
    backend.reader_settings = settings;
    let (view, vcx) = open_reader(cx, backend, book, chapter, 1280., 800.);
    rest(vcx);
    (view, vcx)
}

type Step = fn(&mut ReaderView, &mut gpui::Context<ReaderView>);

const LAST_PARAGRAPH: u32 = 11 * (PROSE.len() as u32 + 1);

const ASKS: [(&str, Step); 2] = [
    ("the menu", |r, cx| {
        r.open_word_menu_at(LAST_PARAGRAPH + 5, (300., 300.), cx)
    }),
    ("Look Up", |r, cx| r.look_up_at(LAST_PARAGRAPH + 5, cx)),
];

fn assert_a_late_reply_opens_nothing(settings: ReaderSettings, leaves: &[(&str, Step)]) {
    for (what, ask) in ASKS {
        for (how, leave) in leaves {
            let mut cx = TestAppContext::single();
            let (view, vcx) = open_two_chapters_with_lookup(&mut cx, settings);
            update_reader(&view, vcx, |r, _, cx| r.go_to(0, LAST_PARAGRAPH, cx));
            let open =
                |r: &ReaderView| r.popovers.word_menu.is_some() || r.model.marks.lookup.is_some();
            update_reader(&view, vcx, |r, _, cx| ask(r, cx));
            assert!(read_reader(&view, vcx, open), "{what} opens on its page");
            press(vcx, "escape");
            update_reader(&view, vcx, |r, _, cx| {
                ask(r, cx);
                leave(r, cx);
            });
            assert!(
                !read_reader(&view, vcx, open),
                "{what} opened after {how} left the page"
            );
        }
    }
}

#[test]
fn the_reply_of_a_lookup_opens_nothing_after_the_page_goes() {
    let settings = ReaderSettings {
        page_turn: PageTurn::None,
        ..ReaderSettings::default()
    };
    assert_a_late_reply_opens_nothing(
        settings,
        &[
            ("a turn", |r, cx| {
                r.next_page(cx);
                assert_eq!(r.model.place.spread.chapter, 1);
            }),
            ("a jump", |r, cx| r.go_to(1, 0, cx)),
        ],
    );
    assert_a_late_reply_opens_nothing(
        scroll_settings(),
        &[("a scroll", |r, cx| r.scroll_by(-60., cx))],
    );
}

#[test]
fn a_hold_on_a_word_looks_up_nothing_after_the_page_turns_under_the_pointer() {
    let mut cx = TestAppContext::single();
    let settings = ReaderSettings {
        page_turn: PageTurn::None,
        ..ReaderSettings::default()
    };
    let (view, vcx) = open_two_chapters_with_lookup(&mut cx, settings);
    let at = read_reader(&view, vcx, |r| {
        let (left, top) = r.text_origin(1280., 0).expect("the page");
        gpui::point(gpui::px(left + 80.), gpui::px(top + 10.))
    });
    for turns in [false, true] {
        update_reader(&view, vcx, |r, window, cx| r.mouse_down(at, window, cx));
        if turns {
            update_reader(&view, vcx, |r, _, cx| r.next_page(cx));
        }
        vcx.executor().advance_clock(HOLD);
        update_reader(&view, vcx, |r, window, cx| r.mouse_up(at, window, cx));
        settle(vcx);
        let open = read_reader(&view, vcx, |r| r.model.marks.lookup.is_some());
        assert_eq!(open, !turns, "the page turned: {turns}");
        if open {
            press(vcx, "escape");
        }
    }
}

#[test]
fn a_right_click_in_japanese_acts_on_the_word_of_the_dictionary_or_on_one_character() {
    let entry = Entry {
        headword: "天気".into(),
        source: "Dictionary".into(),
        ..Entry::default()
    };
    let reading = |text: &str, start: u32, entry: Option<Entry>| Reading {
        text: text.into(),
        start,
        end: start + text.chars().count() as u32,
        entry,
        saved: false,
    };
    let replies = [
        (Some(reading("天気", 3, Some(entry))), None, "天気"),
        (Some(reading("今日は天気がいいです", 0, None)), None, "天"),
        (None, None, "天"),
        (None, Some(2..6), "は天気が"),
    ];
    for (found, selected, acted) in replies {
        let mut cx = TestAppContext::single();
        let chapter = chapter("今日は天気がいいです。明日は雨です。", 3, vec![]);
        let book = reader_book("天気", &chapter, 1);
        let mut backend = two_books();
        backend.lookup = found.map(|reading| Lookup {
            source: "Dictionary".into(),
            sources: vec!["Dictionary".into()],
            readings: vec![reading],
        });
        let (view, vcx) = open_reader(&mut cx, backend, book, chapter, 1280., 800.);
        rest(vcx);
        update_reader(&view, vcx, |r, _, cx| {
            r.model.marks.selection = selected;
            r.open_word_menu_at(3, (300., 300.), cx)
        });
        settle(vcx);
        let (text, marked) = read_reader(&view, vcx, |r| {
            assert!(r.popovers.word_menu.is_some(), "the menu opens: {acted}");
            (r.acted_text(), r.model.marks.selection.clone())
        });
        assert_eq!(text.as_deref(), Some(acted));
        let marked = marked.map(|range| range.end - range.start);
        assert_eq!(marked, Some(acted.chars().count() as u32), "{acted}");
    }
}
