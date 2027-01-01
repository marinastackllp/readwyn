use std::path::{Path, PathBuf};

use ryn_api::{AddedFont, ApiError, ApiResult, Backend, FontAdd, ReaderFont, ReaderSettings};

use super::model::ReaderDoc;
use crate::settings::fonts::has_family;

pub fn stepped_size(size: f32, smaller: bool) -> f32 {
    let next = if smaller {
        (size - 1.0).ceil()
    } else {
        (size + 1.0).floor()
    };
    next.clamp(ReaderSettings::MIN_FONT_SIZE, ReaderSettings::MAX_FONT_SIZE)
}

pub fn size_number(size: f32) -> String {
    if size.fract() == 0.0 {
        (size as i32).to_string()
    } else {
        format!("{size:.1}")
    }
}

pub fn size_text(size: f32) -> String {
    ryn_text::text!("reader-text-size", size = size_number(size))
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

pub fn reset_label(settings: &ReaderSettings) -> String {
    ryn_text::text!("reader-text-reset-to-style", style = settings.style.label())
}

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

pub type AddedFontFile = (PathBuf, ApiResult<FontAdd>);

#[derive(Debug, Clone, Default, PartialEq)]
pub struct FontsAdded {
    pub forget: Vec<(u64, Vec<PathBuf>)>,
    pub chosen: Option<ReaderFont>,
}

pub fn add_font_files(backend: &dyn Backend, files: Vec<PathBuf>) -> Vec<AddedFontFile> {
    files
        .into_iter()
        .map(|file| {
            let added = backend.add_reader_font(&file);
            (file, added)
        })
        .collect()
}

/// The last one, as [`ReaderDoc::apply_add_font_files`] shows it.
pub fn add_failure(added: &[AddedFontFile]) -> Option<String> {
    added.iter().rev().find_map(|(file, result)| {
        let error = result.as_ref().err()?;
        Some(font_failed(file, &error.message))
    })
}

pub fn forget_font(backend: &dyn Backend, id: u64, new_files: &[PathBuf]) -> ApiResult<()> {
    backend
        .remove_reader_font(id, Some(new_files))
        .map_err(font_not_removed)
}

pub fn remove_font(backend: &dyn Backend, id: u64) -> ApiResult<()> {
    backend
        .remove_reader_font(id, None)
        .map_err(font_not_removed)
}

fn font_not_removed(error: ApiError) -> ApiError {
    crate::failure::not_done(|reason| ryn_text::text!("reader-font-not-removed", reason = reason))(
        error,
    )
}

impl ReaderDoc {
    /// Another number means that the reader shows a new failure.
    pub fn failures_given(&self) -> u64 {
        self.notices.failures_given() + self.font_errors_given
    }

    pub fn show_font_error(&mut self, message: String) {
        self.font_error = Some(message);
        self.font_errors_given += 1;
    }

    pub fn clear_font_error(&mut self) {
        self.font_error = None;
    }

    pub fn apply_add_font_files(
        &mut self,
        added: Vec<AddedFontFile>,
        families: &[String],
        mut load: impl FnMut(AddedFont) -> Result<(), String>,
    ) -> FontsAdded {
        let mut applied = FontsAdded::default();
        for (file, result) in added {
            match result {
                Ok(FontAdd {
                    font,
                    other_faces,
                    new_files,
                    system_family,
                }) => {
                    let id = font.id;
                    let others = AddedFont {
                        id,
                        family: font.family.clone(),
                        faces: other_faces,
                    };
                    let present = system_family.filter(|family| has_family(families, family));
                    let loaded = match present {
                        Some(family) => Err(ryn_text::text!("core-font-exists", family = family)),
                        None => load(font),
                    };
                    match loaded {
                        Ok(()) => {
                            if !others.faces.is_empty() {
                                let _ = load(others);
                            }
                            applied.chosen = Some(ReaderFont::Added(id));
                        }
                        Err(reason) => {
                            if !new_files.is_empty() {
                                applied.forget.push((id, new_files));
                            }
                            self.show_font_error(font_failed(&file, &reason));
                        }
                    }
                }
                Err(error) => {
                    self.show_font_error(font_failed(&file, &error.message));
                }
            }
        }
        applied
    }

    /// `place` is the font that showed the added font `id` before its removal.
    pub fn font_after_removal(&self, id: u64, place: ReaderFont) -> Option<ReaderFont> {
        [ReaderFont::Added(id), place]
            .contains(&self.settings.font)
            .then(|| self.settings.style.look().font)
    }
}

#[cfg(test)]
#[path = "text_not_stored_tests.rs"]
mod not_stored_tests;
#[cfg(test)]
#[path = "text_refused_face_tests.rs"]
mod refused_face_tests;
#[cfg(test)]
#[path = "text_tests.rs"]
mod tests;
