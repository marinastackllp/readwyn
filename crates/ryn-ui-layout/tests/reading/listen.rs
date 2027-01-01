use crate::common;

use std::sync::{Arc, Mutex};

use common::*;
use gpui::accesskit::{Role, Toggled};
use gpui::{Entity, TestAppContext, VisualTestContext, px, size};
use ryn_api::*;
use ryn_ui::LibraryWindow;
use ryn_ui::listen::picker::VoicePickerSheet;
use ryn_ui::window::MenuSpot;
use ryn_view::state::BookTab;

/// 7 letters of 0.6 em, the width of a letter in these tests, at the 13.5 px of `.h3`.
const NATURAL_H3: f32 = 7. * 0.6 * 13.5;

fn voice(id: &str, name: &str, accent: &str, quality: VoiceQuality, ready: bool) -> VoiceOption {
    VoiceOption {
        id: id.into(),
        name: name.into(),
        tag: "en-US".into(),
        accent: accent.into(),
        quality,
        pack: if quality == VoiceQuality::Natural {
            "natural-en".into()
        } else {
            id.into()
        },
        ready,
        prepares_ahead: false,
        min_words: 0,
    }
}

fn pack(id: &str, quality: VoiceQuality) -> VoicePack {
    VoicePack {
        id: id.into(),
        quality,
        languages: vec!["en".into()],
        size: 64_000_000,
        state: DictionaryState::Ready,
        kept: 0,
    }
}

struct Voices;

impl PartialBackend for Voices {
    fn libraries(&self) -> ApiResult<Vec<LibraryInfo>> {
        Ok(Vec::new())
    }
    fn speak_settings(&self, _: &[String]) -> ApiResult<SpeakSettings> {
        let heart = voice(
            "natural-heart",
            "Heart",
            "American",
            VoiceQuality::Natural,
            true,
        );
        Ok(SpeakSettings {
            languages: vec![SpeakLanguage {
                language: "en".into(),
                voice: Some(heart.clone()),
                chosen: false,
                voices: vec![
                    heart,
                    voice(
                        "standard-cori",
                        "Cori",
                        "British",
                        VoiceQuality::Standard,
                        true,
                    ),
                ],
                offer: None,
            }],
            packs: vec![
                pack("natural-en", VoiceQuality::Natural),
                pack("standard-cori", VoiceQuality::Standard),
            ],
            credits: Vec::new(),
        })
    }
}

fn picker(cx: &mut TestAppContext, over_reader: bool) -> &mut VisualTestContext {
    cx.update(|cx| {
        ryn_ui::install(cx);
        ryn_ui::theme::apply(Appearance::default(), cx);
    });
    let (_sheet, vcx) = cx.add_window_view(move |_, cx| {
        let theme = ryn_ui::theme::active(cx);
        let sheet = VoicePickerSheet::new(Arc::new(Voices), theme, "en", cx);
        if over_reader {
            sheet.over_reader(ryn_view::listen::picker::PickerBook {
                title: "Middlemarch".into(),
                ..Default::default()
            })
        } else {
            sheet
        }
    });
    vcx.simulate_resize(size(px(1280.), px(800.)));
    settle(vcx);
    vcx
}

#[test]
fn the_picker_starts_40_px_down_in_settings_and_52_px_down_over_the_reader() {
    let mut cx = TestAppContext::single();
    let vcx = picker(&mut cx, false);
    assert_eq!(f(bounds(vcx, "speak-picker").top()), 40.);
    let mut cx = TestAppContext::single();
    let vcx = picker(&mut cx, true);
    assert_eq!(f(bounds(vcx, "speak-picker").top()), 52.);
}

#[test]
fn the_picker_titles_its_groups_in_h3_and_a_name_and_its_accent_share_a_line() {
    let mut cx = TestAppContext::single();
    let vcx = picker(&mut cx, false);
    let title = bounds(vcx, "speak-group-title-0");
    assert!(
        (f(title.size.width) - NATURAL_H3).abs() < 0.5,
        "{title:?} is {NATURAL_H3} px wide in 13.5 px"
    );
    assert_eq!(f(title.size.height), 20., "{title:?}");
    for (name, accent) in [
        ("speak-voice-name-0-0", "speak-voice-accent-0-0"),
        ("speak-voice-name-1-0", "speak-voice-accent-1-0"),
    ] {
        let name = bounds(vcx, name);
        let accent = bounds(vcx, accent);
        assert_eq!(
            (f(name.top()), f(name.size.height)),
            (f(accent.top()), f(accent.size.height)),
            "{name:?} beside {accent:?}"
        );
    }
}

fn audiobook_voice_sheet(cx: &mut TestAppContext) -> &mut VisualTestContext {
    let (view, vcx) = open(
        cx,
        Fake::new(vec![detail(row(1, "Middlemarch", &["George Eliot"]))]),
        Appearance::default(),
        1280.,
        800.,
    );
    update(&view, vcx, |v, _, cx| v.select_book(BookId(1), cx));
    update(&view, vcx, |v, w, cx| {
        v.set_book_tab(BookTab::Overview, w, cx)
    });
    let heart = voice(
        "natural-heart",
        "Heart",
        "American",
        VoiceQuality::Natural,
        true,
    );
    let voices = vec![
        heart.clone(),
        voice(
            "natural-emma",
            "Emma",
            "British",
            VoiceQuality::Natural,
            true,
        ),
        voice(
            "standard-cori",
            "Cori",
            "British",
            VoiceQuality::Standard,
            true,
        ),
    ];
    update(&view, vcx, |v, _, cx| {
        let target = v.state.book_target().expect("the book is on screen");
        v.state.apply_audiobook(
            &target,
            AudiobookState::None {
                voice: Some(heart),
                voices,
                kept: None,
                automatic: false,
            },
        );
        assert!(v.state.book.ask_audiobook_voice(BookId(1)));
        cx.notify();
    });
    settle(vcx);
    vcx
}

#[test]
fn the_audiobook_voice_sheet_has_h3_titles_one_line_for_a_voice_and_24_px_at_the_right() {
    let mut cx = TestAppContext::single();
    let vcx = audiobook_voice_sheet(&mut cx);
    let title = bounds(vcx, "audiobook-voice-title-0");
    assert!(
        (f(title.size.width) - NATURAL_H3).abs() < 0.5,
        "{title:?} is {NATURAL_H3} px wide in 13.5 px"
    );
    assert_eq!(f(title.size.height), 20., "{title:?}");
    let group = bounds(vcx, "audiobook-voice-group-0");
    assert_eq!(f(group.size.height), 28., "{group:?}");
    for (name, accent) in [
        ("audiobook-voice-name-0-0", "audiobook-voice-accent-0-0"),
        ("audiobook-voice-name-1-0", "audiobook-voice-accent-1-0"),
    ] {
        let name = bounds(vcx, name);
        let accent = bounds(vcx, accent);
        assert_eq!(
            (f(name.top()), f(name.size.height)),
            (f(accent.top()), f(accent.size.height)),
            "{name:?} beside {accent:?}"
        );
    }
    let sheet = bounds(vcx, "audiobook-voice");
    let create = bounds(vcx, "audiobook-voice-create");
    assert_eq!(
        f(sheet.right()) - f(create.right()),
        24.,
        "{create:?} in {sheet:?}"
    );
}

#[test]
fn the_note_of_the_audiobook_voice_sheet_ends_20_px_before_cancel() {
    let mut cx = TestAppContext::single();
    let vcx = audiobook_voice_sheet(&mut cx);
    let note = bounds(vcx, "audiobook-voice-other");
    let cancel = bounds(vcx, "audiobook-voice-cancel");
    assert_eq!(
        f(cancel.left()) - f(note.right()),
        20.,
        "{note:?} before {cancel:?}"
    );
}

#[test]
fn listen_in_the_reader_starts_6_px_left_of_the_audiobook_block() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = open(
        &mut cx,
        Fake::new(vec![detail(row(1, "Middlemarch", &["George Eliot"]))]),
        Appearance::default(),
        1280.,
        800.,
    );
    update(&view, vcx, |v, _, cx| v.select_book(BookId(1), cx));
    update(&view, vcx, |v, w, cx| {
        v.set_book_tab(BookTab::Overview, w, cx)
    });
    update(&view, vcx, |v, _, cx| {
        let target = v.state.book_target().expect("the book is on screen");
        v.state.apply_audiobook(
            &target,
            AudiobookState::Ready {
                bytes: 290_000_000,
                voice: "natural-heart".into(),
                voice_id: "natural-heart".into(),
                book_voice: None,
                automatic: false,
            },
        );
        cx.notify();
    });
    let block = bounds(vcx, "book-audiobook");
    let link = bounds(vcx, "audiobook-listen");
    assert_eq!(
        f(link.left()) - f(block.left()),
        -6.,
        "{link:?} in {block:?}"
    );
}

fn british_voice(id: &str, name: &str, accent: &str) -> VoiceOption {
    VoiceOption {
        id: id.into(),
        name: name.into(),
        tag: "en-GB".into(),
        accent: accent.into(),
        quality: VoiceQuality::Natural,
        pack: "natural".into(),
        ready: true,
        prepares_ahead: false,
        min_words: 0,
    }
}

#[test]
fn the_player_bar_names_its_controls_and_escape_closes_its_menu() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = open_middlemarch(&mut cx);
    update_reader(&view, vcx, |r, _, cx| {
        r.model.listen.open = true;
        cx.notify();
    });
    let nodes = tree(vcx);
    let listen = labeled(&nodes, Role::Button, "Listen").and_then(|n| n.toggled());
    assert_eq!(listen, Some(Toggled::True), "Listen is pressed");
    assert!(labeled(&nodes, Role::Button, "Play").is_some());
    let speed = labeled(&nodes, Role::Button, "Speed, 1×");
    assert!(speed.is_some_and(|n| n.toggled().is_none() && n.is_expanded() == Some(false)));
    assert!(
        nodes
            .values()
            .any(|n| n.role() == Role::Toolbar && n.label() == Some("Listening"))
    );
    update_reader(&view, vcx, |r, _, cx| {
        r.popovers.listen_menu = Some(ryn_ui::reader::ListenMenu::Speed);
        cx.notify();
    });
    settle(vcx);
    press(vcx, "escape");
    let (menu, open) = update_reader(&view, vcx, |r, _, _| {
        (r.popovers.listen_menu, r.model.listen.open)
    });
    assert_eq!(menu, None, "Escape closes the menu");
    assert!(open, "the player bar stays");
}

struct VoicePicker;

impl ryn_api::PartialBackend for VoicePicker {
    fn libraries(&self) -> ApiResult<Vec<LibraryInfo>> {
        Ok(Vec::new())
    }
    fn speak_settings(&self, _: &[String]) -> ApiResult<SpeakSettings> {
        let heart = british_voice_of(
            "natural-heart",
            "Heart",
            "American",
            VoiceQuality::Natural,
            true,
        );
        let pack = |id: &str, quality, size, state| VoicePack {
            id: id.into(),
            quality,
            languages: vec!["en".into(), "es".into()],
            size,
            state,
            kept: 0,
        };
        Ok(SpeakSettings {
            languages: vec![SpeakLanguage {
                language: "en".into(),
                voice: Some(heart.clone()),
                chosen: true,
                voices: vec![
                    heart,
                    british_voice_of(
                        "natural-emma",
                        "Emma",
                        "British · Scottish",
                        VoiceQuality::Natural,
                        true,
                    ),
                    british_voice_of(
                        "standard-joe",
                        "Joe",
                        "American",
                        VoiceQuality::Standard,
                        false,
                    ),
                ],
                offer: None,
            }],
            packs: vec![
                pack(
                    "natural",
                    VoiceQuality::Natural,
                    123_000_000,
                    DictionaryState::Ready,
                ),
                pack(
                    "standard-joe",
                    VoiceQuality::Standard,
                    63_000_000,
                    DictionaryState::NotDownloaded,
                ),
            ],
            credits: Vec::new(),
        })
    }
}

fn british_voice_of(
    id: &str,
    name: &str,
    accent: &str,
    quality: VoiceQuality,
    ready: bool,
) -> VoiceOption {
    VoiceOption {
        id: id.into(),
        name: name.into(),
        tag: "en-GB".into(),
        accent: accent.into(),
        quality,
        pack: if quality == VoiceQuality::Natural {
            "natural".into()
        } else {
            id.into()
        },
        ready,
        prepares_ahead: false,
        min_words: 0,
    }
}

#[test]
fn the_voice_picker_holds_no_loose_text_of_its_voices() {
    let mut cx = TestAppContext::single();
    cx.update(|cx| {
        ryn_ui::install(cx);
        ryn_ui::theme::apply(Appearance::default(), cx);
    });
    let backend: Arc<dyn Backend> = Arc::new(VoicePicker);
    let (_sheet, vcx) = cx.add_window_view(move |_, cx| {
        let theme = ryn_ui::theme::active(cx);
        ryn_ui::listen::picker::VoicePickerSheet::new(backend, theme, "en", cx)
    });
    vcx.simulate_resize(gpui::size(gpui::px(900.), gpui::px(900.)));
    vcx.update(|window, _| window.set_a11y_forced(true));
    settle(vcx);
    let nodes = tree(vcx);
    let dialog = nodes
        .iter()
        .find(|(_, n)| n.role() == Role::Dialog)
        .map(|(id, _)| *id)
        .expect("the dialog");
    assert!(
        nodes
            .values()
            .any(|n| n.role() == Role::RadioButton && n.label() == Some("Emma, British · Scottish")),
        "the radio button says the voice and its accent"
    );
    let loose: Vec<String> = loose_texts_in(&nodes, dialog)
        .into_iter()
        .filter(|w| {
            w.contains("Scottish")
                || w.contains("63 MB")
                || ["Heart", "Emma", "Joe", "American"].contains(&w.as_str())
        })
        .collect();
    assert!(loose.is_empty(), "{loose:?}");
}

#[test]
fn the_player_bar_says_its_chapter_and_time_left_and_the_voice_chip_what_it_sets() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = open_laid_out(&mut cx);
    update_reader(&view, vcx, |r, _, cx| {
        r.model.listen.open = true;
        r.model.listen.state = ListenState {
            status: ListenStatus::Paused,
            chapter: 0,
            start: 0,
            end: 20,
            chapter_seconds_left: Some(720),
            ..ListenState::default()
        };
        cx.notify();
    });
    settle(vcx);
    let nodes = tree(vcx);
    let bar = nodes
        .values()
        .find(|n| {
            n.role() == Role::Toolbar && n.label().is_some_and(|l| l.starts_with("Listening"))
        })
        .and_then(|n| n.label())
        .unwrap_or_default()
        .to_owned();
    assert!(
        bar.starts_with("Listening, Chapter ") && bar.ends_with(", 12 min left in chapter"),
        "{bar:?}"
    );
    let voice = starting(&nodes, Role::Button, "Voice,").and_then(|n| n.description());
    assert_eq!(
        voice,
        Some("The voice that you choose here becomes the voice of this book.")
    );
}

fn emma_automatic(view: &Entity<LibraryWindow>, vcx: &mut VisualTestContext) {
    let emma = british_voice("natural-emma", "Emma", "British");
    update_reader(view, vcx, |r, _, cx| {
        r.model.listen.open = true;
        r.model.listen.voices = vec![
            emma.clone(),
            british_voice("natural-george", "George", "British"),
        ];
        r.model.listen.state = ListenState {
            status: ListenStatus::Paused,
            chapter: 0,
            start: 0,
            end: 20,
            voice: Some(emma.clone()),
            automatic: true,
            ..ListenState::default()
        };
        cx.notify();
    });
    settle(vcx);
}

#[test]
fn listen_says_in_one_sentence_what_it_plays() {
    let mut cx = TestAppContext::single();
    let (_view, vcx) = open_laid_out(&mut cx);
    let nodes = tree(vcx);
    let description = nodes
        .values()
        .find(|n| n.role() == Role::Button && n.label() == Some("Listen"))
        .and_then(|n| n.description())
        .unwrap_or_default()
        .to_owned();
    assert!(description.contains("narration"), "{description:?}");
    assert!(!description.contains("Voice menu"), "{description:?}");
    assert!(!description.contains("Edit details"), "{description:?}");
    assert_eq!(
        description.matches(". ").count(),
        0,
        "one sentence: {description:?}"
    );
}

#[test]
fn the_voice_chip_and_its_menu_say_one_name_for_a_voice() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = open_laid_out(&mut cx);
    emma_automatic(&view, vcx);
    update_reader(&view, vcx, |r, _, cx| {
        r.popovers.listen_menu = Some(ryn_ui::reader::ListenMenu::Voice);
        cx.notify();
    });
    settle(vcx);
    let nodes = tree(vcx);
    let chip = nodes
        .values()
        .find(|n| n.role() == Role::Button && n.label().is_some_and(|l| l.starts_with("Voice, ")))
        .and_then(|n| n.label());
    assert_eq!(chip, Some("Voice, Emma, British, Natural (Automatic)"));
    let automatic = "Emma, British, Natural (Automatic)";
    let emma = labeled(&nodes, Role::MenuItemRadio, automatic).expect("the voice of the chip");
    assert_eq!(emma.toggled(), Some(Toggled::True));
    let description = emma.description();
    assert!(
        description.is_some_and(|d| d.contains("Return makes Emma the voice of this book")),
        "{description:?}"
    );
    assert!(labeled(&nodes, Role::MenuItemRadio, "George, British, Natural").is_some());
    update_reader(&view, vcx, |r, _, cx| {
        r.model.listen.state.automatic = false;
        cx.notify();
    });
    settle(vcx);
    let nodes = tree(vcx);
    assert!(
        nodes
            .values()
            .any(|n| n.role() == Role::Button && n.label() == Some("Voice, Emma, British, Natural")),
        "the chip of a chosen voice"
    );
    assert!(labeled(&nodes, Role::MenuItemRadio, automatic).is_none());
}

struct ChoosableVoices {
    speak: Mutex<SpeakSettings>,
}

impl ryn_api::PartialBackend for ChoosableVoices {
    fn libraries(&self) -> ApiResult<Vec<LibraryInfo>> {
        Ok(Vec::new())
    }
    fn speak_settings(&self, _: &[String]) -> ApiResult<SpeakSettings> {
        Ok(self.speak.lock().unwrap().clone())
    }
    fn set_language_voice(&self, _: &str, voice: Option<&str>) -> ApiResult<()> {
        let mut speak = self.speak.lock().unwrap();
        let english = &mut speak.languages[0];
        english.voice = english
            .voices
            .iter()
            .find(|v| Some(v.id.as_str()) == voice)
            .cloned();
        Ok(())
    }
}

fn english_voices() -> SpeakSettings {
    let heart = british_voice_of(
        "natural-heart",
        "Heart",
        "American",
        VoiceQuality::Natural,
        true,
    );
    let pack = |id: &str, quality, size, state| VoicePack {
        id: id.into(),
        quality,
        languages: vec!["en".into(), "es".into()],
        size,
        state,
        kept: 0,
    };
    SpeakSettings {
        languages: vec![SpeakLanguage {
            language: "en".into(),
            voice: Some(heart.clone()),
            chosen: true,
            voices: vec![
                heart,
                british_voice_of(
                    "natural-emma",
                    "Emma",
                    "British",
                    VoiceQuality::Natural,
                    true,
                ),
                british_voice_of(
                    "natural-george",
                    "George",
                    "British",
                    VoiceQuality::Natural,
                    true,
                ),
                british_voice_of(
                    "standard-joe",
                    "Joe",
                    "American",
                    VoiceQuality::Standard,
                    false,
                ),
            ],
            offer: None,
        }],
        packs: vec![
            pack(
                "natural",
                VoiceQuality::Natural,
                123_000_000,
                DictionaryState::Ready,
            ),
            pack(
                "standard-joe",
                VoiceQuality::Standard,
                63_000_000,
                DictionaryState::NotDownloaded,
            ),
        ],
        credits: Vec::new(),
    }
}

fn open_picker(
    cx: &mut TestAppContext,
) -> (
    Entity<ryn_ui::listen::picker::VoicePickerSheet>,
    &mut VisualTestContext,
) {
    let speak = Mutex::new(english_voices());
    open_picker_on(cx, Arc::new(ChoosableVoices { speak }))
}

fn open_picker_on(
    cx: &mut TestAppContext,
    backend: Arc<dyn Backend>,
) -> (
    Entity<ryn_ui::listen::picker::VoicePickerSheet>,
    &mut VisualTestContext,
) {
    cx.update(|cx| {
        ryn_ui::install(cx);
        ryn_ui::theme::apply(Appearance::default(), cx);
    });
    let (sheet, vcx) = cx.add_window_view(move |_, cx| {
        let theme = ryn_ui::theme::active(cx);
        ryn_ui::listen::picker::VoicePickerSheet::new(backend, theme, "en", cx)
    });
    vcx.simulate_resize(gpui::size(gpui::px(900.), gpui::px(900.)));
    vcx.update(|window, _| window.set_a11y_forced(true));
    settle(vcx);
    (sheet, vcx)
}

fn open_audiobook_sheet(
    cx: &mut TestAppContext,
) -> (Entity<LibraryWindow>, &mut VisualTestContext) {
    open_audiobook_sheet_on(cx, false)
}

fn open_audiobook_sheet_on(
    cx: &mut TestAppContext,
    failing_sample: bool,
) -> (Entity<LibraryWindow>, &mut VisualTestContext) {
    let mut books = Fake::new(vec![detail(row(
        1,
        "The Keeper's Almanac",
        &["Wren Ashdown"],
    ))]);
    books.failing_sample = failing_sample;
    let (view, vcx) = open_a11y(cx, books, Appearance::default(), 1280., 800.);
    update(&view, vcx, |v, _, cx| v.select_book(BookId(1), cx));
    update(&view, vcx, |v, _, cx| {
        let target = v.state.book_target().expect("the book");
        let heart = british_voice_of(
            "natural-heart",
            "Heart",
            "American",
            VoiceQuality::Natural,
            true,
        );
        let voices = vec![
            heart.clone(),
            british_voice_of(
                "natural-bella",
                "Bella",
                "American",
                VoiceQuality::Natural,
                true,
            ),
            british_voice_of(
                "standard-fable",
                "Fable",
                "British",
                VoiceQuality::Standard,
                true,
            ),
        ];
        v.state.apply_audiobook(
            &target,
            AudiobookState::None {
                voice: Some(heart),
                voices,
                automatic: false,
                kept: None,
            },
        );
        assert!(v.state.book.ask_audiobook_voice(BookId(1)));
        cx.notify();
    });
    settle(vcx);
    (view, vcx)
}

#[test]
fn the_voices_of_the_picker_are_one_tab_stop_and_a_choice_keeps_the_focus() {
    let mut cx = TestAppContext::single();
    let (_sheet, vcx) = open_picker(&mut cx);
    assert_eq!(
        focused(vcx),
        Some((Role::RadioButton, "Heart, American".to_owned()))
    );
    press(vcx, "down");
    assert_eq!(
        focused(vcx),
        Some((Role::RadioButton, "Emma, British".to_owned()))
    );
    press(vcx, "space");
    settle(vcx);
    assert_eq!(
        focused(vcx),
        Some((Role::RadioButton, "Emma, British".to_owned())),
        "the focus stays on the chosen voice"
    );
    let nodes = tree(vcx);
    let emma = nodes
        .values()
        .find(|n| n.role() == Role::RadioButton && n.label() == Some("Emma, British"))
        .expect("the radio button of Emma");
    assert_eq!(emma.toggled(), Some(gpui::accesskit::Toggled::True));
    press(vcx, "tab");
    assert_eq!(focused(vcx), Some((Role::Button, "Done".to_owned())));
    press(vcx, "shift-tab");
    press(vcx, "shift-tab");
    assert_eq!(
        focused(vcx),
        Some((Role::Button, "Play a sample of Emma".to_owned()))
    );
}

#[test]
fn a_voice_to_download_says_its_name_and_its_download() {
    let mut cx = TestAppContext::single();
    let (_sheet, vcx) = open_picker(&mut cx);
    for _ in 0..3 {
        press(vcx, "down");
    }
    assert_eq!(
        focused(vcx),
        Some((Role::RadioButton, "Joe, American".to_owned()))
    );
    let nodes = tree(vcx);
    let node = nodes
        .values()
        .find(|n| n.role() == Role::RadioButton && n.label() == Some("Joe, American"))
        .expect("the radio button of Joe");
    assert!(node.is_disabled());
    assert_eq!(
        node.description(),
        Some("Not downloaded yet. Tab goes to its Download button.")
    );
    for (id, radio) in nodes.iter().filter(|(_, n)| n.role() == Role::RadioButton) {
        let buttons: Vec<String> = nodes_inside(&nodes, *id)
            .into_iter()
            .filter(|n| n.role() == Role::Button)
            .map(|n| name(&nodes, n))
            .collect();
        assert!(buttons.is_empty(), "{:?} holds {buttons:?}", radio.label());
    }
    press(vcx, "tab");
    assert_eq!(
        focused(vcx),
        Some((Role::Button, "Download Joe, 63 MB".to_owned()))
    );
    press(vcx, "shift-tab");
    press(vcx, "shift-tab");
    assert_eq!(
        focused(vcx),
        Some((Role::Button, "Play a sample of Joe".to_owned()))
    );
}

#[test]
fn the_picker_and_its_groups_say_what_they_are() {
    let mut cx = TestAppContext::single();
    let (_sheet, vcx) = open_picker(&mut cx);
    let nodes = tree(vcx);
    let dialog = nodes
        .values()
        .find(|n| n.role() == Role::Dialog)
        .expect("the dialog");
    assert_eq!(dialog.label(), Some("English voices"));
    assert!(
        dialog.description().is_some_and(|d| d
            .starts_with("English books use Heart, American, unless a book has its own voice.")
            && d.ends_with(
                "Up and Down move from voice to voice, and Space chooses one. \
                 The button before a voice plays its sample."
            )),
        "{:?}",
        dialog.description()
    );
    let groups: Vec<&str> = nodes
        .values()
        .filter(|n| n.role() == Role::RadioGroup)
        .filter_map(|n| n.label())
        .collect();
    assert!(groups.contains(&"Natural voices: ready"), "{groups:?}");
    assert!(
        groups.contains(&"Standard voices: 63 MB for each voice"),
        "{groups:?}"
    );
    let loose: Vec<&str> = nodes
        .values()
        .filter(|n| !matches!(n.role(), Role::Dialog | Role::RadioGroup))
        .filter_map(|n| n.label())
        .filter(|l| l.contains("for each voice") || l.contains("also adds"))
        .collect();
    assert!(loose.is_empty(), "{loose:?}");
}

#[test]
fn a_sample_of_an_audiobook_voice_that_fails_ends() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = open_audiobook_sheet_on(&mut cx, true);
    let play = "Play a sample of Heart";
    press(vcx, "tab");
    assert_eq!(focused(vcx), Some((Role::Button, play.to_owned())));
    press(vcx, "space");
    settle(vcx);
    assert_eq!(
        focused(vcx),
        Some((Role::Button, play.to_owned())),
        "the button of the failed sample shows Play again"
    );
    let toast = view.read_with(vcx, |v, _| {
        (v.state.notices.message.clone(), v.state.notices.is_error)
    });
    let said = "The sample did not play. the voice is gone".to_owned();
    assert_eq!(toast, (Some(said), true));
}

#[test]
fn the_voices_of_an_audiobook_are_one_tab_stop_that_the_arrows_choose() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = open_audiobook_sheet(&mut cx);
    let nodes = tree(vcx);
    let dialog = nodes
        .values()
        .find(|n| n.role() == Role::Dialog && n.label() == Some("Create audiobook"))
        .expect("the dialog Create audiobook");
    assert!(
        dialog
            .description()
            .is_some_and(|d| d.starts_with("The Keeper's Almanac · Wren Ashdown.")
                && d.contains("whole book")),
        "{:?}",
        dialog.description()
    );
    assert_eq!(
        focused(vcx),
        Some((Role::RadioButton, "Heart, American".to_owned()))
    );
    press(vcx, "down");
    assert_eq!(
        focused(vcx),
        Some((Role::RadioButton, "Bella, American".to_owned()))
    );
    assert_eq!(
        view.read_with(vcx, |v, _| v.state.book.audiobook_voice.clone())
            .as_deref(),
        Some("natural-bella")
    );
    let nodes = tree(vcx);
    let sample = nodes
        .values()
        .find(|n| n.role() == Role::Button && n.label() == Some("Play a sample of Bella"))
        .expect("the sample of Bella");
    assert_eq!(sample.toggled(), None, "a sample is no choice");
    press(vcx, "tab");
    assert_eq!(
        focused(vcx),
        Some((Role::Button, "Play a sample of Bella".to_owned()))
    );
    press(vcx, "tab");
    assert_eq!(focused(vcx), Some((Role::Button, "Cancel".to_owned())));
    press(vcx, "tab");
    let nodes = tree(vcx);
    let create = nodes
        .values()
        .find(|n| n.role() == Role::Button && n.label() == Some("Create audiobook"))
        .expect("the button Create audiobook");
    assert_eq!(
        create.description(),
        Some("Makes an audiobook of the whole book, in the voice with the check.")
    );
}

#[test]
fn the_voice_menu_of_the_player_bar_says_that_it_sets_the_voice_of_the_book() {
    let mut cx = TestAppContext::single();
    let chapter = chapter(PROSE, 4, vec![]);
    let book = reader_book("Middlemarch", &chapter, 3);
    let (view, vcx) = open_reader_a11y(&mut cx, stats_fake(), book, chapter, 1280., 800.);
    update_reader(&view, vcx, |r, _, cx| {
        r.model.listen.open = true;
        r.model.listen.voices = vec![british_voice_of(
            "natural-emma",
            "Emma",
            "British",
            VoiceQuality::Natural,
            true,
        )];
        r.popovers.listen_menu = Some(ryn_ui::reader::ListenMenu::Voice);
        cx.notify();
    });
    settle(vcx);
    let nodes = tree(vcx);
    let menu = nodes
        .values()
        .find(|n| n.role() == Role::Menu)
        .expect("the voice menu");
    assert_eq!(menu.label(), Some("Voice"));
    assert_eq!(
        menu.description(),
        Some("The voice that you choose here becomes the voice of this book.")
    );
}

pub fn apply_audiobook(
    view: &Entity<LibraryWindow>,
    vcx: &mut VisualTestContext,
    state: AudiobookState,
) {
    update(view, vcx, |v, _, cx| {
        let target = v.state.book_target().expect("a book is selected");
        v.state.apply_audiobook(&target, state);
        cx.notify();
    });
}

fn voice_to_choose() -> AudiobookState {
    let heart = natural_voice("natural-heart", "Heart", "American");
    let emma = natural_voice("natural-emma", "Emma", "British");
    AudiobookState::None {
        voice: Some(heart.clone()),
        voices: vec![heart, emma],
        kept: None,
        automatic: false,
    }
}

fn open_the_voice_sheet_from_a_right_click(
    cx: &mut TestAppContext,
    books: Fake,
    book: BookId,
) -> (Entity<LibraryWindow>, &mut VisualTestContext) {
    let (view, vcx) = open_with(cx, books);
    right_click_menu(&view, vcx, book);
    let nodes = tree(vcx);
    let (item, _) =
        find_with_id(&nodes, Role::MenuItem, "Create audiobook").expect("the item of the menu");
    a11y_press(vcx, item);
    settle(vcx);
    assert_eq!(names_of_role(vcx, Role::Dialog), ["Create audiobook"]);
    (view, vcx)
}

fn right_click_menu(view: &Entity<LibraryWindow>, vcx: &mut VisualTestContext, book: BookId) {
    let at = MenuSpot::Pointer(400, 300);
    update(view, vcx, |v, _, cx| v.open_book_menu(book, at, cx));
    apply_audiobook(view, vcx, voice_to_choose());
}

#[test]
fn the_voice_sheet_of_a_book_that_is_gone_does_not_open_for_the_next_book() {
    let mut cx = TestAppContext::single();
    let books = two_books();
    let details = books.details.clone();
    let (view, vcx) = open_the_voice_sheet_from_a_right_click(&mut cx, books, BookId(2));
    details.lock().unwrap().retain(|d| d.row.id != BookId(2));
    update(&view, vcx, |v, _, cx| v.refresh(cx));
    right_click_menu(&view, vcx, BookId(1));
    assert_eq!(names_of_role(vcx, Role::Dialog), [""; 0]);
}

#[test]
fn the_voice_sheet_of_a_book_that_another_window_reads_ahead_does_not_open_for_the_next_book() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = open_the_voice_sheet_from_a_right_click(&mut cx, two_books(), BookId(2));
    let creating = AudiobookState::Creating {
        percent: 1,
        seconds_left: None,
        voice_id: String::new(),
        voice: None,
        automatic: false,
    };
    apply_audiobook(&view, vcx, creating);
    right_click_menu(&view, vcx, BookId(1));
    assert_eq!(names_of_role(vcx, Role::Dialog), [""; 0]);
}

#[test]
fn the_alert_of_the_audiobook_of_a_book_that_is_gone_does_not_open_for_the_next_book() {
    let ready = || AudiobookState::Ready {
        bytes: 290_000_000,
        voice: "natural-heart".into(),
        voice_id: "natural-heart".into(),
        book_voice: None,
        automatic: false,
    };
    let mut cx = TestAppContext::single();
    let books = two_books();
    let details = books.details.clone();
    let (view, vcx) = open_with(&mut cx, books);
    update(&view, vcx, |v, _, cx| v.select_book(BookId(2), cx));
    apply_audiobook(&view, vcx, ready());
    click_on(vcx, "audiobook-remove");
    assert_eq!(names_of_role(vcx, Role::Dialog).len(), 1, "the alert");

    details.lock().unwrap().retain(|d| d.row.id != BookId(2));
    update(&view, vcx, |v, _, cx| v.refresh(cx));
    update(&view, vcx, |v, _, cx| v.select_book(BookId(1), cx));
    apply_audiobook(&view, vcx, ready());
    assert!(first_action(vcx).is_some(), "the page of the next book");
    assert_eq!(names_of_role(vcx, Role::Dialog), [""; 0]);
}

fn failed(voices: &[VoiceOption], kept: Option<u32>) -> AudiobookState {
    AudiobookState::Failed {
        message: "The disk is full.".into(),
        voice: voices.first().cloned(),
        voices: voices.to_vec(),
        automatic: false,
        kept,
    }
}

fn press_create_audiobook(vcx: &mut VisualTestContext) -> String {
    let nodes = tree(vcx);
    let (item, node) =
        find_with_id(&nodes, Role::MenuItem, "Create audiobook").expect("the item of the menu");
    let said = name(&nodes, node);
    a11y_press(vcx, item);
    settle(vcx);
    said
}

#[test]
fn create_audiobook_after_a_run_that_failed_names_the_voice_and_starts_again() {
    let heart = natural_voice("natural-heart", "Heart", "American");
    let mut cx = TestAppContext::single();
    let books = two_books();
    let created = books.audiobooks_created.clone();
    let (view, vcx) = open_with(&mut cx, books);
    right_click_menu(&view, vcx, BookId(1));
    apply_audiobook(&view, vcx, failed(&[heart], None));
    assert_eq!(
        press_create_audiobook(vcx),
        "Create audiobook, voice: Heart, American, Natural"
    );
    assert_eq!(*created.lock().unwrap(), [BookId(1)]);
}

#[test]
fn an_audiobook_of_a_narrated_book_makes_its_one_voice_the_voice_of_the_book() {
    let heart = natural_voice("natural-heart", "Heart", "American");
    let state = |kept| AudiobookState::None {
        voice: Some(heart.clone()),
        voices: vec![heart.clone()],
        automatic: true,
        kept,
    };
    let mut cx = TestAppContext::single();
    let mut middlemarch = detail(row(1, "Middlemarch", &["George Eliot"]));
    middlemarch.narrated = true;
    let books = Fake::new(vec![middlemarch]);
    let (edits, created) = (books.edits.clone(), books.audiobooks_created.clone());
    let (view, vcx) = open_with(&mut cx, books);
    right_click_menu(&view, vcx, BookId(1));
    apply_audiobook(&view, vcx, state(None));
    press_create_audiobook(vcx);
    update(&view, vcx, |v, _, cx| v.select_book(BookId(1), cx));
    update(&view, vcx, |v, w, cx| {
        v.set_book_tab(BookTab::Overview, w, cx)
    });
    apply_audiobook(&view, vcx, state(Some(12)));
    let nodes = tree(vcx);
    let (go_on, _) = nodes
        .iter()
        .find(|(_, n)| n.role() == Role::Button && name(&nodes, n) == "Continue")
        .expect("the button Continue");
    a11y_press(vcx, *go_on);
    settle(vcx);
    let written = BookEdit {
        voice: Some(Some("natural-heart".into())),
        ..BookEdit::default()
    };
    assert_eq!(
        *edits.lock().unwrap(),
        [(BookId(1), written.clone()), (BookId(1), written)]
    );
    assert_eq!(*created.lock().unwrap(), [BookId(1), BookId(1)]);
}

#[test]
fn create_audiobook_after_a_run_that_failed_asks_for_the_voice_and_says_what_goes() {
    let heart = natural_voice("natural-heart", "Heart", "American");
    let emma = natural_voice("natural-emma", "Emma", "British");
    let mut cx = TestAppContext::single();
    let books = two_books();
    let created = books.audiobooks_created.clone();
    let (view, vcx) = open_with(&mut cx, books);
    right_click_menu(&view, vcx, BookId(1));
    apply_audiobook(&view, vcx, failed(&[heart, emma], Some(12)));
    assert_eq!(
        press_create_audiobook(vcx),
        "Create audiobook…, voice: Heart, American, Natural"
    );
    let sheet = find_node(vcx, Role::Dialog, "Create audiobook").expect("the sheet of the voices");
    let said = sheet.description().unwrap_or_default().to_owned();
    assert!(said.contains("the 12% made in Heart goes"), "{said}");
    click_on(vcx, "audiobook-voice-create");
    assert_eq!(*created.lock().unwrap(), [BookId(1)]);
}

pub(crate) fn another_mac_to_read() -> Connection {
    Connection {
        target: Target::AnotherMac {
            address: "192.168.1.20:7313".into(),
        },
        level: Some(Level::Reading),
        ..Connection::this_mac("Study")
    }
}

#[test]
fn create_audiobook_of_a_book_that_the_user_can_only_read_starts_in_the_voice_of_the_book() {
    let mut cx = TestAppContext::single();
    let mut books = two_books();
    books.connection = another_mac_to_read();
    let created = books.audiobooks_created.clone();
    let (view, vcx) = open_with(&mut cx, books);
    right_click_menu(&view, vcx, BookId(1));
    assert_eq!(
        press_create_audiobook(vcx),
        "Create audiobook, voice: Heart, American, Natural"
    );
    assert_eq!(names_of_role(vcx, Role::Dialog), [""; 0]);
    assert_eq!(*created.lock().unwrap(), [BookId(1)]);
}

#[test]
fn a_voice_for_a_book_that_the_user_can_only_read_holds_while_the_user_listens() {
    let mut cx = TestAppContext::single();
    let mut fake = middlemarch();
    fake.connection = another_mac_to_read();
    let voices = vec![
        natural_voice("natural-heart", "Heart", "American"),
        natural_voice("natural-emma", "Emma", "British"),
    ];
    let english = SpeakLanguage {
        language: "en".into(),
        voice: voices.first().cloned(),
        chosen: false,
        voices: voices.clone(),
        offer: None,
    };
    fake.speak_languages = [("en".to_owned(), english)].into();
    *fake.listening.lock().unwrap() = Some(ListenState {
        status: ListenStatus::Playing,
        end: 10,
        narration: true,
        narrated: true,
        ..ListenState::default()
    });
    let (edits, controls) = (fake.edits.clone(), fake.listen_controls.clone());
    let chapter = chapter(PROSE, 2, vec![]);
    let book = reader_book("Middlemarch", &chapter, 0);
    let (view, vcx) = open_reader_a11y(&mut cx, fake, book, chapter, WIDTH, HEIGHT);
    update_reader(&view, vcx, |r, _, cx| r.toggle_listen(cx));
    let_the_voice_go_on(vcx);
    for (choice, control) in [
        (
            "Emma, British, Natural",
            ListenControl::Voice("natural-emma".into()),
        ),
        ("Narration", ListenControl::Narration),
    ] {
        click_on(vcx, "listen-voice");
        let_the_voice_go_on(vcx);
        let nodes = tree(vcx);
        let menu = labeled(&nodes, Role::Menu, "Voice").expect("the menu of the voices");
        assert_eq!(menu.description(), None);
        let (item, _) = find_with_id(&nodes, Role::MenuItemRadio, choice).expect(choice);
        a11y_press(vcx, item);
        let_the_voice_go_on(vcx);
        assert_eq!(controls.lock().unwrap().last(), Some(&control));
    }
    assert!(edits.lock().unwrap().is_empty());
    let notice = read_reader(&view, vcx, |r| {
        r.model.doc.notices.shown().map(|n| n.text.clone())
    });
    assert_eq!(notice, None);
}

#[test]
fn the_reader_knows_that_the_user_can_only_read_before_the_other_computer_answers() {
    let mut cx = TestAppContext::single();
    let mut fake = middlemarch();
    fake.connection = another_mac_to_read();
    *fake.listening.lock().unwrap() = Some(ListenState {
        status: ListenStatus::Playing,
        end: 10,
        ..ListenState::default()
    });
    let on_book_voice = fake.on_book_voice.clone();
    let chapter = chapter(PROSE, 2, vec![]);
    let book = reader_book("Middlemarch", &chapter, 0);
    let (view, vcx) = open_reader(&mut cx, fake, book, chapter, WIDTH, HEIGHT);

    let shown = Arc::new(Mutex::new(false));
    let seen = shown.clone();
    let reader = view.read_with(vcx, |v, _| v.reader.clone().unwrap());
    let _watch = vcx.update(|_, cx| {
        cx.observe(&reader, move |reader, cx| {
            *seen.lock().unwrap() = reader.read(cx).model.listen.read_only;
        })
    });
    let before_the_answer = Arc::new(Mutex::new(None));
    let (others, noted) = (vcx.executor(), before_the_answer.clone());
    *on_book_voice.lock().unwrap() = Some(Box::new(move || {
        others.run_until_parked();
        *noted.lock().unwrap() = Some(*shown.lock().unwrap());
    }));
    update_reader(&view, vcx, |r, _, cx| r.toggle_listen(cx));
    let_the_voice_go_on(vcx);
    assert_eq!(
        *before_the_answer.lock().unwrap(),
        Some(true),
        "while the other computer looks for its voice, the reader knows that its menu sets no book"
    );
}

struct RefusingVoices;

const REFUSED: &str = "The disk is full.";

impl PartialBackend for RefusingVoices {
    fn libraries(&self) -> ApiResult<Vec<LibraryInfo>> {
        Ok(Vec::new())
    }
    fn speak_settings(&self, _: &[String]) -> ApiResult<SpeakSettings> {
        Ok(english_voices())
    }
    fn set_language_voice(&self, _: &str, _: Option<&str>) -> ApiResult<()> {
        Err(ApiError::other(REFUSED))
    }
    fn download_voice_pack(&self, _: &str) -> ApiResult<()> {
        Err(ApiError::other(REFUSED))
    }
    fn remove_voice_pack(&self, _: &str) -> ApiResult<()> {
        Err(ApiError::other(REFUSED))
    }
    fn play_voice_sample(&self, _: &str) -> ApiResult<()> {
        Err(ApiError::other(REFUSED))
    }
}

#[derive(Default)]
struct VoicesOfAFullDisk {
    has_space: Mutex<bool>,
}

impl VoicesOfAFullDisk {
    fn saves(&self) -> ApiResult<()> {
        match *self.has_space.lock().unwrap() {
            true => Ok(()),
            false => Err(ApiError::other(REFUSED)),
        }
    }
}

impl PartialBackend for VoicesOfAFullDisk {
    fn libraries(&self) -> ApiResult<Vec<LibraryInfo>> {
        Ok(Vec::new())
    }
    fn speak_settings(&self, _: &[String]) -> ApiResult<SpeakSettings> {
        Ok(english_voices())
    }
    fn set_language_voice(&self, _: &str, _: Option<&str>) -> ApiResult<()> {
        self.saves()
    }
    fn download_voice_pack(&self, _: &str) -> ApiResult<()> {
        self.saves()
    }
    fn play_voice_sample(&self, _: &str) -> ApiResult<()> {
        self.saves()
    }
}

#[test]
fn only_a_second_try_of_a_download_in_the_voice_picker_ends_its_failure() {
    let mut cx = TestAppContext::single();
    let backend = Arc::new(VoicesOfAFullDisk::default());
    let (_sheet, vcx) = open_picker_on(&mut cx, backend.clone());
    let not_started = "The download did not start. The disk is full.";
    for (role, start, said) in [
        (Role::Button, "Download Joe", Some(not_started)),
        (Role::RadioButton, "Emma, British", Some(not_started)),
        (Role::Button, "Play a sample of Heart", Some(not_started)),
        (Role::Button, "Download Joe", None),
    ] {
        let nodes = tree(vcx);
        let (id, _) = find_with_id(&nodes, role, start).expect(start);
        a11y_press(vcx, id);
        settle(vcx);
        let said: Vec<&str> = said.into_iter().collect();
        assert_eq!(names_of_role(vcx, Role::Alert), said, "{start}");
        *backend.has_space.lock().unwrap() = true;
    }
}

#[test]
fn a_step_of_the_voice_picker_that_fails_says_why_over_the_sheet() {
    let steps: [(&[(Role, &str)], &str); 4] = [
        (
            &[
                (Role::Button, "Remove the Natural voices"),
                (Role::Button, "Remove"),
            ],
            "The voices were not removed. The disk is full.",
        ),
        (
            &[(Role::RadioButton, "Emma, British")],
            "The setting was not saved. The disk is full.",
        ),
        (
            &[(Role::Button, "Download Joe")],
            "The download did not start. The disk is full.",
        ),
        (
            &[(Role::Button, "Play a sample of Heart")],
            "The sample did not play. The disk is full.",
        ),
    ];
    let mut cx = TestAppContext::single();
    let (_sheet, vcx) = open_picker_on(&mut cx, Arc::new(RefusingVoices));
    for (step, said) in steps {
        assert_eq!(names_of_role(vcx, Role::Alert), [""; 0]);
        for (role, start) in step {
            let nodes = tree(vcx);
            let (id, _) = find_with_id(&nodes, *role, start).expect(start);
            a11y_press(vcx, id);
            settle(vcx);
        }
        assert_eq!(names_of_role(vcx, Role::Alert), [said], "{step:?}");
        assert!(find_node(vcx, Role::Dialog, "English voices").is_some());
        assert!(tab_to_role_named(vcx, Role::Button, "Dismiss"));
        press(vcx, "space");
        assert_eq!(names_of_role(vcx, Role::Alert), [""; 0], "{step:?}");
        let focus = focused(vcx).map(|(role, _)| role);
        assert_eq!(focus, Some(Role::RadioButton), "{step:?}");
    }
}
