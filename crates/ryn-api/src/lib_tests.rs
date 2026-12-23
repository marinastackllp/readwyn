// The expected marks of one place are a list of one range.
#![allow(clippy::single_range_in_vec_init)]

use super::*;
use std::path::PathBuf;

fn strip_of(status: Option<ReadingStatus>, percent: Option<f32>) -> CoverStrip {
    BookRow {
        id: BookId(1),
        title: "Middlemarch".into(),
        authors: vec![],
        series: None,
        status,
        shelves: vec![],
        rating: None,
        percent_read: percent,
        last_read: None,
        date_added: Timestamp(0),
        languages: vec![],
        formats: vec![],
        readable: true,
        cover_path: None,
        thumb_path: None,
        highlights: 0,
        notes: 0,
        reviewed: false,
        series_group: None,
    }
    .cover_strip()
}

/// `Library.dc.html`: each status has its own strip under the cover.
#[test]
fn each_status_has_its_own_strip_under_the_cover() {
    use ReadingStatus::*;
    assert_eq!(strip_of(Some(ToRead), None), CoverStrip::Track);
    assert_eq!(strip_of(Some(NextUp), None), CoverStrip::NextDot);
    assert_eq!(
        strip_of(Some(CurrentlyReading), Some(22.0)),
        CoverStrip::Reading(StripFill::Percent(22.0))
    );
    assert_eq!(strip_of(Some(Read), None), CoverStrip::Finished);
    assert_eq!(
        strip_of(Some(DidNotFinish), Some(35.0)),
        CoverStrip::Stopped(StripFill::Percent(35.0))
    );
}

#[test]
fn a_book_that_is_not_being_read_ignores_its_progress() {
    use ReadingStatus::*;
    assert_eq!(strip_of(Some(ToRead), Some(40.0)), CoverStrip::Track);
    assert_eq!(strip_of(Some(NextUp), Some(40.0)), CoverStrip::NextDot);
    assert_eq!(strip_of(Some(Read), Some(40.0)), CoverStrip::Finished);
}

/// A stub keeps these two from looking like To read, which has an empty track.
#[test]
fn reading_and_did_not_finish_without_progress_show_a_stub() {
    use ReadingStatus::*;
    for percent in [None, Some(0.0)] {
        assert_eq!(
            strip_of(Some(CurrentlyReading), percent),
            CoverStrip::Reading(StripFill::Stub)
        );
        assert_eq!(
            strip_of(Some(DidNotFinish), percent),
            CoverStrip::Stopped(StripFill::Stub)
        );
    }
}

#[test]
fn a_book_without_a_status_shows_only_its_progress() {
    assert_eq!(
        strip_of(None, Some(41.0)),
        CoverStrip::Reading(StripFill::Percent(41.0))
    );
    assert_eq!(
        strip_of(None, Some(100.0)),
        CoverStrip::Reading(StripFill::Percent(100.0))
    );
    assert_eq!(strip_of(None, None), CoverStrip::Blank);
    assert_eq!(strip_of(None, Some(0.0)), CoverStrip::Blank);
}

#[test]
fn a_library_name_must_be_new_and_not_empty() {
    let library = |id: &str, name: &str| LibraryInfo {
        id: LibraryId(id.into()),
        name: name.into(),
        data_folder: PathBuf::from("/tmp").join(name),
    };
    let libraries = [library("a", "My library"), library("b", "Comics")];
    assert!(!library_name_free("", &libraries, None));
    assert!(!library_name_free("   ", &libraries, None));
    assert!(!library_name_free("my library", &libraries, None));
    assert!(!library_name_free(" MY LIBRARY ", &libraries, None));
    assert!(library_name_free("Poetry", &libraries, None));
    let own = LibraryId("a".into());
    assert!(library_name_free("my Library", &libraries, Some(&own)));
    assert!(!library_name_free("comics", &libraries, Some(&own)));
    assert!(!library_name_free(" ", &libraries, Some(&own)));
}

#[test]
fn a_mark_finds_the_query_without_regard_to_case() {
    assert_eq!(search_marks("Kazuo Ishiguro", "ishi"), [6..10]);
    assert_eq!(search_marks("Kazuo Ishiguro", "ISHI"), [6..10]);
    assert_eq!(search_marks("Kazuo Ishiguro", " kazuo "), [0..5]);
    assert!(search_marks("Kazuo Ishiguro", "x").is_empty());
    assert!(search_marks("Kazuo Ishiguro", "").is_empty());
    assert!(search_marks("Kazuo Ishiguro", "   ").is_empty());
    // Bytes, not characters: Brontë.
    assert_eq!(search_marks("Charlotte Brontë", "brontë"), [10..17]);
    assert_eq!(search_marks("aab", "ab"), [1..3]);
}

/// The library search ignores accents, and its mark does too (`ryn_search::loose`).
#[test]
fn a_mark_finds_the_query_without_regard_to_accents() {
    assert_eq!(search_marks("Charlotte Brontë", "bronte"), [10..17]);
    assert_eq!(search_marks("Charlotte Bronte", "BRONTË"), [10..16]);
    assert_eq!(search_marks("Éloge de l'ombre", "eloge"), [0..6]);
    assert_eq!(search_marks("Die Straße", "strasse"), [4..11]);
    // A decomposed accent after the last letter belongs to the mark.
    assert_eq!(search_marks("Bronte\u{308}", "bronte"), [0..8]);
    let authors = [FacetValue {
        value: "Charlotte Brontë".into(),
        count: 3,
    }];
    assert_eq!(matching_values(&authors, "bronte", 3).len(), 1);
}

/// Each word of the query marks its first place in the text, in the original text. The
/// words of "herbert dune" mark "Dune" in the title and "Herbert" in the author.
#[test]
fn each_word_of_the_query_marks_its_place() {
    assert_eq!(search_marks("Dune", "herbert dune"), [0..4]);
    assert_eq!(search_marks("Frank Herbert", "herbert dune"), [6..13]);
    // Two marks that only a space separates are one mark.
    assert_eq!(search_marks("Frank Herbert", "frank herbert"), [0..13]);
    assert_eq!(search_marks("Frank Herbert", "herbert frank"), [0..13]);
    assert_eq!(search_marks("Kazuo Ishiguro", "kazuo ishi"), [0..10]);
    // Marks that overlap are one mark.
    assert_eq!(search_marks("Middlemarch", "middle dlema"), [0..8]);
    assert_eq!(search_marks("Middlemarch", "march middlemarch"), [0..11]);
    // Marks with other text between them stay apart, in the order of the text.
    assert_eq!(
        search_marks("Jane Eyre Charlotte Brontë", "bronte jane"),
        [0..4, 20..27]
    );
    assert_eq!(
        search_marks("The Remains of the Day", "day the"),
        [0..3, 19..22]
    );
}

/// A value of a facet matches if each word of the query is in it, and its marks show
/// each word.
#[test]
fn a_value_matches_if_each_word_is_in_it() {
    let authors = [
        FacetValue {
            value: "Frank Herbert".into(),
            count: 2,
        },
        FacetValue {
            value: "Brian Herbert".into(),
            count: 5,
        },
    ];
    let found = matching_values(&authors, "herbert frank", 3);
    assert_eq!(found.len(), 1);
    assert_eq!(found[0].0.value, "Frank Herbert");
    assert_eq!(found[0].1, [0..13]);
    let found = matching_values(&authors, "HERB", 3);
    assert_eq!(found.len(), 2);
    assert_eq!(found[0].0.value, "Brian Herbert");
    assert_eq!(found[0].1, [6..10]);
    assert!(matching_values(&authors, "herbert dune", 3).is_empty());
    assert!(matching_values(&authors, " ", 3).is_empty());
}

#[test]
fn the_dropped_books_are_the_added_books_and_the_duplicates() {
    // A file dropped twice is one book.
    let report = AddReport {
        added: vec![BookId(7), BookId(5)],
        duplicates: vec![("a".into(), BookId(2)), ("b".into(), BookId(2))],
        ..AddReport::default()
    };
    assert_eq!(report.dropped_books(), [BookId(7), BookId(5), BookId(2)]);
}

#[test]
fn the_page_of_a_percent_is_an_estimate_from_one_to_the_last_page() {
    let page = |percent, pages| PageNumber::estimated_at(percent, pages).map(|p| p.label());
    assert_eq!(page(0.0, 880).as_deref(), Some("~p. 1"));
    assert_eq!(page(100.0, 880).as_deref(), Some("~p. 880"));
    assert_eq!(page(50.0, 0), None);
}

#[test]
fn the_main_button_of_a_book_reads_continues_reads_privately_or_opens() {
    use PrimaryAction::*;
    assert_eq!(PrimaryAction::of(true, true, None), Read);
    assert_eq!(PrimaryAction::of(true, true, Some(0.0)), Read);
    assert_eq!(PrimaryAction::of(true, true, Some(34.0)), ContinueReading);
    assert_eq!(PrimaryAction::of(true, false, Some(34.0)), ReadPrivately);
    assert_eq!(PrimaryAction::of(false, true, Some(34.0)), Open);
    assert_eq!(PrimaryAction::of(false, false, None), Open);
    assert_eq!(ContinueReading.label(), "Continue reading");
}

/// A book read to its end (100 %) has "Read again", and the reader opens it at its
/// start. A Guest device reads privately, and a book without an EPUB opens in another app,
/// also at 100 %.
#[test]
fn the_main_button_of_a_finished_book_reads_again() {
    use PrimaryAction::*;
    assert_eq!(PrimaryAction::of(true, true, Some(100.0)), ReadAgain);
    assert_eq!(ReadAgain.label(), "Read again");
    assert_eq!(PrimaryAction::of(true, false, Some(100.0)), ReadPrivately);
    assert_eq!(PrimaryAction::of(false, true, Some(100.0)), Open);
}

#[test]
fn status_names_round_trip() {
    for status in ReadingStatus::ALL {
        assert_eq!(status.as_str().parse::<ReadingStatus>().unwrap(), status);
    }
    assert!("favorites".parse::<ReadingStatus>().is_err());
}

fn row(item: SyncItem) -> SyncRow {
    SyncRow {
        id: 1,
        book: BookId(1),
        book_title: "Dune".into(),
        item,
        target_newer: false,
        target_modified: None,
        moves_back: false,
        device_ahead: false,
    }
}

#[test]
fn a_shelf_row_adds_or_keeps_or_deletes_with_the_merge_option() {
    let add = row(SyncItem::AddShelf {
        shelf: "Favourites".into(),
    });
    let only = row(SyncItem::TargetOnlyShelf {
        shelf: "Sci-fi".into(),
    });
    assert_eq!(add.action(true), SyncAction::Add);
    assert_eq!(only.action(true), SyncAction::Keep);
    assert_eq!(only.action(false), SyncAction::Delete);
}

#[test]
fn a_newer_target_and_progress_that_moves_back_start_unticked() {
    let mut field = row(SyncItem::Field {
        field: SyncField::Progress,
        from: Some("22%".into()),
        to: "18%".into(),
    });
    assert!(field.ticked_by_default());
    field.moves_back = true;
    assert!(!field.ticked_by_default());
    field.moves_back = false;
    field.target_newer = true;
    assert!(!field.ticked_by_default());
}

#[test]
fn stored_device_options_without_merge_merge() {
    let options: DeviceOptions =
        serde_json::from_str(r#"{"skip_finished_when_reopened":true,"convert_to_kepub":false}"#)
            .unwrap();
    assert!(options.merge);
    assert!(options.skip_finished_when_reopened);
    let device: DeviceInfo = serde_json::from_str(
        r#"{"name":"KOBOeReader","mount_point":"/Volumes/KOBOeReader","model":null,"firmware":null,"art":null}"#,
    )
    .unwrap();
    assert_eq!(device.connection, DeviceConnection::Usb);
    assert!(!device.writing);
}

#[test]
fn stored_device_options_without_a_kindle_content_type_send_books_as_ebok() {
    let options: DeviceOptions =
        serde_json::from_str(r#"{"skip_finished_when_reopened":true,"convert_to_kepub":false}"#)
            .unwrap();
    assert_eq!(options.kindle_content_type, KindleContentType::Ebok);
    let personal = DeviceOptions {
        kindle_content_type: KindleContentType::Pdoc,
        ..DeviceOptions::default()
    };
    let json = serde_json::to_value(personal).unwrap();
    assert_eq!(json["kindle_content_type"], "pdoc");
    assert_eq!(
        serde_json::from_value::<DeviceOptions>(json).unwrap(),
        personal
    );
    assert_eq!(KindleContentType::Ebok.code(), b"EBOK");
    assert_eq!(KindleContentType::Pdoc.code(), b"PDOC");
}

#[test]
fn the_time_spent_reading_is_called_time_read() {
    assert_eq!(SyncField::TimeSpent.label(), "Time read");
}

#[test]
fn scheme_and_accent_names_are_stored_in_kebab_case() {
    assert_eq!(
        serde_json::to_string(&Scheme::System).unwrap(),
        "\"system\""
    );
    assert_eq!(
        serde_json::from_str::<Accent>("\"magenta\"").unwrap(),
        Accent::Magenta
    );
}

#[test]
fn reader_settings_load_as_they_were_saved() {
    let settings: ReaderSettings = serde_json::from_str(
        r#"{"font": "georgia", "font_size": 17.0, "margins": "medium", "line_spacing": "loose", "page_turn": "curl", "page_theme": "app", "always_one_page": false, "turn_on_side_click": true}"#,
    )
    .unwrap();
    assert_eq!(settings.font, ReaderFont::Georgia);
    assert_eq!(settings.line_spacing, LineSpacing::Loose);
    assert_eq!(settings.page_turn, PageTurn::Curl);
    let back: ReaderSettings =
        serde_json::from_str(&serde_json::to_string(&settings).unwrap()).unwrap();
    assert_eq!(back, settings);
    // A value that the app does not write does not load.
    for field in [
        r#"{"font": "Comic Sans"}"#,
        r#"{"line_spacing": 1.5}"#,
        r#"{"line_spacing": null}"#,
        r#"{"page_turn": "Spin"}"#,
    ] {
        assert!(
            serde_json::from_str::<ReaderSettings>(field).is_err(),
            "{field}"
        );
    }
}

#[test]
fn a_style_sets_its_values_and_a_change_clears_its_tile() {
    let mut settings = ReaderSettings::default();
    assert_eq!(settings.selected_style(), Some(ReaderStyle::Classic));
    settings.choose_style(ReaderStyle::Easy);
    assert_eq!(settings.selected_style(), Some(ReaderStyle::Easy));
    assert_eq!(settings.look(), ReaderStyle::Easy.look());
    // A change in Customize clears the tile and keeps the style for "Reset".
    settings.letter_spacing = TextSpacing::Wider;
    assert_eq!(settings.selected_style(), None);
    assert_eq!(settings.style, ReaderStyle::Easy);
    settings.reset_to_style();
    assert_eq!(settings.selected_style(), Some(ReaderStyle::Easy));
    // The size and the page colour are not part of a style.
    settings.font_size = Some(24.0);
    settings.page_theme = Some(PageTheme::Sepia);
    settings.choose_style(ReaderStyle::Compact);
    assert_eq!(settings.selected_style(), Some(ReaderStyle::Compact));
    assert_eq!(settings.size(), 24.0);
    assert_eq!(settings.page_theme, Some(PageTheme::Sepia));
}

#[test]
fn the_page_is_high_contrast_while_the_system_asks_for_contrast_and_no_colour_is_chosen() {
    let page = |settings: ReaderSettings, increase_contrast: bool| {
        let system = SystemAccessibility {
            increase_contrast,
            ..SystemAccessibility::default()
        };
        settings.page_colour(Accessibility::default().stronger_contrast(system))
    };
    let chosen = |page| ReaderSettings {
        page_theme: Some(page),
        ..ReaderSettings::default()
    };
    assert_eq!(
        page(ReaderSettings::default(), true),
        PageTheme::HighContrast
    );
    assert_eq!(page(ReaderSettings::default(), false), PageTheme::App);
    assert_eq!(page(chosen(PageTheme::App), true), PageTheme::App);
    assert_eq!(page(chosen(PageTheme::Sepia), true), PageTheme::Sepia);
}

#[test]
fn the_easy_to_read_switch_turns_over_the_state_that_it_shows() {
    let mut settings = ReaderSettings::default();
    assert!(!settings.easy_to_read());
    settings.toggle_easy_to_read();
    assert!(settings.easy_to_read());
    assert_eq!(settings.selected_style(), Some(ReaderStyle::Easy));
    // Another font clears the tile Easy, so the switch shows off.
    settings.font = ReaderFont::Lexend;
    assert!(!settings.easy_to_read());
    // A click on the switch that shows off turns it on: the style Easy with its font.
    settings.toggle_easy_to_read();
    assert!(settings.easy_to_read());
    assert_eq!(settings.font, ReaderFont::Atkinson);
    // A click on the switch that shows on turns it off: the default style.
    settings.toggle_easy_to_read();
    assert!(!settings.easy_to_read());
    assert_eq!(settings.selected_style(), Some(ReaderStyle::default()));
}

#[test]
fn the_page_turn_is_curl_by_default() {
    assert_eq!(ReaderSettings::default().page_turn, PageTurn::Curl);
    // Settings of before the page turn have no key for it.
    let old: ReaderSettings = serde_json::from_str("{}").unwrap();
    assert_eq!(old.page_turn, PageTurn::Curl);
    // A saved page turn stays.
    let saved: ReaderSettings = serde_json::from_str(r#"{"page_turn":"slide"}"#).unwrap();
    assert_eq!(saved.page_turn, PageTurn::Slide);
}

#[test]
fn the_view_is_pages_by_default_and_no_style_changes_it() {
    let mut settings = ReaderSettings::default();
    assert_eq!(settings.view, ReadingView::Pages);
    // Settings of before the view have no key for it.
    let old: ReaderSettings = serde_json::from_str(r#"{"page_turn":"curl"}"#).unwrap();
    assert_eq!(old.view, ReadingView::Pages);
    assert_eq!(old.page_turn, PageTurn::Curl);
    // The view is not part of a style, and "Reset" leaves it.
    settings.view = ReadingView::Scroll;
    settings.choose_style(ReaderStyle::Easy);
    settings.reset_to_style();
    assert_eq!(settings.view, ReadingView::Scroll);
    assert_eq!(settings.selected_style(), Some(ReaderStyle::Easy));
    assert_eq!(ReadingView::Scroll.label(), "Scroll");
}

#[test]
fn easy_is_roomier_and_compact_is_denser_than_classic() {
    let classic = ReaderStyle::Classic.look();
    let easy = ReaderStyle::Easy.look();
    let compact = ReaderStyle::Compact.look();
    assert!(easy.line_spacing.factor() > classic.line_spacing.factor());
    assert!(easy.letter_spacing.letter_em() > classic.letter_spacing.letter_em());
    assert!(easy.word_spacing.word_em() > classic.word_spacing.word_em());
    assert_eq!(easy.margins, ReaderMargins::Wide);
    assert!(compact.line_spacing.factor() < classic.line_spacing.factor());
    assert_eq!(compact.margins, ReaderMargins::Narrow);
}

#[test]
fn the_default_style_is_the_default_of_every_value() {
    assert_eq!(
        ReaderSettings::default().look(),
        ReaderStyle::default().look()
    );
}

#[test]
fn an_added_font_survives_the_settings_file() {
    let settings = ReaderSettings {
        font: ReaderFont::Added(u64::MAX - 1),
        ..ReaderSettings::default()
    };
    let back: ReaderSettings =
        serde_json::from_str(&serde_json::to_string(&settings).unwrap()).unwrap();
    assert_eq!(back, settings);
}

#[test]
fn format_from_extension_ignores_case() {
    assert_eq!(Format::from_extension("EPUB"), Some(Format::Epub));
    assert_eq!(Format::from_extension("azw3"), Some(Format::Mobi));
    assert_eq!(Format::from_extension("txt"), None);
}

#[test]
fn larger_text_grows_the_default_size_and_keeps_a_size_that_the_user_set() {
    let default = ReaderSettings::default();
    // The default size is laid out as it is, and the zoom draws it larger.
    assert_eq!(default.page_size(1.25), ReaderSettings::DEFAULT_FONT_SIZE);
    let set = ReaderSettings {
        font_size: Some(25.0),
        ..ReaderSettings::default()
    };
    // A size that the user set keeps its size on the screen.
    assert_eq!(set.page_size(1.25), 20.0);
    assert_eq!(set.for_page(1.25).font_size, Some(20.0));
    assert_eq!(default.for_page(1.25).font_size, None);
    // The default size is no choice: the reader follows Larger text again.
    assert_eq!(
        ReaderSettings::chosen_size(ReaderSettings::DEFAULT_FONT_SIZE),
        None
    );
    assert_eq!(
        ReaderSettings::chosen_size(40.0),
        Some(ReaderSettings::MAX_FONT_SIZE)
    );
}

/// The size stepper and ⌘+ start from the size on the screen: with Larger text the
/// default shows 1.25 times larger, so a step from it goes past that size, not past 19.
#[test]
fn with_larger_text_the_screen_shows_the_default_larger_and_a_step_starts_there() {
    let default = ReaderSettings::default();
    assert_eq!(default.screen_size(1.25), 23.75);
    assert_eq!(default.screen_size(1.0), ReaderSettings::DEFAULT_FONT_SIZE);
    let set = ReaderSettings {
        font_size: Some(25.0),
        ..ReaderSettings::default()
    };
    assert_eq!(set.screen_size(1.25), 25.0);
    // The default on the screen is no choice; 19 under Larger text is one.
    assert_eq!(ReaderSettings::chosen_size_at(23.75, 1.25), None);
    assert_eq!(ReaderSettings::chosen_size_at(19.0, 1.25), Some(19.0));
    assert_eq!(ReaderSettings::chosen_size_at(19.0, 1.0), None);
}

#[test]
fn a_choice_follows_the_system_until_the_user_sets_it() {
    let system = SystemAccessibility {
        increase_contrast: true,
        reduce_motion: true,
        differentiate_without_colour: false,
    };
    let unset = Accessibility::default();
    assert!(unset.stronger_contrast(system));
    assert!(unset.less_motion(system));
    assert!(!unset.shapes(system));
    let set = Accessibility {
        stronger_contrast: Some(false),
        shapes: Some(true),
        ..Accessibility::default()
    };
    assert!(!set.stronger_contrast(system));
    assert!(set.shapes(system));
    assert!(set.less_motion(system));
    assert!(!unset.introduced);
}

/// Larger text has five choices: Off and four sizes, each with its zoom.
#[test]
fn larger_text_has_four_sizes_with_their_zoom() {
    let zooms: Vec<f32> = LargerText::ALL.iter().map(|s| s.zoom()).collect();
    assert_eq!(zooms, vec![1.0, 1.25, 1.5, 1.75, 2.0]);
    assert_eq!(Accessibility::default().larger_text, LargerText::Off);
    assert_eq!(LargerText::Off.larger(), LargerText::Percent125);
    assert_eq!(LargerText::Percent200.larger(), LargerText::Percent200);
    assert_eq!(LargerText::Percent150.smaller(), LargerText::Percent125);
    assert_eq!(LargerText::Off.smaller(), LargerText::Off);
    assert!(!LargerText::Off.is_on());
    assert!(LargerText::Percent175.is_on());
}

/// The size is stored as its percent, `larger_text_size`; Off is no size.
#[test]
fn larger_text_stores_the_size_as_its_percent() {
    let none: Accessibility = serde_json::from_str("{}").expect("empty");
    assert_eq!(none.larger_text, LargerText::Off);
    let set = Accessibility {
        larger_text: LargerText::Percent175,
        stronger_contrast: Some(true),
        ..Accessibility::default()
    };
    let json = serde_json::to_value(set).expect("json");
    assert_eq!(json["larger_text_size"], serde_json::json!(175));
    assert_eq!(json.get("larger_text"), None);
    let back: Accessibility = serde_json::from_value(json).expect("back");
    assert_eq!(back, set);
    let off = serde_json::to_value(Accessibility::default()).expect("json");
    assert_eq!(off.get("larger_text_size"), None);
    // A size that this version does not know is the nearest size that it knows.
    let odd: Accessibility = serde_json::from_str(r#"{"larger_text_size":300}"#).expect("odd");
    assert_eq!(odd.larger_text, LargerText::Percent200);
}

/// The default text size of the reader grows with each size of Larger text, up to the
/// largest text size of the reader (`ReaderSettings::default_screen_size`).
#[test]
fn the_default_text_size_of_the_reader_grows_with_each_size_up_to_the_largest() {
    let default = ReaderSettings::default();
    assert_eq!(default.screen_size(1.5), 28.5);
    assert_eq!(default.screen_size(1.75), 33.25);
    assert_eq!(default.screen_size(2.0), ReaderSettings::MAX_FONT_SIZE);
    // The layout divides the size on the screen by the zoom.
    assert_eq!(default.page_size(2.0), ReaderSettings::MAX_FONT_SIZE / 2.0);
    assert_eq!(
        default.for_page(2.0).font_size,
        Some(ReaderSettings::MAX_FONT_SIZE / 2.0)
    );
    assert_eq!(default.for_page(1.5).font_size, None);
    // The default as the screen shows it is no choice.
    assert_eq!(
        ReaderSettings::chosen_size_at(ReaderSettings::MAX_FONT_SIZE, 2.0),
        None
    );
}
