use super::*;

#[test]
fn a_name_that_windows_changes_or_refuses_is_no_name_of_windows() {
    for name in [
        "",
        ".",
        "..",
        "King Jr.",
        "Etc...",
        "Dune ",
        "What If?.mobi",
        "a<b",
        "a>b",
        "a:b",
        "a\"b",
        "a/b",
        "a\\b",
        "a|b",
        "a*b",
        "a\tb",
        "a\0b",
        "NUL",
        "nul.mobi",
        "Con .txt",
        "COM1.sdr",
        "lpt³",
    ] {
        assert!(!windows_holds(name), "{name:?}");
    }
}

#[test]
fn an_ordinary_name_is_a_name_of_windows() {
    for name in [
        "King Jr",
        "King Jr..sdr",
        "J. R. R. Tolkien - The Hobbit.azw3",
        ".readwyn",
        " Dune.mobi",
        "Connie.mobi",
        "பொன்னியின் செல்வன்.epub",
        "Dune's end; part 1 (2) [x] & more!.pdf",
    ] {
        assert!(windows_holds(name), "{name:?}");
    }
}

/// A send makes its names with `sanitize_component`, so a mirror on Windows holds each one.
#[test]
fn windows_holds_each_name_that_a_send_makes() {
    for text in [
        "King Jr.", "What If?", "NUL", "a\tb", " . ", "COM1.x", "Dune",
    ] {
        let name = sanitize_component(text);
        assert!(windows_holds(&name), "{name:?}");
    }
}
