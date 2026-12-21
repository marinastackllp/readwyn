//! A library of 0 books: the moves to a book do not index the empty list of books.

use ryn_library3d::layout::Library3d;
use ryn_library3d::tier::Tier;

#[test]
fn a_route_to_a_book_of_a_library_of_0_books_stays_where_it_is() {
    let lib = Library3d::new(&[], Tier::for_count(0));
    let route = lib.route_to_book(lib.spawn.eye, 0);
    assert!(route.waypoints.is_empty(), "{:?}", route.waypoints);
    assert_eq!(route.target, lib.spawn.eye);
}

#[test]
fn a_book_of_a_library_of_0_books_stands_nowhere() {
    let lib = Library3d::new(&[], Tier::for_count(0));
    let location = lib.location(0);
    assert!(location.place.is_none());
    assert!(location.bay.is_none());
    assert_eq!((location.shelf, location.book, location.of), (0, 0, 0));
}
