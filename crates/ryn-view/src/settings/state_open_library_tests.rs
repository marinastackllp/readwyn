use super::*;

#[test]
fn each_library_but_the_open_one_has_open() {
    let kids = LibraryId("kids".into());
    assert!(library_opens(&kids, false));
    assert!(!library_opens(&kids, true), "the open library");
    let new = pending_library_id();
    assert!(!library_opens(&new, false), "a new library before the load");
}
