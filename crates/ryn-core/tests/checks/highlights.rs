use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};

use crate::support::{Env, record_count};
use ryn_api::calls::*;
use ryn_api::{
    Annotation, AnnotationKind, BookId, BookQuery, ErrorKind, Filter, HighlightChange,
    HighlightColor, LibraryId, NewHighlight,
};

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
    let lib = env.imported_books(&[PIRANESI]);
    let data = env.core.libraries().unwrap()[0].data_folder.clone();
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
    let lib = env.imported_books(&[PIRANESI]);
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
    let lib = env.imported_books(&[PIRANESI]);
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
            &ryn_api::HighlightChange::note(Some("Another note.".into()))
                .over(Some("Now with a note.")),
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
            &ryn_api::HighlightChange::both(None, HighlightColor::Green)
                .over(Some("Another note.")),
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
    let lib = env.imported_books(&[PIRANESI]);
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
fn a_restored_highlight_has_the_kind_of_its_note() {
    let env = Env::new();
    let lib = env.imported_books(&[PIRANESI]);
    let (start, end) = range_of(&env, &lib, "The beauty of the house is immeasurable;");
    for (note, kind) in [
        (Some("A note."), AnnotationKind::Note),
        (None, AnnotationKind::Highlight),
    ] {
        for sent in [AnnotationKind::Highlight, AnnotationKind::Note] {
            let made = env
                .core
                .create_highlight(&lib, PIRANESI, &new(start, end, HighlightColor::Blue, None))
                .unwrap();
            env.core.delete_highlight(&lib, PIRANESI, &made.id).unwrap();
            let put = Annotation {
                kind: sent,
                note: note.map(str::to_owned),
                ..made.clone()
            };
            env.core.restore_highlight(&lib, PIRANESI, &put).unwrap();
            let stored = stored(&env, &lib, &made.id).unwrap();
            assert_eq!(stored.note.as_deref(), note);
            assert_eq!(stored.kind, kind, "sent as {sent:?}");
        }
    }
}

fn stored(env: &Env, lib: &LibraryId, id: &str) -> Option<Annotation> {
    env.core.book(lib, PIRANESI).unwrap().into_highlight(id)
}

fn change(env: &Env, lib: &LibraryId, id: &str, change: HighlightChange) {
    let shown = stored(env, lib, id).and_then(|shown| shown.note);
    env.core
        .update_highlight(lib, PIRANESI, id, &change.over(shown.as_deref()))
        .unwrap();
}

fn noted(note: &str) -> HighlightChange {
    HighlightChange::note(Some(note.to_owned()))
}

fn old_highlight(env: &Env, lib: &LibraryId) -> Annotation {
    let (start, end) = range_of(env, lib, "The beauty of the house is immeasurable;");
    let new = new(start, end, HighlightColor::Blue, Some("Old."));
    env.core.create_highlight(lib, PIRANESI, &new).unwrap()
}

#[test]
fn an_undo_of_a_delete_puts_back_what_the_library_deleted_and_no_older_copy() {
    let env = Env::new();
    let lib = env.imported_books(&[PIRANESI]);
    let old = old_highlight(&env, &lib);
    let newer = HighlightChange::both(Some("Newer.".into()), HighlightColor::Green);
    for (name, newest) in [
        ("a newer note and colour", newer),
        ("no note", HighlightChange::note(None)),
    ] {
        change(&env, &lib, &old.id, newest);
        let deleted = stored(&env, &lib, &old.id);
        env.core.delete_highlight(&lib, PIRANESI, &old.id).unwrap();
        env.core.restore_highlight(&lib, PIRANESI, &old).unwrap();
        assert_eq!(stored(&env, &lib, &old.id), deleted, "{name}");
    }
}

#[test]
fn an_undo_of_a_delete_keeps_a_note_that_the_library_refused_below_its_own_note() {
    let env = Env::new();
    let lib = env.imported_books(&[PIRANESI]);
    let old = old_highlight(&env, &lib);
    change(&env, &lib, &old.id, noted("Newer."));
    let deleted = stored(&env, &lib, &old.id).unwrap();
    env.core.delete_highlight(&lib, PIRANESI, &old.id).unwrap();
    let typed = Annotation {
        note: Some("Typed offline.".into()),
        color: HighlightColor::Pink,
        ..old
    };
    env.core
        .update_highlight(&lib, PIRANESI, &typed.id, &noted("Typed offline."))
        .unwrap_err();
    env.core.restore_highlight(&lib, PIRANESI, &typed).unwrap();
    let both = stored(&env, &lib, &typed.id).unwrap();
    assert_eq!(both.note.as_deref(), Some("Newer.\n\nTyped offline."));
    assert_eq!(both.color, HighlightColor::Pink);
    assert!(
        both.modified > deleted.modified,
        "the joined note is a change"
    );

    env.core.delete_highlight(&lib, PIRANESI, &both.id).unwrap();
    env.core.restore_highlight(&lib, PIRANESI, &typed).unwrap();
    let again = stored(&env, &lib, &both.id);
    assert_eq!(again, Some(both), "each text one time");
}

#[test]
fn a_new_highlight_of_another_mac_is_stored_as_it_was_sent_with_the_kind_of_its_note() {
    let env = Env::new();
    let lib = env.imported_books(&[PIRANESI]);
    let made = old_highlight(&env, &lib);
    for (id, note, sent, kind) in [
        (
            "with-a-note",
            Some("A note."),
            AnnotationKind::Highlight,
            AnnotationKind::Note,
        ),
        (
            "without-a-note",
            None,
            AnnotationKind::Note,
            AnnotationKind::Highlight,
        ),
    ] {
        let sent = Annotation {
            id: id.into(),
            kind: sent,
            note: note.map(str::to_owned),
            ..made.clone()
        };
        env.core.restore_highlight(&lib, PIRANESI, &sent).unwrap();
        let expected = Annotation { kind, ..sent };
        assert_eq!(stored(&env, &lib, id), Some(expected), "{id}");
    }
}

#[test]
fn an_undo_of_a_delete_works_with_a_damaged_line_in_an_old_segment_of_the_log() {
    let mut env = Env::new();
    let lib = env.imported_books(&[PIRANESI]);
    let old = old_highlight(&env, &lib);
    env.restart();
    change(&env, &lib, &old.id, noted("Newer."));
    env.core.delete_highlight(&lib, PIRANESI, &old.id).unwrap();
    env.core.close_all();
    let log = env.core.libraries().unwrap()[0].data_folder.join("log");
    let first = ryn_store::log::read_all(&log).unwrap()[0].path.clone();
    let mut bytes = std::fs::read(&first).unwrap();
    bytes[60] ^= 1;
    std::fs::write(&first, bytes).unwrap();
    ryn_store::log::read_segment(&first).unwrap_err();
    env.restart();
    env.core.restore_highlight(&lib, PIRANESI, &old).unwrap();
    let note = stored(&env, &lib, &old.id).unwrap().note;
    assert_eq!(note.as_deref(), Some("Newer."));
}

/// Gives the number of reads of the log. At each read, `at_read` runs on a second thread: if the
/// Undo holds the lock of the library, it cannot end, and the test fails.
fn undo_with(
    env: Env,
    lib: &LibraryId,
    copy: &Annotation,
    at_read: fn(&Env, &LibraryId, &Annotation, usize),
) -> (Arc<Env>, usize) {
    let env = Arc::new(env);
    let reads = Arc::new(AtomicUsize::new(0));
    let step = {
        let (env, lib, copy, reads) = (env.clone(), lib.clone(), copy.clone(), reads.clone());
        move || {
            let read = reads.fetch_add(1, Ordering::SeqCst) + 1;
            let (env, lib, copy) = (env.clone(), lib.clone(), copy.clone());
            let (done, is_done) = std::sync::mpsc::channel();
            std::thread::spawn(move || {
                at_read(&env, &lib, &copy, read);
                drop(env);
                let _ = done.send(());
            });
            is_done
                .recv_timeout(std::time::Duration::from_secs(20))
                .expect("another call can use the library while the Undo reads the log");
        }
    };
    ryn_store::at_each_read_of_highlight_versions(step, || {
        env.core.restore_highlight(lib, PIRANESI, copy).unwrap();
    });
    (env, reads.load(Ordering::SeqCst))
}

#[test]
fn an_undo_reads_the_log_one_time_and_without_the_lock_of_the_library() {
    let env = Env::new();
    let lib = env.imported_books(&[PIRANESI]);
    let old = old_highlight(&env, &lib);
    change(&env, &lib, &old.id, noted("Newer."));
    env.core.delete_highlight(&lib, PIRANESI, &old.id).unwrap();
    let (env, reads) = undo_with(env, &lib, &old, |env, lib, _, read| {
        env.core.book(lib, PIRANESI).unwrap();
        if read == 1 {
            old_highlight(env, lib);
        }
    });
    assert_eq!(
        reads, 1,
        "a new highlight of another call needs no new read"
    );
    let note = stored(&env, &lib, &old.id).unwrap().note;
    assert_eq!(note.as_deref(), Some("Newer."));
}

#[test]
fn an_undo_reads_the_log_again_after_a_delete_during_the_read() {
    let env = Env::new();
    let lib = env.imported_books(&[PIRANESI]);
    let old = old_highlight(&env, &lib);
    change(&env, &lib, &old.id, noted("Newer."));
    env.core.delete_highlight(&lib, PIRANESI, &old.id).unwrap();
    let (env, reads) = undo_with(env, &lib, &old, |env, lib, old, read| {
        env.core.book(lib, PIRANESI).unwrap();
        if read == 1 {
            env.core.restore_highlight(lib, PIRANESI, old).unwrap();
            change(env, lib, &old.id, noted("Newest."));
            env.core.delete_highlight(lib, PIRANESI, &old.id).unwrap();
        }
    });
    assert_eq!(reads, 2);
    let note = stored(&env, &lib, &old.id).unwrap().note;
    assert_eq!(note.as_deref(), Some("Newest."));
}

#[test]
fn a_range_without_text_is_refused() {
    let env = Env::new();
    let lib = env.imported_books(&[PIRANESI]);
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
    let lib = env.imported_books(&[BookId(1), PIRANESI]);
    let highlighted = BookQuery {
        filter: Filter {
            highlighted: true,
            ..Filter::default()
        },
        ..BookQuery::default()
    };
    assert_eq!(env.core.list_books(&lib, &highlighted).unwrap(), []);
    let quote = "My notes for the year filled two notebooks and part of a third.";
    let (start, end) = range_of(&env, &lib, quote);
    for color in [HighlightColor::Pink, HighlightColor::Green] {
        env.core
            .create_highlight(&lib, PIRANESI, &new(start, end, color, None))
            .unwrap();
    }
    let after = env.core.list_books(&lib, &highlighted).unwrap();
    let books: Vec<_> = after.iter().map(|row| (row.id, row.highlights)).collect();
    assert_eq!(books, [(PIRANESI, 2)]);
    assert_eq!(env.core.book(&lib, PIRANESI).unwrap().row.highlights, 2);
}

#[test]
fn each_book_counts_its_highlights_and_notes_and_the_notebook_counts_the_library() {
    let env = Env::new();
    let lib = env.imported_books(&[PIRANESI]);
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
    assert_eq!((after.highlights, after.notes, after.books), (2, 1, 1));
    env.core.save_word("forlornness", &lib, PIRANESI).unwrap();
    env.core.save_word("Halls", &lib, PIRANESI).unwrap();
    assert_eq!(env.core.notebook_counts(&lib).unwrap().words, 2);
}

#[test]
fn a_search_of_the_notebook_lists_the_books_by_their_sort_title() {
    let env = Env::new();
    let lib = env.core.create_library("Home").unwrap().id;
    let books = ["The Zoo", "Moby Dick", "An Apple"].map(|title| {
        let spec = ryn_fixtures::books::BookSpec::new(title, "Ann Author");
        let book = env.add_new_book(&lib, &format!("{title}.epub"), &spec);
        env.core
            .create_highlight(&lib, book, &new(0, 16, HighlightColor::Yellow, None))
            .unwrap();
        book
    });
    let hits = env.core.search_highlights(&lib, "this is").unwrap();
    let found: Vec<BookId> = hits.iter().map(|hit| hit.book).collect();
    let [zoo, moby_dick, apple] = books;
    assert_eq!(found, [apple, moby_dick, zoo]);
}

mod contents_out_of_reading_order {
    use std::io::Write;

    use ryn_api::calls::*;
    use ryn_api::{HighlightColor, NewHighlight};

    use crate::support::Env;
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
        assert_eq!(
            ryn_api::reading_place::chapter_path(&reader.toc, 2, 0).as_deref(),
            Some("The Storm")
        );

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

#[test]
fn a_change_of_a_highlight_that_is_gone_says_so_to_the_user() {
    let env = Env::new();
    let lib = env.imported_books(&[PIRANESI]);
    let change = HighlightChange::color(HighlightColor::Blue);
    let error = env
        .core
        .update_highlight(&lib, PIRANESI, "gone", &change)
        .unwrap_err();
    assert_eq!(error.kind, ErrorKind::NotFound);
    assert_eq!(error.message, ryn_text::text!("core-highlight-gone"));
}
