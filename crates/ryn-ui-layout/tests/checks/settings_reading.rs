use crate::common;

use std::collections::HashMap;
use std::sync::{Arc, Mutex};

use common::*;
use gpui::accesskit::{Node, NodeId, Role, Toggled};
use gpui::{Entity, TestAppContext, VisualTestContext, px, size};
use ryn_api::*;
use ryn_ui::settings::{SettingsMenu, SettingsWindow};
use ryn_view::settings::state::Tab;

fn open_reading(cx: &mut TestAppContext, less_motion: bool) -> &mut VisualTestContext {
    open_reading_with(
        cx,
        Accessibility {
            less_motion: Some(less_motion),
            ..Accessibility::default()
        },
    )
}

fn open_reading_with(
    cx: &mut TestAppContext,
    accessibility: Accessibility,
) -> &mut VisualTestContext {
    install_with(cx, accessibility);
    open_reading_of(cx, Fake::new(vec![]))
}

fn install_with(cx: &mut TestAppContext, accessibility: Accessibility) {
    cx.update(|cx| {
        ryn_ui::install(cx);
        let appearance = Appearance {
            accessibility,
            ..Appearance::default()
        };
        ryn_ui::theme::apply(appearance, cx);
    });
}

fn open_reading_of(cx: &mut TestAppContext, fake: Fake) -> &mut VisualTestContext {
    let backend = Arc::new(fake);
    let (_view, vcx) = cx
        .add_window_view(move |window, cx| SettingsWindow::new(backend, Tab::Reading, window, cx));
    vcx.simulate_resize(size(px(880.), px(1100.)));
    vcx.update(|window, _| window.set_a11y_forced(true));
    settle(vcx);
    vcx
}

fn page_colours(vcx: &mut VisualTestContext) -> Vec<(String, bool)> {
    let nodes: HashMap<NodeId, Node> = vcx
        .update(|window, _| window.a11y_nodes())
        .into_iter()
        .collect();
    let Some(group) = nodes
        .values()
        .find(|n| n.role() == Role::RadioGroup && n.label() == Some("Page colour"))
    else {
        return Vec::new();
    };
    group
        .children()
        .iter()
        .filter_map(|c| nodes.get(c))
        .filter(|n| n.role() == Role::RadioButton)
        .map(|n| {
            let name = n.label().unwrap_or_default().to_owned();
            (name, n.toggled() == Some(Toggled::True))
        })
        .collect()
}

#[test]
fn stronger_contrast_shows_high_contrast_as_the_page_colour() {
    let mut cx = TestAppContext::single();
    let strong = Accessibility {
        stronger_contrast: Some(true),
        ..Accessibility::default()
    };
    let vcx = open_reading_with(&mut cx, strong);
    let chosen: Vec<String> = page_colours(vcx)
        .into_iter()
        .filter_map(|(name, on)| on.then_some(name))
        .collect();
    assert_eq!(chosen, ["High contrast"]);
}

#[test]
fn settings_reading_chooses_the_page_colour() {
    let mut cx = TestAppContext::single();
    let vcx = open_reading(&mut cx, false);
    let names: Vec<String> = page_colours(vcx).into_iter().map(|(n, _)| n).collect();
    assert_eq!(names, ["App", "Light", "Sepia", "Dark", "High contrast"]);
    let chosen = |vcx: &mut VisualTestContext| {
        page_colours(vcx)
            .into_iter()
            .filter(|(_, on)| *on)
            .map(|(n, _)| n)
            .collect::<Vec<_>>()
    };
    assert_eq!(chosen(vcx), ["App"]);
    let mut reached = false;
    for _ in 0..80 {
        vcx.simulate_keystrokes("tab");
        settle(vcx);
        let focused = vcx.update(|window, _| window.a11y_focus());
        let nodes: HashMap<NodeId, Node> = vcx
            .update(|window, _| window.a11y_nodes())
            .into_iter()
            .collect();
        if focused
            .and_then(|f| nodes.get(&f))
            .is_some_and(|n| n.role() == Role::RadioButton && n.label() == Some("App"))
        {
            reached = true;
            break;
        }
    }
    assert!(reached, "Tab reaches the chosen page colour");
    vcx.simulate_keystrokes("right");
    settle(vcx);
    assert_eq!(chosen(vcx), ["Light"]);
}

#[test]
fn with_less_motion_animation_says_that_pages_fade() {
    let mut cx = TestAppContext::single();
    let vcx = open_reading(&mut cx, true);
    assert!(
        vcx.debug_bounds("settings-less-motion-fades").is_some(),
        "the note under Page turn"
    );
}

#[test]
fn with_less_motion_a_page_turn_of_none_has_no_note_that_pages_fade() {
    let mut cx = TestAppContext::single();
    let less_motion = Accessibility {
        less_motion: Some(true),
        ..Accessibility::default()
    };
    install_with(&mut cx, less_motion);
    let mut fake = Fake::new(vec![]);
    fake.reader_settings.page_turn = PageTurn::None;
    let vcx = open_reading_of(&mut cx, fake);
    assert!(shows_words(vcx, "Page turn"), "the control shows");
    assert!(!shows_words(vcx, "pages fade"));
}

#[test]
fn without_less_motion_animation_has_no_note() {
    let mut cx = TestAppContext::single();
    let vcx = open_reading(&mut cx, false);
    assert!(vcx.debug_bounds("settings-less-motion-fades").is_none());
}

#[test]
fn the_size_slider_shows_the_size_in_points() {
    let mut cx = TestAppContext::single();
    let vcx = open_reading(&mut cx, false);
    let points = vcx
        .debug_bounds("settings-size-points")
        .expect("the points beside the Size slider");
    let preview = bounds(vcx, "reader-preview");
    assert!(
        f(points.right()) <= f(preview.right()) + 0.5,
        "the points stay inside the column: {points:?} {preview:?}"
    );
    let nodes: HashMap<NodeId, Node> = vcx
        .update(|window, _| window.a11y_nodes())
        .into_iter()
        .collect();
    // A run of text on Linux and Windows, a label on macOS.
    let drawn = |n: &Node| matches!(n.role(), Role::TextRun | Role::Label);
    assert!(
        nodes
            .values()
            .any(|n| drawn(n) && n.value() == Some("19 pt")),
        "the default size reads 19 pt"
    );
}

fn open_larger(
    cx: &mut TestAppContext,
    larger_text: LargerText,
    font_size: Option<f32>,
) -> (Arc<Mutex<Option<ReaderSettings>>>, &mut VisualTestContext) {
    install_with(
        cx,
        Accessibility {
            larger_text,
            ..Accessibility::default()
        },
    );
    let mut fake = Fake::new(vec![]);
    fake.reader_settings.font_size = font_size;
    let stored = fake.stored_reader.clone();
    (stored, open_reading_of(cx, fake))
}

#[test]
fn with_larger_text_the_size_slider_starts_at_the_size_that_the_books_have() {
    for (larger, font_size, shown, key, next) in [
        (LargerText::Percent200, None, "36 pt", "left", 35.),
        (LargerText::Percent125, None, "23.8 pt", "right", 24.),
        (LargerText::Percent125, None, "23.8 pt", "left", 23.),
        (LargerText::Percent200, Some(20.), "20 pt", "left", 19.),
        (LargerText::Off, None, "19 pt", "right", 20.),
    ] {
        let mut cx = TestAppContext::single();
        let (stored, vcx) = open_larger(&mut cx, larger, font_size);
        let slider = node_of(&tree(vcx), Role::Slider, "Text size in points");
        assert_eq!(slider.value(), Some(shown));
        let points = f64::from(
            ReaderSettings {
                font_size,
                ..Default::default()
            }
            .screen_size(larger.zoom()),
        );
        assert_eq!(slider.numeric_value(), Some(points));
        assert!(
            times_said(&tree(vcx), shown) > 1,
            "the points beside the slider"
        );
        assert!(tab_to_role_named(vcx, Role::Slider, "Text size in points"));
        press(vcx, key);
        let size = stored.lock().unwrap().map(|reader| reader.font_size);
        assert_eq!(size, Some(Some(next)), "{shown} {key}");
    }
}

#[test]
fn with_larger_text_the_sample_has_the_size_that_the_books_have() {
    let height = |font_size| {
        let mut cx = TestAppContext::single();
        let (_, vcx) = open_larger(&mut cx, LargerText::Percent200, font_size);
        bounds(vcx, "reader-preview").size.height
    };
    assert_eq!(height(None), height(Some(ReaderSettings::MAX_FONT_SIZE)));
    assert!(height(Some(19.)) < height(None));
}

struct GermanOffer;

impl PartialBackend for GermanOffer {
    fn libraries(&self) -> ApiResult<Vec<LibraryInfo>> {
        Ok(Vec::new())
    }
    fn speak_settings(&self, _: &[String]) -> ApiResult<SpeakSettings> {
        let voice = |id: &str, name: &str, quality: VoiceQuality| VoiceOption {
            id: id.into(),
            name: name.into(),
            tag: "de-DE".into(),
            accent: "German".into(),
            quality,
            pack: id.into(),
            ready: false,
            prepares_ahead: false,
            min_words: 0,
        };
        Ok(SpeakSettings {
            languages: vec![SpeakLanguage {
                language: "de".into(),
                voice: None,
                chosen: false,
                voices: vec![
                    voice("natural-de", "Jürgen", VoiceQuality::Natural),
                    voice("standard-thorsten", "Thorsten", VoiceQuality::Standard),
                ],
                offer: Some(VoicePack {
                    id: "natural-de".into(),
                    quality: VoiceQuality::Natural,
                    languages: vec!["de".into()],
                    size: 160_000_000,
                    state: DictionaryState::NotDownloaded,
                    kept: 0,
                }),
            }],
            ..SpeakSettings::default()
        })
    }
}

#[test]
fn a_language_without_a_ready_voice_opens_its_voices_from_settings() {
    let mut cx = TestAppContext::single();
    cx.update(|cx| {
        ryn_ui::install(cx);
        ryn_ui::theme::apply(Appearance::default(), cx);
    });
    let (_view, vcx) = cx.add_window_view(move |window, cx| {
        SettingsWindow::new(Arc::new(GermanOffer), Tab::Reading, window, cx)
    });
    vcx.simulate_resize(size(px(880.), px(2000.)));
    settle(vcx);
    assert!(vcx.debug_bounds("speak-picker").is_none());
    let voices = bounds(vcx, "speak-voices-0");
    vcx.simulate_click(voices.center(), gpui::Modifiers::none());
    settle(vcx);
    assert!(
        vcx.debug_bounds("speak-picker").is_some(),
        "Voices… opens the voice picker"
    );
}

struct DutchDownload;

impl PartialBackend for DutchDownload {
    fn libraries(&self) -> ApiResult<Vec<LibraryInfo>> {
        Ok(Vec::new())
    }
    fn speak_settings(&self, _: &[String]) -> ApiResult<SpeakSettings> {
        Ok(SpeakSettings {
            languages: vec![SpeakLanguage {
                language: "nl".into(),
                voice: None,
                chosen: false,
                voices: vec![VoiceOption {
                    id: "standard-nl".into(),
                    name: "Rdh".into(),
                    tag: "nl-NL".into(),
                    accent: "Dutch".into(),
                    quality: VoiceQuality::Standard,
                    pack: "standard-nl".into(),
                    ready: false,
                    prepares_ahead: false,
                    min_words: 0,
                }],
                offer: Some(VoicePack {
                    id: "standard-nl".into(),
                    quality: VoiceQuality::Standard,
                    languages: vec!["nl".into()],
                    size: 64_000_000,
                    state: DictionaryState::Downloading {
                        done: 40_000_000,
                        total: Some(64_000_000),
                        seconds_left: Some(60),
                    },
                    kept: 0,
                }),
            }],
            ..SpeakSettings::default()
        })
    }
}

#[test]
fn the_download_line_of_a_voice_shrinks_its_bar_as_the_board() {
    let mut cx = TestAppContext::single();
    cx.update(|cx| {
        ryn_ui::install(cx);
        ryn_ui::theme::apply(Appearance::default(), cx);
    });
    let (_view, vcx) = cx.add_window_view(move |window, cx| {
        SettingsWindow::new(Arc::new(DutchDownload), Tab::Reading, window, cx)
    });
    vcx.simulate_resize(size(px(880.), px(2000.)));
    settle(vcx);
    let bar = bounds(vcx, "progress-line-bar");
    let label = bounds(vcx, "progress-line-label");
    let voices = bounds(vcx, "speak-voices-0");
    assert!(
        label.right() <= voices.left(),
        "{label:?} reaches {voices:?}"
    );
    assert_eq!(f(label.left()) - f(bar.right()), 8., "{bar:?} {label:?}");
    let settings = DutchDownload.speak_settings(&[]).expect("the settings");
    let rows = ryn_view::listen::model::speak_rows(&settings);
    let ryn_view::download_line::DownloadLine::Progress(_, text) = &rows[0].line else {
        panic!("the row downloads: {:?}", rows[0].line);
    };
    let line = 0.6 * 12.5 * text.chars().count() as f32;
    assert!(f(label.size.width) < line, "one line: {label:?}");
    assert!(f(label.size.height) >= 2. * 17., "two lines: {label:?}");
    assert!(f(bar.size.width) < 120., "the bar keeps 120 px: {bar:?}");
    let word = 0.6 * 12.5 * 8.;
    assert!(f(label.size.width) >= word - 0.5, "a word cut: {label:?}");
    if f(label.size.width) > word + 0.5 {
        let (bar_share, label_share) = (
            (120. - f(bar.size.width)) / 120.,
            (line - f(label.size.width)) / line,
        );
        assert!(
            (bar_share - label_share).abs() < 0.02,
            "{bar:?} and {label:?} shrink by {bar_share} and {label_share}"
        );
    }
}

fn with_speak(view: &Entity<SettingsWindow>, vcx: &mut VisualTestContext, chosen: VoiceOption) {
    view.update_in(vcx, |v, _, cx| {
        v.state.speak = SpeakSettings {
            languages: vec![
                SpeakLanguage {
                    language: "en".into(),
                    voice: Some(chosen.clone()),
                    chosen: true,
                    voices: vec![chosen],
                    offer: None,
                },
                SpeakLanguage {
                    language: "ta".into(),
                    voice: None,
                    chosen: false,
                    voices: vec![],
                    offer: None,
                },
            ],
            ..SpeakSettings::default()
        };
        cx.notify();
    });
    settle(vcx);
}

#[test]
fn the_font_button_says_only_its_menu_and_the_tab_says_the_page_colour() {
    let mut cx = TestAppContext::single();
    let (_view, vcx) = open_settings(&mut cx, middlemarch(), Tab::Reading);
    let nodes = tree(vcx);
    let font = description_of(&nodes, Role::Button, "Font: Literata");
    assert!(!font.contains("page colour"), "{font:?}");
    assert_eq!(font, "Opens a menu of choices.");
    let reading = description_of(&nodes, Role::Tab, "Reading");
    assert!(
        reading.contains("voices") && reading.contains("page colour"),
        "{reading:?}"
    );
}

#[test]
fn each_line_of_speak_is_a_sentence_said_once() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = open_settings(&mut cx, middlemarch(), Tab::Reading);
    with_speak(
        &view,
        vcx,
        natural_voice("natural-heart", "Heart", "American"),
    );
    let nodes = tree(vcx);
    assert_eq!(times_said(&nodes, "English: Heart"), 1);
    assert_eq!(
        description_of(&nodes, Role::Button, "Change the voice for English…"),
        "English: Heart, American, Natural."
    );
    assert_eq!(
        description_of(&nodes, Role::Button, "Play a sample of the English voice"),
        ""
    );
    let tamil = read_texts(&nodes, "Tamil");
    assert_eq!(tamil, ["No voices for Tamil yet."], "{tamil:?}");
}

#[test]
fn the_voice_of_a_language_says_its_accent() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = open_settings(&mut cx, middlemarch(), Tab::Reading);
    with_speak(
        &view,
        vcx,
        natural_voice("natural-george", "George", "British"),
    );
    let nodes = tree(vcx);
    let change = description_of(&nodes, Role::Button, "Change the voice for English…");
    assert!(change.starts_with("English: George, British"), "{change:?}");
}

fn dictionary(name: &str, state: DictionaryState) -> DictionaryInfo {
    DictionaryInfo {
        name: name.into(),
        state,
        downloadable: true,
        download_size: Some(40_000_000),
        disk_size: Some(120_000_000),
        kept: 0,
        installed_at: None,
        language: Some("English".into()),
        attribution: None,
    }
}

#[test]
fn the_text_size_slider_gives_its_value_in_points() {
    let mut cx = TestAppContext::single();
    let (_view, vcx) = open_settings(&mut cx, middlemarch(), Tab::Reading);
    let nodes = tree(vcx);
    let slider = labeled(&nodes, Role::Slider, "Text size in points")
        .expect("the slider Text size in points");
    let reader = ReaderSettings::default();
    assert_eq!(slider.numeric_value(), Some(f64::from(reader.size())));
    assert_eq!(
        slider.min_numeric_value(),
        Some(f64::from(ReaderSettings::MIN_FONT_SIZE))
    );
    assert_eq!(
        slider.max_numeric_value(),
        Some(f64::from(ReaderSettings::MAX_FONT_SIZE))
    );
}

#[test]
fn the_letters_beside_the_size_slider_are_not_read() {
    let mut cx = TestAppContext::single();
    let (_view, vcx) = open_settings(&mut cx, middlemarch(), Tab::Reading);
    let nodes = tree(vcx);
    let letters: Vec<&Node> = nodes
        .values()
        .filter(|n| n.label() == Some("A") || n.value() == Some("A"))
        .collect();
    assert!(letters.is_empty(), "{letters:?}");
}

#[test]
fn a_button_that_opens_a_menu_says_its_setting_and_its_value() {
    let mut cx = TestAppContext::single();
    let (_view, vcx) = open_settings(&mut cx, middlemarch(), Tab::Reading);
    let nodes = tree(vcx);
    let font = labeled(&nodes, Role::Button, "Font: Literata").expect("the button Font");
    assert!(font.description().is_some_and(|d| !d.is_empty()));
    let turn = format!(
        "Page turn animation: {}",
        ReaderSettings::default().page_turn.label()
    );
    let turn = labeled(&nodes, Role::Button, &turn).expect("the button of the page turns");
    assert!(turn.description().is_some_and(|d| !d.is_empty()));
}

#[test]
fn the_font_menu_opens_on_the_chosen_font_with_its_whole_name() {
    let mut cx = TestAppContext::single();
    let mut backend = middlemarch();
    backend.reader_settings.font = ReaderFont::Atkinson;
    let (view, vcx) = open_settings(&mut cx, backend, Tab::Reading);
    view.update_in(vcx, |v, _, cx| v.toggle_menu(SettingsMenu::Font, cx));
    settle(vcx);
    assert_eq!(
        focused(vcx),
        Some((Role::MenuItemRadio, "Atkinson Hyperlegible".to_owned()))
    );
}

#[test]
fn the_pages_are_one_tab_stop_that_the_arrows_choose() {
    let two = "Two pages when the window is wide";
    let one = "Always one page";
    let mut cx = TestAppContext::single();
    let (view, vcx) = open_settings(&mut cx, middlemarch(), Tab::Reading);
    let start = tab_to_one_of(vcx, Role::RadioButton, &[two, one]).expect("Tab reaches the pages");
    press(vcx, "tab");
    let next = focused(vcx);
    assert!(
        next.as_ref()
            .is_none_or(|(r, n)| *r != Role::RadioButton || (n != two && n != one)),
        "Tab leaves the choice: {next:?}"
    );
    press(vcx, "shift-tab");
    assert_eq!(focused(vcx), Some((Role::RadioButton, start.clone())));
    press(vcx, "down");
    let other = if start == two { one } else { two };
    assert_eq!(focused(vcx), Some((Role::RadioButton, other.to_owned())));
    let always_one = view.read_with(vcx, |v, _| v.state.reader.always_one_page);
    assert_eq!(always_one, other == one);
}

#[test]
fn the_buttons_of_a_language_of_speak_say_the_language() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = open_settings(&mut cx, middlemarch(), Tab::Reading);
    let voice = VoiceOption {
        id: "natural-heart".into(),
        name: "Heart".into(),
        tag: "en-US".into(),
        accent: "American".into(),
        quality: VoiceQuality::Natural,
        pack: "natural".into(),
        ready: true,
        prepares_ahead: false,
        min_words: 0,
    };
    view.update_in(vcx, |v, _, cx| {
        v.state.speak = SpeakSettings {
            languages: vec![SpeakLanguage {
                language: "en".into(),
                voice: Some(voice.clone()),
                chosen: false,
                voices: vec![voice],
                offer: None,
            }],
            ..SpeakSettings::default()
        };
        cx.notify();
    });
    settle(vcx);
    let buttons = names_of(&tree(vcx), Role::Button);
    for wanted in [
        "Change the voice for English…",
        "Play a sample of the English voice",
    ] {
        assert!(
            buttons.iter().any(|b| b == wanted),
            "no {wanted} in {buttons:?}"
        );
    }
}

#[test]
fn a_sample_of_speak_that_fails_ends() {
    let mut cx = TestAppContext::single();
    let mut backend = middlemarch();
    backend.failing_sample = true;
    let (view, vcx) = open_settings(&mut cx, backend, Tab::Reading);
    let voice = VoiceOption {
        id: "natural-heart".into(),
        name: "Heart".into(),
        tag: "en-US".into(),
        accent: "American".into(),
        quality: VoiceQuality::Natural,
        pack: "natural".into(),
        ready: true,
        prepares_ahead: false,
        min_words: 0,
    };
    view.update_in(vcx, |v, _, cx| {
        v.state.speak = SpeakSettings {
            languages: vec![SpeakLanguage {
                language: "en".into(),
                voice: Some(voice.clone()),
                chosen: false,
                voices: vec![voice],
                offer: None,
            }],
            ..SpeakSettings::default()
        };
        cx.notify();
    });
    settle(vcx);
    let play = "Play a sample of the English voice";
    assert!(tab_to_role_named(vcx, Role::Button, play));
    press(vcx, "space");
    settle(vcx);
    assert!(
        !view.read_with(vcx, |v, _| v.state.speak_sample.plays("natural-heart")),
        "the failed sample does not play"
    );
    assert_eq!(
        focused(vcx),
        Some((Role::Button, play.to_owned())),
        "the button of the failed sample shows Play again"
    );
    assert_eq!(
        view.read_with(vcx, |v, _| v.state.message.clone()),
        Some("the voice is gone".to_owned())
    );
}

#[test]
fn the_line_spacing_and_the_margins_say_the_word_and_the_place_of_their_stop() {
    let reader = ReaderSettings::default();
    let mut cx = TestAppContext::single();
    let (_view, vcx) = open_settings(&mut cx, middlemarch(), Tab::Reading);
    let nodes = tree(vcx);
    for (wanted, word) in [
        ("Line spacing", reader.line_spacing.label()),
        ("Margins", reader.margins.label()),
    ] {
        let slider = labeled(&nodes, Role::Slider, wanted).unwrap_or_else(|| {
            panic!("no slider {wanted} in {:?}", names_of(&nodes, Role::Slider))
        });
        let words = format!("{word}, 2 of 3");
        assert_eq!(slider.value(), Some(words.as_str()), "{wanted}");
        assert_eq!(slider.numeric_value(), Some(1.0), "{wanted}");
        assert_eq!(slider.min_numeric_value(), Some(0.0), "{wanted}");
        assert_eq!(slider.max_numeric_value(), Some(2.0), "{wanted}");
    }
    tab_to_one_of(vcx, Role::Slider, &["Line spacing"]).expect("Tab reaches the line spacing");
    press(vcx, "right");
    let nodes = tree(vcx);
    let slider = labeled(&nodes, Role::Slider, "Line spacing").expect("the line spacing");
    assert_eq!(slider.numeric_value(), Some(2.0));
    assert!(
        slider.value().is_some_and(|v| v.ends_with(", 3 of 3")),
        "{:?}",
        slider.value()
    );
}

#[test]
fn the_sample_of_the_preview_is_not_read() {
    let mut cx = TestAppContext::single();
    let (_view, vcx) = open_settings(&mut cx, middlemarch(), Tab::Reading);
    let nodes = tree(vcx);
    let read = read_texts(&nodes, "unhistoric acts");
    assert!(read.is_empty(), "{read:?}");
}

#[test]
fn a_dictionary_is_a_group_with_its_line_as_its_description() {
    let mut cx = TestAppContext::single();
    let mut backend = middlemarch();
    backend.dictionaries = vec![dictionary(
        "Open English WordNet",
        DictionaryState::NotDownloaded,
    )];
    let (_view, vcx) = open_settings(&mut cx, backend, Tab::Reading);
    let nodes = tree(vcx);
    let group = labeled(&nodes, Role::Group, "Open English WordNet").unwrap_or_else(|| {
        panic!(
            "no group Open English WordNet in {:?}",
            names_of(&nodes, Role::Group)
        )
    });
    assert!(
        group
            .description()
            .is_some_and(|d| d.contains("for offline use")),
        "{:?}",
        group.description()
    );
    let read = read_texts(&nodes, "for offline use");
    assert!(
        read.is_empty(),
        "the line is read once, as the description: {read:?}"
    );
    let look_up = labeled(&nodes, Role::Group, "Look up").expect("the group Look up");
    assert_eq!(look_up.description(), Some("First one that has the word"));
}

#[test]
fn turning_pages_says_both_of_its_parts() {
    let mut cx = TestAppContext::single();
    let (_view, vcx) = open_settings(&mut cx, middlemarch(), Tab::Reading);
    let nodes = tree(vcx);
    let row = labeled(&nodes, Role::Group, "Turning pages").expect("the row Turning pages");
    let description = row.description().unwrap_or_default();
    assert!(
        description.contains("animation") && description.contains("click"),
        "{description:?}"
    );
    let read = read_texts(&nodes, "Slide, Cover");
    assert!(read.is_empty(), "{read:?}");
}

#[test]
fn the_credit_of_a_dictionary_stands_under_its_own_line() {
    let mut cx = TestAppContext::single();
    let mut backend = middlemarch();
    let mut ready = dictionary("Open English WordNet", DictionaryState::Ready);
    ready.attribution = Some(Attribution {
        text: "Definitions from Open English WordNet.".into(),
        licence: "CC BY 4.0".into(),
        licence_url: "https://creativecommons.org/licenses/by/4.0/".into(),
        source_url: "https://en-word.net".into(),
        notice: None,
    });
    backend.dictionaries = vec![ready];
    let (_view, vcx) = open_settings(&mut cx, backend, Tab::Reading);
    let credits = bounds(vcx, "dictionary-credits");
    assert_eq!(f(credits.size.height), 51., "{credits:?}");
}

#[test]
fn the_download_button_of_a_dictionary_says_its_name() {
    let mut cx = TestAppContext::single();
    let mut backend = middlemarch();
    backend.dictionaries = vec![
        dictionary("Open English WordNet", DictionaryState::NotDownloaded),
        dictionary(
            "WordNet",
            DictionaryState::Failed {
                message: "No network.".into(),
            },
        ),
    ];
    let (_view, vcx) = open_settings(&mut cx, backend, Tab::Reading);
    let buttons = names_of(&tree(vcx), Role::Button);
    for wanted in [
        "Download Open English WordNet",
        "Try the download of WordNet again",
    ] {
        assert!(
            buttons.iter().any(|b| b == wanted),
            "no {wanted} in {buttons:?}"
        );
    }
}

#[test]
fn try_again_of_a_dictionary_says_that_it_tries_again() {
    let mut cx = TestAppContext::single();
    let mut backend = middlemarch();
    backend.dictionaries = vec![dictionary(
        "WordNet",
        DictionaryState::Failed {
            message: "No network.".into(),
        },
    )];
    let (_view, vcx) = open_settings(&mut cx, backend, Tab::Reading);
    assert!(find_node(vcx, Role::Status, "Trying again…").is_none());
    assert!(press_to(
        vcx,
        "tab",
        60,
        Role::Button,
        "Try the download of WordNet again"
    ));
    press(vcx, "enter");
    settle(vcx);
    let nodes = tree(vcx);
    assert!(find_node(vcx, Role::Status, "Trying again…").is_some());
    assert_eq!(
        description_of(&nodes, Role::Group, "WordNet"),
        "Trying again…"
    );
    let buttons = names_of(&nodes, Role::Button);
    assert!(
        buttons.iter().any(|b| b == "Stop the download of WordNet"),
        "{buttons:?}"
    );
}

#[test]
fn each_item_of_pages_says_where_the_view_scroll_is() {
    let mut cx = TestAppContext::single();
    let (_view, vcx) = open_settings(&mut cx, middlemarch(), Tab::Reading);
    let nodes = tree(vcx);
    let two = description_of(
        &nodes,
        Role::RadioButton,
        "Two pages when the window is wide",
    );
    assert!(
        two.contains("Side by side, like an open book")
            && two.contains("Scroll")
            && !two.contains("px"),
        "{two:?}"
    );
    let one = description_of(&nodes, Role::RadioButton, "Always one page");
    assert!(one.contains("Scroll"), "{one:?}");
}

#[test]
fn the_first_dictionary_says_the_order_of_look_up() {
    let mut cx = TestAppContext::single();
    let mut backend = middlemarch();
    backend.dictionaries = vec![DictionaryInfo {
        name: "Open English WordNet".into(),
        state: DictionaryState::NotDownloaded,
        downloadable: true,
        download_size: Some(40_000_000),
        disk_size: Some(120_000_000),
        kept: 0,
        installed_at: None,
        language: Some("English".into()),
        attribution: None,
    }];
    let (_view, vcx) = open_settings(&mut cx, backend, Tab::Reading);
    let nodes = tree(vcx);
    let grip = description_of(&nodes, Role::Button, "Move Open English WordNet");
    assert!(
        grip.contains("first dictionary of the list") && grip.contains("arrow keys"),
        "{grip:?}"
    );
    let read = read_texts(&nodes, "First one that has the word");
    assert!(read.is_empty(), "{read:?}");
}

#[test]
fn the_buttons_of_a_language_of_speak_say_its_voice() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = open_settings(&mut cx, middlemarch(), Tab::Reading);
    let voice = VoiceOption {
        id: "natural-heart".into(),
        name: "Heart".into(),
        tag: "en-US".into(),
        accent: "American".into(),
        quality: VoiceQuality::Natural,
        pack: "natural".into(),
        ready: true,
        prepares_ahead: false,
        min_words: 0,
    };
    view.update_in(vcx, |v, _, cx| {
        v.state.speak = SpeakSettings {
            languages: vec![SpeakLanguage {
                language: "en".into(),
                voice: Some(voice.clone()),
                chosen: false,
                voices: vec![voice],
                offer: None,
            }],
            ..SpeakSettings::default()
        };
        cx.notify();
    });
    settle(vcx);
    let nodes = tree(vcx);
    assert_eq!(
        description_of(&nodes, Role::Button, "Change the voice for English…"),
        "English: Heart, American, Natural."
    );
    assert_eq!(
        description_of(&nodes, Role::Button, "Play a sample of the English voice"),
        ""
    );
}

#[test]
fn the_page_turn_button_says_no_click() {
    let mut cx = TestAppContext::single();
    let (_view, vcx) = open_settings(&mut cx, middlemarch(), Tab::Reading);
    let nodes = tree(vcx);
    let turn = nodes
        .values()
        .find(|n| {
            n.role() == Role::Button
                && n.label()
                    .is_some_and(|l| l.starts_with("Page turn animation:"))
        })
        .expect("the button of the page turn");
    let description = turn.description().unwrap_or_default();
    assert!(
        !description.contains("click") && description.ends_with("Opens a menu of choices."),
        "{description:?}"
    );
}

#[test]
fn the_page_colour_is_named_with_its_place() {
    let mut cx = TestAppContext::single();
    let (_view, vcx) = open_settings(&mut cx, middlemarch(), Tab::Appearance);
    let nodes = tree(vcx);
    let light = description_of(&nodes, Role::RadioButton, "Light");
    assert!(
        light.contains("page colour in Text") && !light.contains("unless the reader"),
        "{light:?}"
    );
    let mut cx = TestAppContext::single();
    let (_view, vcx) = open_settings(&mut cx, middlemarch(), Tab::Reading);
    let nodes = tree(vcx);
    let reading = description_of(&nodes, Role::Tab, "Reading");
    assert!(
        reading.contains("page colour") && reading.contains("in Text"),
        "{reading:?}"
    );
    let font = description_of(&nodes, Role::Button, "Font: Literata");
    assert_eq!(font, "Opens a menu of choices.");
}

#[test]
fn speak_says_one_voice_for_each_language_as_a_sentence() {
    let mut cx = TestAppContext::single();
    let (_view, vcx) = open_settings(&mut cx, middlemarch(), Tab::Reading);
    let nodes = tree(vcx);
    let read = read_texts(&nodes, "One voice for each language");
    assert_eq!(read.len(), 1, "{read:?}");
    assert!(
        read[0].ends_with(". One voice for each language."),
        "{read:?}"
    );
}

#[test]
fn a_language_of_speak_says_its_voice_with_the_language() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = open_settings(&mut cx, middlemarch(), Tab::Reading);
    let voice = VoiceOption {
        id: "natural-heart".into(),
        name: "Heart".into(),
        tag: "en-US".into(),
        accent: "American".into(),
        quality: VoiceQuality::Natural,
        pack: "natural".into(),
        ready: true,
        prepares_ahead: false,
        min_words: 0,
    };
    view.update_in(vcx, |v, _, cx| {
        v.state.speak = SpeakSettings {
            languages: vec![SpeakLanguage {
                language: "en".into(),
                voice: Some(voice.clone()),
                chosen: false,
                voices: vec![voice],
                offer: None,
            }],
            ..SpeakSettings::default()
        };
        cx.notify();
    });
    settle(vcx);
    let nodes = tree(vcx);
    assert!(
        read_texts(&nodes, "Heart").is_empty(),
        "{:?}",
        read_texts(&nodes, "Heart")
    );
    let change =
        labeled(&nodes, Role::Button, "Change the voice for English…").expect("the button Change…");
    assert_eq!(
        change.description(),
        Some("English: Heart, American, Natural."),
        "the line is said once, with its language"
    );
}

#[test]
fn the_focus_of_a_screen_reader_scrolls_its_button_into_the_window() {
    let mut cx = TestAppContext::single();
    let mut backend = middlemarch();
    backend.dictionaries = vec![dictionary(
        "Open English WordNet",
        DictionaryState::NotDownloaded,
    )];
    let (_view, vcx) = open_settings(&mut cx, backend, Tab::Reading);
    vcx.simulate_resize(size(px(780.), px(500.)));
    settle(vcx);
    let name = "Download Open English WordNet";
    let button = |vcx: &mut VisualTestContext| {
        let nodes = tree(vcx);
        let id = nodes
            .iter()
            .find(|(_, n)| n.role() == Role::Button && n.label() == Some(name))
            .map(|(id, _)| *id)
            .unwrap_or_else(|| panic!("no button {name}"));
        (id, placed(&nodes, id).map(|(_, y)| y))
    };
    let (id, far) = button(vcx);
    assert!(far.is_some_and(|y| y >= 500.0), "{far:?}");
    vcx.update(|window, cx| {
        window.a11y_perform(
            gpui::accesskit::ActionRequest {
                action: gpui::accesskit::Action::Focus,
                target_tree: gpui::accesskit::TreeId::ROOT,
                target_node: id,
                data: None,
            },
            cx,
        )
    });
    settle(vcx);
    assert_eq!(focused(vcx), Some((Role::Button, name.to_owned())));
    let (_, shown) = button(vcx);
    assert!(
        shown.is_some_and(|y| (0.0..500.0 - 24.0).contains(&y)),
        "{far:?} then {shown:?}"
    );
}

#[test]
fn each_licence_of_a_voice_and_of_a_dictionary_opens_its_page() {
    const CC_BY: &str = "https://creativecommons.org/licenses/by/4.0/";
    let mut cx = TestAppContext::single();
    let (view, vcx) = open_settings(&mut cx, middlemarch(), Tab::Reading);
    vcx.simulate_resize(size(px(880.), px(2600.)));
    let voice = |name: &str, url: &str| VoiceCredit {
        voices: vec![name.into()],
        source: format!("the recordings of {name}"),
        licence: "CC BY 4.0".into(),
        licence_url: url.into(),
    };
    let words = |name: &str| {
        let mut ready = dictionary(name, DictionaryState::Ready);
        ready.attribution = Some(Attribution {
            text: format!("Definitions from {name}."),
            licence: "CC BY 4.0".into(),
            licence_url: CC_BY.into(),
            source_url: "https://example.org".into(),
            notice: None,
        });
        ready
    };
    view.update(vcx, |v, cx| {
        v.state.speak.credits = vec![
            voice("Alba", "https://example.org/alba"),
            voice("Siwis", "https://example.org/siwis"),
        ];
        v.state.dictionaries = vec![words("One"), words("Two")];
        cx.notify();
    });
    settle(vcx);
    let mut opened = Vec::new();
    for link in [
        "voice-licence-0",
        "voice-licence-1",
        "dictionary-licence-0",
        "dictionary-licence-1",
    ] {
        vcx.update(|_, cx| cx.open_url("nothing"));
        click_on(vcx, link);
        opened.push(vcx.opened_url().unwrap());
    }
    let alba = "https://example.org/alba";
    let siwis = "https://example.org/siwis";
    assert_eq!(opened, [alba, siwis, CC_BY, CC_BY]);
}
