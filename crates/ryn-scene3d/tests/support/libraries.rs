use ryn_api::{Genre, Library3dBook, Rgb, SeriesRef};
use ryn_library3d::Tier;
use ryn_library3d::layout::Library3d as Layout;
use ryn_scene3d::Library3d;

const GENRES: [Genre; 8] = [
    Genre::LiteraryFiction,
    Genre::MysteryThriller,
    Genre::ScienceFiction,
    Genre::Fantasy,
    Genre::YoungAdult,
    Genre::Poetry,
    Genre::History,
    Genre::Other,
];

/// Some books have no series, no page count, or no cover.
pub fn books(n: usize) -> Vec<Library3dBook> {
    let mut books = crate::library_books::books(n);
    for (i, book) in books.iter_mut().enumerate() {
        book.genre = GENRES[(i * 3) % GENRES.len()];
        if i % 5 == 0 {
            book.series = Some(SeriesRef {
                name: format!("Series {}", i % 13),
                index: (i % 4 + 1) as f64,
            });
        }
        if i % 9 == 0 {
            book.pages = None;
        }
        if i % 4 != 0 {
            book.has_cover = true;
            book.cover_color = Some(Rgb((i * 40 % 256) as u8, 90, 60));
        }
    }
    books
}

pub fn library(n: usize) -> Library3d {
    Library3d::new(books(n), Tier::for_count(n))
}

/// Each book has the thickest spine, so that few books fill many bays: about 60 books for each bay.
/// The names are short, because a debug build orders 15,000 long names in 0.4 s.
fn thick(n: usize) -> Vec<Library3dBook> {
    let mut books = books(n);
    for (i, book) in books.iter_mut().enumerate() {
        book.pages = Some(2_000);
        book.surname = char::from(b'A' + (i * 7 % 26) as u8).to_string();
        book.authors = vec![book.surname.clone()];
        book.title = char::from(b'A' + (i % 26) as u8).to_string();
    }
    books
}

/// Four rooms with books and the reading rooms between them.
pub fn small_hall() -> Library3d {
    Library3d::new(thick(1_200), Tier::Hall)
}

pub fn hall_of_two_floors() -> Layout {
    let hall = Layout::new(&thick(15_000), Tier::Hall);
    assert_eq!(hall.floors(), 2, "the test needs a hall with two floors");
    hall
}

pub fn each_tier() -> impl Iterator<Item = (&'static str, Library3d)> {
    [("a nook", 22), ("a home", 600), ("a gallery", 3_000)]
        .into_iter()
        .map(|(name, n)| (name, library(n)))
        .chain(std::iter::once_with(|| ("a hall", small_hall())))
}

/// Also a hall with a stair.
pub fn each_space() -> impl Iterator<Item = (&'static str, Layout)> {
    let small = [("a nook", 22), ("a full home", 1_200), ("a gallery", 3_000)];
    small
        .into_iter()
        .map(|(name, n)| (name, Layout::new(&books(n), Tier::for_count(n))))
        .chain(std::iter::once_with(|| {
            ("a hall", Layout::new(&thick(1_200), Tier::Hall))
        }))
        .chain(std::iter::once_with(|| {
            ("a hall of two floors", hall_of_two_floors())
        }))
}
