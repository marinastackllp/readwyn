//! Settings › Reading: the page colour of the reader, and the note under Page turn while
//! Less motion is on (`SettingsReading.dc.html`, `SettingsReadingLessMotion.dc.html`).
//!
//! The keyboard and a screen reader on the rows of Reading and of Listen.

use crate::common;

use std::collections::HashMap;
use std::sync::Arc;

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
    cx.update(|cx| {
        ryn_ui::install(cx);
        let appearance = Appearance {
            accessibility,
            ..Appearance::default()
        };
        ryn_ui::theme::apply(appearance, cx);
    });
    let backend = Arc::new(Fake::new(vec![]));
    let (_view, vcx) = cx
        .add_window_view(move |window, cx| SettingsWindow::new(backend, Tab::Reading, window, cx));
    vcx.simulate_resize(size(px(880.), px(1100.)));
    vcx.update(|window, _| window.set_a11y_forced(true));
    settle(vcx);
    vcx
}

/// The radio buttons of the group "Page colour": the name of each, and whether it is on.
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

/// While Stronger contrast is on, a user who chose no page colour reads on the High contrast
/// page, and Settings shows it as the chosen one.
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
    // Tab reaches the chosen colour, and the arrow keys choose the colour after it.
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
fn without_less_motion_animation_has_no_note() {
    let mut cx = TestAppContext::single();
    let vcx = open_reading(&mut cx, false);
    assert!(vcx.debug_bounds("settings-less-motion-fades").is_none());
}

/// The size of the text in points shows at the end of the row "Size", after the large
/// "A", as the "Aa" panel of the reader shows it (`SettingsReading.dc.html`).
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
    // A run of text on Linux and Windows, a label on macOS; not the value of the slider.
    let drawn = |n: &Node| matches!(n.role(), Role::TextRun | Role::Label);
    assert!(
        nodes
            .values()
            .any(|n| drawn(n) && n.value() == Some("19 pt")),
        "the default size reads 19 pt"
    );
}

/// German with voices but no ready voice: its Natural download, not on this computer.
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

/// A language without a ready voice has "Voices…" beside Download in Settings ›
/// Reading › Listen (`SettingsSpeak.dc.html`, the row German): it opens the voice picker
/// of the language, with its Standard voices too.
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

/// Dutch without a ready voice: its Standard pack downloads, 40 of 64 MB.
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

/// `LinuxSettingsSpeak.dc.html`, row "Dutch": the bar of 120 px and "Standard · 40 of
/// 64 MB · about 1 min left" share the room beside "Voices…" and "Stop" as a browser
/// shares it: both shrink in proportion to their widths, and the label wraps only between
/// words. In the eighth capture check the bar kept 120 px, so the label started 17 px
/// further right than on the board and wrapped one word earlier.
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
    // The letters of these tests are 0.6 em wide: the line does not fit beside the bar on
    // one line, so the label wraps, and the bar gives up its share of the room.
    let settings = DutchDownload.speak_settings(&[]).expect("the settings");
    let rows = ryn_view::listen::model::speak_rows(&settings);
    let ryn_view::download_line::DownloadLine::Progress(_, text) = &rows[0].line else {
        panic!("the row downloads: {:?}", rows[0].line);
    };
    let line = 0.6 * 12.5 * text.chars().count() as f32;
    assert!(f(label.size.width) < line, "one line: {label:?}");
    assert!(f(label.size.height) >= 2. * 17., "two lines: {label:?}");
    assert!(f(bar.size.width) < 120., "the bar keeps 120 px: {bar:?}");
    // The widest word, "Standard" (8 letters of 0.6 em), is never cut.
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

/// Speak with English, whose voice is `chosen`, and Tamil, which has no voices.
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

/// The Font button says only its menu, and the tab Reading says where the page colour is:
/// the first control of Reading does not talk about another setting.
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

/// Each line of Speak is a sentence with a full stop ("English: Heart, Natural No voices
/// for Tamil yet." had none), and "Change…" alone says the voice of English.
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

/// After Done in the voice picker, the line of a language names the accent as the picker
/// does ("George, British", not "George, Natural").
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

/// A dictionary of Look up that the app can download, in the state `state`.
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

/// The text size slider gives its value in points, not a bare step from 0 to 24.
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

/// The two letters beside the size slider are drawn only: a screen reader read them as "A".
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

/// The font button and the page turn button each say the name of the setting, their value,
/// and that they open a menu.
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

/// The font menu says the whole name of a font ("Atkinson Hyperlegible", not "Atkinson"),
/// and opens on the chosen font, not on its first item.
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

/// The choice of the pages is one tab stop: Tab leaves it, and the arrow keys choose the
/// other layout at once and take the focus with them, as the sizes of Larger text do.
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

/// The buttons of a language of Speak say the language: "Change…" and the play button of
/// the sample, which has only an icon.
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

/// A sample of Speak that does not play ends: its button shows Play again, not Pause, and the
/// error shows at the foot of the tab.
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

/// The line spacing and the margins: the name is the setting, and the value says the word
/// ("Normal"), the place, and the count of the stops. A bare step ("1" from 0 to 2) means
/// nothing, and a scale of 1 to 3 in the name did not match the words of the value, which
/// Orca reads.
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

/// The sample paragraph of the preview is not read: otherwise the first Tab into Reading
/// reads the whole paragraph before the font button.
#[test]
fn the_sample_of_the_preview_is_not_read() {
    let mut cx = TestAppContext::single();
    let (_view, vcx) = open_settings(&mut cx, middlemarch(), Tab::Reading);
    let nodes = tree(vcx);
    let read = read_texts(&nodes, "unhistoric acts");
    assert!(read.is_empty(), "{read:?}");
}

/// Each dictionary is a group, and its line is the description: otherwise the line of a
/// dictionary runs on after the note of Look up as one sentence ("First one that has the
/// word About 11 MB for offline use").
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

/// The row "Turning pages" says both of its parts: the list of the animations and its check
/// box of a click on the side. The drawn list is not read.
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

/// The credit of a ready dictionary stands under a line of its own, 10 px under the list
/// (`SettingsWordNet.dc.html`). Without a credit there is no line.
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
    // The line of 1 px, 12 px, the credit, 4 px, and the links: 17 px each.
    assert_eq!(f(credits.size.height), 51., "{credits:?}");
}

/// The button of a dictionary says what it downloads, not only "Download".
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

/// "Try again" of a dictionary: the row and a live status say "Trying again…", and "Stop"
/// takes the place of the button, also if the new try fails at once.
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

/// Each item of Pages says where the view Scroll is, which only a book has. The first item
/// says its line without its width in pixels.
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

/// The first dictionary says the order of Look up in a sentence, and the drawn note ("First
/// one that has the word") is not read: as a text, it was read as a fragment.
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

/// The buttons of a language of Speak say its voice: when the focus goes from the panel
/// Speak to the play button, Orca does not read the voice of the row.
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
    // The row is said once, as a sentence, by Change…, which takes the focus back after the
    // voice picker.
    assert_eq!(
        description_of(&nodes, Role::Button, "Change the voice for English…"),
        "English: Heart, American, Natural."
    );
    assert_eq!(
        description_of(&nodes, Role::Button, "Play a sample of the English voice"),
        ""
    );
}

/// The button of the animation says only that it opens a menu; the check box after it says
/// the turn with a click. With the sentence of the whole row on the button, the reader
/// looked for the click in its menu.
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

/// The hint of Theme names where the page colour is: Text of an open book. The row Text of
/// Settings › Reading says it on its first control.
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
    // The tab Reading names the place of the page colour, and the Font button says only
    // that it opens a menu.
    let reading = description_of(&nodes, Role::Tab, "Reading");
    assert!(
        reading.contains("page colour") && reading.contains("in Text"),
        "{reading:?}"
    );
    let font = description_of(&nodes, Role::Button, "Font: Literata");
    assert_eq!(font, "Opens a menu of choices.");
}

/// The note of Speak says "One voice for each language" as a sentence, and the drawn line
/// is not read: without a full stop, Orca read it into the next sentence.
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

/// The text of a row of Speak says the voice with the language ("Heart · Natural" alone had
/// no language), with a comma for the middle dot, and the drawn texts are not read again.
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
    // The row is one sentence, said once as the description of Change…, and no loose text
    // repeats it.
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

/// A screen reader that moves its focus to a button under the bottom of the window
/// scrolls the button into the window, as Tab does: Orca pressed "Download" of a
/// dictionary there, and the click went past the window, so the download did not start.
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
