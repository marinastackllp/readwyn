use super::*;
use ryn_api::{BookId, SeriesRef};

pub(crate) fn book(id: u64, title: &str, author: &str, genre: Genre) -> Library3dBook {
    Library3dBook {
        language: None,
        spine_ratio: None,
        id: BookId(id),
        title: title.into(),
        authors: if author.is_empty() {
            vec![]
        } else {
            vec![author.into()]
        },
        surname: crate::names::surname(author),
        series: None,
        year: None,
        pages: None,
        genre,
        genre_chosen: false,
        has_cover: false,
        cover_color: None,
        readable: true,
        status: None,
        percent_read: None,
    }
}

fn year(mut b: Library3dBook, y: i32) -> Library3dBook {
    b.year = Some(y);
    b
}

fn series(mut b: Library3dBook, name: &str, index: f64) -> Library3dBook {
    b.series = Some(SeriesRef {
        name: name.into(),
        index,
    });
    b
}

fn titles(books: &[Library3dBook]) -> Vec<&str> {
    shelf_order(books)
        .iter()
        .map(|s| books[s.book].title.as_str())
        .collect()
}

#[test]
fn genres_stand_in_the_order_of_the_list_and_other_comes_last() {
    let books = vec![
        book(1, "Odd", "A Writer", Genre::Other),
        book(2, "Atlas", "B Writer", Genre::ReferenceLearning),
        book(3, "Dune", "Frank Herbert", Genre::ScienceFiction),
        book(4, "Emma", "Jane Austen", Genre::LiteraryFiction),
        book(5, "Ash", "C Writer", Genre::Fantasy),
    ];
    assert_eq!(titles(&books), ["Emma", "Dune", "Ash", "Atlas", "Odd"]);
}

#[test]
fn authors_stand_by_surname_without_regard_to_case_and_accents() {
    let books = vec![
        book(1, "Z", "Anna Zorn", Genre::Poetry),
        book(2, "E", "Éric Émile", Genre::Poetry),
        book(3, "D", "dave dahl", Genre::Poetry),
        book(4, "O", "Ola Øster", Genre::Poetry),
        book(5, "L", "Ursula K. Le Guin", Genre::Poetry),
        book(6, "A", "Anders Ångström", Genre::Poetry),
        book(7, "N", "", Genre::Poetry),
    ];
    assert_eq!(titles(&books), ["A", "D", "E", "L", "O", "Z", "N"]);
}

#[test]
fn two_authors_with_one_surname_do_not_mix() {
    let books = vec![
        year(book(1, "B1", "Zoe Brown", Genre::History), 1990),
        year(book(2, "A1", "Adam Brown", Genre::History), 2000),
        year(book(3, "B2", "Zoe Brown", Genre::History), 1980),
        year(book(4, "A2", "Adam Brown", Genre::History), 1970),
    ];
    assert_eq!(titles(&books), ["A2", "A1", "B2", "B1"]);
}

#[test]
fn a_series_is_one_block_with_the_year_of_its_first_book() {
    let a = "Ursula K. Le Guin";
    let g = Genre::Fantasy;
    let books = vec![
        year(series(book(1, "Tehanu", a, g), "Earthsea", 4.0), 1990),
        year(book(2, "The Lathe of Heaven", a, g), 1971),
        year(
            series(book(3, "A Wizard of Earthsea", a, g), "Earthsea", 1.0),
            1968,
        ),
        year(
            series(book(4, "The Farthest Shore", a, g), "Earthsea", 3.0),
            1972,
        ),
        year(book(5, "Rocannon's World", a, g), 1966),
        year(
            series(book(6, "The Tombs of Atuan", a, g), "Earthsea", 2.0),
            1970,
        ),
        year(book(7, "The Dispossessed", a, g), 1974),
    ];
    assert_eq!(
        titles(&books),
        [
            "Rocannon's World",
            "A Wizard of Earthsea",
            "The Tombs of Atuan",
            "The Farthest Shore",
            "Tehanu",
            "The Lathe of Heaven",
            "The Dispossessed",
        ]
    );
}

#[test]
fn a_series_stays_in_the_genre_of_its_first_book() {
    let a = "Terry Pratchett";
    let books = vec![
        series(
            book(1, "Wee Free Men", a, Genre::YoungAdult),
            "Discworld",
            30.0,
        ),
        series(
            book(2, "The Colour of Magic", a, Genre::Fantasy),
            "Discworld",
            1.0,
        ),
        book(3, "Nation", a, Genre::YoungAdult),
    ];
    let order = shelf_order(&books);
    let shelved: Vec<(&str, Genre)> = order
        .iter()
        .map(|s| (books[s.book].title.as_str(), s.genre))
        .collect();
    assert_eq!(
        shelved,
        [
            ("The Colour of Magic", Genre::Fantasy),
            ("Wee Free Men", Genre::Fantasy),
            ("Nation", Genre::YoungAdult),
        ]
    );
}

#[test]
fn blocks_without_a_year_stand_after_the_blocks_with_a_year() {
    let a = "Agatha Christie";
    let g = Genre::MysteryThriller;
    let books = vec![
        book(1, "Undated B", a, g),
        year(book(2, "Late", a, g), 1960),
        book(3, "Undated A", a, g),
        year(book(4, "Early", a, g), 1920),
        series(book(5, "Poirot 1", a, g), "Poirot", 1.0),
        year(series(book(6, "Poirot 2", a, g), "Poirot", 2.0), 1940),
    ];
    assert_eq!(
        titles(&books),
        [
            "Early",
            "Poirot 1",
            "Poirot 2",
            "Late",
            "Undated A",
            "Undated B"
        ]
    );
}

#[test]
fn books_without_an_author_stand_by_title_and_not_by_year() {
    let unknown = |id, title: &str, y| {
        let mut b = year(book(id, title, "Unknown", Genre::History), y);
        b.surname = String::new();
        b
    };
    let books = vec![
        unknown(1, "Zebra", 1900),
        unknown(2, "Middle", 1950),
        unknown(3, "Apple", 2000),
        series(unknown(4, "A Late Part", 1990), "Beacon", 2.0),
        series(unknown(5, "The First Part", 1980), "Beacon", 1.0),
    ];
    assert_eq!(
        titles(&books),
        ["Apple", "The First Part", "A Late Part", "Middle", "Zebra"]
    );
    let signs: Vec<&str> = shelf_order(&books)
        .iter()
        .map(|s| sort_name(&books[s.book]))
        .collect();
    assert_eq!(signs, ["Apple", "Beacon", "Beacon", "Middle", "Zebra"]);
}

#[test]
fn sections_group_the_order_by_genre_and_by_family() {
    let books = vec![
        book(1, "A", "A A", Genre::LiteraryFiction),
        book(2, "B", "B B", Genre::Romance),
        book(3, "C", "C C", Genre::Romance),
        book(4, "D", "D D", Genre::Horror),
    ];
    let order = shelf_order(&books);
    let genres: Vec<(Genre, Range<usize>)> = genre_sections(&order)
        .into_iter()
        .map(|s| (s.key, s.range))
        .collect();
    assert_eq!(
        genres,
        [
            (Genre::LiteraryFiction, 0..1),
            (Genre::Romance, 1..3),
            (Genre::Horror, 3..4)
        ]
    );
    let families: Vec<(Family, Range<usize>)> = family_sections(&order)
        .into_iter()
        .map(|s| (s.key, s.range))
        .collect();
    assert_eq!(
        families,
        [(Family::Fiction, 0..3), (Family::Speculative, 3..4)]
    );
}

#[test]
fn the_order_does_not_depend_on_the_order_of_the_input() {
    let mut books: Vec<Library3dBook> = (0..40)
        .map(|i| {
            let b = book(
                i,
                &format!("T{}", i % 7),
                &format!("N S{}", i % 5),
                Genre::ALL[(i % 4) as usize],
            );
            if i % 3 == 0 {
                series(b, "S", (i % 4) as f64)
            } else {
                b
            }
        })
        .collect();
    let ids = |books: &[Library3dBook]| -> Vec<u64> {
        shelf_order(books)
            .iter()
            .map(|s| books[s.book].id.0)
            .collect()
    };
    let forward = ids(&books);
    books.reverse();
    assert_eq!(ids(&books), forward);
}
