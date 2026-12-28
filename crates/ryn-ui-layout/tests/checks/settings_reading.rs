use crate::common;

use std::sync::{Arc, Mutex};

use common::*;
use gpui::accesskit::{Node, Role, Toggled};
use gpui::{Entity, TestAppContext, VisualTestContext, px, size};
use ryn_api::*;
use ryn_ui::settings::SettingsWindow;
use ryn_view::settings::state::Tab;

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

fn chosen(vcx: &mut VisualTestContext, group: &str) -> Vec<String> {
    let items = radios(&tree(vcx), group);
    let on = items.into_iter().filter(|(_, t)| *t == Some(Toggled::True));
    on.map(|(name, _)| name).collect()
}

#[test]
fn stronger_contrast_shows_high_contrast_as_the_page_colour() {
    let mut cx = TestAppContext::single();
    let strong = Accessibility {
        stronger_contrast: Some(true),
        ..Accessibility::default()
    };
    install_with(&mut cx, strong);
    let vcx = open_reading_of(&mut cx, Fake::new(vec![]));
    assert_eq!(chosen(vcx, "Page colour"), ["High contrast"]);
}

#[test]
fn settings_reading_chooses_the_page_colour() {
    let mut cx = TestAppContext::single();
    let fake = middlemarch();
    let stored = fake.stored_reader.clone();
    let (_view, vcx) = open_settings(&mut cx, fake, Tab::Reading);
    let names: Vec<String> = radios(&tree(vcx), "Page colour")
        .into_iter()
        .map(|(name, _)| name)
        .collect();
    assert_eq!(names, ["App", "Light", "Sepia", "Dark", "High contrast"]);
    assert_eq!(chosen(vcx, "Page colour"), ["App"]);
    a11y_focus_on(vcx, "App");
    press(vcx, "right");
    assert_eq!(chosen(vcx, "Page colour"), ["Light"]);
    let stored = stored.lock().unwrap().and_then(|reader| reader.page_theme);
    assert_eq!(stored, Some(PageTheme::Light));
}

#[test]
fn the_note_that_pages_fade_shows_only_with_less_motion_and_a_page_turn() {
    for (less_motion, page_turn, shows) in [
        (true, PageTurn::Slide, true),
        (true, PageTurn::None, false),
        (false, PageTurn::Slide, false),
    ] {
        let mut cx = TestAppContext::single();
        let less = Accessibility {
            less_motion: Some(less_motion),
            ..Accessibility::default()
        };
        install_with(&mut cx, less);
        let mut fake = Fake::new(vec![]);
        fake.reader_settings.page_turn = page_turn;
        let vcx = open_reading_of(&mut cx, fake);
        assert!(shows_words(vcx, page_turn.label()), "the control shows");
        assert_eq!(
            shows_words(vcx, "Less motion is on: pages fade."),
            shows,
            "less motion {less_motion}, {page_turn:?}"
        );
    }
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
    for (larger, font_size, points, shown, key, next) in [
        (LargerText::Percent200, None, 36., "36 pt", "left", 35.),
        (LargerText::Percent125, None, 23.75, "23.8 pt", "right", 24.),
        (LargerText::Percent125, None, 23.75, "23.8 pt", "left", 23.),
        (LargerText::Percent200, Some(20.), 20., "20 pt", "left", 19.),
        (LargerText::Off, None, 19., "19 pt", "right", 20.),
    ] {
        let mut cx = TestAppContext::single();
        let (stored, vcx) = open_larger(&mut cx, larger, font_size);
        let nodes = tree(vcx);
        let slider = node_of(&nodes, Role::Slider, "Text size in points");
        assert_eq!(slider.value(), Some(shown));
        assert_eq!(slider.numeric_value(), Some(points));
        assert_eq!(slider.min_numeric_value(), Some(12.));
        assert_eq!(slider.max_numeric_value(), Some(36.));
        assert!(
            times_said(&nodes, shown) > 1,
            "the points beside the slider"
        );
        let beside = bounds(vcx, "settings-size-points");
        let preview = bounds(vcx, "reader-preview");
        assert!(
            f(beside.right()) <= f(preview.right()) + 0.5,
            "{shown} leaves the column: {beside:?} {preview:?}"
        );
        a11y_focus_on(vcx, "Text size in points");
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
fn each_line_of_speak_is_a_sentence_said_once() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = open_settings(&mut cx, middlemarch(), Tab::Reading);
    for (id, name, accent) in [
        ("natural-heart", "Heart", "American"),
        ("natural-george", "George", "British"),
    ] {
        with_speak(&view, vcx, natural_voice(id, name, accent));
        let nodes = tree(vcx);
        assert_eq!(times_said(&nodes, name), 1);
        assert_eq!(
            description_of(&nodes, Role::Button, "Change the voice for English…"),
            format!("English: {name}, {accent}, Natural.")
        );
        assert_eq!(
            description_of(&nodes, Role::Button, "Play a sample of the English voice"),
            ""
        );
        assert_eq!(read_texts(&nodes, "Tamil"), ["No voices for Tamil yet."]);
    }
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
fn a_button_that_opens_a_menu_says_its_setting_and_its_value() {
    let mut cx = TestAppContext::single();
    let (_view, vcx) = open_settings(&mut cx, middlemarch(), Tab::Reading);
    let nodes = tree(vcx);
    for button in ["Font: Literata", "Page turn animation: Curl"] {
        assert_eq!(
            description_of(&nodes, Role::Button, button),
            "Opens a menu of choices."
        );
    }
}

#[test]
fn the_font_menu_opens_on_the_chosen_font_with_its_whole_name() {
    let mut cx = TestAppContext::single();
    let mut backend = middlemarch();
    backend.reader_settings.font = ReaderFont::Atkinson;
    let (_view, vcx) = open_settings(&mut cx, backend, Tab::Reading);
    press_button(vcx, "Font: Atkinson Hyperlegible");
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
    let backend = middlemarch();
    let stored = backend.stored_reader.clone();
    let (_view, vcx) = open_settings(&mut cx, backend, Tab::Reading);
    let pages = |vcx: &mut VisualTestContext| radios(&tree(vcx), "Pages");
    let choice = |now: &str| [two, one].map(|n| (n.to_owned(), Some(Toggled::from(n == now))));
    assert_eq!(pages(vcx), choice(two));
    a11y_focus_on(vcx, two);
    press(vcx, "tab");
    let next = focused(vcx).expect("a focus");
    assert_ne!(next.0, Role::RadioButton, "Tab leaves the choice: {next:?}");
    press(vcx, "shift-tab");
    assert_eq!(focused(vcx), Some((Role::RadioButton, two.to_owned())));
    press(vcx, "down");
    assert_eq!(focused(vcx), Some((Role::RadioButton, one.to_owned())));
    assert_eq!(pages(vcx), choice(one));
    assert!(stored.lock().unwrap().is_some_and(|r| r.always_one_page));
}

#[test]
fn a_sample_of_speak_that_fails_ends() {
    let play = "Play a sample of the English voice";
    let mut cx = TestAppContext::single();
    let mut backend = middlemarch();
    backend.failing_sample = true;
    let (view, vcx) = open_settings(&mut cx, backend, Tab::Reading);
    let voice = natural_voice("natural-heart", "Heart", "American");
    with_speak(&view, vcx, voice);
    a11y_focus_on(vcx, play);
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
    assert!(shows_words(vcx, "the voice is gone"));
}

#[test]
fn the_line_spacing_and_the_margins_say_the_word_and_the_place_of_their_stop() {
    let mut cx = TestAppContext::single();
    let (_view, vcx) = open_settings(&mut cx, middlemarch(), Tab::Reading);
    for (name, last) in [("Line spacing", "Loose"), ("Margins", "Wide")] {
        let slider = node_of(&tree(vcx), Role::Slider, name);
        assert_eq!(slider.value(), Some("Normal, 2 of 3"), "{name}");
        assert_eq!(slider.numeric_value(), Some(1.0), "{name}");
        assert_eq!(slider.min_numeric_value(), Some(0.0), "{name}");
        assert_eq!(slider.max_numeric_value(), Some(2.0), "{name}");
        a11y_focus_on(vcx, name);
        press(vcx, "right");
        let slider = node_of(&tree(vcx), Role::Slider, name);
        assert_eq!(slider.value(), Some(format!("{last}, 3 of 3").as_str()));
        assert_eq!(slider.numeric_value(), Some(2.0), "{name}");
    }
}

#[test]
fn the_drawn_marks_of_the_text_settings_are_not_read() {
    let mut cx = TestAppContext::single();
    let (_view, vcx) = open_settings(&mut cx, middlemarch(), Tab::Reading);
    bounds(vcx, "reader-preview");
    let nodes = tree(vcx);
    let letters: Vec<&Node> = nodes
        .values()
        .filter(|n| n.label() == Some("A") || n.value() == Some("A"))
        .collect();
    assert!(letters.is_empty(), "beside the size slider: {letters:?}");
    let sample = read_texts(&nodes, ryn_text::text!("settings-reading-sample"));
    assert!(sample.is_empty(), "{sample:?}");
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
    bounds(vcx, "settings-turn-animations");
    let nodes = tree(vcx);
    assert_eq!(
        description_of(&nodes, Role::Group, "Turning pages"),
        "The animation of a page turn, and a turn with a click on a side of the page."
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
    let message = "No network.".into();
    backend.dictionaries = vec![
        dictionary("Open English WordNet", DictionaryState::NotDownloaded),
        dictionary("WordNet", DictionaryState::Failed { message }),
    ];
    let (_view, vcx) = open_settings(&mut cx, backend, Tab::Reading);
    let names = buttons(vcx);
    for wanted in [
        "Download Open English WordNet",
        "Try the download of WordNet again",
    ] {
        assert!(names.iter().any(|b| b == wanted), "{wanted}: {names:?}");
    }
}

#[test]
fn try_again_of_a_dictionary_says_that_it_tries_again() {
    let mut cx = TestAppContext::single();
    let mut backend = middlemarch();
    let message = "No network.".into();
    backend.dictionaries = vec![dictionary("WordNet", DictionaryState::Failed { message })];
    let (_view, vcx) = open_settings(&mut cx, backend, Tab::Reading);
    assert!(find_node(vcx, Role::Status, "Trying again…").is_none());
    press_button(vcx, "Try the download of WordNet again");
    settle(vcx);
    let nodes = tree(vcx);
    assert!(find_node(vcx, Role::Status, "Trying again…").is_some());
    assert_eq!(
        description_of(&nodes, Role::Group, "WordNet"),
        "Trying again…"
    );
    let names = names_of(&nodes, Role::Button);
    let stop = "Stop the download of WordNet";
    assert!(names.iter().any(|b| b == stop), "{names:?}");
}

#[test]
fn each_item_of_pages_says_where_the_view_scroll_is() {
    let scroll = "For one column that scrolls, open a book and choose Scroll in Text, Customize, \
                  Layout.";
    let mut cx = TestAppContext::single();
    let (_view, vcx) = open_settings(&mut cx, middlemarch(), Tab::Reading);
    let nodes = tree(vcx);
    let said = |item| description_of(&nodes, Role::RadioButton, item);
    assert_eq!(
        said("Two pages when the window is wide"),
        format!("1 of 2. Side by side, like an open book. {scroll}")
    );
    assert_eq!(said("Always one page"), format!("2 of 2. {scroll}"));
}

#[test]
fn the_first_dictionary_says_the_order_of_look_up() {
    let mut cx = TestAppContext::single();
    let mut backend = middlemarch();
    backend.dictionaries = ["Open English WordNet", "WordNet"]
        .map(|name| dictionary(name, DictionaryState::NotDownloaded))
        .to_vec();
    let (_view, vcx) = open_settings(&mut cx, backend, Tab::Reading);
    let nodes = tree(vcx);
    let order = "looks a word up in the first dictionary of the list";
    let keys = "The up and down arrow keys move it in the list";
    for (name, first) in [("Open English WordNet", true), ("WordNet", false)] {
        let grip = description_of(&nodes, Role::Button, &format!("Move {name}"));
        assert_eq!(grip.contains(order), first, "{name}: {grip:?}");
        assert!(grip.contains(keys), "{name}: {grip:?}");
    }
    let read = read_texts(&nodes, "First one that has the word");
    assert!(read.is_empty(), "{read:?}");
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
        placed(&nodes, id).map(|(_, y)| y)
    };
    let far = button(vcx);
    assert!(far.is_some_and(|y| y >= 500.0), "{far:?}");
    a11y_focus_on(vcx, name);
    assert_eq!(focused(vcx), Some((Role::Button, name.to_owned())));
    let shown = button(vcx);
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
