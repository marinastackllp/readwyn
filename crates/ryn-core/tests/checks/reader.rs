#[path = "../support/mod.rs"]
mod support;

use ryn_api::calls::*;
use ryn_api::{
    Accent, Appearance, BookId, LineSpacing, PageTurn, ReaderFont, ReaderSettings, ReadingPosition,
    RenderBlock, Scheme,
};
use ryn_fixtures::books::{BookSpec, cbz};
use ryn_fixtures::kobo::{KoboBook, KoboHighlight, write_device};
use ryn_store::StepClock;
use support::{Env, START, record_count};

const PIRANESI: BookId = BookId(7);

#[test]
fn the_reader_opens_an_epub_with_its_chapters_and_table_of_contents() {
    let env = Env::new();
    let lib = env.imported();
    let book = env.core.open_reader(&lib, PIRANESI).unwrap();
    assert_eq!(book.title, "Piranesi");
    let languages = env.core.book(&lib, PIRANESI).unwrap().row.languages;
    assert!(!languages.is_empty());
    assert_eq!(book.language.as_ref(), languages.first());
    assert_eq!(book.position, None);
    assert_eq!(book.chapters.len(), 4, "three chapters and the notes");
    assert_eq!(book.chapter_lengths.len(), 4);
    assert!(book.chapter_lengths[0] > 1000);
    let titles: Vec<&str> = book.toc.iter().map(|e| e.title.as_str()).collect();
    assert_eq!(
        titles,
        ["The First Hall", "The Drowned Halls", "Notes on the Tides"]
    );
    let chapter = env.core.reader_chapter(&lib, PIRANESI, 0).unwrap();
    assert_eq!(chapter.path, book.chapters[0]);
    assert!(matches!(chapter.blocks[0], RenderBlock::Text(_)));
    let image = chapter
        .blocks
        .iter()
        .find_map(|b| match b {
            RenderBlock::Image(image) => Some(image.path.clone()),
            _ => None,
        })
        .unwrap();
    assert!(image.is_file());
    assert!(image.starts_with(&env.paths.cache_root));
    assert!(env.core.reader_chapter(&lib, PIRANESI, 99).is_err());
}

#[test]
fn a_book_without_an_epub_cannot_be_read() {
    let env = Env::new();
    let lib = env.imported();
    // A PDF without a text layer does not convert, so the book has no EPUB.
    let scan = b"%PDF-1.4\n1 0 obj << /Type /Catalog /Pages 2 0 R >> endobj\n\
        2 0 obj << /Type /Pages /Kids [3 0 R] /Count 1 >> endobj\n\
        3 0 obj << /Type /Page /MediaBox [0 0 612 792] >> endobj\n\
        4 0 obj << /Title (Notes) >> endobj\ntrailer << /Root 1 0 R /Info 4 0 R >>\n%%EOF";
    let pdf_only = env
        .core
        .add_books(&lib, &[env.file("notes.pdf", scan)])
        .unwrap()
        .added[0];
    let error = env.core.open_reader(&lib, pdf_only).unwrap_err();
    assert_eq!(error.kind, ryn_api::ErrorKind::NotFound);
}

/// Piranesi on the Kobo as the KEPUB of the library's EPUB, with one highlight on the
/// second sentence of the first paragraph.
fn piranesi_on_kobo(env: &Env) -> String {
    let spec = ryn_fixtures::calibre::standard_books()
        .into_iter()
        .find(|b| b.id == 7)
        .unwrap()
        .spec;
    let spans = ryn_fixtures::books::kepub_spans(&spec.chapters[0]);
    let (span, sentence) = spans[0][1].clone();
    let quote = sentence.trim_end().to_owned();
    let mut book = KoboBook::new(
        "Susanna Clarke/Piranesi - Susanna Clarke.kepub.epub",
        "Piranesi",
        "Susanna Clarke",
    );
    book.read_status = 1;
    book.opf_folder = Some("OEBPS".into());
    book.file = Some(ryn_fixtures::books::kepub(&spec, "OEBPS"));
    book.chapters = vec![("text/chapter1.xhtml".into(), Some("The First Hall".into()))];
    let mut highlight = KoboHighlight::new("light", "text/chapter1.xhtml", &quote, None);
    highlight.start = Some((span.clone(), 0));
    highlight.end = Some((span, quote.chars().count() as u32));
    book.highlights = vec![highlight];
    write_device(&env.kobo(), &[book]);
    quote
}

#[test]
fn kobo_highlights_show_in_place_in_their_chapter() {
    let env = Env::new();
    let lib = env.imported();
    let quote = piranesi_on_kobo(&env);
    let report = env.sync(&lib, ryn_api::SyncDirection::FromDevice);
    assert_eq!(report.highlights_added, 1);
    let chapter = env.core.reader_chapter(&lib, PIRANESI, 0).unwrap();
    assert_eq!(chapter.highlights.len(), 1);
    let placed = &chapter.highlights[0];
    assert_eq!(placed.id, "light");
    let text: String = chapter
        .blocks
        .iter()
        .filter_map(|b| match b {
            RenderBlock::Text(t) => Some(t),
            _ => None,
        })
        .flat_map(|t| &t.inlines)
        .filter_map(|i| match i {
            ryn_api::Inline::Text(run) => Some(run),
            ryn_api::Inline::LineBreak => None,
        })
        .flat_map(|run| {
            run.text
                .chars()
                .enumerate()
                .map(move |(i, c)| (run.start as usize + i, c))
        })
        .filter(|(at, _)| (placed.start as usize..placed.end as usize).contains(at))
        .map(|(_, c)| c)
        .collect();
    assert_eq!(text, quote);
    assert!(
        env.core
            .reader_chapter(&lib, PIRANESI, 1)
            .unwrap()
            .highlights
            .is_empty()
    );
}

#[test]
fn the_reading_position_is_stored_in_the_log_and_read_after_a_restart() {
    let mut env = Env::new();
    let lib = env.imported();
    let data = env.core.libraries().unwrap()[0].data_folder.clone();
    let book = env.core.open_reader(&lib, PIRANESI).unwrap();
    let position = ReadingPosition {
        chapter: book.chapters[1].clone(),
        offset: 120,
    };
    env.core
        .set_reading_position(&lib, PIRANESI, &position)
        .unwrap();
    let before = record_count(&data);
    env.core
        .set_reading_position(&lib, PIRANESI, &position)
        .unwrap();
    assert_eq!(record_count(&data), before);
    env.restart();
    let reopened = env.core.open_reader(&lib, PIRANESI).unwrap();
    assert_eq!(reopened.position, Some(position));
}

/// A book that only a device read (a Kobo gives a percent, not a place) opens at that
/// percent, so "Continue reading" continues. A finished book opens at its start.
#[test]
fn a_book_with_a_percent_and_no_place_opens_at_the_percent() {
    let env = Env::new();
    let lib = env.imported();
    let first = env.core.open_reader(&lib, PIRANESI).unwrap();
    assert_eq!(first.position, None);
    env.core.record_progress(&lib, PIRANESI, 50.0).unwrap();
    let book = env.core.open_reader(&lib, PIRANESI).unwrap();
    let Some(position) = book.position.clone() else {
        panic!("the reader opens at the percent");
    };
    let chapter = book
        .chapters
        .iter()
        .position(|c| *c == position.chapter)
        .unwrap();
    let share =
        ryn_api::reading_place::share_at(&book.chapter_lengths, chapter as u32, position.offset);
    assert!((share - 0.5).abs() < 0.01, "{share}");
    env.core.record_progress(&lib, PIRANESI, 100.0).unwrap();
    let done = env.core.open_reader(&lib, PIRANESI).unwrap();
    assert_eq!(done.position, None, "a finished book opens at its start");
}

/// The core keeps the book that the reader has open, so turning pages does not open the
/// file again. A test sees the kept book through its file: with the file moved away, a
/// kept book still gives its chapters, and a released book does not.
#[test]
fn closing_the_reader_releases_the_open_book() {
    let env = Env::new();
    let lib = env.imported();
    let book = env.core.open_reader(&lib, PIRANESI).unwrap();
    let epub = env
        .core
        .book(&lib, PIRANESI)
        .unwrap()
        .reading_epub()
        .unwrap()
        .path
        .clone();
    let moved = epub.with_extension("moved");
    std::fs::rename(&epub, &moved).unwrap();
    assert!(
        env.core.reader_chapter(&lib, PIRANESI, 1).is_ok(),
        "the open book is kept"
    );

    env.core.close_reader(&lib, BookId(1)).unwrap();
    assert!(env.core.reader_chapter(&lib, PIRANESI, 1).is_ok());

    // The last position is stored after the close; it does not keep the book again.
    std::fs::rename(&moved, &epub).unwrap();
    env.core.close_reader(&lib, PIRANESI).unwrap();
    let position = ReadingPosition {
        chapter: book.chapters[1].clone(),
        offset: 120,
    };
    env.core
        .set_reading_position(&lib, PIRANESI, &position)
        .unwrap();
    std::fs::rename(&epub, &moved).unwrap();
    assert!(
        env.core.reader_chapter(&lib, PIRANESI, 1).is_err(),
        "a released book is read from its file again"
    );
    std::fs::rename(&moved, &epub).unwrap();
    assert_eq!(
        env.core.book(&lib, PIRANESI).unwrap().row.percent_read,
        Some(
            ((book.chapter_lengths[0] + 120) * 100 / book.chapter_lengths.iter().sum::<u32>())
                as f32
        )
    );
}

#[test]
fn reading_in_the_reader_records_progress_and_starts_a_read() {
    let env = Env::new();
    let lib = env.imported();
    let book = env.core.open_reader(&lib, PIRANESI).unwrap();
    let total: u32 = book.chapter_lengths.iter().sum();
    let detail = env.core.book(&lib, PIRANESI).unwrap();
    assert_eq!(detail.row.percent_read, None);
    let status = detail.row.status;
    assert_eq!(status, Some(ryn_api::ReadingStatus::NextUp));

    let start = ReadingPosition {
        chapter: book.chapters[0].clone(),
        offset: 0,
    };
    env.core
        .set_reading_position(&lib, PIRANESI, &start)
        .unwrap();
    let detail = env.core.book(&lib, PIRANESI).unwrap();
    assert_eq!(detail.row.percent_read, None);
    assert_eq!(detail.row.status, status);
    assert_eq!(detail.row.last_read, None);

    let offset = 120;
    let position = ReadingPosition {
        chapter: book.chapters[1].clone(),
        offset,
    };
    env.core
        .set_reading_position(&lib, PIRANESI, &position)
        .unwrap();
    let expected = ((book.chapter_lengths[0] + offset) * 100 / total) as f32;
    let detail = env.core.book(&lib, PIRANESI).unwrap();
    assert_eq!(detail.row.percent_read, Some(expected));
    assert_eq!(
        detail.row.status,
        Some(ryn_api::ReadingStatus::CurrentlyReading)
    );
    assert!(detail.row.last_read.is_some());

    let last = book.chapters.len() - 1;
    let end = ReadingPosition {
        chapter: book.chapters[last].clone(),
        offset: book.chapter_lengths[last],
    };
    env.core.set_reading_position(&lib, PIRANESI, &end).unwrap();
    let detail = env.core.book(&lib, PIRANESI).unwrap();
    assert_eq!(detail.row.percent_read, Some(100.0));
    assert_eq!(
        detail.row.status,
        Some(ryn_api::ReadingStatus::CurrentlyReading)
    );
}

#[test]
fn reader_settings_are_kept_across_a_restart() {
    let mut env = Env::new();
    assert_eq!(
        env.core.reader_settings().unwrap(),
        ReaderSettings::default()
    );
    let settings = ReaderSettings {
        font: ReaderFont::Palatino,
        font_size: Some(22.0),
        page_turn: PageTurn::Flip,
        ..ReaderSettings::default()
    };
    env.core.set_reader_settings(settings).unwrap();
    env.restart();
    assert_eq!(env.core.reader_settings().unwrap(), settings);
    assert_eq!(
        env.core.device_options().unwrap(),
        ryn_api::DeviceOptions::default()
    );
}

#[test]
fn the_choices_of_the_text_panel_survive_a_restart_in_the_settings_file() {
    let mut env = Env::new();
    let mut settings = ReaderSettings {
        page_theme: Some(ryn_api::PageTheme::Sepia),
        font_size: Some(23.0),
        ..ReaderSettings::default()
    };
    settings.choose_style(ryn_api::ReaderStyle::Easy);
    // Customized: the font is not the font of the style, and no tile is selected.
    settings.font = ReaderFont::Lexend;
    settings.letter_spacing = ryn_api::TextSpacing::Wider;
    settings.view = ryn_api::ReadingView::Scroll;
    settings.word_spacing = ryn_api::TextSpacing::Normal;
    assert_eq!(settings.selected_style(), None);
    env.core.set_reader_settings(settings).unwrap();

    let file = env.paths.settings_file();
    let json: serde_json::Value = serde_json::from_slice(&std::fs::read(&file).unwrap()).unwrap();
    assert_eq!(json["reader"]["style"], "easy");
    assert_eq!(json["reader"]["font"], "lexend");
    assert_eq!(json["reader"]["letter_spacing"], "wider");
    assert_eq!(json["reader"]["page_theme"], "sepia");
    assert_eq!(json["reader"]["view"], "scroll");

    env.restart();
    let back = env.core.reader_settings().unwrap();
    assert_eq!(back, settings);
    assert_eq!(back.selected_style(), None);
    let mut reset = back;
    reset.reset_to_style();
    assert_eq!(reset.look(), ryn_api::ReaderStyle::Easy.look());
    assert_eq!(reset.selected_style(), Some(ryn_api::ReaderStyle::Easy));
}

#[test]
fn the_reader_type_is_literata_at_the_default_size_by_default() {
    let env = Env::new();
    let settings = env.core.reader_settings().unwrap();
    assert_eq!(settings.font, ReaderFont::Literata);
    assert_eq!(settings.font_size, None);
    assert_eq!(settings.line_spacing, LineSpacing::Normal);
    assert_eq!(settings.size(), ReaderSettings::DEFAULT_FONT_SIZE);
}

#[test]
fn the_appearance_is_kept_across_a_restart() {
    let mut env = Env::new();
    assert_eq!(env.core.appearance().unwrap(), Appearance::default());
    let settings = ReaderSettings {
        font_size: Some(20.0),
        ..ReaderSettings::default()
    };
    env.core.set_reader_settings(settings).unwrap();
    let appearance = Appearance {
        scheme: Scheme::System,
        accent: Accent::Lime,
        larger_covers: true,
        ..Appearance::default()
    };
    env.core.set_appearance(appearance).unwrap();
    env.restart();
    assert_eq!(env.core.appearance().unwrap(), appearance);
    assert_eq!(env.core.reader_settings().unwrap(), settings);
}

/// The Dock tile plug-in (`macos/dock-tile/ReadwynDockTile.m`) reads the accent from
/// this file and this key while the app is closed.
#[test]
fn the_accent_is_in_the_appearance_of_the_settings_file() {
    let env = Env::new();
    let appearance = Appearance {
        accent: Accent::Mint,
        ..Appearance::default()
    };
    env.core.set_appearance(appearance).unwrap();
    let file = env.paths.settings_file();
    let settings: serde_json::Value =
        serde_json::from_slice(&std::fs::read(file).unwrap()).unwrap();
    assert_eq!(settings["appearance"]["accent"], "mint");
}

#[test]
fn an_unknown_key_of_the_reader_settings_changes_nothing() {
    let env = Env::new();
    let file = env.paths.settings_file();
    std::fs::create_dir_all(file.parent().unwrap()).unwrap();
    std::fs::write(
        &file,
        r#"{"reader": {"font": "charter", "font_size": 21.0, "theme": "sepia"}}"#,
    )
    .unwrap();
    let settings = env.core.reader_settings().unwrap();
    assert_eq!(
        (settings.font, settings.font_size),
        (ReaderFont::Charter, Some(21.0))
    );
    assert_eq!(env.core.appearance().unwrap(), Appearance::default());
}

/// A page turn that stays inside the same whole percent is reading too: the book gets the
/// last-read date of that page turn, and it goes first in the sort "Last read".
#[test]
fn a_page_turn_inside_the_same_percent_moves_the_last_read_date() {
    let clock = StepClock::at(START, 1);
    let env = Env::with_clock(clock.clone());
    let lib = env.imported();
    let turn = |book, position: &ReadingPosition| {
        env.core.set_reading_position(&lib, book, position).unwrap();
        env.core.book(&lib, book).unwrap().row
    };
    let spec = BookSpec::with_chapter_words("A Long Novel", &[10_000]);
    let novel = env.add_new_book(&lib, "novel.epub", &spec);
    let chapters = env.core.open_reader(&lib, novel).unwrap().chapters;
    let place = |offset| ReadingPosition {
        chapter: chapters[0].clone(),
        offset,
    };
    let file = env.file("comic.cbz", &cbz("Night Tram", "Ines Okafor", 110));
    let comic = env.core.add_books(&lib, &[file]).unwrap().added[0];
    let pages = env.core.open_comic(&lib, comic).unwrap();

    let turns = [
        (novel, place(20_000), place(20_001)),
        (comic, pages.position_of(11), pages.position_of(12)),
    ];
    for (book, page, next_page) in turns {
        let before = turn(book, &page);
        env.core.record_progress(&lib, PIRANESI, 30.0).unwrap();
        env.core.record_progress(&lib, PIRANESI, 31.0).unwrap();

        clock.advance(86_400);
        let after = turn(book, &next_page);

        assert_eq!(after.percent_read, before.percent_read);
        let day_later = before.last_read.unwrap().0 + 86_400_000;
        assert!(
            after.last_read.unwrap().0 >= day_later,
            "the last-read date of {} stays {:?}",
            after.title,
            after.last_read
        );
        let query = ryn_api::BookQuery {
            sort: ryn_api::SortKey::LastRead,
            descending: true,
            ..ryn_api::BookQuery::default()
        };
        assert_eq!(env.core.list_books(&lib, &query).unwrap()[0].id, book);
    }
}
