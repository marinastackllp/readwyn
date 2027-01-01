use super::*;

#[test]
fn folder_names_keep_unicode_and_work_on_every_system() {
    for (library, folder) in [
        ("Tamil Books / தமிழ்", "Tamil Books _ தமிழ்"),
        ("..hidden", "hidden"),
        ("   ", "Library"),
        ("Notes: A/B * \"C\" <D> | E?.", "Notes_ A_B _ _C_ _D_ _ E_"),
        ("CON", "CON_"),
    ] {
        assert_eq!(folder_name(library), folder, "the library {library:?}");
    }
    let long = folder_name(&"\u{66f8}".repeat(120));
    assert!(long.len() <= 240, "{}", long.len());
    assert!(long.starts_with('\u{66f8}'));
}
