use crate::common::*;
use gpui::{Bounds, Pixels, TestAppContext, VisualTestContext, px, size};
use ryn_api::*;

pub fn middlemarch_reader(
    cx: &mut TestAppContext,
    width: f32,
) -> (gpui::Entity<ryn_ui::LibraryWindow>, &mut VisualTestContext) {
    in_language("ta");
    let chapter = chapter(PROSE, 40, vec![]);
    let book = reader_book("Middlemarch", &chapter, 3);
    let fake = Fake::new(vec![detail(row(1, "Middlemarch", &["George Eliot"]))]);
    open_reader(cx, fake, book, chapter, width, 800.)
}

#[test]
fn the_download_of_the_offer_says_its_progress_on_one_line() {
    ryn_test_rules::own_process!();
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
    assert!(is_inside(label, offer), "{label:?} in {offer:?}");
}

#[test]
fn back_to_voice_and_listen_here_stand_in_the_player_bar() {
    ryn_test_rules::own_process!();
    let mut cx = TestAppContext::single();
    let (view, vcx) = middlemarch_reader(&mut cx, 1280.);
    update_reader(&view, vcx, |r, _, cx| {
        let listen = &mut r.model.listen;
        listen.open = true;
        listen.language = "en".into();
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
        listen.page_moved();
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
    assert!(is_inside(here, player), "{here:?} in the bar {player:?}");
}

fn overlap(a: Bounds<Pixels>, b: Bounds<Pixels>) -> bool {
    f(a.left()) < f(b.right()) - 0.5
        && f(b.left()) < f(a.right()) - 0.5
        && f(a.top()) < f(b.bottom()) - 0.5
        && f(b.top()) < f(a.bottom()) - 0.5
}

#[test]
fn the_tabs_of_the_side_panel_hold_their_labels() {
    ryn_test_rules::own_process!();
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
            f(tab.size.width) >= width_of(label, 13.5) + 16.,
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

#[test]
fn the_title_of_customize_and_the_reset_link_do_not_overlap() {
    ryn_test_rules::own_process!();
    let mut cx = TestAppContext::single();
    let (_view, vcx) = customize(&mut cx, ryn_ui::reader::text::TextRow::Spacing);
    let title = bounds(vcx, "reader-text-title");
    let reset = bounds(vcx, "reader-reset");
    let back = bounds(vcx, "reader-back");
    let panel = bounds(vcx, "reader-panel");
    assert!(!overlap(title, reset), "{title:?} and {reset:?}");
    assert!(!overlap(title, back), "{title:?} and {back:?}");
    assert!(is_inside(reset, panel), "{reset:?} in {panel:?}");
}

#[test]
fn the_items_of_spacing_hold_their_labels() {
    ryn_test_rules::own_process!();
    let mut cx = TestAppContext::single();
    let (_view, vcx) = customize(&mut cx, ryn_ui::reader::text::TextRow::Spacing);
    let panel = bounds(vcx, "reader-panel");
    let lines = ryn_api::LineSpacing::ALL.map(|v| v.label());
    let spacing = TextSpacing::ALL.map(|v| v.label());
    for (name, labels) in [("Line", lines), ("Letters", spacing), ("Words", spacing)] {
        for (n, label) in labels.iter().enumerate() {
            let item = bounds(vcx, leak(format!("reader-choice {name} {n}")));
            assert!(
                f(item.size.width) >= width_of(label, 13.5) + 22.,
                "{name} {n}: {item:?} holds “{label}”"
            );
            assert!(is_inside(item, panel), "{name} {n}: {item:?} in {panel:?}");
        }
    }
}

#[test]
fn the_tabs_of_the_book_page_stay_in_the_window_with_larger_text() {
    ryn_test_rules::own_process!();
    in_language("ta");
    let mut cx = TestAppContext::single();
    let mut appearance = Appearance::default();
    appearance.accessibility.larger_text = LargerText::Percent125;
    let (view, vcx) = open(&mut cx, two_books(), appearance, 1280., 800.);
    update(&view, vcx, |v, _, cx| v.select_book(BookId(1), cx));
    let mut second_row = Vec::new();
    for width in [700., 860., 1280.] {
        vcx.simulate_resize(size(px(width), px(800.)));
        settle(vcx);
        let main = bounds(vcx, "book-main");
        let mut tops = Vec::new();
        while let Some(tab) = vcx.debug_bounds(leak(format!("book-tab-{}", tops.len()))) {
            assert!(
                f(tab.right()) <= f(main.right()) + 0.5,
                "{width} px, tab {}: {tab:?} in {main:?}",
                tops.len()
            );
            tops.push(f(tab.top()));
        }
        assert!(tops.len() >= 4, "the book page shows its tabs");
        if tops.last() > tops.first() {
            second_row.push(width);
        }
    }
    assert!(
        !second_row.is_empty(),
        "the tabs need a second row at a width"
    );
}

#[test]
fn the_buttons_of_the_reader_bar_stay_clear_of_its_middle() {
    ryn_test_rules::own_process!();
    let mut cx = TestAppContext::single();
    let (view, vcx) = middlemarch_reader(&mut cx, 1000.);
    for (width, private) in [(1000., true), (1100., false), (1280., true), (1280., false)] {
        vcx.simulate_resize(size(px(width), px(800.)));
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

#[test]
fn the_title_of_a_file_shows_whole_beside_its_chip() {
    ryn_test_rules::own_process!();
    in_language("ta");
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
                f(title.size.width) >= width_of("Frankenstein", 12.5) - 0.5,
                "the title {title:?} is whole"
            );
            assert!(
                f(chip.left()) >= f(title.right()),
                "{chip:?} after {title:?}"
            );
        }
    }
}

#[test]
fn the_context_of_a_highlight_takes_the_width_of_its_card() {
    ryn_test_rules::own_process!();
    in_language("ta");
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
