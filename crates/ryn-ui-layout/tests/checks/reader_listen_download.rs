use crate::common;

use common::*;
use gpui::accesskit::Role;
use gpui::{Entity, TestAppContext, VisualTestContext};
use ryn_api::*;
use ryn_ui::LibraryWindow;

fn pack(id: &str, quality: VoiceQuality) -> VoicePack {
    VoicePack {
        id: id.into(),
        quality,
        languages: vec!["en".into()],
        size: 64_000_000,
        state: DictionaryState::NotDownloaded,
        kept: 0,
    }
}

fn picker_of_the_offer(
    cx: &mut TestAppContext,
) -> (
    Entity<LibraryWindow>,
    &mut VisualTestContext,
    common::Shared<VoicePack>,
) {
    let mut fake = middlemarch();
    fake.facets.languages = vec![value("en", 1)];
    let heart = VoiceOption {
        ready: false,
        ..natural_voice("natural-heart", "Heart", "American")
    };
    let cori = VoiceOption {
        quality: VoiceQuality::Standard,
        pack: "standard-cori".into(),
        ready: false,
        ..natural_voice("standard-cori", "Cori", "British")
    };
    let language = SpeakLanguage {
        language: "en".into(),
        voice: None,
        chosen: false,
        voices: vec![heart, cori],
        offer: None,
    };
    fake.speak_languages = [("en".to_owned(), language)].into();
    *fake.voice_packs.lock().unwrap() = vec![
        pack("natural", VoiceQuality::Natural),
        pack("standard-cori", VoiceQuality::Standard),
    ];
    *fake.listening.lock().unwrap() = Some(ListenState {
        status: ListenStatus::Playing,
        end: 10,
        ..ListenState::default()
    });
    let packs = fake.voice_packs.clone();
    let chapter = chapter(PROSE, 2, vec![]);
    let book = reader_book("Middlemarch", &chapter, 0);
    let (view, vcx) = open_reader(cx, fake, book, chapter, WIDTH, HEIGHT);
    vcx.update(|window, _| window.set_a11y_forced(true));
    update_reader(&view, vcx, |r, _, cx| r.toggle_listen(cx));
    rest(vcx);
    assert!(find_node(vcx, Role::Button, "Not now").is_some());
    update_reader(&view, vcx, |r, _, cx| r.open_voice_picker(cx));
    (view, vcx, packs)
}

#[test]
fn the_offer_follows_a_download_of_the_voice_picker_and_then_listens() {
    for (button, id) in [
        ("Download", "natural"),
        ("Download Cori, 64 MB", "standard-cori"),
    ] {
        let mut cx = TestAppContext::single();
        let (view, vcx, packs) = picker_of_the_offer(&mut cx);
        let nodes = tree(vcx);
        let (dialog, _) = dialog_of_sheet(&nodes);
        let download = subtree(&nodes, dialog)
            .into_iter()
            .find(|id| nodes[id].role() == Role::Button && name(&nodes, &nodes[id]) == button)
            .expect(button);
        a11y_press(vcx, download);
        let state = |id: &str| {
            let packs = packs.lock().unwrap();
            packs.iter().find(|p| p.id == id).unwrap().state.clone()
        };
        assert!(matches!(state(id), DictionaryState::Downloading { .. }));
        click_on(vcx, "speak-picker-done");
        rest(vcx);
        assert!(find_node(vcx, Role::Button, "Stop").is_some(), "{id}");
        assert!(find_node(vcx, Role::Button, "Not now").is_none(), "{id}");

        for pack in packs.lock().unwrap().iter_mut().filter(|p| p.id == id) {
            pack.state = DictionaryState::Ready;
        }
        rest(vcx);
        let bar = read_reader(&view, vcx, |r| r.model.listen.bar_shows());
        assert!(bar, "{id}: listening starts when the voice is ready");
    }
}

#[test]
fn a_picker_that_closes_with_no_download_leaves_the_offer() {
    let mut cx = TestAppContext::single();
    let (_view, vcx, _packs) = picker_of_the_offer(&mut cx);
    click_on(vcx, "speak-picker-done");
    rest(vcx);
    assert!(find_node(vcx, Role::Button, "Not now").is_some());
}
