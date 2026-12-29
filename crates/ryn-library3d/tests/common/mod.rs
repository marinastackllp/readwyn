#![allow(dead_code)]

pub mod sweep;

use ryn_api::{BookId, Genre, Library3dBook, SeriesRef};
use ryn_library3d::layout::Library3d;
use ryn_library3d::rng::Rng;
use ryn_library3d::tier::Tier;

/// The books out of about 10,000, the median page count, the sigma of its log-normal distribution,
/// and the share of books in a series.
const PROFILE: [(Genre, f64, f64, f64, f64); 26] = [
    (Genre::LiteraryFiction, 1450.0, 330.0, 0.35, 0.04),
    (Genre::HistoricalFiction, 470.0, 410.0, 0.3, 0.25),
    (Genre::MysteryThriller, 1050.0, 370.0, 0.25, 0.55),
    (Genre::Romance, 520.0, 360.0, 0.22, 0.45),
    (Genre::MythLegend, 120.0, 360.0, 0.3, 0.1),
    (Genre::ScienceFiction, 900.0, 380.0, 0.3, 0.5),
    (Genre::Fantasy, 1050.0, 520.0, 0.35, 0.7),
    (Genre::Horror, 300.0, 360.0, 0.3, 0.15),
    (Genre::YoungAdult, 460.0, 380.0, 0.25, 0.6),
    (Genre::Childrens, 260.0, 140.0, 0.6, 0.35),
    (Genre::Poetry, 190.0, 110.0, 0.4, 0.0),
    (Genre::Drama, 100.0, 140.0, 0.35, 0.0),
    (Genre::Comics, 250.0, 180.0, 0.35, 0.5),
    (Genre::Manga, 400.0, 190.0, 0.12, 0.95),
    (Genre::BiographyMemoir, 400.0, 380.0, 0.3, 0.0),
    (Genre::History, 430.0, 470.0, 0.3, 0.05),
    (Genre::ScienceTechnology, 320.0, 340.0, 0.3, 0.0),
    (Genre::MindHealth, 280.0, 290.0, 0.25, 0.0),
    (Genre::PhilosophyReligion, 240.0, 300.0, 0.35, 0.0),
    (Genre::SocietyPolitics, 290.0, 330.0, 0.25, 0.0),
    (Genre::BusinessMoney, 150.0, 280.0, 0.25, 0.0),
    (Genre::ArtsCulture, 200.0, 300.0, 0.4, 0.0),
    (Genre::TravelPlaces, 120.0, 300.0, 0.3, 0.0),
    (Genre::HomeFoodHobbies, 150.0, 260.0, 0.3, 0.0),
    (Genre::ReferenceLearning, 100.0, 520.0, 0.4, 0.0),
    (Genre::Other, 60.0, 250.0, 0.4, 0.0),
];

const GIVEN: [&str; 24] = [
    "Anna", "Bo", "Clara", "David", "Elin", "Frank", "Greta", "Hugo", "Ingrid", "Jonas", "Karin",
    "Lars", "Maja", "Nils", "Olga", "Per", "Rosa", "Sven", "Tove", "Ulf", "Vera", "Wilma", "Åsa",
    "Émile",
];

const SURNAMES: [&str; 40] = [
    "Andersson",
    "Berg",
    "Cederholm",
    "Dahl",
    "Ek",
    "Fors",
    "Gran",
    "Holm",
    "Ibsen",
    "Jansson",
    "Kvist",
    "Lind",
    "Lund",
    "Moberg",
    "Nyström",
    "Ohlsson",
    "Persson",
    "Qvist",
    "Ros",
    "Sandberg",
    "Strand",
    "Tell",
    "Ulvaeus",
    "Vik",
    "Wallin",
    "Zorn",
    "Åberg",
    "Öberg",
    "Le Guin",
    "du Maurier",
    "Haugen",
    "Greer",
    "Ostrowska",
    "Kim",
    "Sato",
    "Ito",
    "Brown",
    "Smith",
    "Mo",
    "Moe",
];

const WORDS: [&str; 30] = [
    "Winter", "Orchard", "Glass", "Harbour", "Lantern", "River", "Night", "Trains", "Letters",
    "Island", "Garden", "Silence", "Mirror", "Salt", "Birch", "Snow", "Bridge", "Map", "Light",
    "Stone", "Ostrava", "Ostrich", "Copper", "Paper", "Fire", "Tide", "Crown", "Forest", "Clock",
    "Shadow",
];

fn author_book_count(rng: &mut Rng) -> usize {
    let r = rng.next_f64();
    if r < 0.46 {
        1
    } else if r < 0.66 {
        2
    } else if r < 0.77 {
        3
    } else if r < 0.88 {
        rng.int(4, 6) as usize
    } else if r < 0.96 {
        rng.int(7, 14) as usize
    } else {
        rng.int(15, 32) as usize
    }
}

pub fn sample_library(total: usize) -> Vec<Library3dBook> {
    let mut rng = Rng::new(20_261_019);
    let sum: f64 = PROFILE.iter().map(|p| p.1).sum();
    let mut counts: Vec<usize> = PROFILE
        .iter()
        .map(|p| (p.1 / sum * total as f64).round() as usize)
        .collect();
    let assigned: usize = counts.iter().sum();
    counts[0] = (counts[0] + total).saturating_sub(assigned);
    let mut books = Vec::with_capacity(total);
    let mut author_no = 0usize;
    for (k, &(genre, _, median, sigma, series_share)) in PROFILE.iter().enumerate() {
        let mut left = counts[k];
        while left > 0 {
            author_no += 1;
            let given = GIVEN[author_no % GIVEN.len()];
            let surname = SURNAMES[(author_no / GIVEN.len() + author_no * 7) % SURNAMES.len()];
            let author = format!(
                "{given} {surname}{}",
                if author_no > 900 {
                    format!(" {}", author_no % 97)
                } else {
                    String::new()
                }
            );
            let n = author_book_count(&mut rng).min(left);
            left -= n;
            let mut year = rng.int(1900, 2020) as i32;
            let mut rest = n;
            while rest > 0 {
                let size = if rest >= 2 && rng.chance(series_share) {
                    rest.min(rng.int(2, 9) as usize)
                } else {
                    1
                };
                let series =
                    (size > 1).then(|| format!("The {} Cycle {}", rng.pick(&WORDS), author_no));
                for i in 0..size {
                    let id = books.len() as u64 + 1;
                    let title = format!(
                        "{} {} {}",
                        rng.pick(&WORDS),
                        rng.pick(&WORDS).to_lowercase(),
                        id
                    );
                    let pages = (rng.normal(median.ln(), sigma).exp().round() as u32).max(24);
                    books.push(Library3dBook {
                        language: None,
                        spine_ratio: None,
                        id: BookId(id),
                        title,
                        authors: vec![author.clone()],
                        surname: ryn_library3d::surname(&author),
                        series: series.as_ref().map(|name| SeriesRef {
                            name: name.clone(),
                            index: (i + 1) as f64,
                        }),
                        year: (!rng.chance(0.05)).then_some(year),
                        pages: (!rng.chance(0.1)).then_some(pages),
                        genre,
                        genre_chosen: false,
                        has_cover: true,
                        cover_color: None,
                        readable: true,
                        status: None,
                        percent_read: None,
                    });
                    year += rng.int(0, 3) as i32;
                }
                rest -= size;
            }
        }
    }
    books
}

/// The values come from a generator of their own, so that the books stay the same.
pub fn with_statuses(mut books: Vec<Library3dBook>) -> Vec<Library3dBook> {
    use ryn_api::ReadingStatus;
    let mut rng = Rng::new(7_001);
    for book in &mut books {
        let r = rng.next_f64();
        let (status, progress) = if r < 0.002 {
            (
                Some(ReadingStatus::CurrentlyReading),
                Some(rng.range(1.0, 95.0) as f32),
            )
        } else if r < 0.022 {
            (Some(ReadingStatus::NextUp), None)
        } else if r < 0.322 {
            (Some(ReadingStatus::ToRead), None)
        } else if r < 0.342 {
            (
                Some(ReadingStatus::DidNotFinish),
                Some(rng.range(5.0, 60.0) as f32),
            )
        } else if r < 0.842 {
            (Some(ReadingStatus::Read), Some(100.0))
        } else {
            (None, None)
        };
        book.status = status;
        book.percent_read = progress;
    }
    books
}

pub fn library(total: usize) -> Vec<Library3dBook> {
    with_statuses(sample_library(total))
}

/// Each book has the thickest spine, so that few books fill many bays: about 60 books for each bay.
pub fn thick_library(total: usize) -> Vec<Library3dBook> {
    let mut books = library(total);
    for book in &mut books {
        book.pages = Some(2_000);
    }
    books
}

pub fn built(total: usize) -> Library3d {
    Library3d::new(&library(total), Tier::for_count(total))
}

/// Four rooms with books and six reading rooms.
pub fn small_hall() -> Library3d {
    one_floor().lib
}

fn one_floor() -> Space {
    Space::new("a hall of one floor", thick_library(1_200), Tier::Hall)
}

/// The rooms of a real library of about 45,000 books.
pub fn hall_of_two_floors() -> Library3d {
    two_floors().lib
}

fn two_floors() -> Space {
    let hall = Space::new("a hall of two floors", thick_library(14_000), Tier::Hall);
    assert_eq!(
        hall.lib.floors(),
        2,
        "the test needs a hall with two floors"
    );
    hall
}

pub struct Space {
    pub name: &'static str,
    pub books: Vec<Library3dBook>,
    pub lib: Library3d,
}

impl Space {
    fn new(name: &'static str, books: Vec<Library3dBook>, tier: Tier) -> Space {
        let lib = Library3d::new(&books, tier);
        Space { name, books, lib }
    }
}

/// The emptiest and the fullest nook and home, two galleries, and two halls.
pub fn each_space() -> impl Iterator<Item = Space> {
    [
        ("a nook of 22 books", 22),
        ("a full nook", 200),
        ("a home of 600 books", 600),
        ("a full home", 1_200),
        ("the smallest gallery", 1_201),
        ("a gallery of 3,000 books", 3_000),
    ]
    .into_iter()
    .map(|(name, n)| Space::new(name, library(n), Tier::for_count(n)))
    .chain(std::iter::once_with(one_floor))
    .chain(std::iter::once_with(two_floors))
}
