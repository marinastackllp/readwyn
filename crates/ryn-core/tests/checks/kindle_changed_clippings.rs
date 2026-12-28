use std::fs;
use std::path::PathBuf;

use crate::support::Env;
use ryn_api::calls::*;
use ryn_api::{Annotation, BookId, HighlightChange, LibraryId, SyncDirection};

struct RedRising {
    env: Env,
    lib: LibraryId,
    book: BookId,
    mount: PathBuf,
}

impl RedRising {
    fn new(chapters: &[&[&str]]) -> RedRising {
        let env = Env::new();
        let lib = env.core.create_library("Library").unwrap().id;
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

    fn write_note(&self, start: &str, note: &str) {
        let id = self.highlight(start).id;
        let change = HighlightChange::note(Some(note.into()));
        let core = &self.env.core;
        core.update_highlight(&self.lib, self.book, &id, &change)
            .unwrap();
    }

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
    let detail = red_rising.env.core.book(&red_rising.lib, red_rising.book);
    assert_eq!(
        detail.unwrap().annotations.len(),
        1,
        "the old words are gone"
    );
}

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

/// The Kindle drops the space between two paragraphs.
#[test]
fn a_highlight_that_a_later_sync_places_shows_in_the_reader() {
    let chains = ("Highlight", "2-2", "Break the chains.");
    let note = ("Note", "11", "Cassius.");
    type Clippings<'a> = &'a [(&'a str, &'a str, &'a str)];
    let cassius = Some("Cassius.");
    let cases: [(&str, Option<&str>, Clippings, Option<&str>); 3] = [
        ("without a note", None, &[chains], None),
        ("with a note of the library", cassius, &[chains], cassius),
        (
            "with a new note of the Kindle",
            None,
            &[note, chains],
            cassius,
        ),
    ];
    for (case, written, later, note) in cases {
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
        assert_eq!(red_rising.highlight("Hope").anchor, None, "{case}");
        if let Some(note) = written {
            red_rising.write_note("Hope", note);
        }

        red_rising.sync(&[&[first], later].concat());

        let highlight = red_rising.highlight("Hope");
        assert!(highlight.anchor.is_some(), "{case}: no place");
        assert_eq!(
            red_rising.marked(&highlight.id, 0).as_deref(),
            Some(ACROSS),
            "{case}: the reader marks the highlight {highlight:?}"
        );
        assert_eq!(highlight.text, ACROSS, "{case}");
        assert_eq!(highlight.note.as_deref(), note, "{case}");
    }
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
