use ryn_library3d::layout::Library3d;
use ryn_library3d::tier::Tier;

#[test]
fn a_library_of_0_books_has_no_place_and_no_route_to_a_book() {
    let lib = Library3d::new(&[], Tier::for_count(0));
    let route = lib.route_to_book(lib.spawn.eye, 0);
    assert!(route.waypoints.is_empty(), "{:?}", route.waypoints);
    assert_eq!(route.target, lib.spawn.eye);
    let location = lib.location(0);
    assert!(location.place.is_none());
    assert!(location.bay.is_none());
    assert_eq!((location.shelf, location.book, location.of), (0, 0, 0));
}
