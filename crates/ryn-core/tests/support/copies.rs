use super::Env;
use ryn_api::calls::*;
use ryn_api::health::BookMerge;
use ryn_api::{BookId, Format, LibraryId, ReadingPosition};
use ryn_fixtures::books::BookSpec;

pub fn paragraphs(name: &str, count: usize) -> Vec<String> {
    let paragraph = |n| {
        format!(
            "The {name} number {n} stands on the quay, and its lamp burns until {n} boats are home."
        )
    };
    (1..=count).map(paragraph).collect()
}

impl Env {
    pub fn home_library(&self) -> LibraryId {
        self.core.create_library("Home").unwrap().id
    }

    pub fn added_text(
        &self,
        lib: &LibraryId,
        title: &str,
        text: &[String],
        per_chapter: usize,
    ) -> BookId {
        let mut spec = BookSpec::new(title, "Mira Okafor");
        spec.chapters = text.chunks(per_chapter).map(<[String]>::to_vec).collect();
        self.add_new_book(lib, &format!("{title}.epub"), &spec)
    }

    pub fn merge(
        &self,
        lib: &LibraryId,
        keep: BookId,
        other: BookId,
        file_of: Option<(Format, BookId)>,
    ) {
        let merge = BookMerge {
            keep,
            others: vec![other],
            files: file_of.into_iter().collect(),
            progress: self.likely_progress(lib, keep, &[other]),
        };
        self.core.merge_duplicates(lib, &merge).unwrap();
    }

    /// What the sheet sends if the user does not touch the choice.
    pub fn likely_progress(
        &self,
        lib: &LibraryId,
        keep: BookId,
        others: &[BookId],
    ) -> Option<BookId> {
        let plan = self.core.merge_plan(lib, keep, others).unwrap();
        plan.progress.map(|choice| choice.likely)
    }

    pub fn read_to(
        &self,
        lib: &LibraryId,
        book: BookId,
        chapter: usize,
        offset: u32,
    ) -> ReadingPosition {
        let reader = self.core.open_reader(lib, book).unwrap();
        let place = ReadingPosition::new(reader.chapters[chapter].clone(), offset);
        self.core.set_reading_position(lib, book, &place).unwrap();
        self.core.close_reader(lib, book).unwrap();
        place
    }
}
