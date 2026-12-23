//! Undo of the language in the sheet "Edit details": the Voice field shows the voices of
//! the restored language again.

use crate::common;

use common::*;
use gpui::TestAppContext;
use gpui::accesskit::Role;
use ryn_api::*;

fn speaker(id: &str, name: &str, tag: &str) -> VoiceOption {
    VoiceOption {
        id: id.into(),
        name: name.into(),
        tag: tag.into(),
        accent: String::new(),
        quality: VoiceQuality::Natural,
        pack: id.into(),
        ready: true,
        prepares_ahead: false,
    }
}

fn row_of(language: &str, voice: VoiceOption) -> SpeakLanguage {
    SpeakLanguage {
        language: language.into(),
        voice: Some(voice.clone()),
        chosen: false,
        voices: vec![voice],
        offer: None,
    }
}

#[test]
fn undo_of_the_language_shows_the_voices_of_the_book_again() {
    let mut cx = TestAppContext::single();
    let mut book = detail(row(1, "Middlemarch", &["George Eliot"]));
    book.row.languages = vec!["eng".into()];
    let mut books = Fake::new(vec![book]);
    books.speak_languages = [
        (
            "eng",
            row_of("en", speaker("natural-heart", "Heart", "en-US")),
        ),
        (
            "fra",
            row_of("fr", speaker("natural-siwis", "Siwis", "fr-FR")),
        ),
    ]
    .map(|(code, row)| (code.to_owned(), row))
    .into();
    let (view, vcx) = open_page(&mut cx, books);
    press(vcx, &shortcut("cmd-e"));
    update(&view, vcx, |v, window, cx| v.toggle_edit_more(window, cx));
    settle(vcx);
    let voice = |vcx: &mut gpui::VisualTestContext| {
        view.read_with(vcx, |v, _| v.edit_form().unwrap().voice_text())
    };
    assert_eq!(voice(vcx), "Heart");

    press_button(vcx, "Language: English");
    let nodes = tree(vcx);
    let (french, _) =
        find_with_id(&nodes, Role::MenuItemRadio, "French").expect("French in the menu");
    a11y_press(vcx, french);
    assert_eq!(voice(vcx), "Siwis");

    click_on(vcx, "edit-undo Language");
    assert_eq!(voice(vcx), "Heart");
    let names: Vec<String> = view.read_with(vcx, |v, _| {
        let menu = v.edit_form().unwrap().voice_menu();
        let voices = menu.groups.into_iter().flat_map(|group| group.voices);
        voices.map(|voice| voice.name).collect()
    });
    assert_eq!(names, ["Heart"]);
}
