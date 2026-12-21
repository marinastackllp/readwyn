//! The offer of a voice over the pages in German: the fault W24 of the review of the
//! Windows captures (`docs/ui/text.md`, "The check of the screens in each language"). The
//! German note of the offer took three lines on Windows, where Linux had two, and the offer
//! grew up over the last line of the page. The language of a process is set once, before
//! its first text, so these tests have a binary of their own. Each test sets German at its
//! start: the call is a no-op after the first.
//!
//! The text of these tests is 0.6 em a letter.

mod common;

use common::*;
use gpui::TestAppContext;
use ryn_api::*;
use ryn_view::listen::reader::ListenOffer;

fn in_german() {
    ryn_text::set_language(ryn_text::Decision {
        language: "de".to_owned(),
        wanted: "de".to_owned(),
    });
    assert_eq!(
        ryn_text::language(),
        "de",
        "the texts of this process are German"
    );
}

/// The offer of the natural voice of English, which adds four languages: its note is the
/// longest note of an offer.
fn natural_voice() -> ListenOffer {
    ListenOffer::Download(VoicePack {
        id: "natural".into(),
        quality: VoiceQuality::Natural,
        languages: ["en", "es", "fr", "pt", "it"].map(String::from).to_vec(),
        size: 100_000_000,
        state: DictionaryState::NotDownloaded,
        kept: 0,
    })
}

/// W24. The offer of a voice never covers the text of the pages, whatever the count of
/// the lines of its note: the pages keep a room under their text as tall as the offer
/// needs. Its bottom stays over the line of the footer, and its top under the top bar
/// (`ReaderListenOffer.dc.html`).
#[test]
fn the_offer_of_a_voice_leaves_the_text_of_the_page_clear_in_german() {
    in_german();
    for (width, height) in [(1280., 800.), (1000., 800.), (840., 700.)] {
        let mut cx = TestAppContext::single();
        let chapter = chapter(PROSE, 40, vec![]);
        let book = reader_book("Middlemarch", &chapter, 3);
        let (view, vcx) = open_reader(&mut cx, middlemarch(), book, chapter, width, height);
        update_reader(&view, vcx, |r, _, cx| {
            let listen = &mut r.model.listen;
            listen.open = true;
            listen.language = "en".into();
            listen.offer = Some(natural_voice());
            cx.notify();
        });
        settle(vcx);
        let offer = bounds(vcx, "reader-player");
        let spread = bounds(vcx, "reader-spread");
        let (g, place, layout) = read_reader(&view, vcx, |r| {
            (
                r.model.pages.geometry.expect("the geometry"),
                r.model.place.spread,
                r.layout(r.model.place.spread.chapter).expect("the layout"),
            )
        });
        // The room of the text that the pages were laid out for, and the lines that they
        // draw in it.
        let text_bottom = f(spread.top()) + g.page_height - g.margin_bottom;
        assert!(
            f(offer.top()) + 0.5 >= text_bottom,
            "{width} px: the offer {offer:?} covers the text, which ends at {text_bottom}"
        );
        for page in layout.pages.iter().skip(place.page).take(g.pages) {
            let last = page
                .lines
                .iter()
                .map(|l| l.top + l.height)
                .fold(0.0_f32, f32::max);
            let line_bottom = f(spread.top()) + g.margin_top + last;
            assert!(
                f(offer.top()) + 0.5 >= line_bottom,
                "{width} px: the offer {offer:?} covers a line that ends at {line_bottom}"
            );
        }
        // The line of the footer starts 18 px under the top of the footer.
        let line_top = height - ryn_view::reader::geometry::FOOTER_HEIGHT + 18.;
        assert!(
            f(offer.bottom()) <= line_top + 0.5,
            "{width} px: the offer {offer:?} covers the line of the footer at {line_top}"
        );
        assert!(
            f(offer.top()) >= ryn_view::reader::geometry::TOOLBAR_HEIGHT,
            "{width} px: {offer:?} under the top bar"
        );
    }
}

/// W24. The room that the offer took goes back to the text when the offer closes: the
/// player bar (48 px) fits the room under the text of the design.
#[test]
fn the_pages_take_back_the_room_of_the_offer() {
    in_german();
    let mut cx = TestAppContext::single();
    let chapter = chapter(PROSE, 40, vec![]);
    let book = reader_book("Middlemarch", &chapter, 3);
    let (view, vcx) = open_reader(&mut cx, middlemarch(), book, chapter, 1280., 800.);
    let before = read_reader(&view, vcx, |r| r.model.pages.geometry.expect("geometry"));
    update_reader(&view, vcx, |r, _, cx| {
        let listen = &mut r.model.listen;
        listen.open = true;
        listen.language = "en".into();
        listen.offer = Some(natural_voice());
        cx.notify();
    });
    settle(vcx);
    update_reader(&view, vcx, |r, _, cx| {
        r.model.listen.offer = None;
        cx.notify();
    });
    settle(vcx);
    let after = read_reader(&view, vcx, |r| r.model.pages.geometry.expect("geometry"));
    assert_eq!(after, before);
}

/// The offer of a voice is as wide as its text needs, up to the room between the margins
/// of 72 px, not 760 px at most: in a window of the usual size its German note keeps few
/// enough lines for the room under the text, and the pages keep their layout when the
/// offer opens (`ReaderListenOffer.dc.html`). Only a narrow window needs the room of
/// `with_offer_room`.
#[test]
fn the_offer_of_a_voice_takes_the_width_it_needs_in_german() {
    in_german();
    let mut cx = TestAppContext::single();
    let chapter = chapter(PROSE, 40, vec![]);
    let book = reader_book("Middlemarch", &chapter, 3);
    let (view, vcx) = open_reader(&mut cx, middlemarch(), book, chapter, 1280., 800.);
    let before = read_reader(&view, vcx, |r| r.model.pages.geometry.expect("geometry"));
    update_reader(&view, vcx, |r, _, cx| {
        let listen = &mut r.model.listen;
        listen.open = true;
        listen.language = "en".into();
        listen.offer = Some(natural_voice());
        cx.notify();
    });
    settle(vcx);
    let offer = bounds(vcx, "reader-player");
    let with_offer = read_reader(&view, vcx, |r| r.model.pages.geometry.expect("geometry"));
    assert!(
        f(offer.size.width) > 760.,
        "the offer {offer:?} is wider than 760 px when its note needs it"
    );
    assert!(
        f(offer.left()) >= 72. - 0.5 && f(offer.right()) <= 1280. - 72. + 0.5,
        "the offer {offer:?} stays between the margins of 72 px"
    );
    assert_eq!(with_offer, before, "the pages keep their layout");
}
