use super::*;

#[test]
fn a_board_is_named_with_or_without_its_extension() {
    assert_eq!(board_name("WindowsLibrary.dc.html"), "WindowsLibrary");
    assert_eq!(board_name("WindowsLibrary"), "WindowsLibrary");
    assert_eq!(png_name("WindowsAbout", true), "WindowsAbout-dark.png");
    assert_eq!(png_name("WindowsAbout", false), "WindowsAbout.png");
}

#[test]
fn each_page_takes_the_css_of_the_tree() {
    let script = pages_script(&["WindowsLibrary", "WindowsAbout"], false);
    assert!(script.contains("@('WindowsLibrary', 'WindowsAbout')"));
    assert!(script.contains("file:///C:/work/readwyn/design/quire/quire.css"));
    assert!(!script.contains("dark'"));
}

#[test]
fn a_dark_page_sets_the_dark_class_on_the_window() {
    let script = pages_script(&["WindowsLibrary"], true);
    assert!(script.contains("'class=\"$1 dark'"));
    assert!(script.contains("'-dark.png'"));
}

#[test]
fn edge_renders_each_page_at_the_size() {
    let script = edge_script(&["WindowsLibrary"], 1280, 800, false);
    assert!(script.contains("msedge.exe"));
    assert!(script.contains("--window-size=1280,800"));
    assert!(script.contains("Test-Path $png"));
}
