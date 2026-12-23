//! A highlight of `My Clippings.txt` that the library has already, and that a later sync
//! changes or finds in the EPUB: its words, its note, and its place stay together.

#[path = "../support/mod.rs"]
mod support;

use std::fs;
use std::path::PathBuf;

use ryn_api::calls::*;
use ryn_api::{Annotation, BookId, HighlightChange, LibraryId, SyncDirection};
use support::Env;

/// A library with the book Red Rising, and a Kindle of firmware 5 with the book as KFX,
/// which Readwyn cannot read: its highlights come from `My Clippings.txt`.
struct RedRising {
    env: Env,
    lib: LibraryId,
    book: BookId,
    mount: PathBuf,
}

impl RedRising {
    fn new(chapters: &[&[&str]]) -> RedRising {
        let env = Env::new();
        let lib = env.imported();
        let mut spec = ryn_fixtures::books::BookSpec::new("Red Rising", "Pierce Brown");
        spec.chapters = chapters
            .iter()
            .map(|chapter| chapter.iter().map(|&p| p.into()).collect())
            .collect();
        let file = env.file(
            "Red Rising - Pierce Brown.epub",
            &ryn_fixtures::books::epub(&spec),
        );
        let book = env.core.add_books(&lib, &[file]).unwrap().added[0];
        let mount = env.paths.mount_roots[0].join("Kindle");
        fs::create_dir_all(mount.join("documents/Red Rising_ABCDEF0123456789.sdr")).unwrap();
        fs::create_dir_all(mount.join("system")).unwrap();
        fs::write(mount.join("system/version.txt"), "Kindle 5.17.1").unwrap();
        fs::write(
            mount.join("documents/Red Rising_ABCDEF0123456789.kfx"),
            b"\xe0\x01\x00\xea not a MOBI book",
        )
        .unwrap();
        RedRising {
            env,
            lib,
            book,
            mount,
        }
    }

    /// Writes the clippings (kind, location, text) to the Kindle, and applies Device →
    /// Readwyn with merge on.
    fn sync(&self, clippings: &[(&str, &str, &str)]) {
        let file: String = clippings
            .iter()
            .enumerate()
            .map(|(minute, (kind, location, text))| {
                format!(
                    "\u{feff}Red Rising (The Red Rising Trilogy, Book 1) (Brown, Pierce)\r\n\
                     - Your {kind} on page 4 | Location {location} | Added on Monday, September 28, 2026 1:{minute:02}:00 AM\r\n\r\n\
                     {text}\r\n==========\r\n"
                )
            })
            .collect();
        fs::write(self.mount.join("documents/My Clippings.txt"), file).unwrap();
        self.env
            .sync_at(&self.lib, &self.mount, SyncDirection::FromDevice);
    }

    /// The highlight of the library whose text starts with `start`.
    fn highlight(&self, start: &str) -> Annotation {
        let annotations = self
            .env
            .core
            .book(&self.lib, self.book)
            .unwrap()
            .annotations;
        let found = annotations.iter().find(|a| a.text.starts_with(start));
        found
            .unwrap_or_else(|| panic!("no highlight {start:?} in {annotations:?}"))
            .clone()
    }

    /// Writes `note` in Readwyn, on the highlight whose text starts with `start`.
    fn write_note(&self, start: &str, note: &str) {
        let id = self.highlight(start).id;
        let change = HighlightChange::note(Some(note.into()));
        let core = &self.env.core;
        core.update_highlight(&self.lib, self.book, &id, &change)
            .unwrap();
    }

    /// The text that the reader marks for the highlight `id` in chapter `chapter`.
    fn marked(&self, id: &str, chapter: u32) -> Option<String> {
        let core = &self.env.core;
        let placed = core.reader_chapter(&self.lib, self.book, chapter).unwrap();
        let mark = placed.highlights.into_iter().find(|h| h.id == id)?;
        let epub = core.book_file(&self.lib, self.book).unwrap();
        let epub = ryn_formats::BookText::open(&epub).unwrap();
        let text = epub.chapter(&epub.spine()[chapter as usize]).unwrap();
        Some(
            text.slice(mark.start as usize..mark.end as usize)
                .to_owned(),
        )
    }
}

/// The user writes a note in Readwyn, and extends the highlight on the Kindle.
#[test]
fn the_new_words_of_a_highlight_come_in_and_its_note_of_the_library_stays() {
    let long = "I live for the dream that my children will be born free.";
    let red_rising = RedRising::new(&[&[long, "Break the chains."]]);
    let first = ("Highlight", "10-10", "I live for the dream");
    red_rising.sync(&[first]);
    red_rising.write_note("I live", "Eo's dream.");

    red_rising.sync(&[first, ("Highlight", "10-10", long)]);

    let highlight = red_rising.highlight("I live");
    assert_eq!(highlight.text, long);
    assert_eq!(highlight.note.as_deref(), Some("Eo's dream."));
}

/// The book has the words twice, so the first sync finds no place for them. Then the user
/// writes a note in Readwyn, and a second highlight on the Kindle gives the place.
#[test]
fn a_highlight_with_a_note_of_only_the_library_gets_its_place() {
    let red_rising = RedRising::new(&[
        &["Break the chains.", "Hope is a dangerous thing."],
        &["Hope is a dangerous thing.", "Live for more."],
    ]);
    let first = ("Highlight", "10-10", "Hope is a dangerous thing.");
    red_rising.sync(&[first]);
    assert_eq!(red_rising.highlight("Hope").anchor, None, "no place yet");
    red_rising.write_note("Hope", "Cassius.");

    red_rising.sync(&[first, ("Highlight", "2-2", "Break the chains.")]);

    let highlight = red_rising.highlight("Hope");
    assert_eq!(highlight.note.as_deref(), Some("Cassius."));
    assert!(
        highlight.anchor.is_some(),
        "the second sync found the place"
    );
}

const ACROSS: &str = "Hope is a dangerous thing. It ends here.";

/// The Kindle drops the space between two paragraphs. The book has the words twice, so the
/// first sync finds no place for them; `later` brings a highlight that gives the place. The
/// user can write the note `written` in Readwyn between the two syncs.
#[track_caller]
fn marks_the_words_of_the_epub(written: Option<&str>, later: &[(&str, &str, &str)]) {
    let red_rising = RedRising::new(&[
        &[
            "Break the chains.",
            "Hope is a dangerous thing.",
            "It ends here.",
        ],
        &[
            "Hope is a dangerous thing.",
            "It ends here.",
            "Live for more.",
        ],
    ]);
    let first = (
        "Highlight",
        "10-11",
        "Hope is a dangerous thing.It ends here.",
    );
    red_rising.sync(&[first]);
    assert_eq!(red_rising.highlight("Hope").anchor, None, "no place yet");
    if let Some(note) = written {
        red_rising.write_note("Hope", note);
    }

    red_rising.sync(&[&[first], later].concat());

    let highlight = red_rising.highlight("Hope");
    assert!(
        highlight.anchor.is_some(),
        "the second sync found the place"
    );
    assert_eq!(
        red_rising.marked(&highlight.id, 0).as_deref(),
        Some(ACROSS),
        "the reader marks the highlight {highlight:?}"
    );
    assert_eq!(highlight.text, ACROSS);
}

#[test]
fn a_highlight_that_a_later_sync_places_shows_in_the_reader() {
    marks_the_words_of_the_epub(None, &[("Highlight", "2-2", "Break the chains.")]);
}

#[test]
fn a_highlight_that_a_later_sync_places_beside_its_kept_note_shows_in_the_reader() {
    let later = [("Highlight", "2-2", "Break the chains.")];
    marks_the_words_of_the_epub(Some("Cassius."), &later);
}

#[test]
fn a_highlight_that_a_later_sync_places_with_a_new_note_shows_in_the_reader() {
    let later = [
        ("Note", "11", "Cassius."),
        ("Highlight", "2-2", "Break the chains."),
    ];
    marks_the_words_of_the_epub(None, &later);
}

const FEAR: &str = "I must not fear. Fear is the mind-killer.";
const KILLER: &str = "Fear is the mind-killer.";

#[test]
fn a_highlight_shortened_to_words_that_the_book_repeats_keeps_its_place() {
    let red_rising = RedRising::new(&[
        &[KILLER, "Break the chains."],
        &["Hope is a dangerous thing.", FEAR, "It ends here."],
    ]);
    let first = ("Highlight", "30-31", FEAR);
    red_rising.sync(&[first]);
    let id = red_rising.highlight("I must").id;
    assert_eq!(red_rising.marked(&id, 1).as_deref(), Some(FEAR));

    red_rising.sync(&[first, ("Highlight", "30-31", KILLER)]);

    let highlight = red_rising.highlight(KILLER);
    assert_eq!(highlight.id, id);
    assert_eq!(red_rising.marked(&id, 1).as_deref(), Some(KILLER));
    let context = highlight.context.expect("the text around the highlight");
    assert!(context.before.ends_with("I must not fear. "), "{context:?}");
}

/// The Kindle has another edition of the book, and its new words are not in the EPUB.
#[test]
fn a_highlight_with_new_words_that_the_book_does_not_have_loses_the_place_of_its_old_words() {
    let red_rising = RedRising::new(&[&[KILLER, "Break the chains."]]);
    let first = ("Highlight", "30-31", KILLER);
    red_rising.sync(&[first]);
    assert!(red_rising.highlight(KILLER).anchor.is_some());

    let longer = "Fear is the mind-killer. It is the little death.";
    red_rising.sync(&[first, ("Highlight", "30-31", longer)]);

    let highlight = red_rising.highlight(KILLER);
    assert_eq!(highlight.text, longer);
    assert_eq!(highlight.context, None, "the text around the old words");
    assert_eq!(highlight.anchor, None, "the place of the old words");
}
