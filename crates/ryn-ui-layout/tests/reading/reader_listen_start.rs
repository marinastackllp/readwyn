use crate::common;

use std::sync::{Arc, Mutex};

use common::*;
use gpui::accesskit::Role;
use gpui::{Entity, Modifiers, TestAppContext, VisualTestContext, point, px};
use ryn_api::*;
use ryn_ui::LibraryWindow;
use ryn_ui::window::Menu;

fn asked(listens: &common::Shared<ListenRequest>) -> Option<(String, u32)> {
    let listens = listens.lock().unwrap();
    let from = &listens.last()?.from;
    Some((from.chapter.clone(), from.offset))
}

#[test]
fn listen_of_the_book_menu_starts_at_the_reading_position() {
    const PLACE: u32 = 12_000;
    let chapter = chapter(PROSE, 60, vec![]);
    assert!(chapter.length > PLACE, "{}", chapter.length);
    let mut book = reader_book("Middlemarch", &chapter, 0);
    book.position = Some(ReadingPosition {
        chapter: chapter.path.clone(),
        offset: PLACE,
    });
    let mut fake = middlemarch();
    fake.reader = Some((book, chapter));
    let listens = fake.listens.clone();

    let mut cx = TestAppContext::single();
    let (view, vcx) = open_a11y(&mut cx, fake, Appearance::default(), WIDTH, HEIGHT);
    update(&view, vcx, |v, _, cx| v.select_book(BookId(1), cx));
    update(&view, vcx, |v: &mut LibraryWindow, _, cx| {
        v.toggle_menu(Menu::More, cx)
    });
    let nodes = tree(vcx);
    let (listen, _) = find_with_id(&nodes, Role::MenuItem, "Listen").expect("Listen in the menu");
    a11y_press(vcx, listen);
    settle(vcx);

    assert!(
        view.read_with(vcx, |v, _| v.reader.is_some()),
        "Listen opens the reader"
    );
    assert_eq!(asked(&listens), Some(("c.xhtml".to_owned(), PLACE)));
}

#[test]
fn listen_of_the_book_menu_of_a_finished_book_starts_at_the_top_of_its_last_page() {
    let chapter = chapter(PROSE, 12, vec![]);
    let mut book = reader_book("Middlemarch", &chapter, 0);
    book.position = Some(ReadingPosition {
        chapter: chapter.path.clone(),
        offset: chapter.length,
    });
    let mut fake = middlemarch();
    fake.reader = Some((book, chapter));
    let listens = fake.listens.clone();

    let mut cx = TestAppContext::single();
    let (view, vcx) = open(&mut cx, fake, Appearance::default(), WIDTH, HEIGHT);
    vcx.update(|window, _| window.set_a11y_forced(true));
    update(&view, vcx, |v, _, cx| v.select_book(BookId(1), cx));
    update(&view, vcx, |v, _, cx| v.toggle_menu(Menu::More, cx));
    let nodes = tree(vcx);
    let (listen, _) = find_with_id(&nodes, Role::MenuItem, "Listen").expect("Listen in the menu");
    a11y_press(vcx, listen);
    let_the_voice_go_on(vcx);

    let (top, percent) = read_reader(&view, vcx, |r| (r.current_offset().unwrap(), r.percent()));
    assert_eq!(percent, 100);
    assert_eq!(asked(&listens), Some(("c.xhtml".to_owned(), top)));
    assert_eq!(listens.lock().unwrap().len(), 1);
}

#[test]
fn listen_in_the_reader_asks_for_the_audiobook_of_a_narrated_book_that_the_user_can_only_read() {
    let chapter = chapter(PROSE, 4, vec![]);
    let mut narrated = detail(row(1, "Middlemarch", &["George Eliot"]));
    narrated.narrated = true;
    let mut fake = Fake::new(vec![narrated]);
    fake.reader = Some((reader_book("Middlemarch", &chapter, 0), chapter));
    fake.connection = crate::listen::another_mac_to_read();
    let (listens, edits) = (fake.listens.clone(), fake.edits.clone());
    let mut cx = TestAppContext::single();
    let (view, vcx) = open(&mut cx, fake, Appearance::default(), WIDTH, HEIGHT);
    update(&view, vcx, |v, _, cx| v.select_book(BookId(1), cx));
    update(&view, vcx, |v, _, cx| {
        let target = v.state.book_target().expect("the book is on screen");
        let ready = AudiobookState::Ready {
            bytes: 290_000_000,
            voice: "Heart".into(),
            voice_id: "natural-heart".into(),
            book_voice: Some(natural_voice("natural-heart", "Heart", "American")),
            automatic: true,
        };
        v.state.apply_audiobook(&target, ready);
        cx.notify();
    });
    click_on(vcx, "audiobook-listen");
    let asked = listens.lock().unwrap().last().map(|l| l.voice.clone());
    assert_eq!(asked, Some(ListenVoice::Voice("natural-heart".to_owned())));
    assert!(edits.lock().unwrap().is_empty());
}

#[test]
fn a_book_opened_to_read_after_a_listen_that_failed_does_not_listen() {
    for from_the_audiobook in [false, true] {
        let chapter = chapter(PROSE, 4, vec![]);
        let mut fake = two_books();
        fake.reader = Some((reader_book("Middlemarch", &chapter, 0), chapter));
        let listens = fake.listens.clone();
        let fails = fake.book_fails.clone();

        let mut cx = TestAppContext::single();
        let (view, vcx) = open_a11y(&mut cx, fake, Appearance::default(), WIDTH, HEIGHT);
        update(&view, vcx, |v, _, cx| v.select_book(BookId(1), cx));
        if from_the_audiobook {
            update(&view, vcx, |v, _, cx| {
                let target = v.state.book_target().expect("the book is on screen");
                let ready = AudiobookState::Ready {
                    bytes: 290_000_000,
                    voice: "natural-heart".into(),
                    voice_id: "natural-heart".into(),
                    book_voice: None,
                    automatic: false,
                };
                v.state.apply_audiobook(&target, ready);
                cx.notify();
            });
        } else {
            update(&view, vcx, |v, _, cx| v.toggle_menu(Menu::More, cx));
        }
        *fails.lock().unwrap() = true;
        if from_the_audiobook {
            click_on(vcx, "audiobook-listen");
        } else {
            let nodes = tree(vcx);
            let (listen, _) =
                find_with_id(&nodes, Role::MenuItem, "Listen").expect("Listen in the menu");
            a11y_press(vcx, listen);
        }
        settle(vcx);
        view.read_with(vcx, |v, _| {
            assert!(v.reader.is_none(), "the book does not open");
            assert!(v.state.notices.is_error);
        });

        *fails.lock().unwrap() = false;
        update(&view, vcx, |v, window, cx| {
            v.select_book(BookId(2), cx);
            v.open_reader(window, cx);
        });
        assert_eq!(
            read_reader(&view, vcx, |r| r.model.doc.book.book),
            BookId(2)
        );
        assert!(
            !read_reader(&view, vcx, |r| r.model.listen.open),
            "from the audiobook: {from_the_audiobook}"
        );
        assert_eq!(asked(&listens), None);
    }
}

#[test]
fn listen_starts_at_the_top_of_the_view_after_a_click_on_the_next_chapter() {
    let chapter = chapter(PROSE, 2, vec![]);
    let mut book = reader_book("Middlemarch", &chapter, 0);
    book.chapters = (0..6).map(|i| format!("c{i}.xhtml")).collect();
    book.chapter_lengths = vec![chapter.length; 6];
    let mut fake = middlemarch();
    fake.reader_settings = scroll_settings();
    let listens = fake.listens.clone();

    let mut cx = TestAppContext::single();
    let (view, vcx) = open_reader(&mut cx, fake, book, chapter, WIDTH, HEIGHT);
    let next = read_reader(&view, vcx, |r| {
        r.column_pages()
            .into_iter()
            .find(|(chapter, ..)| *chapter == 1)
    });
    let (_, _, top) = next.expect("the second chapter is in the view");
    vcx.simulate_click(point(px(WIDTH / 2.), px(top + 10.)), Modifiers::none());
    settle(vcx);
    let pressed = read_reader(&view, vcx, |r| r.model.place.pressed_chapter);
    assert_eq!(
        pressed,
        Some(1),
        "the click is on the text of the second chapter"
    );

    update_reader(&view, vcx, |r, _, cx| r.toggle_listen(cx));
    let top = read_reader(&view, vcx, |r| r.current_offset().unwrap());
    assert_eq!(asked(&listens), Some(("c0.xhtml".to_owned(), top)));
}

fn narrated() -> Fake {
    let fake = middlemarch();
    *fake.listening.lock().unwrap() = Some(ListenState {
        status: ListenStatus::Playing,
        end: 10,
        narration: true,
        narrated: true,
        ..ListenState::default()
    });
    fake
}

fn listen_here_in_another_chapter(
    cx: &mut TestAppContext,
    loads: bool,
) -> (Entity<LibraryWindow>, &mut VisualTestContext) {
    let chapter = chapter(PROSE, 2, vec![]);
    let mut book = reader_book("Middlemarch", &chapter, 0);
    book.chapters = (0..6).map(|i| format!("c{i}.xhtml")).collect();
    book.chapter_lengths = vec![chapter.length; 6];
    let fake = narrated();
    let (slow, controls) = (fake.slow_listen.clone(), fake.listen_controls.clone());
    let failures = fake.chapter_failures.clone();

    let (view, vcx) = open_reader(cx, fake, book, chapter, WIDTH, HEIGHT);
    update_reader(&view, vcx, |r, _, cx| r.toggle_listen(cx));
    let_the_voice_go_on(vcx);
    update_reader(&view, vcx, |r, _, cx| r.go_to(3, 0, cx));
    let_the_voice_go_on(vcx);

    let shown = Arc::new(Mutex::new(Vec::new()));
    let seen = shown.clone();
    let reader = view.read_with(vcx, |v, _| v.reader.clone().unwrap());
    let _watch = vcx.update(|_, cx| {
        cx.observe(&reader, move |reader, cx| {
            let chapter = reader.read(cx).model.place.spread.chapter;
            seen.lock().unwrap().push(chapter);
        })
    });
    *slow.lock().unwrap() = Some(vcx.executor());
    failures.lock().unwrap().insert(3, u32::from(!loads));
    click_on(vcx, "listen-from-page");
    let_the_voice_go_on(vcx);

    let asked = controls.lock().unwrap().clone();
    assert!(matches!(&asked[..], [ListenControl::Seek(to)] if to.chapter == "c3.xhtml"));
    let shown = shown.lock().unwrap().clone();
    assert!(shown.iter().all(|chapter| *chapter == 3), "{shown:?}");
    (view, vcx)
}

#[test]
fn listen_here_keeps_the_page_while_the_voice_comes_from_another_chapter() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = listen_here_in_another_chapter(&mut cx, true);
    let voice = read_reader(&view, vcx, |r| r.model.listen.spoken_place());
    assert_eq!(voice.map(|(chapter, _)| chapter), Some(3));
}

#[test]
fn listen_here_in_a_chapter_that_does_not_load_keeps_the_page_and_says_why() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = listen_here_in_another_chapter(&mut cx, false);
    let (voice, polls, notice) = read_reader(&view, vcx, |r| {
        let listen = &r.model.listen;
        let notice = r.model.doc.notices.shown().map(|n| n.text.clone());
        (listen.spoken_place(), listen.poll_mark().is_some(), notice)
    });
    assert_eq!(voice.map(|(chapter, _)| chapter), Some(0));
    assert!(polls, "the bar follows the voice again");
    assert_eq!(
        notice.as_deref(),
        Some("Listening did not move to the other place. The chapter could not be read.")
    );
}

#[test]
fn a_book_without_a_language_has_the_english_voices_in_the_voice_menu_and_in_the_picker() {
    let heart = natural_voice("natural-heart", "Heart", "American");
    let mut fake = narrated();
    let english = SpeakLanguage {
        language: "en".into(),
        voice: Some(heart.clone()),
        chosen: false,
        voices: vec![heart],
        offer: None,
    };
    fake.speak_languages = [("en".to_owned(), english)].into();
    let chapter = chapter(PROSE, 2, vec![]);
    let book = reader_book("Middlemarch", &chapter, 0);
    assert_eq!(book.language, None);

    let mut cx = TestAppContext::single();
    let (view, vcx) = open_reader_a11y(&mut cx, fake, book, chapter, WIDTH, HEIGHT);
    update_reader(&view, vcx, |r, _, cx| r.toggle_listen(cx));
    let_the_voice_go_on(vcx);
    let voices = read_reader(&view, vcx, |r| r.model.listen.voices.len());
    click_on(vcx, "listen-voice");
    let_the_voice_go_on(vcx);
    let heart = find_node(vcx, Role::MenuItemRadio, "Heart, American, Natural");
    let nodes = tree(vcx);
    let (more, _) = find_with_id(&nodes, Role::MenuItem, "Voices…").expect("Voices… in the menu");
    a11y_press(vcx, more);
    let_the_voice_go_on(vcx);
    let picker = find_node(vcx, Role::Dialog, "English voices");
    assert_eq!(
        (voices, heart.is_some(), picker.is_some()),
        (1, true, true),
        "the voices at the start, Heart in the menu, the picker"
    );
}
