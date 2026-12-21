//! The C entry point of the extension. `macos/preview/ryn_preview.h` declares these items:
//! a change here changes that file.

use std::ffi::{CStr, CString, OsStr, c_char};
use std::os::unix::ffi::OsStrExt;
use std::panic::catch_unwind;
use std::path::Path;
use std::ptr;

use crate::{Colours, Preview, colours, read};

#[repr(C)]
pub struct RynPreviewRow {
    pub label: *const c_char,
    pub value: *const c_char,
}

/// A preview. Every pointer stays valid until `ryn_preview_free`. `author`, `cover`, and
/// `first_lines` can be null.
#[repr(C)]
pub struct RynPreview {
    pub title: *const c_char,
    pub author: *const c_char,
    pub rows: *const RynPreviewRow,
    pub row_count: usize,
    pub cover: *const u8,
    pub cover_len: usize,
    pub first_lines: *const c_char,
}

/// A [`RynPreview`] and the values that its pointers point to. `view` is the first field,
/// so a pointer to this struct is a pointer to the view.
#[repr(C)]
struct Owned {
    view: RynPreview,
    rows: Vec<RynPreviewRow>,
    strings: Vec<CString>,
    cover: Vec<u8>,
}

/// A C string of a text. A NUL byte, which [`crate::clean`] leaves out of each value but the
/// first lines, ends nothing: it goes.
fn c_string(text: &str) -> CString {
    CString::new(text.replace('\0', "")).unwrap_or_default()
}

fn owned(preview: Preview) -> Box<Owned> {
    let mut strings = Vec::new();
    // The heap block of a `CString` stays in its place when the `Vec` moves or grows.
    let mut keep = |text: &str| {
        let string = c_string(text);
        let pointer = string.as_ptr();
        strings.push(string);
        pointer
    };
    let title = keep(&preview.title);
    let author = preview
        .author_line()
        .map_or(ptr::null(), |line| keep(&line));
    let first_lines = preview
        .first_lines
        .as_deref()
        .map_or(ptr::null(), &mut keep);
    let rows: Vec<RynPreviewRow> = preview
        .rows()
        .iter()
        .map(|(label, value)| RynPreviewRow {
            label: keep(label),
            value: keep(value),
        })
        .collect();
    let cover = preview.cover.unwrap_or_default();
    Box::new(Owned {
        view: RynPreview {
            title,
            author,
            rows: rows.as_ptr(),
            row_count: rows.len(),
            cover: if cover.is_empty() {
                ptr::null()
            } else {
                cover.as_ptr()
            },
            cover_len: cover.len(),
            first_lines,
        },
        rows,
        strings,
        cover,
    })
}

/// Reads the preview of the file at `path`. Gives null if the file has no preview: the
/// extension then reports an error, and the system shows its generic preview.
///
/// # Safety
///
/// `path` is null or a C string.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ryn_preview_read(path: *const c_char) -> *mut RynPreview {
    if path.is_null() {
        return ptr::null_mut();
    }
    // SAFETY: the caller gives a C string.
    let bytes = unsafe { CStr::from_ptr(path) }.to_bytes();
    let path = Path::new(OsStr::from_bytes(bytes));
    // A panic must not cross into the extension.
    match catch_unwind(|| read(path).map(owned)) {
        Ok(Ok(owned)) => Box::into_raw(owned).cast(),
        _ => ptr::null_mut(),
    }
}

/// Frees a preview.
///
/// # Safety
///
/// `preview` is null or a value of [`ryn_preview_read`] that was not freed yet.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ryn_preview_free(preview: *mut RynPreview) {
    if !preview.is_null() {
        // SAFETY: `ryn_preview_read` made the pointer from a `Box<Owned>`.
        drop(unsafe { Box::from_raw(preview.cast::<Owned>()) });
    }
}

/// Sets the language of the preview from the preferred languages of the extension
/// (`docs/ui/text.md`, "The language of the app"): `tags` holds `count` C strings, the first
/// first. The extension calls it once, before its first preview. macOS has a font for
/// each script, so each language draws.
///
/// # Safety
///
/// `tags` is null or holds `count` pointers that are each null or a C string.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ryn_preview_set_languages(tags: *const *const c_char, count: usize) {
    let mut preferred = Vec::new();
    if !tags.is_null() {
        // SAFETY: the caller gives `count` pointers.
        let pointers = unsafe { std::slice::from_raw_parts(tags, count) };
        for &tag in pointers {
            if !tag.is_null() {
                // SAFETY: the caller gives C strings.
                let tag = unsafe { CStr::from_ptr(tag) };
                preferred.push(tag.to_string_lossy().into_owned());
            }
        }
    }
    let _ = catch_unwind(|| {
        let preferred: Vec<&str> = preferred.iter().map(String::as_str).collect();
        let variable = ryn_knobs::LANGUAGE.var();
        let decision = ryn_text::decide(
            variable.as_deref(),
            None,
            &preferred,
            &ryn_text::languages(),
            |_| true,
        );
        ryn_text::set_language(decision);
    });
}

#[unsafe(no_mangle)]
pub extern "C" fn ryn_preview_colours(dark: bool) -> Colours {
    colours(dark)
}
