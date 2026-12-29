use ryn_library3d::Tier;
use ryn_scene3d::Library3d;

/// These libraries ask for things that the full libraries of the tier do not. A user can choose a
/// tier that is larger than the library needs.
pub fn libraries(tier: Tier) -> impl Iterator<Item = Library3d> {
    let counts: &[usize] = match tier {
        Tier::Nook => &[1, 59],
        Tier::Home => &[1, 201, 800],
        Tier::Gallery => &[1, 1400, 2650],
        Tier::Hall => &[1, 8000, 9500],
    };
    let long_books = (tier == Tier::Gallery).then(|| {
        let mut books = crate::library_books::books(5000);
        for book in &mut books {
            book.pages = Some(600);
        }
        Library3d::new(books, tier)
    });
    counts
        .iter()
        .map(move |&count| Library3d::new(crate::library_books::books(count), tier))
        .chain(long_books)
}
