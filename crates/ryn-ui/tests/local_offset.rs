#[test]
fn the_local_offset_is_the_offset_of_the_zone_of_the_computer() {
    // SAFETY: this is the only test of the binary, and no other thread reads the
    // environment while it changes.
    unsafe { std::env::set_var("TZ", "Asia/Tokyo") };
    assert_eq!(
        ryn_ui::shared::local_offset(),
        9 * 3600,
        "local_offset gives 0 outside macOS: the Sync screen says \"Today, 03:05\" for a \
         sync at 12:05 in Tokyo, and the bookmarks count UTC days"
    );
}
