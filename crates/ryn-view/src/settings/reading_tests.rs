use ryn_api::{DictionaryInfo, DictionaryState};

use super::*;

fn dictionary(name: &str) -> DictionaryInfo {
    DictionaryInfo {
        name: name.into(),
        state: DictionaryState::Ready,
        downloadable: false,
        download_size: None,
        disk_size: None,
        kept: 0,
        installed_at: None,
        language: None,
        attribution: None,
    }
}

fn names(state: &SettingsState) -> Vec<&str> {
    state.dictionaries.iter().map(|d| d.name.as_str()).collect()
}

fn three() -> SettingsState {
    SettingsState {
        dictionaries: vec![dictionary("a"), dictionary("b"), dictionary("c")],
        ..Default::default()
    }
}

#[test]
fn a_moved_dictionary_goes_to_its_new_place() {
    let mut state = three();
    assert_eq!(
        state.begin_move_dictionary(0, 2),
        Some(vec!["b".to_owned(), "c".to_owned(), "a".to_owned()])
    );
    assert_eq!(names(&state), ["b", "c", "a"]);
}

#[test]
fn a_move_that_goes_nowhere_changes_nothing() {
    let mut state = three();
    assert_eq!(state.begin_move_dictionary(1, 1), None);
    assert_eq!(state.begin_move_dictionary(3, 0), None);
    assert_eq!(state.begin_move_dictionary(0, 3), None);
    assert_eq!(names(&state), ["a", "b", "c"]);
}

#[test]
fn the_button_of_a_dictionary_follows_its_state() {
    let mut info = dictionary("a");
    assert_eq!(dictionary_action(&info), DictionaryAction::Ready);
    info.downloadable = true;
    assert_eq!(dictionary_action(&info), DictionaryAction::Remove);
    info.state = DictionaryState::NotDownloaded;
    assert_eq!(
        dictionary_action(&info),
        DictionaryAction::Download("Download")
    );
    info.state = DictionaryState::Failed {
        message: "No network.".into(),
    };
    assert_eq!(
        dictionary_action(&info),
        DictionaryAction::Download("Try again")
    );
    info.state = DictionaryState::Downloading {
        done: 1,
        total: Some(2),
        seconds_left: None,
    };
    assert_eq!(dictionary_action(&info), DictionaryAction::Stop);
    info.state = DictionaryState::Finishing { done: 1, total: 2 };
    assert_eq!(dictionary_action(&info), DictionaryAction::Nothing);
}

#[test]
fn a_dictionary_that_tries_again_says_so_until_a_server_answers() {
    let downloading = |total| DictionaryInfo {
        state: DictionaryState::Downloading {
            done: 0,
            total,
            seconds_left: None,
        },
        ..dictionary("a")
    };
    let mut state = three();
    state.dictionaries[0].state = DictionaryState::Failed {
        message: "No network.".into(),
    };
    assert_eq!(state.retry_spoken(), None);

    state.retry.start("a", &state.dictionaries, Timestamp(0));
    state.apply_dictionaries(vec![downloading(None), dictionary("b")]);
    let row = |state: &SettingsState, at: usize| {
        state.dictionary_row(&state.dictionaries[at], Timestamp(0))
    };
    let trying = (
        DownloadLine::Plain("Trying again…".into()),
        DictionaryAction::Stop,
    );
    assert_eq!(row(&state, 0), trying);
    assert_eq!(row(&state, 1).1, DictionaryAction::Ready);
    assert_eq!(state.retry_spoken(), Some("Trying again…"));

    state.apply_dictionaries(vec![downloading(Some(100))]);
    assert_ne!(row(&state, 0), trying);
    assert_eq!(row(&state, 0).1, DictionaryAction::Stop);
    assert_eq!(state.retry_spoken(), None);
}

#[test]
fn only_a_ready_dictionary_gives_its_credit() {
    let credit = |text: &str, licence: &str, url: &str| ryn_api::Attribution {
        text: text.into(),
        licence: licence.into(),
        licence_url: url.into(),
        ..ryn_api::Attribution::default()
    };
    let mut full = dictionary("full");
    full.attribution = Some(ryn_api::Attribution {
        notice: Some(ryn_api::Notice {
            name: "Notice".into(),
            path: "/data/NOTICE.txt".into(),
        }),
        ..credit("Full", "CC BY-SA 4.0", "https://licence")
    });
    let mut no_url = dictionary("no url");
    no_url.attribution = Some(credit("No url", "CC BY-SA 4.0", ""));
    let mut waiting = dictionary("waiting");
    waiting.state = DictionaryState::NotDownloaded;
    waiting.attribution = Some(credit("Waiting", "CC0", "https://cc0"));
    let plain = dictionary("plain");
    assert_eq!(
        dictionary_credits(&[full, no_url, waiting, plain]),
        [
            DictionaryCredit {
                text: "Full".into(),
                licence: Some(("CC BY-SA 4.0".into(), "https://licence".into())),
                notice: Some(("Notice".into(), "/data/NOTICE.txt".into())),
            },
            DictionaryCredit {
                text: "No url".into(),
                licence: None,
                notice: None,
            },
        ]
    );
}

#[test]
fn a_text_slider_shows_the_settings_and_sets_them() {
    let mut state = SettingsState::default();
    state.reader.line_spacing = LineSpacing::Loose;
    state.reader.margins = ReaderMargins::Narrow;
    state.reader.font_size = Some(24.0);
    assert_eq!(state.text_slider_share(TextSlider::Spacing, 1.0), 1.0);
    assert_eq!(state.text_slider_share(TextSlider::Margins, 1.0), 0.0);
    assert_eq!(state.text_slider_share(TextSlider::Size, 1.0), 0.5);
    let next = state.slid(TextSlider::Spacing, 0.4, 1.0);
    assert_eq!(next.line_spacing, LineSpacing::Normal);
    assert_eq!(next.margins, ReaderMargins::Narrow);
    assert_eq!(next.font_size, Some(24.0));
    assert_eq!(
        state.slid(TextSlider::Margins, 1.0, 1.0).margins,
        ReaderMargins::Wide
    );
    let size = |share| state.slid(TextSlider::Size, share, 1.0).font_size;
    assert_eq!(size(0.0), Some(12.0));
    assert_eq!(size(1.0), Some(36.0));
}
