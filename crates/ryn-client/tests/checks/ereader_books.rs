use std::path::{Path, PathBuf};

use ryn_api::calls::*;
use ryn_api::{BookId, Level, LibraryId, NewHighlight, SyncChoices, SyncDirection, SyncPreview};
use ryn_fixtures::BookSpec;
use ryn_fixtures::kindle::{KindleBook, write_kindle};
use ryn_fixtures::kobo::KoboBook;

use crate::other_computer::highlight_with;
use crate::two_computers::Computer;

pub const QUOTE: &str = "I keep a list of the statues that I like best, and why.";
pub const PIRANESI_ON_THE_KOBO: &str = "Susanna Clarke/Piranesi - Susanna Clarke.kepub.epub";

fn book(title: &str, author: &str, chapters: &[&str]) -> BookSpec {
    let mut spec = BookSpec::new(title, author);
    let chapters = chapters.iter().map(|text| vec![(*text).to_owned()]);
    spec.chapters = chapters.collect();
    spec
}

pub fn emma() -> BookSpec {
    let text = "Emma Woodhouse, handsome, clever, and rich, had lived nearly twenty-one years.";
    book("Emma", "Jane Austen", &[text])
}

pub fn piranesi() -> BookSpec {
    let first = format!("The tide comes into the first hall. {QUOTE} The birds are quiet.");
    let second = "The drowned halls are below. The sea is in them.";
    book("Piranesi", "Susanna Clarke", &[&first, second])
}

pub fn piranesi_on_the_kobo() -> KoboBook {
    let mut book = KoboBook::new(PIRANESI_ON_THE_KOBO, "Piranesi", "Susanna Clarke");
    book.read_status = 1;
    book.opf_folder = Some("OEBPS".into());
    book.file = Some(ryn_fixtures::books::kepub(&piranesi(), "OEBPS"));
    book.chapters = vec![
        ("text/chapter1.xhtml".into(), Some("The First Hall".into())),
        ("text/chapter2.xhtml".into(), Some("The Halls".into())),
    ];
    book
}

pub fn write_kindle_with_a_version(mount: &Path, books: &[KindleBook]) {
    write_kindle(mount, books);
    let version = "Kindle 5.16.2.1.1 (1234)\n";
    std::fs::write(mount.join("system/version.txt"), version).unwrap();
}

pub struct Through {
    pub a: Computer,
    pub b: Computer,
    pub library: LibraryId,
    pub emma: BookId,
    pub piranesi: BookId,
}

impl Through {
    pub fn new() -> Through {
        Through::of(Computer::new(), Computer::new(), Level::Reading)
    }

    pub fn of(a: Computer, b: Computer, level: Level) -> Through {
        let (library, emma) = a.library_with(&emma());
        let piranesi = a.add(&library, &piranesi());
        b.pair_with(&a, level);
        Through {
            a,
            b,
            library,
            emma,
            piranesi,
        }
    }

    pub fn kobo(&self) -> PathBuf {
        self.b.mount("KOBOeReader")
    }

    pub fn kindle(&self) -> PathBuf {
        self.b.mount("Kindle")
    }

    pub fn preview(&self, device: &Path, direction: SyncDirection) -> SyncPreview {
        self.b
            .client
            .preview_device_sync(&self.library, device, direction)
            .unwrap()
    }

    pub fn sync(&self, device: &Path, direction: SyncDirection) -> SyncPreview {
        let preview = self.preview(device, direction);
        self.b
            .client
            .apply_device_sync(&self.library, preview.id, &every_change())
            .unwrap();
        preview
    }
}

pub fn every_change() -> SyncChoices {
    SyncChoices {
        merge: true,
        unchecked: Vec::new(),
    }
}

pub fn quote() -> NewHighlight {
    let text = &piranesi().chapters[0][0];
    let start = text[..text.find(QUOTE).unwrap()].chars().count() as u32;
    NewHighlight {
        start,
        end: start + QUOTE.chars().count() as u32,
        ..highlight_with(None)
    }
}
