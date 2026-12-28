use crate::common;

use common::*;
use gpui::accesskit::Role;
use gpui::{Context, Entity, TestAppContext, VisualTestContext};
use ryn_api::*;
use ryn_ui::LibraryWindow;
use ryn_ui::reader::ReaderView;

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

struct Offer {
    packs: common::Shared<VoicePack>,
    listens: common::Shared<ListenRequest>,
}

impl Offer {
    fn finish_downloads(&self) {
        for pack in self.packs.lock().unwrap().iter_mut() {
            pack.state = DictionaryState::Ready;
        }
    }
}

fn picker_of_the_offer(
    cx: &mut TestAppContext,
) -> (Entity<LibraryWindow>, &mut VisualTestContext, Offer) {
    let (view, vcx, offer) = offer_of(cx, false, |r, cx| r.toggle_listen(cx));
    update_reader(&view, vcx, |r, _, cx| r.open_voice_picker(cx));
    (view, vcx, offer)
}

fn offer_of(
    cx: &mut TestAppContext,
    ready: bool,
    listen: fn(&mut ReaderView, &mut Context<ReaderView>),
) -> (Entity<LibraryWindow>, &mut VisualTestContext, Offer) {
    let mut fake = middlemarch();
    fake.facets.languages = vec![value("en", 1)];
    let heart = VoiceOption {
        ready,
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
    let offer = Offer {
        packs: fake.voice_packs.clone(),
        listens: fake.listens.clone(),
    };
    let chapter = chapter(PROSE, 2, vec![]);
    let book = reader_book("Middlemarch", &chapter, 0);
    let (view, vcx) = open_reader(cx, fake, book, chapter, WIDTH, HEIGHT);
    vcx.update(|window, _| window.set_a11y_forced(true));
    update_reader(&view, vcx, |r, _, cx| listen(r, cx));
    let_the_voice_go_on(vcx);
    assert!(find_node(vcx, Role::Button, "Not now").is_some());
    (view, vcx, offer)
}

#[test]
fn the_offer_follows_a_download_of_the_voice_picker_and_then_listens() {
    for (button, id) in [
        ("Download", "natural"),
        ("Download Cori, 64 MB", "standard-cori"),
    ] {
        let mut cx = TestAppContext::single();
        let (view, vcx, Offer { packs, .. }) = picker_of_the_offer(&mut cx);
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
        let_the_voice_go_on(vcx);
        assert!(find_node(vcx, Role::Button, "Stop").is_some(), "{id}");
        assert!(find_node(vcx, Role::Button, "Not now").is_none(), "{id}");

        for pack in packs.lock().unwrap().iter_mut().filter(|p| p.id == id) {
            pack.state = DictionaryState::Ready;
        }
        let_the_voice_go_on(vcx);
        let bar = read_reader(&view, vcx, |r| r.model.listen.bar_shows());
        assert!(bar, "{id}: listening starts when the voice is ready");
    }
}

#[test]
fn a_picker_that_closes_with_no_download_leaves_the_offer() {
    let mut cx = TestAppContext::single();
    let (_view, vcx, _offer) = picker_of_the_offer(&mut cx);
    click_on(vcx, "speak-picker-done");
    let_the_voice_go_on(vcx);
    assert!(find_node(vcx, Role::Button, "Not now").is_some());
}

#[test]
fn listen_from_here_starts_at_the_word_after_the_download_of_a_voice() {
    const WORD: u32 = 120;
    let from_word = |r: &mut ReaderView, cx: &mut Context<ReaderView>| {
        r.model.marks.selection = Some(WORD..WORD + 6);
        r.listen_from_selection(cx);
    };
    for picker in [false, true] {
        let mut cx = TestAppContext::single();
        let (view, vcx, offer) = offer_of(&mut cx, picker, from_word);
        if picker {
            update_reader(&view, vcx, |r, _, cx| r.open_voice_picker(cx));
            offer.finish_downloads();
            click_on(vcx, "speak-picker-done");
        } else {
            let nodes = tree(vcx);
            let (download, _) = find_with_id(&nodes, Role::Button, "Download").unwrap();
            a11y_press(vcx, download);
            offer.finish_downloads();
        }
        let_the_voice_go_on(vcx);
        assert!(read_reader(&view, vcx, |r| r.model.listen.bar_shows()));
        let listens = offer.listens.lock().unwrap();
        let asked: Vec<_> = listens.iter().map(|l| (l.from.offset, l.word)).collect();
        assert_eq!(asked, [(WORD, true); 2], "picker: {picker}");
    }
}

#[test]
fn the_picker_shows_the_voices_of_a_book_whose_language_no_library_has() {
    let mut fake = middlemarch();
    let siwis = VoiceOption {
        quality: VoiceQuality::Standard,
        pack: "standard-siwis".into(),
        ready: false,
        ..natural_voice("standard-siwis", "Siwis", "France")
    };
    let french = SpeakLanguage {
        language: "fr".into(),
        voice: None,
        chosen: false,
        voices: vec![siwis],
        offer: None,
    };
    fake.speak_languages = [("fr".to_owned(), french)].into();
    *fake.voice_packs.lock().unwrap() = vec![pack("standard-siwis", VoiceQuality::Standard)];
    let chapter = chapter(PROSE, 2, vec![]);
    let mut book = reader_book("Candide", &chapter, 0);
    book.language = Some("fr".into());
    let mut cx = TestAppContext::single();
    let (view, vcx) = open_reader(&mut cx, fake, book, chapter, WIDTH, HEIGHT);
    vcx.update(|window, _| window.set_a11y_forced(true));
    update_reader(&view, vcx, |r, _, cx| r.open_voice_picker(cx));
    let_the_voice_go_on(vcx);
    assert!(find_node(vcx, Role::Dialog, "French voices").is_some());
    assert!(find_node(vcx, Role::RadioButton, "Siwis, France").is_some());

    let nodes = tree(vcx);
    let (download, _) =
        find_with_id(&nodes, Role::Button, "Download Siwis").expect("the download of the voice");
    a11y_press(vcx, download);
    let_the_voice_go_on(vcx);
    assert!(find_node(vcx, Role::RadioButton, "Siwis, France").is_some());
    assert!(find_node(vcx, Role::Button, "Stop").is_some());
}

#[test]
fn the_picker_over_the_reader_names_the_voice_that_reads_the_book_now() {
    let mut fake = middlemarch();
    fake.facets.languages = vec![value("en", 1)];
    let heart = natural_voice("natural-heart", "Heart", "American");
    let emma = natural_voice("natural-emma", "Emma", "British");
    let language = SpeakLanguage {
        language: "en".into(),
        voice: Some(heart.clone()),
        chosen: false,
        voices: vec![heart.clone(), emma.clone()],
        offer: None,
    };
    fake.speak_languages = [("en".to_owned(), language)].into();
    let playing = ListenState {
        status: ListenStatus::Playing,
        end: 10,
        ..ListenState::default()
    };
    *fake.listening.lock().unwrap() = Some(ListenState {
        narration: true,
        ..playing.clone()
    });
    let listening = fake.listening.clone();
    let chapter = chapter(PROSE, 2, vec![]);
    let book = reader_book("Middlemarch", &chapter, 0);
    let mut cx = TestAppContext::single();
    let (view, vcx) = open_reader(&mut cx, fake, book, chapter, WIDTH, HEIGHT);
    vcx.update(|window, _| window.set_a11y_forced(true));
    update_reader(&view, vcx, |r, _, cx| r.toggle_listen(cx));
    let_the_voice_go_on(vcx);
    update_reader(&view, vcx, |r, _, cx| r.open_voice_picker(cx));
    let_the_voice_go_on(vcx);
    let note =
        |vcx: &mut VisualTestContext| description_of(&tree(vcx), Role::Dialog, "English voices");
    let narrated = note(vcx);
    assert!(
        narrated.contains("“Middlemarch” plays its own narration."),
        "{narrated}"
    );
    let mut read_by = |voice: &VoiceOption| {
        *listening.lock().unwrap() = Some(ListenState {
            voice: Some(voice.clone()),
            ..playing.clone()
        });
        let_the_voice_go_on(vcx);
        note(vcx)
    };
    let other = read_by(&emma);
    assert!(other.contains("Emma reads “Middlemarch” now."), "{other}");
    let checked = read_by(&heart);
    assert!(!checked.contains("“Middlemarch”"), "{checked}");
}
