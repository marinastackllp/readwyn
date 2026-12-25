//! Geist, Literata, Atkinson Hyperlegible, and Lexend, under the SIL Open Font License
//! (`assets/fonts/OFL-*.txt`). `tools/make-fonts` makes the files.
//! GPUI has no letter spacing: the Display, Title, and Sentence faces have it in their advances.

use std::borrow::Cow;
use std::sync::Arc;

use gpui::{App, Context};
use parking_lot::Mutex;
use ryn_api::{AddedFont, ReaderFont, StoredFonts};
use ryn_view::settings::fonts::AddedFonts;

use crate::LibraryWindow;

macro_rules! bundled {
    ($($name:literal),* $(,)?) => {
        const NAMES: &[&str] = &[$($name),*];
        // A `static`, not a `const`: each use of a `const` can get its own copy of the bytes. A
        // second use put 3.6 MB more in the binary.
        pub(crate) static FONTS: &[&[u8]] =
            &[$(include_bytes!(concat!("../assets/fonts/", $name, ".ttf")).as_slice()),*];
    };
}

bundled!(
    "GeistDisplay-SemiBold",
    "GeistSentence-Medium",
    "GeistTitle-SemiBold",
    "Geist-Bold",
    "Geist-Italic",
    "Geist-Medium",
    "GeistOblique-Regular",
    "Geist-Regular",
    "Geist-SemiBold",
    "Literata14-Italic",
    "Literata-Bold",
    "Literata-BoldItalic",
    "Literata-Italic",
    "Literata-Medium",
    "Literata-Regular",
    "Literata-SemiBold",
    "LiterataDisplay-Medium",
    "LiterataDisplay-MediumItalic",
    "AtkinsonHyperlegible-Regular",
    "AtkinsonHyperlegible-Bold",
    "AtkinsonHyperlegible-Italic",
    "AtkinsonHyperlegible-BoldItalic",
    "Lexend-Regular",
    "Lexend-Bold",
    "Lexend-Italic",
    "Lexend-BoldItalic",
);

pub(crate) static SCRIPT_NAMES: [&[u8]; 5] = [
    include_bytes!("../assets/fonts/script-names/tamil.ttf"),
    include_bytes!("../assets/fonts/script-names/japanese.ttf"),
    include_bytes!("../assets/fonts/script-names/simplified-chinese.ttf"),
    include_bytes!("../assets/fonts/script-names/traditional-chinese.ttf"),
    include_bytes!("../assets/fonts/script-names/korean.ttf"),
];

pub fn data(name: &str) -> Option<&'static [u8]> {
    NAMES.iter().position(|n| *n == name).map(|i| FONTS[i])
}

pub const FAMILIES: [&str; 10] = [
    "Geist",                 // Not UI text: a font family.
    "Literata",              // Not UI text: a font family.
    "Geist Oblique",         // Not UI text: a font family.
    "Literata 14",           // Not UI text: a font family.
    "Literata Display",      // Not UI text: a font family.
    "Geist Display",         // Not UI text: a font family.
    "Geist Title",           // Not UI text: a font family.
    "Geist Sentence",        // Not UI text: a font family.
    "Atkinson Hyperlegible", // Not UI text: a font family.
    "Lexend",                // Not UI text: a font family.
];

struct Added {
    list: AddedFonts,
    faces: Vec<(u64, Vec<Arc<Vec<u8>>>)>,
}

static ADDED: Mutex<Added> = Mutex::new(Added {
    list: AddedFonts::new(),
    faces: Vec::new(),
});

pub fn load_from(backend: Arc<dyn ryn_api::Backend>, cx: &mut Context<LibraryWindow>) {
    cx.spawn(async move |window, cx| {
        let stored = cx
            .background_executor()
            .spawn(async move { ryn_view::settings::actions::load_reader_fonts(&*backend) })
            .await;
        let StoredFonts { fonts, fault } = stored.unwrap_or_else(|error| StoredFonts {
            fonts: Vec::new(),
            fault: Some(error),
        });
        if !fonts.is_empty() {
            let _ = cx.update(|cx| {
                let _ = load_added(fonts, cx);
                cx.refresh_windows();
            });
        }
        if let Some(fault) = fault {
            let _ = window.update(cx, |window, cx| window.error(fault.message, cx));
        }
    })
    .detach();
}

pub fn load_added(fonts: Vec<AddedFont>, cx: &mut App) -> Result<(), String> {
    // Before the first added face: afterwards the text system also names the added families.
    let families = system_families(cx);
    let mut new_face = false;
    let result = load_faces(&mut ADDED.lock(), fonts, families, |face| {
        let loaded = cx
            .text_system()
            .add_fonts(vec![Cow::Owned(face.to_vec())])
            .is_ok();
        #[cfg(target_os = "macos")]
        if loaded {
            register_face_with_core_text(face.clone());
        }
        new_face |= loaded;
        loaded
    });
    crate::languages::fonts::add_reader_fonts(cx);
    if new_face {
        crate::languages::fonts::faces_changed(cx);
    }
    result
}

fn load_faces(
    added: &mut Added,
    fonts: Vec<AddedFont>,
    families: &[String],
    mut load: impl FnMut(&Arc<Vec<u8>>) -> bool,
) -> Result<(), String> {
    let mut result = Ok(());
    for font in fonts {
        let at = added.faces.iter().position(|(id, _)| *id == font.id);
        let known: &[Arc<Vec<u8>>] = at.map_or(&[], |i| &added.faces[i].1);
        let (old, new): (Vec<_>, Vec<_>) = font
            .faces
            .into_iter()
            .map(Arc::new)
            .partition(|face| known.contains(face));
        let had_new = !new.is_empty();
        let new: Vec<Arc<Vec<u8>>> = new.into_iter().filter(&mut load).collect();
        if had_new && new.is_empty() && old.is_empty() {
            result = Err(ryn_text::text!("fonts-not-loaded").to_owned());
            continue;
        }
        match at {
            Some(i) => added.faces[i].1.extend(new),
            None => added.faces.push((font.id, new)),
        }
        let family = font.family;
        let fills = ryn_view::settings::fonts::filled_by(&family, families);
        added.list.show(font.id, fills, move || -> &'static str {
            Box::leak(family.into_boxed_str())
        });
    }
    added.list.sort();
    result
}

pub fn hide_added(id: u64) {
    ADDED.lock().list.hide(id);
}

pub fn added() -> Vec<ReaderFont> {
    ADDED.lock().list.shown()
}

pub fn choices() -> Vec<ReaderFont> {
    ADDED.lock().list.choices()
}

#[cfg(not(target_os = "macos"))]
pub(crate) fn added_faces() -> Vec<Arc<Vec<u8>>> {
    let added = ADDED.lock();
    added
        .list
        .entries()
        .iter()
        .flat_map(|entry| {
            added
                .faces
                .iter()
                .filter(move |(id, _)| *id == entry.id)
                .flat_map(|(_, faces)| faces.iter().cloned())
        })
        .collect()
}

pub fn place_of(font: ReaderFont) -> ReaderFont {
    ADDED.lock().list.place_of(font)
}

pub fn added_id(font: ReaderFont) -> Option<u64> {
    ADDED.lock().list.added_id(font)
}

pub fn family_of(font: ReaderFont) -> &'static str {
    ADDED.lock().list.family_of(font)
}

pub fn label_of(font: ReaderFont) -> &'static str {
    ADDED.lock().list.label_of(font)
}

static SYSTEM_FAMILIES: std::sync::OnceLock<Vec<String>> = std::sync::OnceLock::new();

pub fn system_families(cx: &App) -> &'static [String] {
    SYSTEM_FAMILIES.get_or_init(|| {
        let mut families = cx.text_system().all_font_names();
        families.extend(FAMILIES.map(str::to_owned));
        families
    })
}

pub fn on_this_computer(font: ReaderFont, cx: &App) -> bool {
    added_id(font).is_some()
        || ryn_view::settings::fonts::on_this_computer(font, system_families(cx))
}

pub fn italic_14(family: &'static str) -> &'static str {
    match family {
        // Not UI text: font families.
        "Literata" => "Literata 14",
        other => other,
    }
}

/// Also with Core Text: the page pictures of the curl turns and the stickers draw with it by family
/// name.
pub fn register(cx: &mut App) {
    cx.text_system()
        .add_fonts(
            FONTS
                .iter()
                .chain(SCRIPT_NAMES.iter())
                .map(|bytes| Cow::Borrowed(*bytes))
                .collect(),
        )
        .expect("the fonts are embedded in the binary and are valid font files");
    #[cfg(target_os = "macos")]
    register_with_core_text();
}

#[cfg(target_os = "macos")]
#[link(name = "CoreText", kind = "framework")]
unsafe extern "C" {
    fn CTFontManagerRegisterGraphicsFont(
        font: core_graphics::sys::CGFontRef,
        error: *mut *const std::ffi::c_void,
    ) -> bool;
}

#[cfg(target_os = "macos")]
pub(crate) fn register_with_core_text() {
    use core_graphics::data_provider::CGDataProvider;
    use core_graphics::font::CGFont;
    use foreign_types::ForeignType;
    use std::sync::Once;

    static ONCE: Once = Once::new();
    ONCE.call_once(|| {
        for bytes in FONTS.iter().chain(SCRIPT_NAMES.iter()) {
            // The bytes are static, so the provider never outlives them.
            let provider = unsafe { CGDataProvider::from_slice(bytes) };
            if let Ok(font) = CGFont::from_data_provider(provider) {
                let mut error = std::ptr::null();
                // A font that is already registered fails; that is fine.
                unsafe { CTFontManagerRegisterGraphicsFont(font.as_ptr(), &mut error) };
            }
        }
    });
}

#[cfg(target_os = "macos")]
pub(crate) fn register_face_with_core_text(data: Arc<Vec<u8>>) {
    use core_graphics::data_provider::CGDataProvider;
    use core_graphics::font::CGFont;
    use foreign_types::ForeignType;

    let provider = CGDataProvider::from_buffer(data);
    if let Ok(font) = CGFont::from_data_provider(provider) {
        let mut error = std::ptr::null();
        // A font that is already registered fails; that is fine.
        unsafe { CTFontManagerRegisterGraphicsFont(font.as_ptr(), &mut error) };
    }
}

#[cfg(test)]
#[path = "fonts_tests.rs"]
mod tests;

#[cfg(test)]
#[path = "fonts_latin_letters_tests.rs"]
mod latin_letters_tests;

#[cfg(test)]
#[path = "fonts_refused_face_tests.rs"]
mod refused_face_tests;
