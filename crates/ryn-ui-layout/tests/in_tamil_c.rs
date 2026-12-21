//! The reader, the comic reader, the Notebook, listening, and the book page in Tamil. A
//! Tamil text is longer than the English text: each screen changes its layout to hold it
//! (`docs/ui/text.md`, "The check of the screens in each language"). The language of a
//! process is set once, before its first text, so these tests have a binary of their own.
//!
//! The text of these tests is 0.6 em a character (`common::FAKE_TEXT_EXCESS`): a Tamil
//! word of many characters is wide here as it is wide on the screen.

mod common;

use common::*;
use gpui::{Bounds, Pixels, TestAppContext, VisualTestContext};
use ryn_api::*;

/// Sets the language of the process to Tamil. The first call sets it; the calls after it
/// change nothing.
fn tamil() {
    ryn_text::set_language(ryn_text::Decision {
        language: "ta".to_owned(),
        wanted: "ta".to_owned(),
    });
    assert_eq!(
        ryn_text::language(),
        "ta",
        "the texts of this process are Tamil"
    );
}

fn middlemarch_reader(
    cx: &mut TestAppContext,
    width: f32,
) -> (gpui::Entity<ryn_ui::LibraryWindow>, &mut VisualTestContext) {
    tamil();
    let chapter = chapter(PROSE, 40, vec![]);
    let book = reader_book("Middlemarch", &chapter, 3);
    let fake = Fake::new(vec![detail(row(1, "Middlemarch", &["George Eliot"]))]);
    open_reader(cx, fake, book, chapter, width, 800.)
}

/// True if `inner` is inside `outer`, with half a pixel of play.
fn inside(inner: Bounds<Pixels>, outer: Bounds<Pixels>) -> bool {
    f(inner.left()) + 0.5 >= f(outer.left())
        && f(inner.right()) <= f(outer.right()) + 0.5
        && f(inner.top()) + 0.5 >= f(outer.top())
        && f(inner.bottom()) <= f(outer.bottom()) + 0.5
}

/// T89. The progress line of the offer of a voice says how much came on one line after its
/// bar, as `ReaderListenOfferDownloading.dc.html` shows it: it does not stand one
/// character on each line.
#[test]
fn the_download_of_the_offer_says_its_progress_on_one_line() {
    use ryn_view::listen::reader::ListenOffer;
    let mut cx = TestAppContext::single();
    let (view, vcx) = middlemarch_reader(&mut cx, 1280.);
    update_reader(&view, vcx, |r, _, cx| {
        let listen = &mut r.model.listen;
        listen.open = true;
        listen.language = "en".into();
        listen.offer = Some(ListenOffer::Download(VoicePack {
            id: "natural".into(),
            quality: VoiceQuality::Natural,
            languages: ["en", "es", "fr", "pt", "it"].map(String::from).to_vec(),
            size: 100_000_000,
            state: DictionaryState::Downloading {
                done: 40_000_000,
                total: Some(100_000_000),
                seconds_left: Some(60),
            },
            kept: 0,
        }));
        cx.notify();
    });
    settle(vcx);
    let label = bounds(vcx, "progress-line-label");
    let bar = bounds(vcx, "progress-line-bar");
    let offer = bounds(vcx, "reader-player");
    assert!(
        f(label.size.height) <= 20.,
        "the label {label:?} takes one line"
    );
    assert!(f(label.left()) >= f(bar.right()), "{label:?} after {bar:?}");
    assert!(inside(label, offer), "{label:?} in {offer:?}");
}

/// T57. While the page shows another place than the voice, "Back to voice" and "Listen
/// here" stand in the player bar, after the voice chip (`ReaderListeningAway.dc.html`).
#[test]
fn back_to_voice_and_listen_here_stand_in_the_player_bar() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = middlemarch_reader(&mut cx, 1280.);
    update_reader(&view, vcx, |r, _, cx| {
        let listen = &mut r.model.listen;
        listen.open = true;
        listen.language = "en".into();
        // The voice reads a later chapter than the page shows.
        listen.state = ListenState {
            status: ListenStatus::Playing,
            chapter: 5,
            start: 0,
            end: 20,
            word: Some(0..4),
            speed: 1.0,
            chapter_seconds_left: Some(14 * 60),
            ..ListenState::default()
        };
        listen.followed = Some((5, 0..4));
        cx.notify();
    });
    settle(vcx);
    let player = bounds(vcx, "reader-player");
    let voice = bounds(vcx, "listen-voice");
    let back = bounds(vcx, "listen-back-to-voice");
    let here = bounds(vcx, "listen-from-page");
    assert!(
        f(back.left()) > f(voice.right()),
        "{back:?} after {voice:?}"
    );
    assert!(f(here.left()) >= f(back.right()), "{here:?} after {back:?}");
    assert!(inside(here, player), "{here:?} in the bar {player:?}");
}

/// The width of `text` on one line in the text of these tests: 0.6 em a character.
fn drawn(text: &str, size: f32) -> f32 {
    text.chars().count() as f32 * 0.6 * size
}

/// True if two boxes share some area.
fn overlap(a: Bounds<Pixels>, b: Bounds<Pixels>) -> bool {
    f(a.left()) < f(b.right()) - 0.5
        && f(b.left()) < f(a.right()) - 0.5
        && f(a.top()) < f(b.bottom()) - 0.5
        && f(b.top()) < f(a.bottom()) - 0.5
}

/// T13. The tabs of the side panel of the reader each hold their whole label: a tab that
/// does not fit beside the others goes to a second row. No two tabs overlap.
#[test]
fn the_tabs_of_the_side_panel_hold_their_labels() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = middlemarch_reader(&mut cx, 1280.);
    update_reader(&view, vcx, |r, _, cx| r.toggle_contents(cx));
    settle(vcx);
    let labels = [
        ryn_text::text!("reader-contents-tab"),
        ryn_text::text!("reader-bookmarks-tab"),
        ryn_text::text!("reader-highlights-tab"),
    ];
    let tabs: Vec<_> = (0..3)
        .filter_map(|n| vcx.debug_bounds(leak(format!("contents-tab {n}"))))
        .collect();
    assert!(tabs.len() >= 2, "the panel shows its tabs");
    for (tab, label) in tabs.iter().zip(labels) {
        assert!(
            f(tab.size.width) >= drawn(label, 13.5) + 16.,
            "the tab {tab:?} holds “{label}”"
        );
    }
    for (n, a) in tabs.iter().enumerate() {
        for b in &tabs[n + 1..] {
            assert!(!overlap(*a, *b), "{a:?} and {b:?}");
        }
    }
}

fn customize(
    cx: &mut TestAppContext,
    row: ryn_ui::reader::text::TextRow,
) -> (gpui::Entity<ryn_ui::LibraryWindow>, &mut VisualTestContext) {
    let (view, vcx) = middlemarch_reader(cx, 1280.);
    update_reader(&view, vcx, |r, _, cx| {
        r.toggle_panel(ryn_ui::reader::ReaderPanel::Settings, cx);
        r.open_customize(Some(row), cx);
    });
    settle(vcx);
    (view, vcx)
}

/// T21. The title "Customize" of the Text panel and the reset link do not overlap: a reset
/// link that has no room beside the title goes under it.
#[test]
fn the_title_of_customize_and_the_reset_link_do_not_overlap() {
    let mut cx = TestAppContext::single();
    let (_view, vcx) = customize(&mut cx, ryn_ui::reader::text::TextRow::Spacing);
    let title = bounds(vcx, "reader-text-title");
    let reset = bounds(vcx, "reader-reset");
    let back = bounds(vcx, "reader-back");
    let panel = bounds(vcx, "reader-panel");
    assert!(!overlap(title, reset), "{title:?} and {reset:?}");
    assert!(!overlap(title, back), "{title:?} and {back:?}");
    assert!(inside(reset, panel), "{reset:?} in {panel:?}");
}

/// T27. Each item of the segmented controls of Spacing holds its whole label, in the
/// panel.
#[test]
fn the_items_of_spacing_hold_their_labels() {
    let mut cx = TestAppContext::single();
    let (_view, vcx) = customize(&mut cx, ryn_ui::reader::text::TextRow::Spacing);
    let panel = bounds(vcx, "reader-panel");
    let lines = ryn_api::LineSpacing::ALL.map(|v| v.label());
    let spacing = TextSpacing::ALL.map(|v| v.label());
    for (name, labels) in [("Line", lines), ("Letters", spacing), ("Words", spacing)] {
        for (n, label) in labels.iter().enumerate() {
            let item = bounds(vcx, leak(format!("reader-choice {name} {n}")));
            assert!(
                f(item.size.width) >= drawn(label, 13.5) + 22.,
                "{name} {n}: {item:?} holds “{label}”"
            );
            assert!(inside(item, panel), "{name} {n}: {item:?} in {panel:?}");
        }
    }
}

/// T39. The line of a font that the computer lacks stays in its tile, and the tile "Add
/// font…" holds its text.
#[test]
fn the_font_tiles_hold_their_text() {
    let mut cx = TestAppContext::single();
    let (_view, vcx) = customize(&mut cx, ryn_ui::reader::text::TextRow::Font);
    let mut missing = 0;
    for n in 0..8 {
        let (Some(line), Some(tile)) = (
            vcx.debug_bounds(leak(format!("reader-font-missing {n}"))),
            vcx.debug_bounds(leak(format!("reader-choice Font {n}"))),
        ) else {
            continue;
        };
        missing += 1;
        assert!(inside(line, tile), "font {n}: {line:?} in {tile:?}");
    }
    assert!(missing > 0, "a font is missing on the computer of the test");
    let add = bounds(vcx, "reader-font-add");
    let words = ryn_text::text!("reader-text-add-font");
    // The text wraps in the tile, inside its padding of 6 px.
    let lines = (drawn(words, 11.5) / (f(add.size.width) - 12.)).ceil();
    assert!(
        f(add.size.height) >= 22. + lines * 16.,
        "{add:?} holds “{words}”"
    );
}

/// T58. With Larger text, the last tab of the book page stays in the window: the tabs that
/// do not fit the row wrap to a second row.
#[test]
fn the_tabs_of_the_book_page_stay_in_the_window_with_larger_text() {
    tamil();
    let mut cx = TestAppContext::single();
    let mut appearance = Appearance::default();
    appearance.accessibility.larger_text = LargerText::Percent125;
    let (view, vcx) = open(&mut cx, two_books(), appearance, 1280., 800.);
    update(&view, vcx, |v, _, cx| v.select_book(BookId(1), cx));
    settle(vcx);
    let main = bounds(vcx, "book-main");
    let mut n = 0;
    while let Some(tab) = vcx.debug_bounds(leak(format!("book-tab-{n}"))) {
        assert!(
            f(tab.right()) <= f(main.right()) + 0.5,
            "tab {n}: {tab:?} in {main:?}"
        );
        n += 1;
    }
    assert!(n >= 4, "the book page shows its tabs");
}

/// T4. The buttons of the top bar of the reader stay clear of the chapter title and of the
/// chip of private reading: the first button starts after the middle.
#[test]
fn the_buttons_of_the_reader_bar_stay_clear_of_its_middle() {
    for (width, private) in [(1280., false), (1280., true), (1000., true), (1100., false)] {
        let mut cx = TestAppContext::single();
        let (view, vcx) = middlemarch_reader(&mut cx, width);
        update_reader(&view, vcx, |r, _, cx| {
            r.model.doc.private = private;
            cx.notify();
        });
        settle(vcx);
        let contents = bounds(vcx, "reader-contents");
        let title = bounds(vcx, "reader-chapter");
        let back = bounds(vcx, "reader-close");
        assert!(
            f(title.right()) <= f(contents.left()),
            "{width} px: the title {title:?} before {contents:?}"
        );
        assert!(
            f(title.left()) >= f(back.right()),
            "{width} px: the title {title:?} after {back:?}"
        );
        if private {
            let pill = bounds(vcx, "reader-private");
            assert!(
                f(pill.right()) <= f(contents.left()),
                "{width} px: the chip {pill:?} before {contents:?}"
            );
            assert!(
                f(pill.left()) >= f(title.right()),
                "{pill:?} after {title:?}"
            );
        }
    }
}

fn comic_reader(
    cx: &mut TestAppContext,
    width: f32,
) -> (gpui::Entity<ryn_ui::LibraryWindow>, &mut VisualTestContext) {
    tamil();
    let mut row = row(1, "The Lantern Keeper", &["Mira Okafor"]);
    row.formats = vec![Format::Cbz];
    let mut detail = detail(row);
    detail.page_count = Some(4);
    let mut fake = Fake::new(vec![detail]);
    fake.comic = Some(ComicBook {
        book: BookId(1),
        title: "The Lantern Keeper #1".into(),
        pages: (1..=4)
            .map(|n| ComicPage {
                name: format!("p{n:02}.jpg"),
                width: 1000,
                height: 1500,
                spread: false,
            })
            .collect(),
        direction: ReadingDirection::LeftToRight,
        position: None,
        series: Some(SeriesRef {
            name: "The Lantern Keeper".into(),
            index: 1.0,
        }),
        bookmarks: Vec::new(),
    });
    let (view, vcx) = open(cx, fake, Appearance::default(), width, 800.);
    update(&view, vcx, |v, _, cx| v.select_book(BookId(1), cx));
    update(&view, vcx, |v, w, cx| v.open_reader(w, cx));
    settle(vcx);
    (view, vcx)
}

/// T9. The fit control and Bookmarks of the comic reader stay clear of the series title.
/// Without its least room, the series title goes (U12, `in_tamil_n.rs`).
#[test]
fn the_controls_of_the_comic_bar_stay_clear_of_the_series_title() {
    for width in [1280., 900.] {
        let mut cx = TestAppContext::single();
        let (_view, vcx) = comic_reader(&mut cx, width);
        let Some(series) = vcx.debug_bounds("comic-series") else {
            continue;
        };
        let fit = bounds(vcx, "comic-fit-page");
        let back = bounds(vcx, "comic-close");
        assert!(
            f(series.right()) <= f(fit.left()),
            "{width} px: the title {series:?} before {fit:?}"
        );
        assert!(
            f(series.left()) >= f(back.right()),
            "{width} px: the title {series:?} after {back:?}"
        );
    }
}

/// T19. The title of a file that is not in the library shows whole beside the chip "Not in
/// your library", as "Frankenstein" shows in English, and the chip stays clear of the add
/// button. With the caption buttons of Windows, the chip stays clear of the add button too.
#[test]
fn the_title_of_a_file_shows_whole_beside_its_chip() {
    tamil();
    for (width, windows) in [(1280., false), (1216., true), (1600., true)] {
        let mut cx = TestAppContext::single();
        if windows {
            cx.update(ryn_ui::chrome::simulate_windows);
        }
        let chapter = chapter(PROSE, 40, Vec::new());
        let book = reader_book("Frankenstein", &chapter, 1);
        let mut fake = Fake::new(vec![detail(row(1, "Middlemarch", &["George Eliot"]))]);
        fake.libraries = vec![library("home", "Home library")];
        *fake.opening.lock().unwrap() = Some(Ok(FileOpening::Outside(Box::new(OpenFile {
            id: FileId(7),
            copy: std::path::PathBuf::from("/cache/opened-files/1/Frankenstein.epub"),
            content: FileContent::Book(ReaderBook {
                opened_from_device: None,
                book: BookId(0),
                ..book.clone()
            }),
        }))));
        fake.reader = Some((book, chapter));
        let (view, vcx) = open(&mut cx, fake, Appearance::default(), width, 800.);
        update(&view, vcx, |v, _, cx| {
            v.open_book_files(
                vec![std::path::PathBuf::from("/Downloads/Frankenstein.epub")],
                cx,
            )
        });
        settle(vcx);
        update_reader(&view, vcx, |_, _, cx| cx.notify());
        let add = bounds(vcx, "reader-add");
        let Some(chip) = vcx.debug_bounds("reader-not-in-library") else {
            assert!(windows, "at {width} px the chip shows");
            continue;
        };
        assert!(
            f(chip.right()) + 8. <= f(add.left()),
            "at {width} px: {chip:?} before {add:?}"
        );
        if !windows {
            let title = bounds(vcx, "reader-file-title");
            assert!(
                f(title.size.width) >= drawn("Frankenstein", 12.5) - 0.5,
                "the title {title:?} is whole"
            );
            assert!(
                f(chip.left()) >= f(title.right()),
                "{chip:?} after {title:?}"
            );
        }
    }
}

/// T23. The count line under a title in the book list of the Notebook ("1,234 highlights ·
/// 567 notes") stays in its row: a longer line ends with "…".
#[test]
fn the_count_line_of_a_book_stays_in_its_row_in_the_notebook() {
    tamil();
    let mut cx = TestAppContext::single();
    let mut row = row(1, "Middlemarch", &["George Eliot"]);
    row.highlights = 1234;
    row.notes = 567;
    let fake = Fake::new(vec![detail(row)]);
    let (view, vcx) = open(&mut cx, fake, Appearance::default(), 1280., 800.);
    update(&view, vcx, |v, _, cx| {
        v.go(ryn_view::state::Screen::Notebook, cx)
    });
    let books = bounds(vcx, "notebook-books");
    let item = bounds(vcx, "notebook-book 1");
    let line = bounds(vcx, "book-item-line");
    assert!(inside(item, books), "{item:?} in {books:?}");
    assert!(
        f(line.right()) <= f(item.right()) - 8. + 0.5,
        "{line:?} in {item:?}"
    );
}

/// T47. The paragraphs of the context of a highlight take the width of the context card:
/// they do not wrap at each letter.
#[test]
fn the_context_of_a_highlight_takes_the_width_of_its_card() {
    tamil();
    let mut cx = TestAppContext::single();
    let mut row = row(1, "Middlemarch", &["George Eliot"]);
    row.highlights = 1;
    let mut detail = detail(row);
    let mut mark = highlight("a", "Some discouragement, some faintness of heart.");
    mark.page = Some(PageNumber::Print("3".into()));
    mark.context = Some(AnnotationContext {
        before: "Dorothea had been crying. ".repeat(6),
        after: " However, she said nothing.".repeat(6),
        notes: Vec::new(),
    });
    detail.annotations = vec![mark];
    let fake = Fake::new(vec![detail]);
    let (view, vcx) = open(&mut cx, fake, Appearance::default(), 1280., 800.);
    update(&view, vcx, |v, _, cx| {
        v.go(ryn_view::state::Screen::Notebook, cx)
    });
    update(&view, vcx, |v, _, cx| v.toggle_context(0, cx));
    settle(vcx);
    let card = bounds(vcx, "highlight-context");
    let lead = bounds(vcx, "highlight-context-lead");
    assert!(
        f(lead.size.width) >= f(card.size.width) * 0.8,
        "{lead:?} in {card:?}"
    );
}
