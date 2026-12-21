//! The offer of a language on the first run (`WelcomeLanguageOffer.dc.html`). The language
//! of a process is set once, before its first text, so these tests have a binary of their
//! own.

mod common;

use common::*;
use gpui::TestAppContext;
use ryn_api::*;

/// The system is in Tamil, the computer has no Tamil font, and the library has no books:
/// the first run is in English, and the welcome page shows the offer of Tamil.
#[test]
fn the_first_run_shows_the_offer_of_the_language_of_the_system() {
    ryn_text::set_language(ryn_text::Decision {
        language: "en".to_owned(),
        wanted: "ta".to_owned(),
    });
    ryn_ui::languages::system_fonts::assume(Script::ALL.into_iter().map(|s| (s, None)).collect());
    let mut cx = TestAppContext::single();
    let mut fake = Fake::new(vec![]);
    fake.script_fonts = Script::ALL
        .into_iter()
        .map(|script| ScriptFont {
            script,
            size: 800_000,
            ready: false,
            download: DictionaryState::NotDownloaded,
            used: None,
            families: vec![],
            serif_families: vec![],
        })
        .collect();
    let (_view, vcx) = open(&mut cx, fake, Appearance::default(), 1280., 800.);
    settle(vcx);
    let welcome = vcx.debug_bounds("welcome").expect("the first run");
    let offer = vcx.debug_bounds("language-offer").expect("the offer");
    // The offer is the first part of the column of the welcome page, not the offer of an
    // earlier frame of the grid (`docs/ui/gpui.md`, "Stale debug bounds").
    assert!(
        offer.left() >= welcome.left()
            && offer.right() <= welcome.right()
            && offer.top() >= welcome.top()
            && offer.bottom() <= welcome.bottom(),
        "{offer:?} in {welcome:?}"
    );
}
