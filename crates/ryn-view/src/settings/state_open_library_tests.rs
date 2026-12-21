//! "Open" on a row of Settings › Libraries (`SettingsLibraries.dc.html`).

use super::*;

#[test]
fn each_library_but_the_open_one_has_open() {
    let kids = LibraryId("kids".into());
    assert!(library_opens(&kids, false));
    assert!(!library_opens(&kids, true), "the open library has no Open");
}

#[test]
fn the_row_of_a_new_library_before_the_load_has_no_open() {
    assert!(!library_opens(&pending_library_id(), false));
}
