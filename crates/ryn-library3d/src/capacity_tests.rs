use super::*;

#[test]
fn a_bay_holds_about_200_books() {
    let book = crate::order::tests::book(1, "T", "A B", Genre::LiteraryFiction);
    let size = BookSize {
        thickness: 0.0183,
        ..book_size(&book, Genre::LiteraryFiction)
    };
    let per_bay = BAY_BOOK_LENGTH / footprint(&size);
    assert!((190.0..230.0).contains(&per_bay), "{per_bay}");
}

#[test]
fn a_section_takes_whole_bays() {
    assert_eq!(bays_for_length(0.1), 1);
    assert_eq!(bays_for_length(BAY_BOOK_LENGTH), 1);
    assert_eq!(bays_for_length(BAY_BOOK_LENGTH * 1.01), 2);
}

#[test]
fn the_hall_has_at_least_five_rooms_on_each_side_and_at_most_fifteen() {
    let one = |bays: usize| vec![(Genre::History, BAY_BOOK_LENGTH * bays as f64)];
    let small = hall_size(&one(30));
    assert_eq!(
        (
            small.book_rooms,
            small.floors,
            small.rooms_per_side,
            small.reading_rooms
        ),
        (4, 1, 5, 6)
    );
    let thirty = hall_size(&one(240));
    assert_eq!(
        (thirty.book_rooms, thirty.floors, thirty.rooms_per_side),
        (30, 1, 15)
    );
    let more = hall_size(&one(241));
    assert_eq!(
        (more.book_rooms, more.floors, more.rooms_per_side),
        (31, 2, 8)
    );
    assert_eq!(more.reading_rooms, 1);
}
