use super::*;

pub fn two_saved_words() -> Fake {
    let mut fake = Fake::new(vec![
        detail(row(1, "Great Expectations", &["Charles Dickens"])),
        detail(row(2, "Walden", &["Henry David Thoreau"])),
    ]);
    let book = |id: u64| WordBook {
        library: LibraryId("home".into()),
        book: BookId(id),
    };
    let group = |headword: &str, id: u64, title: &str| WordGroup {
        headword: headword.into(),
        entry: None,
        terms: vec![SavedWord {
            term: headword.into(),
            book: Some(book(id)),
            book_title: Some(title.into()),
            saved_at: Timestamp(0),
        }],
    };
    let info = |id: u64, title: &str| WordBookInfo {
        book: book(id),
        title: title.into(),
        thumb_path: None,
        words: 1,
    };
    fake.words = MyWords {
        groups: vec![
            group("forlorn", 1, "Great Expectations"),
            group("melancholy", 2, "Walden"),
        ],
        books: vec![info(1, "Great Expectations"), info(2, "Walden")],
        total: 2,
    };
    fake
}
