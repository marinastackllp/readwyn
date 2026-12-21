#[path = "../support/mod.rs"]
mod support;

use ryn_api::calls::*;
use ryn_api::{
    AnnotationKind, BookId, BookQuery, ErrorKind, Filter, HighlightColor, LibraryId, NewHighlight,
};
use support::{Env, record_count};

const PIRANESI: BookId = BookId(7);

fn range_of(env: &Env, lib: &LibraryId, quote: &str) -> (u32, u32) {
    let path = env.core.book_file(lib, PIRANESI).unwrap();
    let book = ryn_formats::BookText::open(&path).unwrap();
    let reader = env.core.open_reader(lib, PIRANESI).unwrap();
    let text = book.chapter(&reader.chapters[0]).unwrap().text();
    let at = text.find(quote).unwrap();
    let start = text[..at].chars().count() as u32;
    (start, start + quote.chars().count() as u32)
}

fn new(start: u32, end: u32, color: HighlightColor, note: Option<&str>) -> NewHighlight {
    NewHighlight {
        chapter: 0,
        start,
        end,
        color,
        note: note.map(str::to_owned),
    }
}

#[test]
fn a_mac_highlight_is_stored_with_its_anchor_context_footnotes_and_page() {
    let env = Env::new();
    let lib = env.imported();
    let data = env.core.libraries().unwrap()[0].data_folder.clone();
    // The end of paragraph 3 of chapter 1, just before its footnote reference.
    let quote = "My notes for the year filled two notebooks and part of a third.";
    let (start, end) = {
        let path = env.core.book_file(&lib, PIRANESI).unwrap();
        let book = ryn_formats::BookText::open(&path).unwrap();
        let reader = env.core.open_reader(&lib, PIRANESI).unwrap();
        let text = book.chapter(&reader.chapters[0]).unwrap().text();
        let at = text.find(&format!("{quote}fn1")).unwrap();
        let start = text[..at].chars().count() as u32;
        (start, start + quote.chars().count() as u32)
    };
    let before = record_count(&data);
    let made = env
        .core
        .create_highlight(&lib, PIRANESI, &new(start, end, HighlightColor::Blue, None))
        .unwrap();
    assert_eq!(record_count(&data), before + 1, "one log record");
    assert_eq!(made.source, "mac");
    assert_eq!(made.kind, AnnotationKind::Highlight);
    assert_eq!(made.color, HighlightColor::Blue);
    assert_eq!(made.text, quote);
    assert_eq!(made.chapter_title.as_deref(), Some("The First Hall"));
    assert_eq!(made.chapter_index, Some(0));
    assert!(made.created.is_some() && made.created == made.modified);
    // The anchor is measured on the converted EPUB 3 of the book's file group (the fixture
    // is an EPUB 2), which the reader opens.
    let anchor = made.anchor.clone().unwrap();
    assert_eq!((anchor.start, anchor.end), (start, end));
    let detail = env.core.book(&lib, PIRANESI).unwrap();
    let epub = detail.reading_epub().unwrap();
    assert!(epub.converted_from.is_some());
    assert_eq!(anchor.book_hash, epub.content_hash);
    let context = made.context.clone().unwrap();
    assert!(context.after.starts_with("¹"), "{:?}", context.after);
    assert_eq!(
        context.notes[0].text,
        "The Other comes on Tuesdays and Fridays."
    );
    assert_eq!(
        made.location.as_ref().unwrap().print_page.as_deref(),
        Some("1")
    );
    assert_eq!(made.page, Some(ryn_api::PageNumber::Print("1".into())));
    let detail = env.core.book(&lib, PIRANESI).unwrap();
    assert_eq!(detail.annotations, vec![made.clone()]);
    let chapter = env.core.reader_chapter(&lib, PIRANESI, 0).unwrap();
    let placed = &chapter.highlights[0];
    assert_eq!(
        (placed.id.as_str(), placed.start, placed.end, placed.color),
        (made.id.as_str(), start, end, HighlightColor::Blue)
    );
}

#[test]
fn a_highlight_with_a_note_in_each_colour() {
    let mut env = Env::new();
    let lib = env.imported();
    let (start, end) = range_of(&env, &lib, "The beauty of the house is immeasurable;");
    for color in HighlightColor::ALL {
        let note = format!("A {} note.", color.label());
        let made = env
            .core
            .create_highlight(&lib, PIRANESI, &new(start, end, color, Some(&note)))
            .unwrap();
        assert_eq!(made.kind, AnnotationKind::Note);
        assert_eq!(made.note.as_deref(), Some(note.as_str()));
        assert_eq!(made.color, color);
    }
    env.restart();
    let colours: Vec<HighlightColor> = env
        .core
        .book(&lib, PIRANESI)
        .unwrap()
        .annotations
        .iter()
        .map(|a| a.color)
        .collect();
    let mut sorted = colours.clone();
    sorted.sort_by_key(|c| HighlightColor::ALL.iter().position(|x| x == c));
    assert_eq!(sorted, HighlightColor::ALL);
    let placed = env
        .core
        .reader_chapter(&lib, PIRANESI, 0)
        .unwrap()
        .highlights;
    assert_eq!(placed.len(), 4);
    assert!(placed.iter().all(|h| h.note.is_some()));
}

#[test]
fn a_highlight_can_be_edited_one_field_at_a_time_and_deleted() {
    let env = Env::new();
    let lib = env.imported();
    let (start, end) = range_of(&env, &lib, "The beauty of the house is immeasurable;");
    let made = env
        .core
        .create_highlight(
            &lib,
            PIRANESI,
            &new(start, end, HighlightColor::Yellow, None),
        )
        .unwrap();
    env.core
        .update_highlight(
            &lib,
            PIRANESI,
            &made.id,
            &ryn_api::HighlightChange::both(Some("Now with a note.".into()), HighlightColor::Green),
        )
        .unwrap();
    let edited = env.core.book(&lib, PIRANESI).unwrap().annotations[0].clone();
    assert_eq!(edited.kind, AnnotationKind::Note);
    assert_eq!(edited.note.as_deref(), Some("Now with a note."));
    assert_eq!(edited.color, HighlightColor::Green);
    assert!(edited.modified > made.modified);
    assert_eq!(edited.created, made.created);
    assert_eq!(
        (&edited.anchor, &edited.context),
        (&made.anchor, &made.context)
    );
    assert_eq!(edited.source, "mac");
    // A change of one field keeps the stored value of the other field.
    env.core
        .update_highlight(
            &lib,
            PIRANESI,
            &made.id,
            &ryn_api::HighlightChange::color(HighlightColor::Pink),
        )
        .unwrap();
    let recoloured = env.core.book(&lib, PIRANESI).unwrap().annotations[0].clone();
    assert_eq!(
        (recoloured.note.as_deref(), recoloured.color),
        (Some("Now with a note."), HighlightColor::Pink)
    );
    env.core
        .update_highlight(
            &lib,
            PIRANESI,
            &made.id,
            &ryn_api::HighlightChange::note(Some("Another note.".into())),
        )
        .unwrap();
    let renoted = env.core.book(&lib, PIRANESI).unwrap().annotations[0].clone();
    assert_eq!(
        (renoted.note.as_deref(), renoted.color),
        (Some("Another note."), HighlightColor::Pink)
    );
    env.core
        .update_highlight(
            &lib,
            PIRANESI,
            &made.id,
            &ryn_api::HighlightChange::both(None, HighlightColor::Green),
        )
        .unwrap();
    let plain = env.core.book(&lib, PIRANESI).unwrap().annotations[0].clone();
    assert_eq!((plain.kind, plain.note), (AnnotationKind::Highlight, None));
    env.core.delete_highlight(&lib, PIRANESI, &made.id).unwrap();
    assert!(
        env.core
            .book(&lib, PIRANESI)
            .unwrap()
            .annotations
            .is_empty()
    );
    assert!(
        env.core
            .reader_chapter(&lib, PIRANESI, 0)
            .unwrap()
            .highlights
            .is_empty()
    );
    // A highlight that is gone already (a second copy of the app deleted it first) is
    // deleted: the call works and writes nothing (`docs/storage.md`, "Faults of the
    // computer"). The book must still be there.
    let data = env.core.libraries().unwrap()[0].data_folder.clone();
    let records = record_count(&data);
    env.core
        .delete_highlight(&lib, PIRANESI, &made.id)
        .expect("a highlight that is gone already is deleted");
    assert_eq!(
        record_count(&data),
        records,
        "no record for a gone highlight"
    );
    assert!(
        env.core
            .book(&lib, PIRANESI)
            .unwrap()
            .annotations
            .is_empty()
    );
    let no_book = env
        .core
        .delete_highlight(&lib, BookId(999), &made.id)
        .unwrap_err();
    assert_eq!(no_book.kind, ErrorKind::NotFound);
}

#[test]
fn a_deleted_highlight_comes_back_as_it_was_with_restore() {
    let env = Env::new();
    let lib = env.imported();
    let (start, end) = range_of(&env, &lib, "The beauty of the house is immeasurable;");
    let made = env
        .core
        .create_highlight(
            &lib,
            PIRANESI,
            &new(start, end, HighlightColor::Blue, Some("A note.")),
        )
        .unwrap();
    let before = env.core.book(&lib, PIRANESI).unwrap().annotations;
    env.core.delete_highlight(&lib, PIRANESI, &made.id).unwrap();
    env.core
        .restore_highlight(&lib, PIRANESI, &before[0])
        .unwrap();
    let after = env.core.book(&lib, PIRANESI).unwrap().annotations;
    assert_eq!(after, before);
    assert_eq!(
        env.core
            .reader_chapter(&lib, PIRANESI, 0)
            .unwrap()
            .highlights
            .len(),
        1
    );
    let error = env
        .core
        .restore_highlight(&lib, BookId(999), &before[0])
        .unwrap_err();
    assert_eq!(error.kind, ErrorKind::NotFound);
}

#[test]
fn a_range_without_text_is_refused() {
    let env = Env::new();
    let lib = env.imported();
    let (start, _) = range_of(&env, &lib, "The beauty of the house");
    for (a, b) in [(start, start), (start + 5, start), (999_999, 1_000_000)] {
        let error = env
            .core
            .create_highlight(&lib, PIRANESI, &new(a, b, HighlightColor::Pink, None))
            .unwrap_err();
        assert_eq!(error.kind, ErrorKind::Invalid);
    }
    assert!(
        env.core
            .book(&lib, PIRANESI)
            .unwrap()
            .annotations
            .is_empty()
    );
    let made = env
        .core
        .create_highlight(
            &lib,
            PIRANESI,
            &new(start - 1, start + 11, HighlightColor::Pink, None),
        )
        .unwrap();
    assert_eq!(made.text, "The beauty");
    assert_eq!(made.anchor.unwrap().start, start);
}

#[test]
fn the_notebook_lists_the_books_with_highlights_and_counts_them() {
    let env = Env::new();
    let lib = env.imported();
    let highlighted = BookQuery {
        filter: Filter {
            highlighted: true,
            ..Filter::default()
        },
        ..BookQuery::default()
    };
    let before = env.core.list_books(&lib, &highlighted).unwrap();
    assert!(before.iter().all(|row| row.highlights > 0));
    assert!(!before.iter().any(|row| row.id == PIRANESI));
    let quote = "My notes for the year filled two notebooks and part of a third.";
    let (start, end) = range_of(&env, &lib, quote);
    for color in [HighlightColor::Pink, HighlightColor::Green] {
        env.core
            .create_highlight(&lib, PIRANESI, &new(start, end, color, None))
            .unwrap();
    }
    let after = env.core.list_books(&lib, &highlighted).unwrap();
    let piranesi = after.iter().find(|row| row.id == PIRANESI).unwrap();
    assert_eq!(piranesi.highlights, 2);
    assert_eq!(after.len(), before.len() + 1);
    assert_eq!(env.core.book(&lib, PIRANESI).unwrap().row.highlights, 2);
}

#[test]
fn each_book_counts_its_highlights_and_notes_and_the_notebook_counts_the_library() {
    let env = Env::new();
    let lib = env.imported();
    let before = env.core.notebook_counts(&lib).unwrap();
    let quote = "My notes for the year filled two notebooks and part of a third.";
    let (start, end) = range_of(&env, &lib, quote);
    env.core
        .create_highlight(&lib, PIRANESI, &new(start, end, HighlightColor::Pink, None))
        .unwrap();
    env.core
        .create_highlight(
            &lib,
            PIRANESI,
            &new(start, end, HighlightColor::Blue, Some("A note.")),
        )
        .unwrap();
    let row = env.core.book(&lib, PIRANESI).unwrap().row;
    assert_eq!((row.highlights, row.notes), (2, 1));
    let listed = env
        .core
        .list_books(&lib, &BookQuery::default())
        .unwrap()
        .into_iter()
        .find(|row| row.id == PIRANESI)
        .unwrap();
    assert_eq!((listed.highlights, listed.notes), (2, 1));
    let after = env.core.notebook_counts(&lib).unwrap();
    assert_eq!(after.highlights, before.highlights + 2);
    assert_eq!(after.notes, before.notes + 1);
    assert_eq!(after.books, before.books + 1);
    let rows = env.core.list_books(&lib, &BookQuery::default()).unwrap();
    assert_eq!(
        rows.iter().map(|r| r.highlights).sum::<u32>(),
        after.highlights
    );
    assert_eq!(rows.iter().map(|r| r.notes).sum::<u32>(), after.notes);
    // My Words belongs to the app: the notebook counts every word.
    env.core.save_word("forlornness", &lib, PIRANESI).unwrap();
    env.core.save_word("Halls", &lib, PIRANESI).unwrap();
    assert_eq!(
        env.core.notebook_counts(&lib).unwrap().words,
        after.words + 2
    );
}

/// A highlight stores the title of the table-of-contents entry that holds it, also in a
/// book whose contents are not in reading order (the copyright page last).
mod contents_out_of_reading_order {
    use std::io::Write;

    use ryn_api::calls::*;
    use ryn_api::{HighlightColor, NewHighlight};

    use super::support::Env;
    /// An EPUB 3 whose spine is the copyright page, then two chapters, and whose table of
    /// contents lists the two chapters first and the copyright page last.
    fn epub() -> Vec<u8> {
        let files: [(&str, String); 7] = [
            ("mimetype", "application/epub+zip".to_owned()),
            (
                "META-INF/container.xml",
                "<?xml version=\"1.0\"?><container version=\"1.0\" xmlns=\"urn:oasis:names:tc:opendocument:xmlns:container\"><rootfiles><rootfile full-path=\"OEBPS/content.opf\" media-type=\"application/oebps-package+xml\"/></rootfiles></container>".to_owned(),
            ),
            (
                "OEBPS/content.opf",
                "<?xml version=\"1.0\" encoding=\"utf-8\"?>\
    <package xmlns=\"http://www.idpf.org/2007/opf\" version=\"3.0\" unique-identifier=\"uid\">\
    <metadata xmlns:dc=\"http://purl.org/dc/elements/1.1/\">\
    <dc:identifier id=\"uid\">urn:uuid:5f0c3a4e-8d1b-4c2a-9e47-0b7d3c1a2f10</dc:identifier>\
    <dc:title>The Lighthouse Ledger</dc:title><dc:creator>Wren Aldous</dc:creator>\
    <dc:language>en</dc:language><meta property=\"dcterms:modified\">2026-01-01T00:00:00Z</meta>\
    </metadata><manifest>\
    <item id=\"nav\" href=\"nav.xhtml\" media-type=\"application/xhtml+xml\" properties=\"nav\"/>\
    <item id=\"copyright\" href=\"copyright.xhtml\" media-type=\"application/xhtml+xml\"/>\
    <item id=\"one\" href=\"one.xhtml\" media-type=\"application/xhtml+xml\"/>\
    <item id=\"two\" href=\"two.xhtml\" media-type=\"application/xhtml+xml\"/>\
    </manifest><spine><itemref idref=\"copyright\"/><itemref idref=\"one\"/><itemref idref=\"two\"/></spine></package>"
                    .to_owned(),
            ),
            (
                "OEBPS/nav.xhtml",
                "<?xml version=\"1.0\" encoding=\"utf-8\"?><html xmlns=\"http://www.w3.org/1999/xhtml\" xmlns:epub=\"http://www.idpf.org/2007/ops\"><head><title>Contents</title></head><body>\
    <nav epub:type=\"toc\"><h1>Contents</h1><ol>\
    <li><a href=\"one.xhtml\">The Keeper</a></li>\
    <li><a href=\"two.xhtml\">The Storm</a></li>\
    <li><a href=\"copyright.xhtml\">Copyright</a></li>\
    </ol></nav></body></html>"
                    .to_owned(),
            ),
            ("OEBPS/copyright.xhtml", page("Copyright", "Copyright 2026 by Wren Aldous. All rights reserved.")),
            ("OEBPS/one.xhtml", page("The Keeper", "The keeper climbed the stairs every evening and lit the great lamp above the bay.")),
            ("OEBPS/two.xhtml", page("The Storm", "The storm came over the headland at night, and the rainfall drummed on the glass of the lantern room.")),
        ];
        let mut zip = zip::ZipWriter::new(std::io::Cursor::new(Vec::new()));
        for (name, content) in files {
            let method = if name == "mimetype" {
                zip::CompressionMethod::Stored
            } else {
                zip::CompressionMethod::Deflated
            };
            zip.start_file(
                name,
                zip::write::SimpleFileOptions::default().compression_method(method),
            )
            .unwrap();
            zip.write_all(content.as_bytes()).unwrap();
        }
        zip.finish().unwrap().into_inner()
    }

    fn page(title: &str, text: &str) -> String {
        format!(
            "<?xml version=\"1.0\" encoding=\"utf-8\"?><html xmlns=\"http://www.w3.org/1999/xhtml\"><head><title>{title}</title></head><body><h1>{title}</h1><p>{text}</p></body></html>"
        )
    }

    #[test]
    fn a_highlight_takes_the_title_of_the_entry_that_holds_it() {
        let env = Env::new();
        let lib = env.core.create_library("Library").unwrap().id;
        let file = env.dir.path().join("ledger.epub");
        std::fs::write(&file, epub()).unwrap();
        let report = env.core.add_books(&lib, &[file]).unwrap();
        assert_eq!(report.added.len(), 1, "{report:?}");
        let book = report.added[0];

        let reader = env.core.open_reader(&lib, book).unwrap();
        assert_eq!(
            reader.chapters.len(),
            3,
            "the copyright page and two chapters"
        );
        // The reader's own top bar names the chapter of a place by the entry that holds it.
        assert_eq!(
            ryn_api::reading_place::chapter_path(&reader.toc, 2, 0).as_deref(),
            Some("The Storm")
        );

        // A highlight of the first word of the paragraph of "The Storm" (spine index 2).
        let text = ryn_formats::BookText::open(&env.core.book_file(&lib, book).unwrap()).unwrap();
        let canonical = text.chapter(&reader.chapters[2]).unwrap().text().to_owned();
        let at = canonical.find("The storm").unwrap();
        let start = canonical[..at].chars().count() as u32;
        let made = env
            .core
            .create_highlight(
                &lib,
                book,
                &NewHighlight {
                    chapter: 2,
                    start,
                    end: start + "The storm".chars().count() as u32,
                    color: HighlightColor::Yellow,
                    note: None,
                },
            )
            .unwrap();
        assert_eq!(made.text, "The storm");
        assert_eq!(
            made.chapter_title.as_deref(),
            Some("The Storm"),
            "a highlight in the chapter \"The Storm\" is stored with the title of another \
             entry of the contents: the Notebook, Copy all, and Export list it under it"
        );
    }
}
