use ryn_library3d::Tier;
use ryn_scene3d::Library3d;

#[path = "books.rs"]
mod library_books;

/// These counts ask for vases and baskets that the full libraries of the tier do not. A user can
/// choose a tier that is larger than the library needs.
pub fn libraries(tier: Tier) -> impl Iterator<Item = Library3d> {
    let counts: &[usize] = match tier {
        Tier::Nook => &[1, 59],
        Tier::Home => &[1, 201],
        Tier::Gallery => &[1, 1400],
        Tier::Hall => &[1, 8000, 9500],
    };
    counts
        .iter()
        .map(move |&count| Library3d::new(library_books::books(count), tier))
}
