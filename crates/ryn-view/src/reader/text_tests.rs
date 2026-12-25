use super::*;
use crate::reader::model::ReaderModel;
use crate::reader::source::Source;
use ryn_api::{ApiError, BookId, LibraryId, ReaderBook, ReadingView, TextSpacing};

#[test]
fn the_size_steps_one_point_within_the_limits() {
    assert_eq!(stepped_size(19.0, false), 20.0);
    assert_eq!(stepped_size(19.0, true), 18.0);
    assert_eq!(stepped_size(18.5, false), 19.0);
    assert_eq!(stepped_size(18.5, true), 18.0);
    assert_eq!(
        stepped_size(ReaderSettings::MAX_FONT_SIZE, false),
        ReaderSettings::MAX_FONT_SIZE
    );
    assert_eq!(
        stepped_size(ReaderSettings::MIN_FONT_SIZE, true),
        ReaderSettings::MIN_FONT_SIZE
    );
}

#[test]
fn reset_names_the_style_that_it_puts_back() {
    let mut settings = ReaderSettings::default();
    assert_eq!(reset_label(&settings), "Reset to Classic");
    settings.style = ryn_api::ReaderStyle::Compact;
    assert_eq!(reset_label(&settings), "Reset to Compact");
}

#[test]
fn the_stepper_names_the_size_in_points() {
    assert_eq!(size_text(19.0), "19 pt");
    assert_eq!(size_text(18.5), "18.5 pt");
}

#[test]
fn the_summaries_name_the_font_the_layout_and_the_spacing() {
    let mut settings = ReaderSettings::default();
    assert_eq!(
        customize_summary(settings.font.label(), &settings),
        "Literata · Pages"
    );
    assert_eq!(spacing_summary(&settings), "Normal");
    settings.font = ReaderFont::Atkinson;
    assert_eq!(
        customize_summary(settings.font.label(), &settings),
        "Atkinson · Pages"
    );
    settings.view = ReadingView::Scroll;
    assert_eq!(
        customize_summary(settings.font.label(), &settings),
        "Atkinson · Scroll"
    );
    assert_eq!(layout_summary(&settings), "Scroll");
    settings.word_spacing = TextSpacing::Wide;
    assert_eq!(spacing_summary(&settings), "Custom");
}

#[test]
fn a_failed_file_is_named_in_its_message() {
    assert_eq!(
        font_failed(
            std::path::Path::new("/a/notes.ttf"),
            "This file is not a font."
        ),
        "Could not add “notes.ttf”. This file is not a font."
    );
}

fn doc() -> ReaderDoc {
    let book = ReaderBook {
        opened_from_device: None,
        book: BookId(1),
        title: "A book".into(),
        chapters: vec![],
        chapter_lengths: vec![],
        toc: vec![],
        position: None,
        language: None,
        bookmarks: vec![],
    };
    ReaderModel::new(
        Source::Library(LibraryId("a".into())),
        book,
        ReaderSettings::default(),
    )
    .doc
}

fn font(id: u64) -> FontAdd {
    FontAdd {
        font: AddedFont {
            id,
            family: format!("Family {id}"),
            faces: vec![],
        },
        other_faces: vec![],
        new_files: vec![stored(id)],
        system_family: None,
    }
}

fn stored(id: u64) -> PathBuf {
    PathBuf::from(format!("/fonts/{id}.font"))
}

fn file(name: &str, added: ApiResult<FontAdd>) -> AddedFontFile {
    (PathBuf::from(name), added)
}

#[test]
fn the_last_font_that_loads_becomes_the_font_of_the_page() {
    let mut doc = doc();
    let mut loaded = vec![];
    let applied = doc.apply_add_font_files(
        vec![
            file("/a/one.ttf", Ok(font(1))),
            file("/a/two.ttf", Ok(font(2))),
        ],
        &[],
        |font| {
            loaded.push(font.id);
            Ok(())
        },
    );
    assert_eq!(loaded, [1, 2]);
    assert_eq!(
        applied,
        FontsAdded {
            forget: vec![],
            chosen: Some(ReaderFont::Added(2)),
        }
    );
    assert_eq!(doc.font_error, None);
}

#[test]
fn a_font_that_does_not_load_is_forgotten_and_leaves_its_message() {
    let mut doc = doc();
    let applied = doc.apply_add_font_files(vec![file("/a/one.ttf", Ok(font(1)))], &[], |_| {
        Err("The system could not load this font.".to_owned())
    });
    assert_eq!(
        applied,
        FontsAdded {
            forget: vec![(1, vec![stored(1)])],
            chosen: None,
        }
    );
    assert_eq!(
        doc.font_error.as_deref(),
        Some("Could not add “one.ttf”. The system could not load this font.")
    );
}

#[test]
fn a_file_that_the_backend_refuses_leaves_its_message_and_is_not_forgotten() {
    let mut doc = doc();
    let applied = doc.apply_add_font_files(
        vec![
            file("/a/one.ttf", Ok(font(1))),
            file(
                "/a/notes.ttf",
                Err(ApiError::invalid("This file is not a font.")),
            ),
        ],
        &[],
        |_| Ok(()),
    );
    assert_eq!(
        applied,
        FontsAdded {
            forget: vec![],
            chosen: Some(ReaderFont::Added(1)),
        }
    );
    assert_eq!(
        doc.font_error.as_deref(),
        Some("Could not add “notes.ttf”. This file is not a font.")
    );
    doc.clear_font_error();
    assert_eq!(doc.font_error, None);
}

#[test]
fn only_the_removal_of_the_font_of_the_page_changes_the_page() {
    let mut doc = doc();
    doc.settings.font = ReaderFont::Added(7);
    assert_eq!(doc.font_after_removal(8, ReaderFont::Added(8)), None);
    assert_eq!(
        doc.font_after_removal(7, ReaderFont::Added(7)),
        Some(doc.settings.style.look().font)
    );
}

#[test]
fn a_font_of_the_system_is_refused_only_if_the_computer_has_it() {
    let georgia = || FontAdd {
        system_family: Some("Georgia"),
        ..font(1)
    };
    let mut doc = doc();
    let families = ["georgia".to_owned()];
    let added = vec![file("/a/georgia.ttf", Ok(georgia()))];
    let applied = doc.apply_add_font_files(added, &families, |_| Ok(()));
    assert_eq!(
        applied,
        FontsAdded {
            forget: vec![(1, vec![stored(1)])],
            chosen: None,
        }
    );
    assert_eq!(
        doc.font_error.as_deref(),
        Some("Could not add “georgia.ttf”. Readwyn already has a font named “Georgia”.")
    );
    doc.clear_font_error();
    let families = ["Charter".to_owned()];
    let added = vec![file("/a/georgia.ttf", Ok(georgia()))];
    let applied = doc.apply_add_font_files(added, &families, |_| Ok(()));
    assert_eq!(applied.chosen, Some(ReaderFont::Added(1)));
    assert_eq!(doc.font_error, None);
}

#[test]
fn the_removal_of_a_font_that_fills_the_font_of_the_page_changes_the_page() {
    let mut doc = doc();
    doc.settings.font = ReaderFont::Georgia;
    assert_eq!(doc.font_after_removal(7, ReaderFont::Charter), None);
    assert_eq!(
        doc.font_after_removal(7, ReaderFont::Georgia),
        Some(doc.settings.style.look().font)
    );
}
