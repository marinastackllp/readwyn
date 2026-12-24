mod common;

use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use common::*;
use gpui::accesskit::Role;
use gpui::{SharedString, TestAppContext, TextRun, VisualTestContext, font, px, rgb, size};
use ryn_api::*;
use ryn_ui::languages::fonts;
use ryn_ui::reader::shapes::Shapes;
use ryn_ui::settings::SettingsWindow;
use ryn_view::languages::LanguagesState;
use ryn_view::settings::state::Tab;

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
    let _turn = in_english_for_tamil();
    let mut cx = TestAppContext::single();
    let mut fake = Fake::new(vec![]);
    fake.script_fonts = script_fonts(false);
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
    let _turn = in_english_for_tamil();
    let mut cx = TestAppContext::single();
    let mut fake = victorian_shelf();
    fake.script_fonts = script_fonts(true);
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
