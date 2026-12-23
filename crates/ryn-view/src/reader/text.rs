use std::path::{Path, PathBuf};

use ryn_api::{AddedFont, ApiResult, Backend, ReaderFont, ReaderSettings};

use super::model::ReaderDoc;

pub fn stepped_size(size: f32, smaller: bool) -> f32 {
    let next = if smaller {
        (size - 1.0).ceil()
    } else {
        (size + 1.0).floor()
    };
    next.clamp(ReaderSettings::MIN_FONT_SIZE, ReaderSettings::MAX_FONT_SIZE)
}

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

pub type AddedFontFile = (PathBuf, ApiResult<AddedFont>);

#[derive(Debug, Clone, Default, PartialEq)]
pub struct FontsAdded {
    pub forget: Vec<u64>,
    pub chosen: Option<ReaderFont>,
}

pub fn add_font_files(backend: &dyn Backend, files: Vec<PathBuf>) -> ApiResult<Vec<AddedFontFile>> {
    Ok(files
        .into_iter()
        .map(|file| {
            let added = backend.add_reader_font(&file);
            (file, added)
        })
        .collect::<Vec<_>>())
}

pub fn forget_font(backend: &dyn Backend, id: u64) -> ApiResult<()> {
    backend.remove_reader_font(id)
}

pub fn remove_font(backend: &dyn Backend, id: u64) -> ApiResult<()> {
    backend.remove_reader_font(id)
}

impl ReaderDoc {
    pub fn clear_font_error(&mut self) {
        self.font_error = None;
    }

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
        // `Backend::remove_reader_font` removes every face of a family: a family with a face that
        // loaded keeps its files.
        applied.forget.retain(|id| !loaded.contains(id));
        applied
    }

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
