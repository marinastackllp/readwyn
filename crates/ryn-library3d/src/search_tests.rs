use super::*;
use crate::order::shelf_order;
use crate::order::tests::book;
use ryn_api::SeriesRef;

fn library() -> Vec<Library3dBook> {
    let mut night = book(5, "Night Trains", "Tomas Vik", Genre::ScienceFiction);
    night.series = Some(SeriesRef {
        name: "The Ostrava Cycle".into(),
        index: 1.0,
    });
    vec![
        book(
            1,
            "A Winter in Ostrava Road",
            "Ingrid Greer",
            Genre::LiteraryFiction,
        ),
        book(2, "The Ostrich Year", "Mara Lind", Genre::LiteraryFiction),
        book(
            3,
            "Letters from Ostrava",
            "Ingrid Greer",
            Genre::BiographyMemoir,
        ),
        book(
            4,
            "Ostrom’s Lighthouse",
            "Pell Haugen",
            Genre::MysteryThriller,
        ),
        night,
        book(6, "The Glass Orchard", "Kasia Ostrowska", Genre::Fantasy),
        book(7, "Nostromo", "Joseph Conrad", Genre::LiteraryFiction),
        book(
            8,
            "Émile",
            "Jean-Jacques Rousseau",
            Genre::PhilosophyReligion,
        ),
    ]
}

type Found = (String, Field, Rank, String, String);

fn found(query: &str) -> (Vec<Found>, usize) {
    let books = library();
    let order = shelf_order(&books);
    let index = SearchIndex::new(&books, &order);
    let results = index.search(&books, query);
    let list = results
        .matches
        .iter()
        .map(|m| {
            let b = &books[m.book];
            let text = match m.field {
                Field::Title => b.title.clone(),
                Field::Author(i) => b.authors[i].clone(),
                Field::Series => b.series.as_ref().unwrap().name.clone(),
            };
            (
                b.title.clone(),
                m.field,
                m.rank,
                text[m.range.clone()].to_owned(),
                m.genre.path(),
            )
        })
        .collect();
    (list, results.total)
}

#[test]
fn titles_authors_and_series_match_with_the_start_of_a_text_first() {
    let (list, total) = found("ostr");
    assert_eq!(total, 7);
    let short: Vec<(&str, Field, Rank)> = list
        .iter()
        .map(|(t, f, r, _, _)| (t.as_str(), *f, *r))
        .collect();
    assert_eq!(
        short,
        [
            ("Ostrom’s Lighthouse", Field::Title, Rank::Start),
            ("A Winter in Ostrava Road", Field::Title, Rank::Word),
            ("The Ostrich Year", Field::Title, Rank::Word),
            ("Night Trains", Field::Series, Rank::Word),
            ("The Glass Orchard", Field::Author(0), Rank::Word),
            ("Letters from Ostrava", Field::Title, Rank::Word),
            ("Nostromo", Field::Title, Rank::Inside),
        ]
    );
    assert!(
        list.iter()
            .all(|(_, _, _, hl, _)| hl == "Ostr" || hl == "ostr")
    );
    assert_eq!(list[0].4, "Fiction › Mystery & thriller");
    assert_eq!(list[4].4, "Speculative › Fantasy");
}

#[test]
fn the_search_ignores_case_and_accents_both_ways() {
    let (list, _) = found("EMILE");
    assert_eq!(list[0].0, "Émile");
    assert_eq!(list[0].3, "Émile");
    let (list, _) = found("ostrom's");
    assert_eq!(list[0].3, "Ostrom’s");
    let (list, total) = found("  ");
    assert!(list.is_empty());
    assert_eq!(total, 0);
}

#[test]
fn each_word_of_the_query_must_match_in_any_order() {
    let mut dune = book(1, "Dune", "Frank Herbert", Genre::ScienceFiction);
    dune.series = Some(SeriesRef {
        name: "Dune Chronicles".into(),
        index: 1.0,
    });
    let books = vec![
        dune,
        book(
            2,
            "Children of Dune",
            "Frank Herbert",
            Genre::ScienceFiction,
        ),
        book(3, "Emma", "Jane Austen", Genre::LiteraryFiction),
        book(4, "Jane Eyre", "Charlotte Brontë", Genre::LiteraryFiction),
    ];
    let index = SearchIndex::new(&books, &shelf_order(&books));
    let found = |query: &str| -> (Vec<(String, Field, Rank, String)>, usize) {
        let results = index.search(&books, query);
        let list = results
            .matches
            .iter()
            .map(|m| {
                let b = &books[m.book];
                let text = match m.field {
                    Field::Title => b.title.clone(),
                    Field::Author(i) => b.authors[i].clone(),
                    Field::Series => b.series.as_ref().unwrap().name.clone(),
                };
                (
                    b.title.clone(),
                    m.field,
                    m.rank,
                    text[m.range.clone()].to_owned(),
                )
            })
            .collect();
        (list, results.total)
    };
    for query in ["herbert dune", "DUNE Herbert", "  dune   herb "] {
        let (list, total) = found(query);
        assert_eq!(total, 2, "{query}");
        assert_eq!(
            list,
            [
                (
                    "Dune".to_owned(),
                    Field::Title,
                    Rank::Start,
                    "Dune".to_owned()
                ),
                (
                    "Children of Dune".to_owned(),
                    Field::Title,
                    Rank::Word,
                    "Dune".to_owned()
                ),
            ],
            "{query}"
        );
    }
    let (list, total) = found("chronicles frank");
    assert_eq!(total, 1);
    assert_eq!(list[0].0, "Dune");
    assert_eq!((list[0].1, list[0].2), (Field::Author(0), Rank::Start));
    assert_eq!(list[0].3, "Frank");
    let (list, total) = found("herbert emma");
    assert!(list.is_empty());
    assert_eq!(total, 0);
    let (list, _) = found("bronte EYRE");
    assert_eq!(
        list,
        [(
            "Jane Eyre".to_owned(),
            Field::Title,
            Rank::Word,
            "Eyre".to_owned()
        )]
    );
    let (list, _) = found("bronte");
    assert_eq!(list[0].3, "Brontë");
}

#[test]
fn at_most_eight_matches_show() {
    let books: Vec<Library3dBook> = (0..30)
        .map(|i| book(i, &format!("Saga {i}"), "A B", Genre::Fantasy))
        .collect();
    let index = SearchIndex::new(&books, &shelf_order(&books));
    let results = index.search(&books, "saga");
    assert_eq!(results.total, 30);
    assert_eq!(results.matches.len(), MAX_RESULTS);
}

#[test]
fn a_folded_range_maps_back_to_the_original_text() {
    assert_eq!(original_range("Straße", 4..6), 4..6);
    assert_eq!(original_range("Straße", 4..5), 4..6);
    assert_eq!(original_range("Ça va", 0..2), 0..3);
}

#[test]
fn the_search_finds_and_marks_a_letter_with_its_mark_apart() {
    let books = [book(1, "Ночнои\u{306} дозор", "A B", Genre::Fantasy)];
    let index = SearchIndex::new(&books, &shelf_order(&books));
    for (query, range) in [("ночной", 0..14), ("дозор", 15..25)] {
        let results = index.search(&books, query);
        assert_eq!(results.total, 1, "{query}");
        assert_eq!(results.matches[0].range, range, "{query}");
    }
}
