//! The C entry point of the extension (`macos/preview/ryn_preview.h`).

use std::ffi::{CStr, CString};
use std::ptr;

use ryn_quicklook::ffi::{RynPreview, ryn_preview_colours, ryn_preview_free, ryn_preview_read};

/// The path of the file `name` of the corpus, in the private files
/// (`ryn_test_rules::private`). `None` after a skip if the private files are absent: the
/// caller returns.
fn path(name: &str) -> Option<CString> {
    let path = ryn_test_rules::private::file(&format!("corpus/{name}"))?;
    Some(CString::new(path.to_str().unwrap()).unwrap())
}

fn text(pointer: *const std::ffi::c_char) -> Option<String> {
    // SAFETY: the pointer is null or a C string of the preview.
    (!pointer.is_null()).then(|| {
        unsafe { CStr::from_ptr(pointer) }
            .to_str()
            .unwrap()
            .to_owned()
    })
}

#[test]
fn sec_a_book_crosses_the_boundary_whole() {
    let Some(file) = path("comics/the-lantern-keeper-1.cbz") else {
        return;
    };
    // SAFETY: `file` is a C string.
    let preview: *mut RynPreview = unsafe { ryn_preview_read(file.as_ptr()) };
    assert!(!preview.is_null());
    // SAFETY: the preview is valid until `ryn_preview_free`.
    let value = unsafe { &*preview };
    assert!(text(value.title).is_some());
    assert!(text(value.first_lines).is_none());
    assert_eq!(value.row_count, 4);
    // SAFETY: `rows` holds `row_count` rows.
    let rows = unsafe { std::slice::from_raw_parts(value.rows, value.row_count) };
    assert_eq!(text(rows[0].label).as_deref(), Some("Format"));
    assert!(text(rows[0].value).unwrap().starts_with("CBZ · "));
    assert_eq!(text(rows[1].value).as_deref(), Some("10 pages"));
    assert!(value.cover_len > 1000);
    // SAFETY: `cover` holds `cover_len` bytes.
    let cover = unsafe { std::slice::from_raw_parts(value.cover, value.cover_len) };
    assert!(image::load_from_memory(cover).is_ok());
    // SAFETY: this preview came from `ryn_preview_read`, and it is freed once.
    unsafe { ryn_preview_free(preview) };
}

#[test]
fn sec_a_damaged_file_gives_a_null_pointer() {
    let Some(file) = path("comics/no-pages.cbz") else {
        return;
    };
    // SAFETY: `file` is a C string.
    assert!(unsafe { ryn_preview_read(file.as_ptr()) }.is_null());
}

#[test]
fn sec_a_null_path_and_a_null_preview_do_nothing() {
    // SAFETY: both functions take a null pointer.
    unsafe {
        assert!(ryn_preview_read(ptr::null()).is_null());
        ryn_preview_free(ptr::null_mut());
    }
}

#[test]
fn sec_the_colours_cross_the_boundary() {
    assert_eq!(ryn_preview_colours(false).win, 0xffffff);
    assert_eq!(ryn_preview_colours(true).win, 0x0f141d);
}
