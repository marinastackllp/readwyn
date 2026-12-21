//! The physical size of a book and its small random differences on the shelf.

use ryn_api::{Genre, Library3dBook, ReadingStatus};

use crate::rng::Rng;

pub const DEFAULT_PAGES: u32 = 300;

/// The tallest book that a shelf holds, in metres: the clear height between two shelves
/// is 0.28 m.
pub const MAX_HEIGHT: f64 = 0.268;

/// The height of a book varies by up to this fraction of the height of its format.
pub const HEIGHT_VARIATION: f64 = 0.025;

/// The smallest thickness of a book with a printed spine image, in metres. A book whose
/// image gives less has this thickness ([`book_size`]).
pub const MIN_SPINE_THICKNESS: f64 = 0.006;
/// The largest thickness of a book with a printed spine image, in metres. A book whose
/// image gives more has this thickness ([`book_size`]).
pub const MAX_SPINE_THICKNESS: f64 = 0.080;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Format {
    /// A small paperback (poetry, drama, classics).
    Pocket,
    MassMarket,
    Trade,
    Hardcover,
    /// A large hardcover (art, cookery, reference).
    Large,
    /// A manga volume (B6).
    Manga,
    Comic,
    /// A children's picture book: wider than it is tall.
    Picture,
    /// A children's chapter book: shorter and relatively wider than a trade paperback.
    Junior,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct FormatSize {
    /// The height in metres.
    pub height: f64,
    /// The depth from the spine to the fore-edge, in metres.
    pub depth: f64,
    /// The thickness of one page, in millimetres.
    pub paper_mm: f64,
    /// The thickness of both covers together, in millimetres.
    pub cover_mm: f64,
    /// The book has hard boards that overhang the pages.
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

/// The size of one book in metres.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct BookSize {
    pub format: Format,
    pub height: f64,
    /// From the spine to the fore-edge.
    pub depth: f64,
    /// The width of the spine.
    pub thickness: f64,
    pub hard: bool,
}

/// The weights of the formats of the books of a genre that are not manga, comics, or
/// children's books.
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

/// The format of a book, from its genre and its page count. The choice is fixed by the
/// book ID.
///
/// - Manga is a manga volume; comics are comics.
/// - A children's book of 64 pages or fewer is a picture book; a longer one is a
///   children's chapter book.
/// - Every other book is a paperback or a hardcover, with the weights of its genre. A long
///   book (more than 600 pages) is more often a hardcover; a short one (fewer than 160
///   pages) is more often a pocket book.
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

/// The size of a book on the shelf of `genre` (the genre of its section, see
/// [`crate::order::Shelved`]). The height is the height of its format with a random
/// variation of ±2.5 %, fixed by the book ID. The thickness comes from the page count, or
/// from 300 pages for a book without one. A book with a printed spine image
/// ([`Library3dBook::spine_ratio`]) has the thickness of the image instead: its height
/// times the width of the image divided by its height, from [`MIN_SPINE_THICKNESS`] to
/// [`MAX_SPINE_THICKNESS`], so that the image is not stretched.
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

/// The largest lean of a book on a loose shelf, in degrees. A larger random lean clamps
/// to it. Books that stand side by side hold each other nearly upright: with a spread of
/// 0.7° and up to 2.2°, neighbours leant at random angles to each other, which read as
/// books that intersect.
pub const MAX_LEAN_DEG: f64 = 1.2;
/// The largest lean of a book on a tight shelf (a nook that is nearly full), in degrees.
/// A larger random lean clamps to it (`crate::layout::nook`).
pub const MAX_LEAN_TIGHT_DEG: f64 = 0.5;

/// The small random differences of one book on its shelf, fixed by the book ID.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ShelfJitter {
    /// A value of the standard normal distribution that sets the lean.
    lean_z: f64,
    /// A value in [0, 1) that sets the gap before the book.
    gap_u: f64,
    /// How far the front of the spine stands behind the shelf edge, in metres: 5 to 20 mm,
    /// and 12 mm for the book being read.
    pub inset: f64,
    /// How far the book stands forward of the others, in metres: 4 cm for the book being
    /// read, so that its ribbon hangs in front of the shelf edge; else 0.
    pub pull: f64,
    reading: bool,
}

impl ShelfJitter {
    /// The lean of the book about its long axis, in radians: a normal distribution with 0.4°
    /// of spread, at most [`MAX_LEAN_DEG`]; on a tight shelf, 0.2° of spread, at most
    /// [`MAX_LEAN_TIGHT_DEG`]. A book being read stands straight.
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

    /// The gap before the book on the shelf, in metres: 0.6 to 2.8 mm on a loose shelf,
    /// 0.3 to 0.9 mm on a tight one.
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
