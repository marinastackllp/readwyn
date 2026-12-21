//! The rules of a smart shelf over the cache, and the records of a smart shelf
//! (`docs/library/view.md`, "Smart shelves").

use std::path::PathBuf;
use std::sync::Arc;

use ryn_api::smart::NO_STATUS;
use ryn_api::{
    BookId, BookQuery, Filter, Format, ReadingStatus, SeriesRef, SmartCondition as C,
    SmartField as F, SmartMatch, SmartRule, SmartRules, StatusFilter, Timestamp,
};
use ryn_store::{BookScope, Event, SmartSql, Store, SystemClock, smart_sql};

const DAY: i64 = 86_400_000;
const NOW: i64 = 2_000_000_000_000;
const NOW_TS: Timestamp = Timestamp(NOW);

struct Dirs {
    _root: tempfile::TempDir,
    data: PathBuf,
    cache: PathBuf,
}

fn dirs() -> Dirs {
    let root = tempfile::tempdir().unwrap();
    Dirs {
        data: root.path().join("data"),
        cache: root.path().join("cache/index.db"),
        _root: root,
    }
}

fn open(d: &Dirs) -> Store {
    Store::open(&d.data, &d.cache, Arc::new(SystemClock), "owner-1").unwrap()
}

fn added(id: u64, title: &str, author: &str, days_ago: i64) -> Event {
    Event::BookAdded {
        book: BookId(id),
        title: title.into(),
        authors: vec![author.into()],
        added_at: Timestamp(NOW - days_ago * DAY),
    }
}

/// Five books. "Blank" has no value in any field that can be without one.
fn library(d: &Dirs) -> Store {
    let mut store = open(d);
    let blob = store.blobs().put_bytes(b"a book", "epub").unwrap();
    let book = |id| BookId(id);
    let read_at = |id, days_ago: i64| Event::ProgressRecorded {
        book: BookId(id),
        percent: 10.0,
        at: Timestamp(NOW - days_ago * DAY),
        source: None,
    };
    let status = |id, status| Event::StatusSet {
        book: BookId(id),
        status: Some(status),
    };
    let rating = |id, rating| Event::RatingSet {
        book: BookId(id),
        rating: Some(rating),
        at: NOW_TS,
    };
    let pages = |id, pages| Event::PageCountSet {
        book: BookId(id),
        pages: Some(pages),
    };
    let language = |id, language: &str| Event::LanguagesSet {
        book: BookId(id),
        languages: vec![language.into()],
    };
    let events = vec![
        added(1, "Emma", "Jane Austen", 10),
        added(2, "Dune", "Frank Herbert", 400),
        added(3, "Villette", "Charlotte Brontë", 40),
        added(4, "Sanditon", "JANE AUSTEN", 1),
        added(5, "Blank", "Unknown", 2),
        status(1, ReadingStatus::ToRead),
        status(2, ReadingStatus::Read),
        status(3, ReadingStatus::CurrentlyReading),
        status(4, ReadingStatus::ToRead),
        pages(1, 300),
        pages(2, 600),
        pages(3, 299),
        language(1, "eng"),
        language(2, "eng"),
        language(3, "fra"),
        // Quarter stars: 4½ and 2 stars. A rule counts quarter stars too.
        rating(2, 18),
        rating(3, 8),
        read_at(2, 5),
        read_at(3, 100),
        Event::TagsSet {
            book: book(1),
            tags: vec!["Reread".into(), "Gift from Mum".into()],
        },
        Event::TagsSet {
            book: book(2),
            tags: vec!["Science".into()],
        },
        Event::ShelfAdded {
            book: book(1),
            shelf: "Favourites".into(),
        },
        Event::SeriesSet {
            book: book(2),
            series: Some(SeriesRef {
                name: "Dune Chronicles".into(),
                index: 1.0,
            }),
        },
        Event::FormatAdded {
            book: book(1),
            format: Format::Epub,
            blob: blob.clone(),
            size: 1,
            original_name: None,
        },
        Event::FormatAdded {
            book: book(2),
            format: Format::Pdf,
            blob: blob.clone(),
            size: 1,
            original_name: None,
        },
    ];
    store.append(events).unwrap();
    store
}

fn rule(field: F, condition: C, value: &str) -> SmartRule {
    SmartRule {
        field,
        condition,
        value: value.into(),
    }
}

fn all(rules: Vec<SmartRule>) -> SmartRules {
    SmartRules {
        matching: SmartMatch::All,
        rules,
    }
}

fn any(rules: Vec<SmartRule>) -> SmartRules {
    SmartRules {
        matching: SmartMatch::Any,
        rules,
    }
}

/// Book 3 is the only book of the genre "fantasy".
fn compile(rules: &SmartRules, now: Timestamp) -> SmartSql {
    smart_sql(rules, now, &|genre| {
        if genre == "fantasy" {
            vec![BookId(3)]
        } else {
            Vec::new()
        }
    })
}

/// The titles that `rules` match, by title. The count and the list of the same condition
/// must agree.
fn titles_at(store: &Store, rules: &SmartRules, now: Timestamp) -> Vec<String> {
    let sql = compile(rules, now);
    let filter = Filter {
        smart_shelves: vec!["s".into()],
        ..Filter::default()
    };
    let query = BookQuery {
        filter,
        sort: ryn_api::SortKey::Title,
        ..BookQuery::default()
    };
    let cache = store.cache();
    let scope = BookScope::new(None, Some(sql.clone()));
    let rows = cache
        .list_books_scoped(&query, &scope, store.blobs())
        .unwrap();
    let names: Vec<String> = rows.iter().map(|r| r.title.clone()).collect();
    assert_eq!(
        cache.smart_counts(std::slice::from_ref(&sql)).unwrap(),
        [names.len() as u32],
        "the count disagrees with the list"
    );
    assert_eq!(
        cache.smart_preview(&sql, store.blobs()).unwrap().0,
        names.len() as u32
    );
    names
}

fn titles(store: &Store, rules: &SmartRules) -> Vec<String> {
    titles_at(store, rules, NOW_TS)
}

#[test]
fn each_field_and_condition_matches_as_the_document_says() {
    let d = dirs();
    let store = library(&d);
    let table: Vec<(SmartRule, &[&str])> = vec![
        // A book without a status is not "To read", and it is not "Read" either.
        (
            rule(F::Status, C::Is, "to-read"),
            &["Emma", "Sanditon"] as &[&str],
        ),
        (
            rule(F::Status, C::IsNot, "to-read"),
            &["Blank", "Dune", "Villette"],
        ),
        (rule(F::Status, C::Is, NO_STATUS), &["Blank"]),
        (
            rule(F::Status, C::IsNot, NO_STATUS),
            &["Dune", "Emma", "Sanditon", "Villette"],
        ),
        // A book without a page count is neither under nor over.
        (rule(F::Pages, C::IsUnder, "300"), &["Villette"]),
        (rule(F::Pages, C::IsOver, "300"), &["Dune"]),
        (rule(F::Language, C::Is, "eng"), &["Dune", "Emma"]),
        (
            rule(F::Language, C::IsNot, "eng"),
            &["Blank", "Sanditon", "Villette"],
        ),
        // Words ignore case and accents, as in the search of the library.
        (rule(F::Author, C::Is, "jane austen"), &["Emma", "Sanditon"]),
        (
            rule(F::Author, C::IsNot, "Jane Austen"),
            &["Blank", "Dune", "Villette"],
        ),
        (rule(F::Author, C::Contains, "AUST"), &["Emma", "Sanditon"]),
        (rule(F::Author, C::Contains, "brontë"), &["Villette"]),
        (rule(F::Author, C::Contains, "bronte"), &["Villette"]),
        (rule(F::Author, C::Is, "CHARLOTTE BRONTE"), &["Villette"]),
        (rule(F::Genre, C::Is, "fantasy"), &["Villette"]),
        (
            rule(F::Genre, C::IsNot, "fantasy"),
            &["Blank", "Dune", "Emma", "Sanditon"],
        ),
        // A book without a rating has no rating to compare.
        (rule(F::Rating, C::Is, "18"), &["Dune"]),
        (rule(F::Rating, C::IsOver, "8"), &["Dune"]),
        (rule(F::Rating, C::IsUnder, "18"), &["Villette"]),
        (
            rule(F::Rating, C::Never, ""),
            &["Blank", "Emma", "Sanditon"],
        ),
        // A book that the reader never read has no date to compare.
        (rule(F::LastRead, C::InLastDays, "30"), &["Dune"]),
        (rule(F::LastRead, C::NotInLastDays, "30"), &["Villette"]),
        (
            rule(F::LastRead, C::Never, ""),
            &["Blank", "Emma", "Sanditon"],
        ),
        (
            rule(F::DateAdded, C::InLastDays, "30"),
            &["Blank", "Emma", "Sanditon"],
        ),
        (
            rule(F::DateAdded, C::NotInLastDays, "30"),
            &["Dune", "Villette"],
        ),
        (rule(F::Tag, C::Is, "reread"), &["Emma"]),
        (
            rule(F::Tag, C::IsNot, "Reread"),
            &["Blank", "Dune", "Sanditon", "Villette"],
        ),
        (rule(F::Tag, C::Contains, "from mum"), &["Emma"]),
        (rule(F::Shelf, C::Is, "Favourites"), &["Emma"]),
        (
            rule(F::Shelf, C::IsNot, "Favourites"),
            &["Blank", "Dune", "Sanditon", "Villette"],
        ),
        (rule(F::Series, C::Is, "dune chronicles"), &["Dune"]),
        (
            rule(F::Series, C::IsNot, "Dune Chronicles"),
            &["Blank", "Emma", "Sanditon", "Villette"],
        ),
        (rule(F::Series, C::Contains, "chron"), &["Dune"]),
        (rule(F::Format, C::Is, "pdf"), &["Dune"]),
        (
            rule(F::Format, C::IsNot, "pdf"),
            &["Blank", "Emma", "Sanditon", "Villette"],
        ),
    ];
    for (one, expected) in table {
        let got = titles(&store, &all(vec![one.clone()]));
        assert_eq!(got, expected, "{one:?}");
    }
}

#[test]
fn all_needs_every_rule_and_any_needs_one() {
    let d = dirs();
    let store = library(&d);
    let rules = vec![
        rule(F::Status, C::Is, "to-read"),
        rule(F::Pages, C::IsOver, "100"),
    ];
    assert_eq!(titles(&store, &all(rules.clone())), ["Emma"]);
    assert_eq!(
        titles(&store, &any(rules)),
        ["Dune", "Emma", "Sanditon", "Villette"]
    );
}

#[test]
fn what_this_app_cannot_read_matches_no_book_and_never_every_book() {
    let d = dirs();
    let store = library(&d);
    let known = rule(F::Pages, C::IsOver, "100");
    let unknown = [
        rule(F::Other("mood".into()), C::Is, "calm"),
        rule(F::Pages, C::Other("about".into()), "100"),
        // A condition of another field.
        rule(F::Pages, C::Contains, "100"),
        rule(F::Status, C::IsNot, "paused"),
        rule(F::Rating, C::IsNot, "4"),
        // Not complete.
        rule(F::Pages, C::IsOver, ""),
        rule(F::Pages, C::IsUnder, "many"),
        rule(F::Author, C::IsNot, "   "),
        rule(F::Genre, C::IsNot, "no-such-genre"),
        rule(F::Format, C::IsNot, "kfx"),
    ];
    for one in unknown {
        assert!(
            titles(&store, &all(vec![one.clone()])).is_empty(),
            "{one:?}"
        );
        assert!(
            titles(&store, &all(vec![known.clone(), one.clone()])).is_empty(),
            "{one:?}"
        );
        assert_eq!(
            titles(&store, &any(vec![known.clone(), one.clone()])),
            ["Dune", "Emma", "Villette"],
            "{one:?}"
        );
    }
    assert!(titles(&store, &SmartRules::default()).is_empty());
    assert!(titles(&store, &any(Vec::new())).is_empty());
    let rules = SmartRules {
        matching: SmartMatch::Other("most".into()),
        rules: vec![known],
    };
    assert!(titles(&store, &rules).is_empty());
}

#[test]
fn too_many_rules_match_no_book() {
    let d = dirs();
    let store = library(&d);
    let rules = any(vec![rule(F::Pages, C::IsOver, "1"); 33]);
    assert!(titles(&store, &rules).is_empty());
}

#[test]
fn a_value_is_only_a_value_for_sql() {
    let d = dirs();
    let store = library(&d);
    let hostile = "x' OR 1=1 --";
    for field in [F::Author, F::Tag, F::Series] {
        for condition in [C::Is, C::Contains] {
            let one = rule(field.clone(), condition, hostile);
            assert!(titles(&store, &all(vec![one])).is_empty());
        }
    }
    let shelf = rule(F::Shelf, C::Is, hostile);
    let language = rule(F::Language, C::Is, "'); DROP TABLE books; --");
    assert!(titles(&store, &all(vec![shelf])).is_empty());
    assert!(titles(&store, &all(vec![language])).is_empty());
    let sql = compile(&all(vec![rule(F::Author, C::Contains, hostile)]), NOW_TS);
    assert!(!sql.sql.contains("1=1"), "{}", sql.sql);
    assert_eq!(sql.args, [hostile.to_lowercase()]);
    assert_eq!(store.cache().all_book_ids().unwrap().len(), 5);
}

#[test]
fn a_date_rule_moves_with_the_time() {
    let d = dirs();
    let store = library(&d);
    let rules = all(vec![rule(F::LastRead, C::InLastDays, "30")]);
    assert_eq!(titles_at(&store, &rules, NOW_TS), ["Dune"]);
    assert!(titles_at(&store, &rules, Timestamp(NOW + 26 * DAY)).is_empty());
    assert_eq!(
        titles_at(&store, &rules, Timestamp(NOW - 75 * DAY)),
        ["Dune", "Villette"],
        "a date after the clock still counts as in the last days"
    );
}

#[test]
fn a_removed_book_leaves_the_shelf() {
    let d = dirs();
    let mut store = library(&d);
    let rules = all(vec![rule(F::Status, C::Is, "to-read")]);
    assert_eq!(titles(&store, &rules), ["Emma", "Sanditon"]);
    store
        .append(vec![Event::BookRemoved { book: BookId(1) }])
        .unwrap();
    assert_eq!(titles(&store, &rules), ["Sanditon"]);
}

#[test]
fn a_book_joins_and_leaves_by_itself() {
    let d = dirs();
    let mut store = library(&d);
    let rules = all(vec![rule(F::Status, C::Is, "to-read")]);
    store
        .append(vec![
            Event::StatusSet {
                book: BookId(5),
                status: Some(ReadingStatus::ToRead),
            },
            Event::StatusSet {
                book: BookId(1),
                status: Some(ReadingStatus::Read),
            },
        ])
        .unwrap();
    assert_eq!(titles(&store, &rules), ["Blank", "Sanditon"]);
}

#[test]
fn a_smart_shelf_joins_a_shelf_and_narrows_the_other_filters() {
    let d = dirs();
    let store = library(&d);
    let smart = compile(&all(vec![rule(F::Status, C::Is, "read")]), NOW_TS);
    let scope = BookScope::new(None, Some(smart));
    let list = |filter: Filter| -> Vec<String> {
        let query = BookQuery {
            filter,
            sort: ryn_api::SortKey::Title,
            ..BookQuery::default()
        };
        store
            .cache()
            .list_books_scoped(&query, &scope, store.blobs())
            .unwrap()
            .into_iter()
            .map(|r| r.title)
            .collect()
    };
    let shelf = Filter {
        smart_shelves: vec!["s".into()],
        ..Filter::default()
    };
    assert_eq!(list(shelf.clone()), ["Dune"]);
    // In the Shelf section, a book matches if it is on any chosen shelf.
    let with_shelf = Filter {
        shelves: vec!["Favourites".into()],
        ..shelf.clone()
    };
    assert_eq!(list(with_shelf.clone()), ["Dune", "Emma"]);
    // A filter of another section narrows them.
    let narrowed = Filter {
        status: Some(StatusFilter::Is(ReadingStatus::ToRead)),
        ..with_shelf
    };
    assert_eq!(list(narrowed.clone()), ["Emma"]);
    let facets = store.cache().facets_scoped(&narrowed, &scope).unwrap();
    assert_eq!(facets.total, 2, "{facets:?}");
}

#[test]
fn a_filter_without_the_condition_of_its_smart_shelf_matches_no_book() {
    let d = dirs();
    let store = library(&d);
    let filter = Filter {
        smart_shelves: vec!["s".into()],
        ..Filter::default()
    };
    assert!(store.cache().book_ids(&filter).unwrap().is_empty());
}

#[test]
fn many_shelves_count_in_groups() {
    let d = dirs();
    let store = library(&d);
    let shelves: Vec<SmartSql> = (0..70)
        .map(|i| {
            let value = if i % 2 == 0 { "to-read" } else { "read" };
            compile(&all(vec![rule(F::Status, C::Is, value)]), NOW_TS)
        })
        .collect();
    let counts = store.cache().smart_counts(&shelves).unwrap();
    assert_eq!(counts.len(), 70);
    assert!(
        counts
            .iter()
            .enumerate()
            .all(|(i, &n)| n == 2 - i as u32 % 2)
    );
}

#[test]
fn the_preview_gives_six_books_with_a_cover_first() {
    let d = dirs();
    let mut store = open(&d);
    let mut events = Vec::new();
    for id in 1..=9 {
        events.push(added(id, &format!("Book {id}"), "Anon", id as i64));
    }
    let cover = store.blobs().put_bytes(b"a cover", "jpg").unwrap();
    events.push(Event::CoverSet {
        book: BookId(9),
        cover: Some(cover),
        origin: None,
    });
    store.append(events).unwrap();
    let sql = compile(&all(vec![rule(F::DateAdded, C::InLastDays, "100")]), NOW_TS);
    let (count, books) = store.cache().smart_preview(&sql, store.blobs()).unwrap();
    assert_eq!(count, 9);
    let ids: Vec<u64> = books.iter().map(|b| b.id.0).collect();
    assert_eq!(ids, [9, 1, 2, 3, 4, 5]);
}

fn shelf_set(id: &str, name: &str) -> Event {
    Event::SmartShelfSet {
        id: id.into(),
        name: name.into(),
        rules: all(vec![rule(F::Status, C::Is, "to-read")]),
    }
}

fn names(store: &Store) -> Vec<String> {
    let shelves = store.cache().smart_shelves().unwrap();
    shelves.into_iter().map(|s| s.name).collect()
}

/// The log holds the smart shelves: the cache can go at any time.
#[test]
fn a_smart_shelf_survives_a_restart_a_rebuild_and_a_compaction() {
    let d = dirs();
    let mut store = library(&d);
    store
        .append(vec![
            shelf_set("a", "Kept"),
            shelf_set("b", "Gone"),
            shelf_set("c", "Old name"),
            shelf_set("c", "New name"),
            Event::SmartShelfRemoved { id: "b".into() },
            // The removed book makes the compaction rewrite the log.
            Event::BookRemoved { book: BookId(1) },
        ])
        .unwrap();
    assert_eq!(names(&store), ["Kept", "New name"]);
    drop(store);
    let mut store = open(&d);
    assert_eq!(names(&store), ["Kept", "New name"]);
    store.rebuild_cache().unwrap();
    assert_eq!(names(&store), ["Kept", "New name"]);
    assert_eq!(store.compact().unwrap().books_purged, 1);
    assert_eq!(names(&store), ["Kept", "New name"]);
    store.rebuild_cache().unwrap();
    assert_eq!(names(&store), ["Kept", "New name"]);
    let shelves = store.cache().smart_shelves().unwrap();
    assert_eq!(shelves[0].rules.rules[0].value, "to-read");
    drop(store);
    // Without its cache file, the app makes the cache from the log.
    std::fs::rename(&d.cache, d.cache.with_extension("old")).unwrap();
    assert_eq!(names(&open(&d)), ["Kept", "New name"]);
}

#[test]
fn a_rule_of_a_newer_app_stays_in_the_cache() {
    let d = dirs();
    let mut store = library(&d);
    let rules = all(vec![rule(
        F::Other("mood".into()),
        C::Other("feels".into()),
        "x",
    )]);
    store
        .append(vec![Event::SmartShelfSet {
            id: "a".into(),
            name: "From the future".into(),
            rules: rules.clone(),
        }])
        .unwrap();
    assert_eq!(store.cache().smart_shelves().unwrap()[0].rules, rules);
}
