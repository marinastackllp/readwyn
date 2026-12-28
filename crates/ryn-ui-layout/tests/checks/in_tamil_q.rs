use crate::common::*;
use gpui::{Bounds, Pixels, TestAppContext, VisualTestContext};
use ryn_api::*;
use ryn_view::state::{BookTab, Screen};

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
) -> (gpui::Entity<ryn_ui::LibraryWindow>, &mut VisualTestContext) {
    tamil();
    let chapter = chapter(PROSE, 40, vec![]);
    let book = reader_book("Middlemarch", &chapter, 3);
    let fake = Fake::new(vec![detail(row(1, "Middlemarch", &["George Eliot"]))]);
    open_reader(cx, fake, book, chapter, 1280., 800.)
}

fn inside(inner: Bounds<Pixels>, outer: Bounds<Pixels>) -> bool {
    f(inner.left()) + 0.5 >= f(outer.left())
        && f(inner.right()) <= f(outer.right()) + 0.5
        && f(inner.top()) + 0.5 >= f(outer.top())
        && f(inner.bottom()) <= f(outer.bottom()) + 0.5
}

#[test]
fn the_offer_of_a_voice_leaves_the_line_of_the_footer_clear() {
    ryn_test_rules::own_process!();
    use ryn_view::listen::reader::ListenOffer;
    let mut cx = TestAppContext::single();
    let (view, vcx) = middlemarch_reader(&mut cx);
    update_reader(&view, vcx, |r, _, cx| {
        let listen = &mut r.model.listen;
        listen.open = true;
        listen.language = "en".into();
        listen.offer = Some(ListenOffer::Download(VoicePack {
            id: "natural".into(),
            quality: VoiceQuality::Natural,
            languages: ["en", "es", "fr", "pt", "it"].map(String::from).to_vec(),
            size: 100_000_000,
            state: DictionaryState::NotDownloaded,
            kept: 0,
        }));
        cx.notify();
    });
    settle(vcx);
    let offer = bounds(vcx, "reader-player");
    let line_top = 800. - ryn_view::reader::geometry::FOOTER_HEIGHT + 18.;
    assert!(
        f(offer.bottom()) <= line_top + 0.5,
        "the offer {offer:?} covers the line of the footer, which starts at {line_top}"
    );
    assert!(
        f(offer.top()) >= ryn_view::reader::geometry::TOOLBAR_HEIGHT,
        "{offer:?} under the top bar"
    );
}

#[test]
fn the_line_of_a_missing_font_keeps_the_padding_of_its_tile() {
    ryn_test_rules::own_process!();
    let mut cx = TestAppContext::single();
    let (view, vcx) = middlemarch_reader(&mut cx);
    update_reader(&view, vcx, |r, _, cx| {
        r.toggle_panel(ryn_ui::reader::ReaderPanel::Settings, cx);
        r.open_customize(Some(ryn_ui::reader::text::TextRow::Font), cx);
    });
    settle(vcx);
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
        assert!(
            f(line.top()) + 0.5 >= f(tile.top()) + 5.,
            "font {n}: {line:?} keeps the padding of {tile:?}"
        );
        assert!(
            f(line.bottom()) + 2. + 16. + 5. <= f(tile.bottom()) + 0.5,
            "font {n}: the name under {line:?} keeps the padding of {tile:?}"
        );
    }
    assert!(missing > 0, "a font is missing on the computer of the test");
}

#[test]
fn the_export_menu_holds_each_file_name_on_one_line() {
    ryn_test_rules::own_process!();
    tamil();
    let mut cx = TestAppContext::single();
    let (view, vcx) = open(
        &mut cx,
        annotated_middlemarch(two_highlights()),
        Appearance::default(),
        1280.,
        800.,
    );
    update(&view, vcx, |v, _, cx| v.select_book(BookId(1), cx));
    update(&view, vcx, |v, window, cx| {
        v.set_book_tab(BookTab::Highlights, window, cx)
    });
    settle(vcx);
    update(&view, vcx, |v, _, cx| {
        v.toggle_menu(ryn_ui::window::Menu::NotebookExport, cx)
    });
    settle(vcx);
    let menu = bounds(vcx, "highlights-export-menu");
    let detail = detail(row(1, "Middlemarch", &["George Eliot"]));
    for format in ExportFormat::ALL {
        let name = ryn_view::book::highlights::export_file_name(&detail, format);
        let line = drawn(&name, 12.);
        assert!(line <= ryn_ui::ui::SECOND_LINE_MAX, "{line}");
        assert!(
            f(menu.size.width) >= 5. + 10. + 16. + 10. + line + 10. + 5. - 0.5,
            "{menu:?} is narrower than “{name}” ({line} px)"
        );
    }
}

fn drawn(text: &str, size: f32) -> f32 {
    text.chars().count() as f32 * 0.6 * size
}

#[test]
fn the_line_of_the_streak_keeps_its_dot_after_a_word() {
    ryn_test_rules::own_process!();
    tamil();
    let mut cx = TestAppContext::single();
    let mut fake = stats_fake();
    let mut stats = october();
    stats.longest_streak = Some(Streak {
        days: 23,
        first: Day::new(2026, 10, 3),
        last: Day::new(2026, 10, 25),
    });
    fake.stats = Some(stats);
    let (view, vcx) = open(&mut cx, fake, Appearance::default(), 1280., 800.);
    vcx.update(|window, _| window.set_a11y_forced(true));
    update(&view, vcx, |v, _, cx| v.go(Screen::Stats, cx));
    settle(vcx);
    let nodes = tree(vcx);
    let lines: Vec<String> = read_texts(&nodes, "·")
        .into_iter()
        .filter(|line| line.contains("23"))
        .collect();
    assert!(!lines.is_empty(), "the line of the streak shows");
    for line in lines {
        assert!(!line.contains(" ·"), "“{line}” can start a line with “·”");
    }
}

#[test]
fn english_has_a_name_of_its_own_in_the_chips_of_the_languages() {
    ryn_test_rules::own_process!();
    tamil();
    for code in ["eng", "en"] {
        assert_eq!(ryn_view::format::own_language_name(code), "English");
    }
    assert_eq!(ryn_view::format::own_language_name("fra"), "Français");
    assert_eq!(
        ryn_view::state::language_spoken("eng"),
        ryn_text::text!(
            "library-filter-language-spoken",
            name = ryn_api::language_name("eng"),
            own = "English"
        )
    );
}
