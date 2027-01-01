use crate::bookmark_and_word_not_stored::look_up_word;
use crate::common;
use crate::common::comic::{comic, comic_detail};
use crate::common::languages::script_fonts;
use crate::common::quit_while_a_change_of_the_library_is_open::click;
use crate::common::quit_while_a_store_is_open::*;
use crate::common::voice_picker_closed::{CHOICE, open_book};
use crate::quit_with_a_refused_change_of_a_list::Act;

use std::sync::{Arc, Mutex};

use common::*;
use gpui::accesskit::Role;
use gpui::{TestAppContext, VisualTestContext};
use ryn_api::*;
use ryn_view::listen::reader::ListenOffer;
use ryn_view::reader::lookup::Offer;

use crate::book_quick_changes::{message, quit_with_check_in};

type Fails = Arc<Mutex<bool>>;
type Opened<'a> = (View, &'a mut VisualTestContext, Fails);
type Case = (fn(&mut TestAppContext) -> Opened<'_>, Act, &'static str);

fn in_the_book(view: &View, vcx: &VisualTestContext) -> Option<String> {
    view.read_with(vcx, |v, cx| {
        let of_book = v.reader.as_ref().map(|r| &r.read(cx).model.doc.notices);
        let of_comic = v.comic.as_ref().map(|c| &c.read(cx).state.notices);
        let shown = of_book.or(of_comic).expect("the book stays open").shown();
        shown.map(|notice| notice.text.clone())
    })
}

fn a_quit_stops_with_the_message_in_the_book(cases: &[Case]) {
    let mut wrong = Vec::new();
    for (turn, (open, act, words)) in cases.iter().enumerate() {
        let ticks = if turn % 2 == 0 { 1000 } else { 0 };
        let mut cx = TestAppContext::single();
        let (view, vcx, fails) = open(&mut cx);
        *fails.lock().unwrap() = true;
        act(&view, vcx);
        assert!(!in_the_book(&view, vcx).is_some_and(|said| said == *words));
        quit_with_check_in(ticks, vcx);
        let first = (vcx.cx.quits(), in_the_book(&view, vcx), message(&view, vcx));
        *fails.lock().unwrap() = false;
        quit_with_check_in(ticks, vcx);
        let ended = (first, vcx.cx.quits());
        if ended != ((0, Some((*words).to_owned()), None), 1) {
            wrong.push((turn, *words, ended));
        }
    }
    assert_eq!(wrong, []);
}

fn with_a_highlight(cx: &mut TestAppContext) -> Opened<'_> {
    let fake = annotated_middlemarch(vec![anchored("left", 5, 19, HighlightColor::Yellow)]);
    let fails = fake.saves_fail.clone();
    let (view, vcx) = open_short_highlighted(cx, fake);
    let left = read_reader(&view, vcx, |r| {
        r.model.pages.chapters[&0].highlights[0].clone()
    });
    update_reader(&view, vcx, |r, _, cx| r.open_highlight(&left, cx));
    (view, vcx, fails)
}

fn with_a_deleted_highlight(cx: &mut TestAppContext) -> Opened<'_> {
    let (view, vcx, fails) = with_a_highlight(cx);
    in_reader(&view, vcx, |r, cx| r.delete_highlight(cx));
    settle(vcx);
    (view, vcx, fails)
}

fn without_highlights(cx: &mut TestAppContext, fails: fn(&Fake) -> &Fails) -> Opened<'_> {
    let fake = annotated_middlemarch(Vec::new());
    let fails = fails(&fake).clone();
    let (view, vcx) = open_short_highlighted(cx, fake);
    (view, vcx, fails)
}

#[test]
fn a_quit_stops_with_the_message_of_a_change_of_a_highlight_that_the_library_refuses() {
    a_quit_stops_with_the_message_in_the_book(&[
        (
            |cx| without_highlights(cx, |fake| &fake.create_fails),
            |view, vcx| {
                in_reader(view, vcx, |r, cx| {
                    r.select(5..19, cx);
                    r.pick_color(HighlightColor::Green, cx);
                });
            },
            "The highlight was not saved. The other computer is offline.",
        ),
        (
            with_a_highlight,
            |view, vcx| in_reader(view, vcx, |r, cx| r.pick_color(HighlightColor::Pink, cx)),
            "The colour of the highlight was not saved. The disk is full.",
        ),
        (
            with_a_highlight,
            |view, vcx| in_reader(view, vcx, |r, cx| r.delete_highlight(cx)),
            "The highlight was not deleted. The disk is full.",
        ),
        (
            with_a_deleted_highlight,
            |view, vcx| in_reader(view, vcx, |r, cx| r.undo_delete(cx)),
            "The highlight was not restored. The disk is full.",
        ),
    ]);
}

const BOOKMARK: Act = |view, vcx| in_reader(view, vcx, |r, cx| r.toggle_bookmark(cx));

const BOOKMARK_OF_A_COMIC: Act = |view, vcx| {
    let comic = view.read_with(vcx, |v, _| v.comic.clone().expect("the comic is open"));
    comic.update(vcx, |c, cx| c.toggle_bookmark(cx));
};

fn a_comic(cx: &mut TestAppContext) -> Opened<'_> {
    let fake = Fake {
        comic: Some(comic(ReadingDirection::LeftToRight)),
        ..Fake::new(vec![comic_detail()])
    };
    let fails = fake.bookmarks_and_words_fail.clone();
    let (view, vcx) = open(cx, fake, Appearance::default(), WIDTH, HEIGHT);
    update(&view, vcx, |v, w, cx| {
        v.select_book(BookId(1), cx);
        v.open_reader(w, cx);
    });
    (view, vcx, fails)
}

const NO_BOOKMARK: &str = "The bookmark was not saved. The other computer is offline.";
const NOT_REMOVED: &str = "The bookmark was not removed. The other computer is offline.";

#[test]
fn a_quit_stops_with_the_message_of_a_bookmark_or_a_word_that_the_library_refuses() {
    a_quit_stops_with_the_message_in_the_book(&[
        (
            |cx| without_highlights(cx, |fake| &fake.bookmarks_and_words_fail),
            BOOKMARK,
            NO_BOOKMARK,
        ),
        (
            |cx| {
                let opened = without_highlights(cx, |fake| &fake.bookmarks_and_words_fail);
                BOOKMARK(&opened.0, opened.1);
                settle(opened.1);
                opened
            },
            BOOKMARK,
            NOT_REMOVED,
        ),
        (
            |cx| {
                let fake = middlemarch();
                let fails = fake.bookmarks_and_words_fail.clone();
                let (view, vcx) = look_up_word(cx, fake, false);
                (view, vcx, fails)
            },
            |view, vcx| in_reader(view, vcx, |r, cx| r.toggle_saved_word(cx)),
            "The word was not saved. The other computer is offline.",
        ),
    ]);
}

#[test]
fn a_quit_stops_with_the_message_of_a_bookmark_of_a_comic_that_the_library_refuses() {
    a_quit_stops_with_the_message_in_the_book(&[
        (a_comic, BOOKMARK_OF_A_COMIC, NO_BOOKMARK),
        (
            |cx| {
                let opened = a_comic(cx);
                BOOKMARK_OF_A_COMIC(&opened.0, opened.1);
                settle(opened.1);
                opened
            },
            BOOKMARK_OF_A_COMIC,
            NOT_REMOVED,
        ),
    ]);
}

fn listens(cx: &mut TestAppContext) -> Opened<'_> {
    listens_with(cx, |fake| &fake.saves_fail)
}

fn listens_with(cx: &mut TestAppContext, fails: fn(&Fake) -> &Fails) -> Opened<'_> {
    let fake = middlemarch();
    *fake.listening.lock().unwrap() = Some(ListenState {
        status: ListenStatus::Playing,
        end: 10,
        ..ListenState::default()
    });
    let fails = fails(&fake).clone();
    let (view, vcx) = open_short_with_highlights(cx, fake, Vec::new());
    in_reader(&view, vcx, |r, cx| r.toggle_listen(cx));
    settle(vcx);
    click_on(vcx, "listen-speed");
    settle(vcx);
    (view, vcx, fails)
}

const NOT_SAVED: &str = "The setting was not saved. The disk is full.";

#[test]
fn a_quit_stops_with_the_message_of_a_setting_in_the_book_that_this_computer_refuses() {
    a_quit_stops_with_the_message_in_the_book(&[
        (
            |cx| without_highlights(cx, |fake| &fake.saves_fail),
            |view, vcx| {
                in_reader(view, vcx, |r, cx| {
                    let margins = ReaderMargins::Wide;
                    let settings = r.model.doc.settings;
                    r.set_settings(
                        ReaderSettings {
                            margins,
                            ..settings
                        },
                        cx,
                    );
                });
            },
            NOT_SAVED,
        ),
        (
            listens,
            |_, vcx| click(vcx, Role::MenuItemRadio, "1.5"),
            NOT_SAVED,
        ),
        (
            |cx| without_highlights(cx, |fake| &fake.saves_fail),
            |view, vcx| {
                in_reader(view, vcx, |r, cx| {
                    r.add_font_files(vec!["booker.ttf".into()], cx);
                });
            },
            "Could not add “booker.ttf”. The disk is full.",
        ),
    ]);
}

fn offers_voices(cx: &mut TestAppContext) -> Opened<'_> {
    let fake = middlemarch();
    let fails = fake.saves_fail.clone();
    let (view, vcx) = open_short_with_highlights(cx, fake, Vec::new());
    in_reader(&view, vcx, |r, cx| {
        let listen = &mut r.model.listen;
        listen.open = true;
        listen.language = "en".into();
        listen.offer = Some(ListenOffer::Download(VoicePack {
            id: "natural".into(),
            quality: VoiceQuality::Natural,
            languages: vec!["en".into()],
            size: 100_000_000,
            state: DictionaryState::NotDownloaded,
            kept: 0,
        }));
        cx.notify();
    });
    settle(vcx);
    (view, vcx, fails)
}

fn offers_a_font(cx: &mut TestAppContext) -> Opened<'_> {
    let chapter = chapter("吾輩は猫である。", 4, vec![]);
    let mut book = reader_book("吾輩は猫である", &chapter, 0);
    book.language = Some("ja".into());
    let fake = middlemarch();
    *fake.script_fonts.lock().unwrap() = script_fonts(false);
    let fails = fake.saves_fail.clone();
    let (view, vcx) = open_reader_a11y(cx, fake, book, chapter, 1280., 800.);
    (view, vcx, fails)
}

const DOWNLOAD: Act = |_, vcx| click(vcx, Role::Button, "Download");
const DOWNLOAD_A_DICTIONARY: Act = |view, vcx| {
    let word_net = "Open English WordNet".to_owned();
    in_reader(view, vcx, |r, cx| {
        r.act_on_offer(Offer::Download, word_net, cx)
    });
};

#[test]
fn a_quit_stops_with_the_message_of_a_download_that_does_not_start() {
    let words = "The download did not start. The disk is full.";
    for (opened, download) in [
        (
            offers_voices as fn(&mut TestAppContext) -> Opened<'_>,
            DOWNLOAD,
        ),
        (offers_a_font, DOWNLOAD),
        (
            |cx| without_highlights(cx, |fake| &fake.saves_fail),
            DOWNLOAD_A_DICTIONARY,
        ),
    ] {
        a_quit_stops_with_the_message_in_the_book(&[(opened, download, words); 2]);
    }
}

#[test]
fn a_player_that_does_not_answer_after_a_stored_speed_stops_no_quit() {
    for ticks in [1000, 0] {
        let mut cx = TestAppContext::single();
        let (_, vcx, state_fails) = listens_with(&mut cx, |fake| &fake.listen_state_fails);
        *state_fails.lock().unwrap() = true;
        click(vcx, Role::MenuItemRadio, "1.5");
        quit_with_check_in(ticks, vcx);
        assert_eq!(vcx.cx.quits(), 1, "ticks: {ticks}");
    }
}

/// The sheet over the book shows the message, or the library window if the sheet closed before it.
#[test]
fn a_quit_stops_with_the_message_of_a_voice_that_this_computer_refuses() {
    for (ticks, closes_sheet) in [(1000, false), (0, true)] {
        let mut cx = TestAppContext::single();
        let (view, vcx) = open_book(&mut cx, true);
        in_reader(&view, vcx, |r, cx| r.open_voice_picker(cx));
        settle(vcx);
        (CHOICE.0)(vcx);
        if closes_sheet {
            in_reader(&view, vcx, |r, cx| r.close(cx));
        }
        quit_with_check_in(ticks, vcx);
        vcx.update(|window, _| window.set_a11y_forced(true));
        settle(vcx);
        let said = names_of_role(vcx, Role::Alert);
        assert_eq!((vcx.cx.quits(), said), (0, vec![CHOICE.1.to_owned()]));
        quit_with_check_in(ticks, vcx);
        assert_eq!(vcx.cx.quits(), 1, "ticks: {ticks}");
    }
}

#[test]
fn a_quit_after_the_close_of_the_book_stops_with_the_message_in_the_window() {
    let mut wrong = Vec::new();
    for ticks in [1000, 0] {
        let mut cx = TestAppContext::single();
        let (view, vcx, fails) = with_a_highlight(&mut cx);
        *fails.lock().unwrap() = true;
        in_reader(&view, vcx, |r, cx| {
            r.pick_color(HighlightColor::Pink, cx);
            r.close_book(cx);
        });
        quit_with_check_in(ticks, vcx);
        let first = (vcx.cx.quits(), message(&view, vcx));
        quit_with_check_in(ticks, vcx);
        let ended = (first, vcx.cx.quits());
        let words = "The colour of the highlight was not saved. The disk is full.";
        if ended != ((0, Some(words.to_owned())), 1) {
            wrong.push((ticks, ended));
        }
    }
    assert_eq!(wrong, []);
}
