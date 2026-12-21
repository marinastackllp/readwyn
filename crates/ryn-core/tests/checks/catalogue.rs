//! The pages of the OPDS catalogue: one page of a book list with the details that a
//! catalogue entry shows (`docs/engine/server.md`, "Reader apps").

#[path = "../support/mod.rs"]
mod support;

use ryn_api::calls::*;
use ryn_api::{BookQuery, Filter, Format, ReadingStatus, SortKey, StatusFilter};
use ryn_fixtures::books::{self, BookSpec};
use support::Env;

fn add(env: &Env, lib: &ryn_api::LibraryId, title: &str, author: &str) -> ryn_api::BookId {
    let mut spec = BookSpec::new(title, author);
    spec.description = Some(format!("About {title}."));
    spec.chapters = vec![books::paragraphs(3, 10, "word")];
    spec.cover = Some(books::cover_jpeg([20, 30, 200], [5, 5, 60]));
    let file = env.file(&format!("{title}.epub"), &books::epub(&spec));
    env.core.add_books(lib, &[file]).unwrap().added[0]
}

#[test]
fn a_page_gives_its_books_with_the_total_and_their_details() {
    let env = Env::new();
    let lib = env.core.create_library("Home").unwrap().id;
    for (title, author) in [
        ("Persuasion", "Jane Austen"),
        ("Middlemarch", "George Eliot"),
        ("Emma", "Jane Austen"),
        ("Frankenstein", "Mary Shelley"),
        ("Jane Eyre", "Charlotte Brontë"),
    ] {
        add(&env, &lib, title, author);
    }
    let query = BookQuery {
        sort: SortKey::Title,
        ..BookQuery::default()
    };
    let page = env.core.catalogue_page(&lib, &query, 1, 2).unwrap();
    assert_eq!(page.total, 5);
    let titles: Vec<&str> = page.books.iter().map(|b| b.row.title.as_str()).collect();
    assert_eq!(titles, ["Frankenstein", "Jane Eyre"]);
    let first = &page.books[0];
    assert_eq!(first.description.as_deref(), Some("About Frankenstein."));
    // The fixture is an EPUB 2: the book has the original and the converted EPUB 3.
    assert!(first.files.iter().all(|f| f.format == Format::Epub));
    assert!(
        first
            .reading_epub()
            .is_some_and(|f| f.converted_from.is_some())
    );
    assert!(first.row.cover_path.is_some());
    assert!(first.row.thumb_path.as_ref().is_some_and(|p| p.exists()));

    let last = env.core.catalogue_page(&lib, &query, 4, 2).unwrap();
    assert_eq!(last.books.len(), 1);
    assert_eq!(last.total, 5);
    assert!(
        env.core
            .catalogue_page(&lib, &query, 10, 2)
            .unwrap()
            .books
            .is_empty()
    );
}

#[test]
fn a_page_follows_the_filter_of_its_feed() {
    let env = Env::new();
    let lib = env.core.create_library("Home").unwrap().id;
    let emma = add(&env, &lib, "Emma", "Jane Austen");
    add(&env, &lib, "Persuasion", "Jane Austen");
    add(&env, &lib, "Middlemarch", "George Eliot");
    env.core
        .set_status(&lib, emma, Some(ReadingStatus::CurrentlyReading))
        .unwrap();
    let by = |filter: Filter| {
        let query = BookQuery {
            filter,
            sort: SortKey::Title,
            descending: false,
            group_series: false,
        };
        let page = env.core.catalogue_page(&lib, &query, 0, 50).unwrap();
        page.books
            .iter()
            .map(|b| b.row.title.clone())
            .collect::<Vec<_>>()
    };
    assert_eq!(
        by(Filter {
            author: Some("Jane Austen".into()),
            ..Filter::default()
        }),
        ["Emma", "Persuasion"]
    );
    assert_eq!(
        by(Filter {
            status: Some(StatusFilter::Is(ReadingStatus::CurrentlyReading)),
            ..Filter::default()
        }),
        ["Emma"]
    );
    assert_eq!(
        by(Filter {
            text: Some("middle".into()),
            ..Filter::default()
        }),
        ["Middlemarch"]
    );
}

#[test]
fn a_page_of_one_series_follows_its_numbers() {
    let env = Env::new();
    let lib = env.core.create_library("Home").unwrap().id;
    for (title, index) in [
        ("Caliban's War", 2.0),
        ("Leviathan Wakes", 1.0),
        ("Abaddon's Gate", 3.0),
    ] {
        let mut spec = BookSpec::new(title, "James S. A. Corey");
        spec.series = Some(("The Expanse".into(), index));
        spec.chapters = vec![books::paragraphs(3, 10, "word")];
        let file = env.file(&format!("{title}.epub"), &books::epub(&spec));
        env.core.add_books(&lib, &[file]).unwrap();
    }
    let query = BookQuery {
        filter: Filter {
            series: Some("The Expanse".into()),
            ..Filter::default()
        },
        sort: SortKey::Title,
        descending: false,
        group_series: false,
    };
    let page = env.core.catalogue_page(&lib, &query, 0, 50).unwrap();
    let titles: Vec<&str> = page.books.iter().map(|b| b.row.title.as_str()).collect();
    assert_eq!(
        titles,
        ["Leviathan Wakes", "Caliban's War", "Abaddon's Gate"]
    );
}

#[test]
fn the_lists_of_names_count_their_books() {
    let env = Env::new();
    let lib = env.core.create_library("Home").unwrap().id;
    let emma = add(&env, &lib, "Emma", "Jane Austen");
    add(&env, &lib, "Persuasion", "Jane Austen");
    add(&env, &lib, "Middlemarch", "George Eliot");
    env.core.set_shelf(&lib, emma, "Book club", true).unwrap();
    env.core
        .set_status(&lib, emma, Some(ReadingStatus::CurrentlyReading))
        .unwrap();
    use ryn_core::catalogue::CatalogueNames;
    let names = |kind| {
        env.core
            .catalogue_names(&lib, kind)
            .unwrap()
            .into_iter()
            .map(|v| (v.value, v.count))
            .collect::<Vec<_>>()
    };
    assert_eq!(
        names(CatalogueNames::Authors),
        [
            ("George Eliot".to_owned(), 1),
            ("Jane Austen".to_owned(), 2)
        ]
    );
    assert_eq!(
        names(CatalogueNames::Shelves),
        [("Book club".to_owned(), 1)]
    );
    assert!(names(CatalogueNames::Series).is_empty());
    assert_eq!(
        env.core.catalogue_count(&lib, &Filter::default()).unwrap(),
        3
    );
    let reading = Filter {
        status: Some(StatusFilter::Is(ReadingStatus::CurrentlyReading)),
        ..Filter::default()
    };
    assert_eq!(env.core.catalogue_count(&lib, &reading).unwrap(), 1);
}
