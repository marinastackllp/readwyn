use std::borrow::Cow;
use std::sync::Arc;
use std::time::Duration;

use gpui::{App, FontFallbacks, SharedString};
use parking_lot::Mutex;
use ryn_api::{ApiResult, Backend, LanguageSetting, ReaderFont, Script, ScriptFont};
use ryn_view::asks::Asks;
use ryn_view::languages::{FontInUse, LanguagesState};

pub fn names_family(script: Script) -> &'static str {
    // Not UI text: the names of font families.
    match script {
        Script::Tamil => "Readwyn Names Tamil",
        Script::Japanese => "Readwyn Names Japanese",
        Script::SimplifiedChinese => "Readwyn Names Simplified Chinese",
        Script::TraditionalChinese => "Readwyn Names Traditional Chinese",
        Script::Korean => "Readwyn Names Korean",
    }
}

const SERIF: [&str; 3] = [
    "Literata",         // Not UI text: a font family.
    "Literata 14",      // Not UI text: a font family.
    "Literata Display", // Not UI text: a font family.
];

struct Applied {
    asked: Asks,
    loaded: Vec<(Script, Vec<Arc<Vec<u8>>>)>,
    fallbacks: Option<(Vec<String>, Vec<String>)>,
    families: Vec<(SharedString, FontFallbacks)>,
}

static GENERATION: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);

pub fn generation() -> u64 {
    GENERATION.load(std::sync::atomic::Ordering::SeqCst)
}

pub(crate) fn faces_changed(cx: &mut App) {
    GENERATION.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
    cx.refresh_windows();
}

impl Applied {
    fn has(&self, script: Script) -> bool {
        self.loaded.iter().any(|(loaded, _)| *loaded == script)
    }
}

static APPLIED: Mutex<Applied> = Mutex::new(Applied {
    asked: Asks::new(),
    loaded: Vec::new(),
    fallbacks: None,
    families: Vec::new(),
});

pub const POLL: Duration = Duration::from_secs(1);

pub struct Loaded {
    languages: (LanguageSetting, Vec<ScriptFont>),
    system: Vec<(Script, Option<String>)>,
}

pub fn load(backend: &dyn Backend) -> ApiResult<Loaded> {
    Ok(Loaded {
        languages: ryn_view::languages::actions::load(backend)?,
        system: super::system_fonts::system_fonts()
            .iter()
            .map(|(script, family)| (*script, family.map(str::to_owned)))
            .collect(),
    })
}

pub fn apply_load(
    state: &mut LanguagesState,
    counter: u64,
    loaded: Loaded,
    backend: Arc<dyn Backend>,
    cx: &mut App,
) {
    if !state.loads_asked.is_latest(counter) {
        return;
    }
    state.set_system_fonts(loaded.system);
    state.apply_load(counter, loaded.languages);
    apply(state, backend, cx);
}

pub fn apply(state: &LanguagesState, backend: Arc<dyn Backend>, cx: &mut App) {
    let (asked, wanted) = {
        let mut applied = APPLIED.lock();
        let wanted: Vec<Script> = Script::ALL
            .into_iter()
            .filter(|s| state.font_in_use(*s) == FontInUse::Readwyn && !applied.has(*s))
            .collect();
        (applied.asked.ask(), wanted)
    };
    let state = state.clone();
    if wanted.is_empty() {
        set_fallbacks(&state, cx);
        return;
    }
    cx.spawn(async move |cx| {
        let faces = cx
            .background_executor()
            .spawn(async move {
                wanted
                    .into_iter()
                    .map(|script| {
                        (
                            script,
                            ryn_view::languages::actions::faces(&*backend, script),
                        )
                    })
                    .collect::<Vec<_>>()
            })
            .await;
        let _ = cx.update(|cx| {
            for (script, faces) in faces {
                let Ok(faces) = faces else { continue };
                if faces.is_empty() || APPLIED.lock().has(script) {
                    continue;
                }
                let faces: Vec<Arc<Vec<u8>>> = faces.into_iter().map(Arc::new).collect();
                // The fallbacks of macOS are cascade lists of Core Text, which find a face by its
                // family only if the process registered it.
                #[cfg(target_os = "macos")]
                for face in &faces {
                    crate::fonts::register_face_with_core_text(face.clone());
                }
                let copies = faces.iter().map(|face| Cow::Owned(face.to_vec()));
                if cx.text_system().add_fonts(copies.collect()).is_ok() {
                    APPLIED.lock().loaded.push((script, faces));
                }
            }
            let latest = APPLIED.lock().asked.is_latest(asked);
            if latest {
                set_fallbacks(&state, cx);
            }
        });
    })
    .detach();
}

pub fn script_faces() -> Vec<Arc<Vec<u8>>> {
    let applied = APPLIED.lock();
    let faces = applied.loaded.iter().flat_map(|(_, faces)| faces);
    faces.cloned().collect()
}

fn common_of(sans: &[String], serif: &[String]) -> Vec<String> {
    let mut common = sans.to_vec();
    common.extend(serif.iter().filter(|f| !sans.contains(f)).cloned());
    common
}

#[cfg(not(target_os = "macos"))]
pub fn common_fallbacks() -> Option<(Vec<String>, &'static str)> {
    let applied = APPLIED.lock();
    let (sans, serif) = applied.fallbacks.as_ref()?;
    Some((common_of(sans, serif), locale_of(ryn_text::language())))
}

/// The locale from which cosmic-text takes its own fallbacks of the Han characters (Linux).
fn locale_of(language: &str) -> &str {
    match language {
        // Not UI text: language tags.
        "zh-Hant" => "zh-TW",
        "zh-Hans" => "zh-CN",
        other => other,
    }
}

fn set_fallbacks(state: &LanguagesState, cx: &mut App) {
    let language = ryn_text::language();
    let sans = state.fallbacks(language, false, names_family);
    let serif = state.fallbacks(language, true, names_family);
    if set_family_fallbacks(sans, serif, cx) {
        crate::shared::publish(crate::shared::Change::Languages, cx);
    }
}

pub fn add_reader_fonts(cx: &mut App) {
    let lists = APPLIED.lock().fallbacks.clone();
    if let Some((sans, serif)) = lists {
        set_family_fallbacks(sans, serif, cx);
    }
}

fn family_fallbacks(sans: &[String], serif: &[String]) -> Vec<(SharedString, FontFallbacks)> {
    let sans = FontFallbacks::from_fonts(sans.to_vec());
    let serif = FontFallbacks::from_fonts(serif.to_vec());
    let of_the_reader = ReaderFont::ALL.map(crate::fonts::family_of);
    let known = crate::fonts::FAMILIES.into_iter().chain(of_the_reader);
    let known = known.map(|family| {
        let list = if SERIF.contains(&family) {
            &serif
        } else {
            &sans
        };
        (family.into(), list.clone())
    });
    let added = crate::fonts::added().into_iter();
    let added = added.map(|font| (crate::fonts::family_of(font).into(), serif.clone()));
    known.chain(added).collect()
}

fn set_family_fallbacks(sans: Vec<String>, serif: Vec<String>, cx: &mut App) -> bool {
    let families = family_fallbacks(&sans, &serif);
    let mut applied = APPLIED.lock();
    if applied.families == families {
        return false;
    }
    // On Linux, cosmic-text has one list for every font: the faces of the UI first.
    let common = common_of(&sans, &serif);
    cx.text_system().set_family_fallbacks(
        families.iter().cloned(),
        &common,
        locale_of(ryn_text::language()),
    );
    applied.fallbacks = Some((sans, serif));
    applied.families = families;
    drop(applied);
    faces_changed(cx);
    true
}
