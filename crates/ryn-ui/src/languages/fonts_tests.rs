use std::sync::Arc;

use gpui::{App, TestAppContext, font};
use parking_lot::Mutex;
use ryn_api::{
    AddedFont, ApiResult, DictionaryState, LanguageSetting, PartialBackend, ReaderFont, Script,
    ScriptFont, ScriptFontUse,
};
use ryn_view::languages::LanguagesState;

use super::fonts;

const DOWNLOADED: &str = "Downloaded Japanese";
const OF_THE_SYSTEM: &str = "Japanese of the system";

pub(crate) static FONTS_OF_THE_PROCESS: Mutex<()> = Mutex::new(());

struct Downloads;

impl PartialBackend for Downloads {
    fn script_font_faces(&self, _: Script) -> ApiResult<Vec<Vec<u8>>> {
        Ok(vec![crate::fonts::SCRIPT_NAMES[1].to_vec()])
    }
}

fn japanese(used: ScriptFontUse) -> LanguagesState {
    let mut state = LanguagesState::default();
    let counter = state.load();
    let font = ScriptFont {
        script: Script::Japanese,
        size: 0,
        ready: true,
        download: DictionaryState::NotDownloaded,
        used: Some(used),
        families: vec![DOWNLOADED.to_owned()],
        serif_families: Vec::new(),
    };
    state.apply_load(counter, (LanguageSetting::default(), vec![font]));
    state.set_system_fonts(vec![(Script::Japanese, Some(OF_THE_SYSTEM.to_owned()))]);
    state
}

fn system_font(family: &str) -> LanguagesState {
    let mut state = LanguagesState::default();
    state.set_system_fonts(vec![(Script::Japanese, Some(family.to_owned()))]);
    state
}

/// The text system of the tests has one id for every font, so call it only once after each change
/// of the fallbacks: a change forgets the fonts that it resolved.
fn first_fallback(family: &'static str, cx: &App) -> Option<String> {
    let text = cx.text_system();
    let resolved = text.get_font_for_id(text.resolve_font(&font(family)))?;
    assert_eq!(resolved.family, family);
    resolved.fallbacks?.fallback_list().first().cloned()
}

#[gpui::test]
fn each_font_of_the_reader_takes_the_letters_of_a_script_from_its_font(cx: &mut TestAppContext) {
    let _alone = FONTS_OF_THE_PROCESS.lock();
    for (index, reader_font) in ReaderFont::ALL.into_iter().enumerate() {
        let script_font = format!("Japanese {index}");
        let state = system_font(&script_font);
        cx.update(|cx| fonts::apply(&state, Arc::new(Downloads), cx));
        let used = cx.update(|cx| first_fallback(reader_font.family(), cx));
        assert_eq!(used, Some(script_font), "{reader_font:?}");
    }
}

#[gpui::test]
fn a_font_that_the_user_adds_later_takes_the_letters_of_a_script_from_its_font(
    cx: &mut TestAppContext,
) {
    let _alone = FONTS_OF_THE_PROCESS.lock();
    let state = system_font("Japanese before the added font");
    cx.update(|cx| fonts::apply(&state, Arc::new(Downloads), cx));
    let family = Script::Tamil.names_family();
    let added = AddedFont {
        id: 4101,
        family: family.to_owned(),
        faces: vec![crate::fonts::SCRIPT_NAMES[0].to_vec()],
    };
    let used = cx.update(|cx| {
        crate::fonts::load_added(vec![added], cx).expect("the font loads");
        first_fallback(family, cx)
    });
    crate::fonts::hide_added(4101);
    assert_eq!(used.as_deref(), Some("Japanese before the added font"));
}

#[gpui::test]
fn the_last_choice_of_a_font_wins_while_the_faces_of_the_first_choice_load(
    cx: &mut TestAppContext,
) {
    let _alone = FONTS_OF_THE_PROCESS.lock();
    let backend = Arc::new(Downloads);
    for used in [ScriptFontUse::Readwyn, ScriptFontUse::System] {
        cx.update(|cx| fonts::apply(&japanese(used), backend.clone(), cx));
    }
    cx.run_until_parked();
    let used = cx.update(|cx| first_fallback("Literata", cx));
    assert_eq!(used.as_deref(), Some(OF_THE_SYSTEM));
}
