//! The Text panel of the reader: the words of its size stepper and its rows, and the
//! actions of the fonts that a reader adds.

use std::path::{Path, PathBuf};

use ryn_api::{AddedFont, ApiResult, Backend, ReaderFont, ReaderSettings};

use super::model::ReaderDoc;

/// The size one step smaller (`smaller`) or larger, in whole points, within the sizes
/// that the reader allows.
pub fn stepped_size(size: f32, smaller: bool) -> f32 {
    let next = if smaller {
        (size - 1.0).ceil()
    } else {
        (size + 1.0).floor()
    };
    next.clamp(ReaderSettings::MIN_FONT_SIZE, ReaderSettings::MAX_FONT_SIZE)
}

/// The size of the stepper: "19 pt", with a fraction only if the size has one.
pub fn size_text(size: f32) -> String {
    let size = if size.fract() == 0.0 {
        (size as i32).to_string()
    } else {
        format!("{size:.1}")
    };
    ryn_text::text!("reader-text-size", size = size)
}

pub fn spacing_summary(settings: &ReaderSettings) -> &'static str {
    if settings.normal_spacing() {
        ryn_text::text!("reader-spacing-normal")
    } else {
        ryn_text::text!("reader-spacing-custom")
    }
}

pub fn layout_summary(settings: &ReaderSettings) -> &'static str {
    settings.view.label()
}

/// The button "Reset" of Customize names the style whose values it puts back ("Reset to
/// Classic"), because it puts back only the five values of that style (the font, the
/// spacing, and the margins), not the size, the page colour, the view, or the page turn
/// (`ReaderSettings::reset_to_style`).
pub fn reset_label(settings: &ReaderSettings) -> String {
    ryn_text::text!("reader-text-reset-to-style", style = settings.style.label())
}

/// The right side of the row "Customize": the font and the layout ("Literata · Pages").
/// `font` is the name of the font: the front end knows the names of the added fonts.
pub fn customize_summary(font: &str, settings: &ReaderSettings) -> String {
    format!("{} · {}", font, layout_summary(settings))
}

fn font_failed(file: &Path, reason: &str) -> String {
    let name = file.file_name().map_or_else(
        || file.display().to_string(),
        |n| n.to_string_lossy().into_owned(),
    );
    ryn_text::text!("reader-font-failed", name = name, reason = reason)
}

/// One file of [`add_font_files`], and what the backend did with it.
pub type AddedFontFile = (PathBuf, ApiResult<AddedFont>);

/// What the front end does after [`ReaderDoc::apply_add_font_files`], in this order.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct FontsAdded {
    /// The fonts of which no face loaded: the front end removes their files. A family with
    /// a face that loaded, in this add or before, is not one of them.
    pub forget: Vec<u64>,
    /// The last font that loaded: the front end makes it the font of the page.
    pub chosen: Option<ReaderFont>,
}

/// Adds the font files of the reader. A file that fails does not stop the other files.
pub fn add_font_files(backend: &dyn Backend, files: Vec<PathBuf>) -> ApiResult<Vec<AddedFontFile>> {
    Ok(files
        .into_iter()
        .map(|file| {
            let added = backend.add_reader_font(&file);
            (file, added)
        })
        .collect::<Vec<_>>())
}

/// Removes the file of a font that did not load.
pub fn forget_font(backend: &dyn Backend, id: u64) -> ApiResult<()> {
    backend.remove_reader_font(id)
}

/// Removes a font of the reader.
pub fn remove_font(backend: &dyn Backend, id: u64) -> ApiResult<()> {
    backend.remove_reader_font(id)
}

impl ReaderDoc {
    /// The message of the font file that failed last goes.
    pub fn clear_font_error(&mut self) {
        self.font_error = None;
    }

    /// Applies the reply of [`add_font_files`]. `load` gives each font to the text system
    /// of the front end, in the order of the files. A file that fails changes nothing and
    /// leaves its message in `font_error`. Only a family of which no face loaded goes to
    /// `forget`.
    pub fn apply_add_font_files(
        &mut self,
        added: Vec<AddedFontFile>,
        mut load: impl FnMut(AddedFont) -> Result<(), String>,
    ) -> FontsAdded {
        let mut applied = FontsAdded::default();
        let mut loaded = Vec::new();
        for (file, result) in added {
            match result {
                Ok(font) => {
                    let id = font.id;
                    // The folder holds another face of the family: it loaded in this call or
                    // in an earlier session.
                    let other_faces = font.faces.len() > 1;
                    match load(font) {
                        Ok(()) => {
                            loaded.push(id);
                            applied.chosen = Some(ReaderFont::Added(id));
                        }
                        Err(reason) => {
                            if !other_faces {
                                applied.forget.push(id);
                            }
                            self.font_error = Some(font_failed(&file, &reason));
                        }
                    }
                }
                Err(error) => {
                    self.font_error = Some(font_failed(&file, &error.message));
                }
            }
        }
        // `Backend::remove_reader_font` removes every face of a family: a family with a face
        // that loaded keeps its files.
        applied.forget.retain(|id| !loaded.contains(id));
        applied
    }

    /// The font of the page after the removal of the added font `id`: the font of the
    /// style if `id` is the font of the page, or `None` if the page keeps its font.
    pub fn font_after_removal(&self, id: u64) -> Option<ReaderFont> {
        (self.settings.font == ReaderFont::Added(id)).then(|| self.settings.style.look().font)
    }
}

#[cfg(test)]
#[path = "text_refused_face_tests.rs"]
mod refused_face_tests;
#[cfg(test)]
#[path = "text_tests.rs"]
mod tests;
