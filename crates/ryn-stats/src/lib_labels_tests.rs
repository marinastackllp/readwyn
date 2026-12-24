use ryn_api::Timestamp;
use ryn_store::{Event, StepClock};

use super::support::host;
use super::*;

fn book_of_genre(id: u64, genre: &str) -> Vec<Event> {
    let book = BookId(id);
    vec![
        Event::BookAdded {
            book,
            title: format!("Book {id}"),
            authors: Vec::new(),
            added_at: Timestamp(0),
        },
        Event::GenresSet {
            book,
            genres: vec![genre.into()],
        },
    ]
}

#[test]
fn a_book_that_arrives_during_the_count_of_the_genres_is_in_the_next_count() {
    let host = host(StepClock::at(0, 1));
    let library = host.add_library("Home");
    let area = host.stats();
    area.with_store(&library, |store| {
        ryn_host::store::append(store, book_of_genre(1, "Fantasy"))
    })
    .unwrap();
    let to = library.clone();
    host.host.after_store_calls(1, move |host| {
        ryn_host::with_store(host, &to, |store| {
            ryn_host::store::append(store, book_of_genre(2, "History"))
        })
        .unwrap();
    });
    area.library_labels(&library).unwrap();
    let books = area
        .with_store(&library, |store| {
            store
                .cache()
                .book_ids(&ryn_api::Filter::default())
                .map_err(store_error)
        })
        .unwrap();
    assert_eq!(books.len(), 2);

    let labels = area.library_labels(&library).unwrap();
    let genres: Vec<(&str, u32)> = labels
        .genres
        .iter()
        .map(|g| (g.value.as_str(), g.count))
        .collect();
    assert_eq!(genres, [("fantasy", 1), ("history", 1)]);
}
