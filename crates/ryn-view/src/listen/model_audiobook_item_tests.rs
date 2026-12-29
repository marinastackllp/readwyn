use super::*;

#[test]
fn the_item_says_its_voice_in_its_name() {
    let line = spoken_create_audiobook_line(Some(&super::listen_line_tests::heart()), true);
    assert_eq!(
        spoken_create_audiobook_item("Create audiobook…", &line),
        "Create audiobook…, voice: Heart, American, Natural (Automatic)"
    );
}

#[test]
fn an_item_without_a_voice_says_the_missing_step_in_its_name() {
    let line = spoken_create_audiobook_line(None, true);
    assert_eq!(
        spoken_create_audiobook_item("Create audiobook", &line),
        "Create audiobook, First download a voice in Settings"
    );
}
