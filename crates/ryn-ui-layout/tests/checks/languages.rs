use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use crate::common::*;
use gpui::accesskit::Role;
use gpui::{SharedString, TestAppContext, TextRun, VisualTestContext, font, px, rgb, size};
use ryn_api::*;
use ryn_ui::languages::fonts;
use ryn_ui::reader::shapes::Shapes;
use ryn_ui::settings::SettingsWindow;
use ryn_view::languages::{FontInUse, LanguagesState, OfferStep};
use ryn_view::settings::state::Tab;

type Shared = Arc<Mutex<Vec<ScriptFont>>>;

/// The tests of this binary share the fonts of the scripts of the process.
static TURN: Mutex<()> = Mutex::new(());

fn turn() -> MutexGuard<'static, ()> {
    TURN.lock().unwrap_or_else(PoisonError::into_inner)
}

fn in_english_for_tamil() -> MutexGuard<'static, ()> {
    let turn = turn();
    ryn_text::set_language(ryn_text::Decision {
        language: "en".to_owned(),
        wanted: "ta".to_owned(),
    });
    let font = |script| (script == Script::Korean).then_some("Noto Sans CJK KR");
    ryn_ui::languages::system_fonts::assume(
        Script::ALL.into_iter().map(|s| (s, font(s))).collect(),
    );
    turn
}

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

#[test]
fn the_first_run_shows_the_offer_of_the_language_of_the_system() {
    ryn_test_rules::own_process!();
    let _turn = in_english_for_tamil();
    let mut cx = TestAppContext::single();
    let fake = Fake::new(vec![]);
    *fake.script_fonts.lock().unwrap() = script_fonts(false);
    let (_view, vcx) = open(&mut cx, fake, Appearance::default(), 1280., 800.);
    settle(vcx);
    let welcome = vcx.debug_bounds("welcome").expect("the first run");
    let offer = vcx.debug_bounds("language-offer").expect("the offer");
    assert!(
        offer.left() >= welcome.left()
            && offer.right() <= welcome.right()
            && offer.top() >= welcome.top()
            && offer.bottom() <= welcome.bottom(),
        "{offer:?} in {welcome:?}"
    );
}

#[test]
fn the_restart_of_the_offer_asks_first_while_an_import_runs() {
    ryn_test_rules::own_process!();
    let _turn = in_english_for_tamil();
    let mut cx = TestAppContext::single();
    let fake = victorian_shelf();
    *fake.script_fonts.lock().unwrap() = script_fonts(true);
    let jobs = fake.jobs.clone();
    let (view, vcx) = open_with(&mut cx, fake);
    // The question waits for the jobs: the ticks let the wait take each task that waits already.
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

#[derive(Default)]
struct KoreanFont {
    used: Mutex<Option<ScriptFontUse>>,
}

impl PartialBackend for KoreanFont {
    fn libraries(&self) -> ApiResult<Vec<LibraryInfo>> {
        Ok(vec![library("home", "Home")])
    }
    fn script_fonts(&self) -> ApiResult<Vec<ScriptFont>> {
        let mut fonts = script_fonts(true);
        for font in &mut fonts {
            font.used = (*self.used.lock().unwrap()).filter(|_| font.script == Script::Korean);
        }
        Ok(fonts)
    }
    fn set_script_font_use(&self, script: Script, used: ScriptFontUse) -> ApiResult<()> {
        assert_eq!(script, Script::Korean);
        *self.used.lock().unwrap() = Some(used);
        Ok(())
    }
}

#[test]
fn the_arrow_keys_choose_the_font_of_a_script() {
    ryn_test_rules::own_process!();
    let _turn = in_english_for_tamil();
    let mut cx = TestAppContext::single();
    cx.update(|cx| {
        ryn_ui::install(cx);
        ryn_ui::theme::apply(Appearance::default(), cx);
    });
    let backend = Arc::new(KoreanFont::default());
    let shared = backend.clone();
    let (_view, vcx) = cx
        .add_window_view(move |window, cx| SettingsWindow::new(shared, Tab::Language, window, cx));
    vcx.simulate_resize(size(px(880.), px(1400.)));
    vcx.update(|window, _| window.set_a11y_forced(true));
    settle(vcx);
    assert!(tab_to_role_named(vcx, Role::RadioButton, "Readwyn font"));
    for (key, used, name) in [
        ("right", ScriptFontUse::System, "System font"),
        ("left", ScriptFontUse::Readwyn, "Readwyn font"),
        ("down", ScriptFontUse::System, "System font"),
    ] {
        press(vcx, key);
        assert_eq!(*backend.used.lock().unwrap(), Some(used), "{key}");
        let now = Some((Role::RadioButton, name.to_owned()));
        assert_eq!(focused(vcx), now, "{key}");
    }
}

fn shape(shapes: &mut Shapes, text: &str, vcx: &mut VisualTestContext) {
    let text = SharedString::from(text.to_owned());
    let run = TextRun {
        len: text.len(),
        font: font("Literata"),
        color: rgb(0x222222).into(),
        background_color: None,
        underline: None,
        strikethrough: None,
    };
    vcx.update(|window, _| shapes.shape(text, px(19.), run, window));
}

#[test]
fn a_new_font_of_a_script_ends_the_shapes_of_the_fonts_before_it() {
    ryn_test_rules::own_process!();
    let _turn = turn();
    let mut cx = TestAppContext::single();
    let vcx = cx.add_empty_window();
    let mut shapes = Shapes::default();
    shape(&mut shapes, "日", vcx);
    assert_eq!(shapes.len(), 1);
    let mut languages = LanguagesState::default();
    languages.set_system_fonts(vec![(Script::Japanese, Some("IPAexGothic".into()))]);
    vcx.update(|_, cx| fonts::apply(&languages, Arc::new(Fake::new(vec![])), cx));
    shape(&mut shapes, "本", vcx);
    assert_eq!(
        shapes.len(),
        1,
        "a shape with the old fonts is still in use"
    );
}

fn offers_the_japanese_font(vcx: &mut VisualTestContext) -> bool {
    let nodes = tree(vcx);
    starting(&nodes, Role::Dialog, "This book is in Japanese.").is_some()
}

fn download_in_another_window(fonts_of_the_computer: Shared, vcx: &mut VisualTestContext) {
    let mut ready = script_fonts(true);
    for font in &mut ready {
        font.families = vec![format!("Downloaded {:?}", font.script)];
    }
    *fonts_of_the_computer.lock().unwrap() = ready;
    let mut other = Fake::new(vec![]);
    other.script_fonts = fonts_of_the_computer;
    let mut languages = LanguagesState::default();
    let counter = languages.load();
    let loaded = fonts::load(&other).expect("the fonts");
    vcx.update(|_, cx| fonts::apply_load(&mut languages, counter, loaded, Arc::new(other), cx));
    settle(vcx);
}

#[test]
fn the_offer_of_the_reader_goes_when_the_font_comes_from_another_window() {
    ryn_test_rules::own_process!();
    let _turn = in_english_for_tamil();
    let mut cx = TestAppContext::single();
    let chapter = chapter("吾輩は猫である。", 4, vec![]);
    let mut book = reader_book("吾輩は猫である", &chapter, 0);
    book.language = Some("ja".into());
    let fake = middlemarch();
    let shared = fake.script_fonts.clone();
    *shared.lock().unwrap() = script_fonts(false);
    let (_view, vcx) = open_reader(&mut cx, fake, book, chapter, 1280., 800.);
    vcx.update(|window, _| window.set_a11y_forced(true));
    settle(vcx);
    assert!(offers_the_japanese_font(vcx), "the font is missing");
    download_in_another_window(shared, vcx);
    assert!(!offers_the_japanese_font(vcx), "the font is there");
}

#[test]
fn the_offer_of_the_reader_says_why_the_download_failed() {
    ryn_test_rules::own_process!();
    let _turn = in_english_for_tamil();
    let mut cx = TestAppContext::single();
    let chapter = chapter("吾輩は猫である。", 4, vec![]);
    let mut book = reader_book("吾輩は猫である", &chapter, 0);
    book.language = Some("ja".into());
    let fake = middlemarch();
    let shared = fake.script_fonts.clone();
    *shared.lock().unwrap() = script_fonts(false);
    let (_view, vcx) = open_reader(&mut cx, fake, book, chapter, 1280., 800.);
    vcx.update(|window, _| window.set_a11y_forced(true));
    settle(vcx);
    let reason = "The download stopped: this computer could not reach the server.";
    for font in shared.lock().unwrap().iter_mut() {
        font.download = DictionaryState::Failed {
            message: reason.to_owned(),
        };
    }
    press_button(vcx, "Download");
    settle(vcx);
    let nodes = tree(vcx);
    let offer = starting(&nodes, Role::Dialog, "This book is in Japanese.").expect("the offer");
    let label = offer.label().unwrap_or_default();
    assert!(label.ends_with(reason), "{label}");
    assert!(vcx.debug_bounds("reader-script-offer-failed").is_some());
    *shared.lock().unwrap() = script_fonts(true);
    press_button(vcx, "Retry");
    settle(vcx);
    assert!(!offers_the_japanese_font(vcx), "the font is there");
}

#[test]
fn the_offer_of_the_library_is_ready_when_the_font_comes_from_another_window() {
    ryn_test_rules::own_process!();
    let _turn = in_english_for_tamil();
    let mut cx = TestAppContext::single();
    let fake = victorian_shelf();
    let shared = fake.script_fonts.clone();
    *shared.lock().unwrap() = script_fonts(false);
    let (view, vcx) = open_with(&mut cx, fake);
    let step = |vcx: &mut VisualTestContext| {
        let offer = view.read_with(vcx, |v, _| v.state.languages.offer("en", "ta"));
        offer.expect("the offer").step
    };
    assert_eq!(step(vcx), OfferStep::Offer);
    download_in_another_window(shared, vcx);
    assert_eq!(step(vcx), OfferStep::Ready);
}

#[test]
fn settings_shows_a_font_that_comes_from_another_window() {
    ryn_test_rules::own_process!();
    let _turn = in_english_for_tamil();
    let mut cx = TestAppContext::single();
    let fake = Fake::new(vec![]);
    let shared = fake.script_fonts.clone();
    *shared.lock().unwrap() = script_fonts(false);
    let (view, vcx) = open_settings(&mut cx, fake, Tab::Language);
    let ready = |vcx: &mut VisualTestContext| {
        view.read_with(vcx, |v, _| {
            v.state.languages.font_in_use(Script::Japanese) == FontInUse::Readwyn
        })
    };
    assert!(!ready(vcx));
    download_in_another_window(shared, vcx);
    assert!(ready(vcx));
}

#[test]
fn a_reply_that_a_newer_question_made_old_changes_no_fonts() {
    ryn_test_rules::own_process!();
    let _turn = in_english_for_tamil();
    let mut cx = TestAppContext::single();
    let vcx = cx.add_empty_window();
    let mut languages = LanguagesState::default();
    languages.set_system_fonts(vec![(Script::Japanese, Some("TakaoPGothic".into()))]);
    let backend = Arc::new(Fake::new(vec![]));
    let old = languages.load();
    let loaded = fonts::load(backend.as_ref()).expect("the fonts");
    languages.load();
    let before = fonts::generation();
    vcx.update(|_, cx| fonts::apply_load(&mut languages, old, loaded, backend, cx));
    assert_eq!(fonts::generation(), before);
}

#[test]
fn space_presses_not_now_in_the_offer_of_the_reader_and_keeps_the_page() {
    ryn_test_rules::own_process!();
    let _turn = in_english_for_tamil();
    let mut cx = TestAppContext::single();
    let chapter = chapter(PROSE, 40, vec![]);
    let mut book = reader_book("Middlemarch", &chapter, 1);
    book.language = Some("ja".into());
    let mut fake = middlemarch();
    *fake.script_fonts.lock().unwrap() = script_fonts(false);
    fake.reader_settings.page_turn = PageTurn::None;
    let (view, vcx) = open_reader(&mut cx, fake, book, chapter, 1280., 800.);
    vcx.update(|window, _| window.set_a11y_forced(true));
    lay_out(&view, vcx);
    assert!(find_node(vcx, Role::Dialog, "This book is in Japanese").is_some());
    let spread = read_reader(&view, vcx, |r| r.model.place.spread);
    assert!(tab_to_node(vcx, (Role::Button, "Not now"), 60));
    press(vcx, "space");
    assert_eq!(read_reader(&view, vcx, |r| r.model.place.spread), spread);
    assert!(find_node(vcx, Role::Dialog, "This book is in Japanese").is_none());
}

struct TamilFont {
    chosen: Mutex<Option<String>>,
    ready: Mutex<bool>,
}

impl PartialBackend for TamilFont {
    fn libraries(&self) -> ApiResult<Vec<LibraryInfo>> {
        Ok(vec![library("home", "Home")])
    }
    fn services(&self) -> ApiResult<Vec<ServiceInfo>> {
        Ok(Vec::new())
    }
    fn device_options(&self) -> ApiResult<DeviceOptions> {
        Ok(DeviceOptions::default())
    }
    fn language_setting(&self) -> ApiResult<LanguageSetting> {
        Ok(LanguageSetting {
            chosen: self.chosen.lock().unwrap().clone(),
            system: vec!["ta-IN".to_owned()],
            offers_closed: vec![],
        })
    }
    fn set_language(&self, language: Option<&str>) -> ApiResult<()> {
        *self.chosen.lock().unwrap() = language.map(str::to_owned);
        Ok(())
    }
    fn script_fonts(&self) -> ApiResult<Vec<ScriptFont>> {
        let mut fonts = script_fonts(false);
        for font in fonts.iter_mut().filter(|f| f.script == Script::Tamil) {
            font.ready = *self.ready.lock().unwrap();
            font.families = vec!["Noto Sans Tamil".to_owned()];
        }
        Ok(fonts)
    }
    fn remove_script_font(&self, _: Script) -> ApiResult<()> {
        *self.ready.lock().unwrap() = false;
        Ok(())
    }
}

fn choose(vcx: &mut VisualTestContext, language: &str) {
    let nodes = tree(vcx);
    let (id, _) = find_with_id(&nodes, Role::RadioButton, language).expect("the language");
    a11y_press(vcx, id);
    settle(vcx);
}

#[test]
fn the_offer_of_the_library_follows_the_language_and_the_font_of_settings() {
    ryn_test_rules::own_process!();
    let _turn = in_english_for_tamil();
    let mut cx = TestAppContext::single();
    ryn_ui::library3d::draw_no_scene();
    cx.update(|cx| {
        ryn_ui::install(cx);
        ryn_ui::theme::apply(Appearance::default(), cx);
    });
    let backend = Arc::new(TamilFont {
        chosen: Mutex::new(None),
        ready: Mutex::new(true),
    });
    let shared = backend.clone();
    let library = cx.add_window(move |window, cx| ryn_ui::LibraryWindow::new(shared, window, cx));
    let (_settings, vcx) = cx
        .add_window_view(move |window, cx| SettingsWindow::new(backend, Tab::Language, window, cx));
    vcx.simulate_resize(size(px(880.), px(1400.)));
    vcx.update(|window, _| window.set_a11y_forced(true));
    settle(vcx);
    let offer = |vcx: &mut VisualTestContext| {
        let offer = library.read_with(vcx, |v, _| v.state.languages.offer("en", "ta"));
        offer.expect("the library").map(|offer| offer.step)
    };
    assert_eq!(offer(vcx), Some(OfferStep::Ready));
    choose(vcx, "English");
    assert_eq!(offer(vcx), None, "the user chose a language");
    choose(vcx, "Same as the");
    assert_eq!(offer(vcx), Some(OfferStep::Ready));
    press_button(vcx, "Remove");
    settle(vcx);
    assert_eq!(offer(vcx), Some(OfferStep::Offer), "the font is gone");
}
