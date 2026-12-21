use super::*;

#[test]
fn linux_labels_name_ctrl() {
    let english = crate::texts_of("en");
    for (mac, linux) in [
        ("⌘O", "Ctrl+O"),
        ("⇧⌘L", "Ctrl+Shift+L"),
        ("⌘,", "Ctrl+,"),
        ("⇧⌘G", "Ctrl+Shift+G"),
        ("⌥⌘R", "Ctrl+Alt+R"),
        ("⌘[", "Alt+←"),
        ("⌘0", "Ctrl+0"),
        ("⇧Return", "Shift+Enter"),
    ] {
        assert_eq!(linux_key_label(english, mac), linux, "{mac}");
    }
}

/// The words of the keys come from the language of the messages: a journey in German
/// names the keys of the German app.
#[test]
fn a_label_takes_the_words_of_its_language() {
    let german = crate::texts_of("de");
    assert_eq!(german.language(), "de");
    let ctrl = german.message("ui-key-ctrl");
    assert_eq!(linux_key_label(german, "⌘F"), format!("{ctrl}+F"));
}
