//! The fonts of the scripts in the text system (`docs/ui/components.md`, "The fonts of the
//! scripts"). The faces of the UI have Latin letters only. A letter of another script
//! draws with the fallbacks of its family: the font of the script that the app uses
//! (`ryn_view::languages::LanguagesState::font_in_use`), the script of the language of the
//! app first, and last the small fonts of the names of the languages, which the app embeds.
//!
//! A change applies at once: the Readwyn faces load into the text system, and the new
//! fallbacks make each text lay out again. The text system cannot unload a font, so a
//! removed font only stops being a fallback.
//!
//! On Linux, cosmic-text takes one list of fallbacks for every font, when its font system is
//! made. A new list makes the font system again (`vendor/gpui/READWYN.md`), so a change of
//! the fonts costs one load of the families of the app again.

use std::borrow::Cow;
use std::sync::Arc;
use std::time::Duration;

use gpui::{App, FontFallbacks, SharedString};
use parking_lot::Mutex;
use ryn_api::{ApiResult, Backend, LanguageSetting, Script, ScriptFont};
use ryn_view::languages::{FontInUse, LanguagesState};

/// The family of the small font of the names of the languages of `script`.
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

/// The families of the serif text of the design. The other families of the app take the
/// fallbacks of the UI.
const SERIF: [&str; 3] = [
    "Literata",         // Not UI text: a font family.
    "Literata 14",      // Not UI text: a font family.
    "Literata Display", // Not UI text: a font family.
];

/// The scripts whose Readwyn faces are in the text system, and the fallbacks that the text
/// system has.
struct Applied {
    loaded: Vec<Script>,
    fallbacks: Option<(Vec<String>, Vec<String>)>,
}

/// The count of the changes of the fallbacks: a view that measured text with older fonts
/// measures again (the reader lays its pages out again).
static GENERATION: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);

/// The count of the changes of the fonts of the scripts.
pub fn generation() -> u64 {
    GENERATION.load(std::sync::atomic::Ordering::SeqCst)
}

static APPLIED: Mutex<Applied> = Mutex::new(Applied {
    loaded: Vec::new(),
    fallbacks: None,
});

/// The time between two loads while the font of a script downloads.
pub const POLL: Duration = Duration::from_secs(1);

/// What [`load`] read.
pub struct Loaded {
    languages: (LanguageSetting, Vec<ScriptFont>),
    system: Vec<(Script, Option<String>)>,
}

/// Reads the setting of the language, the fonts of the scripts, and the fonts of the system
/// (once in a run). It runs off the main thread, and its reply goes to [`apply_load`].
pub fn load(backend: &dyn Backend) -> ApiResult<Loaded> {
    Ok(Loaded {
        languages: ryn_view::languages::actions::load(backend)?,
        system: super::system_fonts::system_fonts()
            .iter()
            .map(|(script, family)| (*script, family.map(str::to_owned)))
            .collect(),
    })
}

/// Puts the reply of the load `counter` in `state`, and the fonts in the text system
/// ([`apply`]).
pub fn apply_load(
    state: &mut LanguagesState,
    counter: u64,
    loaded: Loaded,
    backend: Arc<dyn Backend>,
    cx: &mut App,
) {
    state.set_system_fonts(loaded.system);
    state.apply_load(counter, loaded.languages);
    apply(state, backend, cx);
}

/// Loads the Readwyn faces that `state` uses into the text system, off the main thread,
/// and sets the fallbacks of each family. The windows draw again: `set_fallbacks` draws
/// each window again (`cx.refresh_windows()`), and the count [`generation`] makes the
/// reader lay out again. The library window, the reader, and Settings › Language call it
/// after each load of the fonts of the scripts. The faces load by their bytes: a Linux
/// system can have a font of the same family as a download ("Noto Sans JP").
pub fn apply(state: &LanguagesState, backend: Arc<dyn Backend>, cx: &mut App) {
    let wanted: Vec<Script> = {
        let applied = APPLIED.lock();
        Script::ALL
            .into_iter()
            .filter(|s| state.font_in_use(*s) == FontInUse::Readwyn && !applied.loaded.contains(s))
            .collect()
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
                if faces.is_empty() || APPLIED.lock().loaded.contains(&script) {
                    continue;
                }
                #[cfg(target_os = "macos")]
                for face in &faces {
                    register_with_core_text(face.clone());
                }
                // A face that the text system refuses does not draw; the font of the system
                // or the small font of the names still does.
                if cx
                    .text_system()
                    .add_fonts(faces.into_iter().map(Cow::Owned).collect())
                    .is_ok()
                {
                    APPLIED.lock().loaded.push(script);
                }
            }
            set_fallbacks(&state, cx);
        });
    })
    .detach();
}

/// The locale that cosmic-text gives its own fallbacks of the Han characters (Linux).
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
    let mut applied = APPLIED.lock();
    if applied.fallbacks.as_ref() == Some(&(sans.clone(), serif.clone())) {
        return;
    }
    let sans_list = FontFallbacks::from_fonts(sans.clone());
    let serif_list = FontFallbacks::from_fonts(serif.clone());
    let mut families: Vec<(SharedString, FontFallbacks)> = Vec::new();
    for family in crate::fonts::FAMILIES {
        let list = if SERIF.contains(&family) {
            serif_list.clone()
        } else {
            sans_list.clone()
        };
        families.push((family.into(), list));
    }
    // The fonts that the reader added draw the text of books: the serif faces.
    for font in crate::fonts::added() {
        families.push((crate::fonts::family_of(font).into(), serif_list.clone()));
    }
    // Linux has one list for every font: the faces of the UI first.
    let mut common = sans.clone();
    common.extend(serif.iter().filter(|f| !sans.contains(f)).cloned());
    cx.text_system()
        .set_family_fallbacks(families, &common, locale_of(language));
    applied.fallbacks = Some((sans, serif));
    GENERATION.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
    drop(applied);
    // Each window draws again with the new fallbacks, also when the faces were already
    // loaded: no frame of a window changes by itself.
    cx.refresh_windows();
}

/// Registers a face for the process, so that the cascade lists of Core Text find it by its
/// family: the fallbacks of macOS are such lists.
#[cfg(target_os = "macos")]
fn register_with_core_text(data: Vec<u8>) {
    crate::fonts::register_face_with_core_text(Arc::new(data));
}
