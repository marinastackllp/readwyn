//! The fonts of Quire, bundled in the app: Geist for the app, Literata for books, and
//! Atkinson Hyperlegible and Lexend for readers who need them. All of them use the SIL
//! Open Font License (`assets/fonts/OFL-*.txt`). `tools/make-fonts` makes them from the
//! fonts of github.com/google/fonts (`ofl/geist/`, `ofl/literata/`, `ofl/lexend/`,
//! `ofl/atkinsonhyperlegible/`). "Literata Display"
//! (Literata at the optical size of 34 px, upright and italic) and "Geist Display" (Geist
//! SemiBold) have the negative letter spacing of the design in their advances: the
//! headlines, the emphasis lines, and the big numbers of year in review, and the titles of
//! books. "Geist Title" (Geist SemiBold) has the letter spacing of `.h1` (-0.02 em): the
//! titles of the screens and the large figures. "Geist Sentence" (Geist Medium) has the
//! letter spacing of `.say` (-0.01 em): the sentences of the introduction.
//!
//! The fonts that a reader adds (`docs/reading/reader.md`, "Added fonts") come from the backend.
//! This module keeps them for the life of the process: the text system cannot unload a
//! font, so a removed font only stops showing.

use std::borrow::Cow;
use std::sync::Arc;

use gpui::App;
use parking_lot::Mutex;
use ryn_api::{AddedFont, ReaderFont};
use ryn_view::settings::fonts::AddedFonts;

macro_rules! bundled {
    ($($name:literal),* $(,)?) => {
        const NAMES: &[&str] = &[$($name),*];
        // A `static`, not a `const`: each use of a `const` can get its own copy of the
        // bytes. A second use of a `const` array of the fonts put 3.6 MB more in the
        // binary. Put each embedded file in a `static`.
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

/// The small fonts of the names of the languages and of the offers, one for each script
/// (`docs/ui/design-assets.md`, "The fonts of the scripts"): the fallbacks of every family
/// before a font of the script is on the computer (`languages::fonts::names_family`).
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

/// The fonts that the reader added: the list of the Font menus, and the faces of each
/// font by id.
struct Added {
    list: AddedFonts,
    faces: Vec<(u64, Vec<Arc<Vec<u8>>>)>,
}

static ADDED: Mutex<Added> = Mutex::new(Added {
    list: AddedFonts::new(),
    faces: Vec::new(),
});

/// Loads the fonts that the reader added, off the main thread. A book that uses one lays
/// out again when it arrives.
pub fn load_from(backend: Arc<dyn ryn_api::Backend>, cx: &mut App) {
    cx.spawn(async move |cx| {
        let fonts = cx
            .background_executor()
            .spawn(async move { ryn_view::settings::actions::load_reader_fonts(&*backend) })
            .await;
        if let Ok(fonts) = fonts
            && !fonts.is_empty()
        {
            let _ = cx.update(|cx| {
                // A font that the text system refuses does not show.
                let _ = load_added(fonts, cx);
                cx.refresh_windows();
            });
        }
    })
    .detach();
}

pub fn load_added(fonts: Vec<AddedFont>, cx: &mut App) -> Result<(), String> {
    let mut added = ADDED.lock();
    for font in fonts {
        let at = added.faces.iter().position(|(id, _)| *id == font.id);
        let known: &[Arc<Vec<u8>>] = at.map_or(&[], |i| &added.faces[i].1);
        let new: Vec<Vec<u8>> = font
            .faces
            .into_iter()
            .filter(|face| !known.iter().any(|k| **k == *face))
            .collect();
        cx.text_system()
            .add_fonts(new.iter().cloned().map(Cow::Owned).collect())
            .map_err(|_| ryn_text::text!("fonts-not-loaded").to_owned())?;
        let new: Vec<Arc<Vec<u8>>> = new.into_iter().map(Arc::new).collect();
        #[cfg(target_os = "macos")]
        for face in &new {
            register_face_with_core_text(face.clone());
        }
        match at {
            Some(i) => added.faces[i].1.extend(new),
            None => added.faces.push((font.id, new)),
        }
        let family = font.family;
        added.list.show(font.id, move || -> &'static str {
            Box::leak(family.into_boxed_str())
        });
    }
    added.list.sort();
    Ok(())
}

pub fn hide_added(id: u64) {
    ADDED.lock().list.hide(id);
}

pub fn added() -> Vec<ReaderFont> {
    ADDED.lock().list.shown()
}

/// The choices of a Font menu: the fonts of the app, then the added fonts that show.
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

/// The family of the page in `font`. An added font that is gone gives the default family.
pub fn family_of(font: ReaderFont) -> &'static str {
    ADDED.lock().list.family_of(font)
}

pub fn label_of(font: ReaderFont) -> &'static str {
    ADDED.lock().list.label_of(font)
}

/// The families that the text system knows, with the families of the app, read once: the
/// fonts of a system do not change while the app runs.
static SYSTEM_FAMILIES: std::sync::OnceLock<Vec<String>> = std::sync::OnceLock::new();

/// True if the computer has `font` (`ryn_view::settings::fonts::on_this_computer`). On
/// Linux and Windows, the system fonts of the Text panel (Georgia, Palatino, Charter, Avenir,
/// Helvetica) are often missing, and the text system shows another font in their place.
pub fn on_this_computer(font: ReaderFont, cx: &App) -> bool {
    let families = SYSTEM_FAMILIES.get_or_init(|| {
        let mut families = cx.text_system().all_font_names();
        families.extend(FAMILIES.map(str::to_owned));
        families
    });
    ryn_view::settings::fonts::on_this_computer(font, families)
}

/// The italic of a reader face at the optical size of 14 px text: the examples of the
/// lookup popover, as a browser sets them. Other faces are their own.
pub fn italic_14(family: &'static str) -> &'static str {
    match family {
        // Not UI text: font families.
        "Literata" => "Literata 14",
        other => other,
    }
}

/// Adds the fonts to GPUI's text system, and to Core Text for the process: the page
/// pictures of the curl turns and the stickers draw with Core Text by family name.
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

/// Registers a face of an added font, for the page pictures of the curl turns and the
/// print of a page.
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
