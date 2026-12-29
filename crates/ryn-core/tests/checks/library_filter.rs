use crate::support;

use crate::support::{Env, START};
use ryn_api::calls::*;
use ryn_api::{
    BookEdit, BookId, BookQuery, Facets, Filter, Genre, LibraryId, ReadingStatus, SortKey,
    Timestamp,
};
use ryn_store::Event;

const THREE: [(&str, &str, &str); 3] = [
    ("Middlemarch", "Classics", "19th century"),
    ("Dune", "Science Fiction", "Reread"),
    ("Neuromancer", "Science Fiction", "19th century"),
];

fn library_of(env: &mut Env, events: &[Event]) -> LibraryId {
    let lib = env.core.create_library("Home library").unwrap();
    support::write_records(&lib.data_folder, Timestamp(START), events);
    env.restart();
    lib.id
}

fn library() -> (Env, LibraryId) {
    let mut events = Vec::new();
    for (id, (title, genre, tag)) in THREE.into_iter().enumerate() {
        let book = BookId(id as u64 + 1);
        events.push(Event::BookAdded {
            book,
            title: title.into(),
            authors: vec!["Anon".into()],
            added_at: Timestamp(id as i64),
        });
        events.push(Event::GenresSet {
            book,
            genres: vec![genre.into()],
        });
        events.push(Event::TagsSet {
            book,
            tags: vec![tag.into()],
        });
    }
    let mut env = Env::new();
    let lib = library_of(&mut env, &events);
    (env, lib)
}

fn count(values: &[ryn_api::FacetValue], value: &str) -> u32 {
    values
        .iter()
        .find(|v| v.value == value)
        .map_or(0, |v| v.count)
}

fn titles(env: &Env, lib: &LibraryId, filter: Filter) -> Vec<String> {
    env.core
        .list_books(
            lib,
            &BookQuery {
                filter,
                sort: SortKey::Title,
                ..BookQuery::default()
            },
        )
        .unwrap()
        .into_iter()
        .map(|r| r.title)
        .collect()
}

#[test]
fn the_facets_count_the_primary_genres_and_the_tags_of_the_library() {
    let (env, lib) = library();
    let science_fiction = Genre::ScienceFiction.id();
    let literary = Genre::LiteraryFiction.id();
    // A list of all books gives the facets too, so it comes first.
    env.core.list_books(&lib, &BookQuery::default()).unwrap();
    for facets in [
        env.core.facets(&lib).unwrap(),
        env.core.facets_for(&lib, &Filter::default()).unwrap(),
    ] {
        assert_eq!(count(&facets.genres, science_fiction), 2, "{facets:?}");
        assert_eq!(count(&facets.genres, literary), 1, "{facets:?}");
        assert_eq!(count(&facets.tags, "19th century"), 2, "{facets:?}");
        assert_eq!(count(&facets.tags, "Reread"), 1, "{facets:?}");
    }
}

#[test]
fn a_genre_and_a_tag_narrow_each_other() {
    let (env, lib) = library();
    let science_fiction = Genre::ScienceFiction.id().to_owned();
    assert_eq!(
        titles(
            &env,
            &lib,
            Filter {
                genre: Some(science_fiction.clone()),
                ..Filter::default()
            }
        ),
        ["Dune", "Neuromancer"]
    );
    assert_eq!(
        titles(
            &env,
            &lib,
            Filter {
                genre: Some(science_fiction),
                tags: vec!["19th century".into()],
                ..Filter::default()
            }
        ),
        ["Neuromancer"]
    );
}

#[test]
fn each_count_follows_the_other_filters_and_not_its_own() {
    let (env, lib) = library();
    let science_fiction = Genre::ScienceFiction.id();
    let literary = Genre::LiteraryFiction.id();
    let filter = Filter {
        genre: Some(science_fiction.to_owned()),
        tags: vec!["19th century".into()],
        ..Filter::default()
    };
    let facets: Facets = env.core.facets_for(&lib, &filter).unwrap();
    assert_eq!(count(&facets.genres, science_fiction), 1, "{facets:?}");
    assert_eq!(count(&facets.genres, literary), 1, "{facets:?}");
    assert_eq!(count(&facets.tags, "19th century"), 1, "{facets:?}");
    assert_eq!(count(&facets.tags, "Reread"), 1, "{facets:?}");
    assert_eq!(facets.total, 1);
}

#[test]
fn a_change_of_the_tags_shows_in_the_counts_and_reading_keeps_them() {
    let (env, lib) = library();
    let dune = BookId(2);
    env.core
        .set_status(&lib, dune, Some(ReadingStatus::Read))
        .unwrap();
    let facets = env.core.facets(&lib).unwrap();
    assert_eq!(count(&facets.tags, "Reread"), 1);
    env.core
        .edit_details(
            &lib,
            dune,
            &BookEdit {
                tags: Some(vec!["Sand".to_owned()]),
                ..BookEdit::default()
            },
        )
        .unwrap();
    let facets = env.core.facets(&lib).unwrap();
    assert_eq!(count(&facets.tags, "Reread"), 0);
    assert_eq!(count(&facets.tags, "Sand"), 1);
}

#[test]
fn sec_a_text_filter_over_the_limit_is_refused() {
    let (env, lib) = library();
    let query = |text: String| BookQuery {
        filter: Filter {
            text: Some(text),
            ..Filter::default()
        },
        ..BookQuery::default()
    };
    let longest = "a".repeat(1024);
    assert!(env.core.list_books(&lib, &query(longest)).is_ok());
    let too_long = format!("{}b", "a".repeat(1024));
    let error = env
        .core
        .list_books(&lib, &query(too_long.clone()))
        .unwrap_err();
    assert_eq!(error.kind, ryn_api::ErrorKind::Invalid);
    assert!(
        env.core
            .catalogue_count(&lib, &query(too_long).filter)
            .is_err()
    );
}
