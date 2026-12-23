use ryn_api::{Genre, Library3dBook, ReadingStatus};

use crate::rng::Rng;

pub const DEFAULT_PAGES: u32 = 300;

/// The height of the tallest book, in metres: the clear height between two shelves is 0.28 m.
pub const MAX_HEIGHT: f64 = 0.268;

pub const HEIGHT_VARIATION: f64 = 0.025;

pub const MIN_SPINE_THICKNESS: f64 = 0.006;
/// The thickness of a book with a printed spine image, in metres.
pub const MAX_SPINE_THICKNESS: f64 = 0.080;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Format {
    Pocket,
    MassMarket,
    Trade,
    Hardcover,
    Large,
    Manga,
    Comic,
    Picture,
    Junior,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct FormatSize {
    /// In metres.
    pub height: f64,
    pub depth: f64,
    /// Of one page.
    pub paper_mm: f64,
    /// Of both covers together.
    pub cover_mm: f64,
    pub hard: bool,
}

impl Format {
    pub const ALL: [Format; 9] = [
        Format::Pocket,
        Format::MassMarket,
        Format::Trade,
        Format::Hardcover,
        Format::Large,
        Format::Manga,
        Format::Comic,
        Format::Picture,
        Format::Junior,
    ];

    pub fn size(self) -> FormatSize {
        let (height, depth, paper_mm, cover_mm, hard) = match self {
            Format::Pocket => (0.165, 0.105, 0.056, 0.8, false),
            Format::MassMarket => (0.176, 0.108, 0.055, 0.8, false),
            Format::Trade => (0.208, 0.137, 0.058, 0.9, false),
            Format::Hardcover => (0.237, 0.160, 0.060, 4.6, true),
            Format::Large => (0.262, 0.190, 0.075, 4.8, true),
            Format::Manga => (0.182, 0.128, 0.060, 0.9, false),
            Format::Comic => (0.262, 0.172, 0.090, 1.2, false),
            Format::Picture => (0.205, 0.240, 0.160, 5.0, true),
            Format::Junior => (0.198, 0.140, 0.070, 1.0, false),
        };
        FormatSize {
            height,
            depth,
            paper_mm,
            cover_mm,
            hard,
        }
    }
}

/// In metres.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct BookSize {
    pub format: Format,
    pub height: f64,
    pub depth: f64,
    pub thickness: f64,
    pub hard: bool,
}

fn format_weights(genre: Genre) -> &'static [(Format, f64)] {
    use Format::{Hardcover, Large, MassMarket, Pocket, Trade};
    use Genre::*;
    match genre {
        LiteraryFiction => &[
            (Trade, 5.0),
            (Hardcover, 3.0),
            (MassMarket, 1.0),
            (Pocket, 1.0),
        ],
        HistoricalFiction => &[(Trade, 5.0), (Hardcover, 3.0), (MassMarket, 2.0)],
        MysteryThriller => &[(MassMarket, 5.0), (Trade, 4.0), (Hardcover, 2.0)],
        Romance => &[(MassMarket, 5.0), (Trade, 5.0)],
        MythLegend => &[(Hardcover, 3.0), (Trade, 4.0)],
        ScienceFiction => &[(MassMarket, 4.0), (Trade, 5.0), (Hardcover, 2.0)],
        Fantasy => &[(Trade, 5.0), (MassMarket, 3.0), (Hardcover, 3.0)],
        Horror => &[(MassMarket, 4.0), (Trade, 4.0), (Hardcover, 1.0)],
        YoungAdult => &[(Trade, 4.0), (Hardcover, 4.0)],
        Poetry => &[(Pocket, 4.0), (Trade, 4.0), (Hardcover, 1.0)],
        Drama => &[(Pocket, 5.0), (Trade, 3.0)],
        BiographyMemoir | ScienceTechnology | SocietyPolitics => &[(Trade, 5.0), (Hardcover, 4.0)],
        History => &[(Trade, 4.0), (Hardcover, 5.0)],
        MindHealth => &[(Trade, 5.0), (Hardcover, 3.0)],
        PhilosophyReligion => &[(Pocket, 2.0), (Trade, 5.0), (Hardcover, 2.0)],
        BusinessMoney => &[(Trade, 4.0), (Hardcover, 5.0)],
        ArtsCulture => &[(Trade, 4.0), (Hardcover, 3.0), (Large, 2.0)],
        TravelPlaces => &[(Trade, 6.0), (Hardcover, 2.0)],
        HomeFoodHobbies => &[(Large, 4.0), (Hardcover, 4.0), (Trade, 2.0)],
        ReferenceLearning => &[(Hardcover, 3.0), (Trade, 3.0), (Large, 2.0)],
        Childrens | Comics | Genre::Manga | Other => &[(Trade, 4.0), (Hardcover, 2.0)],
    }
}

pub fn format_of(book: &Library3dBook, genre: Genre) -> Format {
    let pages = book.pages.unwrap_or(DEFAULT_PAGES);
    match genre {
        Genre::Manga => return Format::Manga,
        Genre::Comics => return Format::Comic,
        Genre::Childrens if pages <= 64 => return Format::Picture,
        Genre::Childrens => return Format::Junior,
        _ => {}
    }
    let weights: Vec<(Format, f64)> = format_weights(genre)
        .iter()
        .map(|&(f, w)| {
            let factor = match f {
                Format::Hardcover | Format::Large if pages > 600 => 2.0,
                Format::Pocket | Format::MassMarket if pages > 600 => 0.5,
                Format::Pocket if pages < 160 => 2.0,
                Format::Large if pages < 160 => 0.5,
                _ => 1.0,
            };
            (f, w * factor)
        })
        .collect();
    Rng::for_book(book.id, "format").weighted(&weights)
}

/// A printed spine image gives the thickness of its book, so that the image is not stretched.
pub fn book_size(book: &Library3dBook, genre: Genre) -> BookSize {
    let format = format_of(book, genre);
    let f = format.size();
    let mut rng = Rng::for_book(book.id, "size");
    let pages = f64::from(book.pages.unwrap_or(DEFAULT_PAGES));
    let height =
        (f.height * (1.0 + rng.range(-HEIGHT_VARIATION, HEIGHT_VARIATION))).min(MAX_HEIGHT);
    let thickness = match book.spine_ratio.filter(|r| r.is_finite() && *r > 0.0) {
        Some(ratio) => (height * f64::from(ratio)).clamp(MIN_SPINE_THICKNESS, MAX_SPINE_THICKNESS),
        None => (pages * f.paper_mm + f.cover_mm) / 1000.0,
    };
    BookSize {
        format,
        height,
        depth: f.depth * (1.0 + rng.range(-0.03, 0.03)),
        thickness,
        hard: f.hard,
    }
}

/// A larger lean is clamped. With up to 2.2°, neighbours looked as if they intersect.
pub const MAX_LEAN_DEG: f64 = 1.2;
/// The same limit for a tight shelf (a nook that is nearly full).
pub const MAX_LEAN_TIGHT_DEG: f64 = 0.5;

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ShelfJitter {
    lean_z: f64,
    gap_u: f64,
    /// How far the front of the spine stands behind the shelf edge, in metres.
    pub inset: f64,
    /// How far the book stands forward of the others, in metres: the ribbon of the book being read
    /// hangs in front of the shelf edge.
    pub pull: f64,
    reading: bool,
}

impl ShelfJitter {
    pub fn lean(&self, tight: bool) -> f64 {
        if self.reading {
            return 0.0;
        }
        let (sd, limit) = if tight {
            (0.2, MAX_LEAN_TIGHT_DEG)
        } else {
            (0.4, MAX_LEAN_DEG)
        };
        (self.lean_z * sd).clamp(-limit, limit).to_radians()
    }

    pub fn gap(&self, tight: bool) -> f64 {
        if tight {
            (0.3 + 0.6 * self.gap_u) / 1000.0
        } else {
            (0.6 + 2.2 * self.gap_u) / 1000.0
        }
    }
}

pub fn shelf_jitter(book: &Library3dBook) -> ShelfJitter {
    let mut rng = Rng::for_book(book.id, "place");
    let reading = book.status == Some(ReadingStatus::CurrentlyReading);
    let lean_z = rng.normal(0.0, 1.0);
    let gap_u = rng.next_f64();
    let inset = rng.range(0.005, 0.02);
    ShelfJitter {
        lean_z,
        gap_u,
        inset: if reading { 0.012 } else { inset },
        pull: if reading { 0.04 } else { 0.0 },
        reading,
    }
}

#[cfg(test)]
#[path = "physical_tests.rs"]
mod tests;
