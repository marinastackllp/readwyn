//! The Filter menu of the library: the genre and the tags, their counts, and the time of
//! a large library.

#[path = "../support/mod.rs"]
mod support;

use std::time::{Duration, Instant};

use ryn_api::calls::*;
use ryn_api::{
    BookEdit, BookId, BookQuery, Facets, Filter, Genre, LibraryId, ReadingStatus, SeriesRef,
    SortKey, Timestamp,
};
use ryn_store::Event;
use support::{Env, START};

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
    // A list of all books gives the facets too: they still hold the genres and the tags.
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
    // The chosen genre does not narrow the genres, but the chosen tag does.
    assert_eq!(count(&facets.genres, science_fiction), 1, "{facets:?}");
    assert_eq!(count(&facets.genres, literary), 1, "{facets:?}");
    // The chosen tag does not narrow the tags, but the chosen genre does.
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

fn large_library() -> Vec<Event> {
    const GENRES: [&str; 8] = [
        "Science Fiction",
        "Fantasy",
        "Romance",
        "Mystery",
        "History",
        "Biography",
        "Poetry",
        "Classics",
    ];
    let mut events = Vec::new();
    for i in 0..60_000u64 {
        let book = BookId(i + 1);
        events.push(Event::BookAdded {
            book,
            title: format!("Book {i}"),
            authors: vec![format!("First{} Last{}", i % 90, i % 9000)],
            added_at: Timestamp(i as i64),
        });
        events.push(Event::GenresSet {
            book,
            genres: vec![GENRES[i as usize % GENRES.len()].to_owned()],
        });
        events.push(Event::TagsSet {
            book,
            tags: (0..5)
                .map(|t| format!("tag {}", (i * 7 + t * 311) % 2000))
                .collect(),
        });
        events.push(Event::LanguagesSet {
            book,
            languages: vec![if i % 3 == 0 { "fra" } else { "eng" }.to_owned()],
        });
        events.push(Event::PageCountSet {
            book,
            pages: Some((i % 900) as u32),
            estimated: false,
        });
        if i % 4 != 3 {
            events.push(Event::StatusSet {
                book,
                status: Some(ReadingStatus::ALL[i as usize / 7 % 3]),
            });
        }
        if i % 5 != 4 {
            events.push(Event::SeriesSet {
                book,
                series: Some(SeriesRef {
                    name: format!("Series {}", i / 5),
                    index: (i % 5 + 1) as f64,
                }),
            });
        }
    }
    events
}

/// The queries of the library view on a library of 60,000 books, in a release build:
/// `cargo test --release -p ryn-core --test checks library_filter:: -- --ignored --nocapture`.
/// It prints the time of each query.
#[test]
#[ignore = "on request, a measurement in a release build: it writes 60,000 books"]
fn the_queries_of_a_library_of_60000_books() {
    let mut env = Env::new();
    let lib = library_of(&mut env, &large_library());
    // The first list opens the store, which applies the log to the cache.
    env.core.list_books(&lib, &BookQuery::default()).unwrap();
    let first = Instant::now();
    let facets = env.core.facets(&lib).unwrap();
    println!(
        "facets, first time: {:?} ({} tags, {} genres)",
        first.elapsed(),
        facets.tags.len(),
        facets.genres.len()
    );
    let time = |name: &str, run: &mut dyn FnMut() -> usize| {
        let mut best = Duration::MAX;
        let mut size = 0;
        for _ in 0..3 {
            let started = Instant::now();
            size = run();
            best = best.min(started.elapsed());
        }
        println!("{name}: {best:?} ({size})");
        best
    };
    let list = |query: BookQuery| env.core.list_books(&lib, &query).unwrap().len();
    time("list, date added", &mut || list(BookQuery::default()));
    time("list, author", &mut || {
        list(BookQuery {
            sort: SortKey::Author,
            ..BookQuery::default()
        })
    });
    time("list, group series", &mut || {
        list(BookQuery {
            sort: SortKey::LastRead,
            descending: true,
            group_series: true,
            ..BookQuery::default()
        })
    });
    let genre = Genre::ScienceFiction.id().to_owned();
    let tag = Filter {
        tags: vec!["tag 7".into()],
        ..Filter::default()
    };
    let in_genre = Filter {
        genre: Some(genre),
        ..Filter::default()
    };
    time("list, one genre", &mut || {
        list(BookQuery {
            filter: in_genre.clone(),
            ..BookQuery::default()
        })
    });
    time("list, one tag", &mut || {
        list(BookQuery {
            filter: tag.clone(),
            ..BookQuery::default()
        })
    });
    time("facets, no filter", &mut || {
        env.core.facets(&lib).unwrap().tags.len()
    });
    time("facets, one genre", &mut || {
        env.core.facets_for(&lib, &in_genre).unwrap().tags.len()
    });
    time("facets, one tag", &mut || {
        env.core.facets_for(&lib, &tag).unwrap().tags.len()
    });
    use ryn_api::{SmartCondition as C, SmartField as F, SmartMatch, SmartRule, SmartRules};
    let rule = |field, condition, value: &str| SmartRule {
        field,
        condition,
        value: value.to_owned(),
    };
    let rules = |list: Vec<SmartRule>| SmartRules {
        matching: SmartMatch::All,
        rules: list,
    };
    let board = rules(vec![
        rule(F::Status, C::Is, "to-read"),
        rule(F::Pages, C::IsUnder, "300"),
        rule(F::Language, C::Is, "eng"),
    ]);
    let samples = [
        ("three rules of the board", board.clone()),
        (
            "author contains",
            rules(vec![rule(F::Author, C::Contains, "last12")]),
        ),
        ("tag is", rules(vec![rule(F::Tag, C::Is, "TAG 7")])),
        (
            "genre is",
            rules(vec![rule(F::Genre, C::Is, Genre::ScienceFiction.id())]),
        ),
        (
            "series contains",
            rules(vec![rule(F::Series, C::Contains, "series 12")]),
        ),
        (
            "date added in the last 30 days, or never read",
            SmartRules {
                matching: SmartMatch::Any,
                rules: vec![
                    rule(F::DateAdded, C::InLastDays, "30"),
                    rule(F::LastRead, C::Never, ""),
                ],
            },
        ),
    ];
    for (name, sample) in &samples {
        time(&format!("smart shelf preview, {name}"), &mut || {
            env.core.preview_smart_shelf(&lib, sample).unwrap().count as usize
        });
    }
    let mut ids = Vec::new();
    for (name, sample) in &samples {
        let shelf = env.core.save_smart_shelf(&lib, None, name, sample).unwrap();
        ids.push(shelf.id);
    }
    let first = Instant::now();
    let shelves = env.core.facets(&lib).unwrap().smart_shelves.len();
    println!(
        "facets with {shelves} smart shelves, first time: {:?}",
        first.elapsed()
    );
    time("facets with smart shelves, after that", &mut || {
        env.core.facets(&lib).unwrap().smart_shelves.len()
    });
    let chosen = Filter {
        smart_shelves: vec![ids[0].clone()],
        ..Filter::default()
    };
    time("list, one smart shelf", &mut || {
        list(BookQuery {
            filter: chosen.clone(),
            ..BookQuery::default()
        })
    });
    time("facets, one smart shelf", &mut || {
        env.core.facets_for(&lib, &chosen).unwrap().tags.len()
    });
}

#[test]
fn the_switch_group_series_survives_a_restart() {
    let mut env = Env::new();
    let appearance = ryn_api::Appearance {
        group_series: true,
        ..env.core.appearance().unwrap()
    };
    env.core.set_appearance(appearance).unwrap();
    env.restart();
    assert!(env.core.appearance().unwrap().group_series);
}

/// The text filter of a client has at most 1,024 characters, as the Notebook search: a
/// search compares the text at each place of each title, so a longer one is refused before
/// the library lock (`docs/information/security.md`, "Calls of the core").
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
