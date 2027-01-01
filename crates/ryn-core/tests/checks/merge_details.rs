use crate::support::Env;
use ryn_api::calls::*;
use ryn_api::health::BookMerge;
use ryn_api::{BookDetail, BookEdit, BookId, Genre, LibraryId, SeriesRef};
use ryn_fixtures::books::{BookSpec, cover_jpeg};
use ryn_fixtures::calibre::{FileFormat, standard_books, standard_columns, write_library};

fn added(env: &Env, lib: &LibraryId, title: &str, author: &str) -> BookId {
    let mut spec = BookSpec::new(title, author);
    spec.chapters = vec![vec!["The lamp burns until the boats are home.".to_owned()]];
    env.add_new_book(lib, &format!("{title}.epub"), &spec)
}

fn merged(env: &Env, lib: &LibraryId, keep: BookId, others: &[BookId]) -> BookDetail {
    env.core
        .merge_duplicates(
            lib,
            &BookMerge {
                keep,
                others: others.to_vec(),
                files: Vec::new(),
                progress: None,
            },
        )
        .unwrap();
    env.core.book(lib, keep).unwrap()
}

fn judged(env: &Env, lib: &LibraryId, book: BookId, rating: u8, review: &str) {
    env.core.set_rating(lib, book, Some(rating)).unwrap();
    env.core
        .set_review(lib, book, Some(review.to_owned()))
        .unwrap();
}

fn strings(names: &[&str]) -> Vec<String> {
    names.iter().map(|name| (*name).to_owned()).collect()
}

fn series(name: &str, index: f64) -> Option<SeriesRef> {
    Some(SeriesRef {
        name: name.to_owned(),
        index,
    })
}

fn typed(name: &str, tag: &str) -> BookEdit {
    let isbn = match name {
        "Kept" => "9780141439686",
        _ => "9780141439587",
    };
    BookEdit {
        series: Some(series(&format!("{name} Series"), 2.0)),
        publisher: Some(Some(format!("{name} Press"))),
        pubdate: Some(Some("1871-12-01".to_owned())),
        language: Some(Some("fra".to_owned())),
        page_count: Some(Some(880)),
        genres: Some(strings(&["Classics"])),
        tags: Some(strings(&[tag])),
        description: Some(Some(format!("{name}: a study of provincial life."))),
        voice: Some(Some("en-GB".to_owned())),
        section: Some(Some(Genre::ScienceFiction)),
        identifiers: [("isbn".to_owned(), Some(isbn.to_owned()))].into(),
        ..BookEdit::default()
    }
}

#[test]
fn a_merge_gives_the_kept_book_the_details_that_only_the_other_book_has() {
    let env = Env::new();
    let lib = env.home_library();
    let kept = added(&env, &lib, "Middlemarch", "Unknown");
    let mut spec = BookSpec::new("Middlemarch (1871)", "George Eliot");
    spec.chapters = vec![vec!["Miss Brooke had that kind of beauty.".to_owned()]];
    spec.cover = Some(cover_jpeg([120, 40, 40], [30, 30, 60]));
    let other = env.add_new_book(&lib, "other.epub", &spec);
    env.core
        .edit_details(
            &lib,
            kept,
            &BookEdit {
                language: Some(None),
                ..BookEdit::default()
            },
        )
        .unwrap();
    env.core
        .edit_details(&lib, other, &typed("Other", "Book club"))
        .unwrap();
    judged(&env, &lib, other, 9, "Dorothea marries the wrong man.");
    env.core.set_review_spoilers(&lib, other, true).unwrap();
    let before = env.core.book(&lib, other).unwrap();
    assert!(before.row.cover_path.is_some());

    let after = merged(&env, &lib, kept, &[other]);

    assert_eq!(after.tags, strings(&["Book club"]));
    assert_eq!(after.row.series, series("Other Series", 2.0));
    assert_eq!(after.description, before.description);
    assert_eq!(after.genres, strings(&["Classics"]));
    assert_eq!(after.publisher.as_deref(), Some("Other Press"));
    assert_eq!(after.pubdate.as_deref(), Some("1871-12-01"));
    assert_eq!(after.row.languages, before.row.languages);
    assert_eq!(after.row.authors, strings(&["George Eliot"]));
    assert_eq!(after.voice.chosen.as_deref(), Some("en-GB"));
    assert_eq!(after.section.chosen, Some(Genre::ScienceFiction));
    assert_eq!(
        after.page_count,
        Some(880),
        "the page count that the user typed takes the place of an estimate"
    );
    assert_eq!(after.row.title, "Middlemarch");
    assert_eq!(after.row.rating, Some(9));
    assert_eq!(
        (after.review.as_deref(), after.review_spoilers),
        (Some("Dorothea marries the wrong man."), true)
    );
    assert_eq!(after.row.cover_path, before.row.cover_path);
    assert_eq!(after.identifiers, before.identifiers);
}

#[test]
fn a_merge_keeps_the_details_of_the_kept_book_and_adds_the_tags_of_the_others() {
    let env = Env::new();
    let lib = env.home_library();
    let kept = added(&env, &lib, "Persuasion", "Jane Austen");
    let first = added(&env, &lib, "Emma", "J. Austen");
    let second = added(&env, &lib, "Sanditon", "Austen");
    env.core
        .edit_details(&lib, kept, &typed("Kept", "To lend"))
        .unwrap();
    env.core
        .edit_details(
            &lib,
            first,
            &BookEdit {
                page_count: Some(Some(300)),
                genres: Some(strings(&["Romance"])),
                voice: Some(Some("en-US".to_owned())),
                section: Some(Some(Genre::Other)),
                pubdate: Some(Some("1999".to_owned())),
                tags: Some(strings(&["Book club", "To lend"])),
                ..typed("First", "")
            },
        )
        .unwrap();
    env.core
        .edit_details(&lib, second, &typed("Second", "Signed"))
        .unwrap();
    judged(&env, &lib, kept, 8, "Anne waits eight years.");
    judged(&env, &lib, first, 3, "Emma is wrong about everyone.");
    let before = env.core.book(&lib, kept).unwrap();

    let after = merged(&env, &lib, kept, &[first, second]);

    assert_eq!(after.tags, strings(&["To lend", "Book club", "Signed"]));
    assert_eq!(after.row.authors, before.row.authors);
    assert_eq!(after.row.series, before.row.series);
    assert_eq!(after.row.languages, before.row.languages);
    assert_eq!(after.description, before.description);
    assert_eq!(after.genres, before.genres);
    assert_eq!(after.publisher, before.publisher);
    assert_eq!(after.pubdate, before.pubdate);
    assert_eq!(after.page_count, before.page_count);
    assert_eq!(after.word_count, before.word_count);
    assert_eq!(after.voice.chosen, before.voice.chosen);
    assert_eq!(after.section.chosen, before.section.chosen);
    assert_eq!(after.identifiers, before.identifiers);
    assert_eq!(after.row.rating, Some(8));
    assert_eq!(after.review.as_deref(), Some("Anne waits eight years."));
}

#[test]
fn a_language_from_the_other_book_detects_the_voice_again() {
    let env = Env::new();
    let lib = env.home_library();
    let mut spec = BookSpec::new("Ponniyin Selvan", "Kalki");
    let british = "\u{2018}The colour of the harbour,\u{2019} she said, \u{2018}is a favourite of my neighbour.\u{2019}";
    spec.chapters = vec![vec![british.to_owned(); 10]];
    let kept = env.add_new_book(&lib, "kept.epub", &spec);
    let other = added(&env, &lib, "Ponniyin Selvan 1", "Kalki K.");
    let language = |language: Option<&str>| BookEdit {
        language: Some(language.map(str::to_owned)),
        ..BookEdit::default()
    };
    env.core.edit_details(&lib, kept, &language(None)).unwrap();
    env.core
        .edit_details(&lib, other, &language(Some("tam")))
        .unwrap();
    let before = env.core.book(&lib, kept).unwrap();
    assert!(before.row.languages.is_empty());
    assert_eq!(before.voice.automatic.as_deref(), Some("en-GB"));

    let after = merged(&env, &lib, kept, &[other]);

    assert_eq!(after.row.languages.first().unwrap(), "tam");
    assert_eq!(after.voice.automatic, None);
}

#[test]
fn a_merge_keeps_the_word_count_and_the_page_count_of_the_other_book() {
    let env = Env::new();
    let root = env.home().join("Calibre Library");
    let twin = standard_books().into_iter().next().unwrap();
    let mut dune = twin.clone();
    dune.custom
        .retain(|(label, _)| label != "word_count" && label != "page_count");
    let mut twin = twin;
    twin.id = 2;
    twin.path = "Frank Herbert/Dune (2)".into();
    twin.formats = vec![FileFormat::Mobi];
    write_library(&root, &standard_columns(), &[dune, twin]);
    let lib = env.core.import_calibre(Some(root)).unwrap().library.id;
    let kept = env.core.book(&lib, BookId(1)).unwrap();
    assert_eq!((kept.word_count, kept.page_count), (None, None));

    let after = merged(&env, &lib, BookId(1), &[BookId(2)]);

    assert_eq!(
        (after.word_count, after.page_count),
        (Some(186_000), Some(412))
    );
}
