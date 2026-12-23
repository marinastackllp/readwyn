//! The offer of a language on the first run (`WelcomeLanguageOffer.dc.html`), and its
//! restart while an import from calibre runs. The language of a process is set once, before
//! its first text, so these tests have a binary of their own.

mod common;

use common::*;
use gpui::TestAppContext;
use ryn_api::*;

/// The process is in English, because the computer has no font for the language of the
/// system, Tamil.
fn in_english_for_tamil() {
    ryn_text::set_language(ryn_text::Decision {
        language: "en".to_owned(),
        wanted: "ta".to_owned(),
    });
    ryn_ui::languages::system_fonts::assume(Script::ALL.into_iter().map(|s| (s, None)).collect());
}

/// The Readwyn font of each script: downloaded, or not.
fn script_fonts(ready: bool) -> Vec<ScriptFont> {
    Script::ALL
        .into_iter()
        .map(|script| ScriptFont {
            script,
            size: 800_000,
            ready,
            download: DictionaryState::NotDownloaded,
            used: None,
            families: vec![],
            serif_families: vec![],
        })
        .collect()
}

/// The system is in Tamil, the computer has no Tamil font, and the library has no books:
/// the first run is in English, and the welcome page shows the offer of Tamil.
#[test]
fn the_first_run_shows_the_offer_of_the_language_of_the_system() {
    in_english_for_tamil();
    let mut cx = TestAppContext::single();
    let mut fake = Fake::new(vec![]);
    fake.script_fonts = script_fonts(false);
    let (_view, vcx) = open(&mut cx, fake, Appearance::default(), 1280., 800.);
    settle(vcx);
    let welcome = vcx.debug_bounds("welcome").expect("the first run");
    let offer = vcx.debug_bounds("language-offer").expect("the offer");
    // The offer is the first part of the column of the welcome page, not the offer of an
    // earlier frame of the grid (`docs/information/interface.md`, "Write a layout test").
    assert!(
        offer.left() >= welcome.left()
            && offer.right() <= welcome.right()
            && offer.top() >= welcome.top()
            && offer.bottom() <= welcome.bottom(),
        "{offer:?} in {welcome:?}"
    );
}

/// "Restart in Tamil" of the offer while an import from calibre runs in the app: the app
/// ended at once, and the next start removed the new library. Now it asks first, as "Restart
/// now" of Settings does (`checks/restart_while_importing.rs`).
#[test]
fn the_restart_of_the_offer_asks_first_while_an_import_runs() {
    in_english_for_tamil();
    let mut cx = TestAppContext::single();
    let mut fake = victorian_shelf();
    fake.script_fonts = script_fonts(true);
    let jobs = fake.jobs.clone();
    let (view, vcx) = open_with(&mut cx, fake);
    // The question waits for the jobs: the wait takes each task that waits already.
    vcx.executor().set_block_on_ticks(1000..=1000);
    let restarts = count_restarts(vcx);
    let job = Job {
        id: JobId(1),
        kind: JobKind::Import,
        library: view.read_with(vcx, |v, _| v.state.library.libraries[0].id.clone()),
        state: JobState::Running,
        done: 412,
        total: 1206,
        percent: 34,
        current: None,
        step: None,
        seconds_left: None,
        message: None,
        warnings: vec![],
        problem_books: 0,
        device: None,
    };
    *jobs.lock().unwrap() = vec![job.clone()];
    update(&view, vcx, |v, _, cx| {
        v.state.library.extras.jobs = vec![job];
        cx.notify();
    });
    let restart = view.read_with(vcx, |v, _| {
        let offer = v.state.languages.offer("en", "ta").expect("the offer");
        offer.main.expect("the font is ready")
    });
    press_button(vcx, restart);
    let count = || restarts.lock().unwrap().len();
    assert_eq!(count(), 0, "the app ended in the middle of the import");
    let asked = view.read_with(vcx, |v, _| v.state.quit.asked.clone());
    assert_eq!(asked, [JobId(1)], "the restart did not ask");
    click_on(vcx, "quit-alert-quit");
    assert_eq!(count(), 1, "the app did not start again");
}
