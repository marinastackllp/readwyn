use crate::common::*;
use gpui::{TestAppContext, px, size};
use ryn_api::*;
use ryn_view::listen::reader::ListenOffer;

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

#[test]
fn the_offer_of_a_voice_leaves_the_text_of_the_page_clear_in_german() {
    ryn_test_rules::own_process!();
    in_language("de");
    let mut cx = TestAppContext::single();
    let chapter = chapter(PROSE, 40, vec![]);
    let book = reader_book("Middlemarch", &chapter, 3);
    let (view, vcx) = open_reader(&mut cx, middlemarch(), book, chapter, 1280., 800.);
    update_reader(&view, vcx, |r, _, cx| {
        let listen = &mut r.model.listen;
        listen.open = true;
        listen.language = "en".into();
        listen.offer = Some(natural_voice());
        cx.notify();
    });
    for (width, height) in [(840., 700.), (1000., 800.), (1280., 800.)] {
        vcx.simulate_resize(size(px(width), px(height)));
        settle(vcx);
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

#[test]
fn the_offer_of_a_voice_takes_the_width_it_needs_in_german() {
    ryn_test_rules::own_process!();
    in_language("de");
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

#[test]
fn the_pages_take_back_the_room_of_the_offer() {
    ryn_test_rules::own_process!();
    in_language("de");
    let mut cx = TestAppContext::single();
    let chapter = chapter(PROSE, 40, vec![]);
    let book = reader_book("Middlemarch", &chapter, 3);
    let (view, vcx) = open_reader(&mut cx, middlemarch(), book, chapter, 840., 700.);
    let geometry =
        |vcx: &mut _| read_reader(&view, vcx, |r| r.model.pages.geometry.expect("geometry"));
    let before = geometry(vcx);
    let offer = |vcx: &mut _, offer| {
        update_reader(&view, vcx, |r, _, cx| {
            let listen = &mut r.model.listen;
            listen.open = true;
            listen.language = "en".into();
            listen.offer = offer;
            cx.notify();
        });
        settle(vcx);
    };
    offer(vcx, Some(natural_voice()));
    let with_offer = geometry(vcx);
    assert!(
        with_offer.margin_bottom > before.margin_bottom,
        "the pages give room to the offer: {with_offer:?}"
    );
    offer(vcx, None);
    assert_eq!(geometry(vcx), before);
}
