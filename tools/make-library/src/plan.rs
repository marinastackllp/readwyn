//! The plan of a library: what each book gets. It is a pure function of the size and the
//! number of source books, so the same size gives the same library.

use ryn_api::{HighlightColor, ReadingStatus, Timestamp};

/// SplitMix64: a small, fast, deterministic random number generator.
pub struct Rng(u64);

impl Rng {
    pub fn new(seed: u64) -> Rng {
        Rng(seed)
    }

    pub fn next_u64(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        z ^ (z >> 31)
    }

    pub fn below(&mut self, n: u64) -> u64 {
        if n == 0 { 0 } else { self.next_u64() % n }
    }

    pub fn unit(&mut self) -> f64 {
        (self.next_u64() >> 11) as f64 / (1u64 << 53) as f64
    }

    pub fn pick<'a, T>(&mut self, items: &'a [T]) -> &'a T {
        &items[self.below(items.len() as u64) as usize]
    }

    /// An index into `weights`, with the chance of each index in proportion to its
    /// weight.
    pub fn weighted(&mut self, weights: &[u32]) -> usize {
        let total: u32 = weights.iter().sum();
        let mut n = self.below(total as u64) as u32;
        for (i, w) in weights.iter().enumerate() {
            if n < *w {
                return i;
            }
            n -= w;
        }
        weights.len() - 1
    }

    pub fn permutation(&mut self, n: usize) -> Vec<usize> {
        let mut out: Vec<usize> = (0..n).collect();
        for i in (1..n).rev() {
            out.swap(i, self.below(i as u64 + 1) as usize);
        }
        out
    }
}

const DAY: i64 = 86_400_000;
/// 2016-01-01: the first book of each library was added then.
const FIRST_ADDED: i64 = 1_451_606_400_000;
/// 2026-09-01: the last book was added then.
const LAST_ADDED: i64 = 1_788_220_800_000;
/// 2026-09-30: no reading happens after this date.
const LAST_READ: i64 = 1_790_726_400_000;
/// The progress of the latest book, the book that the perf run opens.
pub const LATEST_PROGRESS: f32 = 40.;

const ADJECTIVES: [&str; 40] = [
    "Silent",
    "Hidden",
    "Last",
    "Golden",
    "Distant",
    "Broken",
    "Quiet",
    "Crimson",
    "Northern",
    "Forgotten",
    "Little",
    "Wild",
    "Burning",
    "Winter",
    "Summer",
    "Secret",
    "Glass",
    "Iron",
    "Paper",
    "Salt",
    "Hollow",
    "Bright",
    "Long",
    "Lost",
    "Second",
    "Gentle",
    "Restless",
    "Endless",
    "Small",
    "Ancient",
    "Bitter",
    "Clear",
    "Sleeping",
    "Painted",
    "Green",
    "Pale",
    "Open",
    "Narrow",
    "Patient",
    "Wandering",
];

const NOUNS: [&str; 48] = [
    "Harbor",
    "Garden",
    "River",
    "Mountain",
    "House",
    "Letter",
    "Island",
    "Forest",
    "Lantern",
    "Tide",
    "Orchard",
    "Bridge",
    "Kingdom",
    "Station",
    "Library",
    "Window",
    "Shore",
    "Field",
    "Map",
    "Voyage",
    "Clock",
    "Archive",
    "Mirror",
    "Road",
    "Country",
    "Season",
    "Promise",
    "Shadow",
    "Song",
    "Storm",
    "City",
    "Valley",
    "Inheritance",
    "Witness",
    "Machine",
    "Theory",
    "History",
    "Atlas",
    "Feast",
    "Silence",
    "Engine",
    "Tower",
    "Lighthouse",
    "Market",
    "Notebook",
    "Kitchen",
    "Journey",
    "Compass",
];

const PLACES: [&str; 24] = [
    "Avalon",
    "Kerala",
    "the North",
    "Lisbon",
    "the Sea",
    "Madras",
    "Kyoto",
    "Prague",
    "the Marsh",
    "Carthage",
    "the Steppe",
    "Vienna",
    "the Delta",
    "Samarkand",
    "Galway",
    "the Coast",
    "Cordoba",
    "the Hills",
    "Alexandria",
    "Zanzibar",
    "the Plain",
    "Bruges",
    "Quito",
    "Hampi",
];

const FIRST_NAMES: [&str; 40] = [
    "Anna", "Ravi", "Meera", "Thomas", "Elena", "Kenji", "Amara", "Lucas", "Priya", "Jonas",
    "Sofia", "Arjun", "Clara", "Mateo", "Lena", "Omar", "Ingrid", "Vikram", "Hana", "Pierre",
    "Nadia", "Samuel", "Isabel", "Kofi", "Maya", "Felix", "Leila", "Henrik", "Aiko", "Diego",
    "Zara", "Tomas", "Yuki", "Esther", "Rahul", "Greta", "Idris", "Marta", "Nikolai", "Ada",
];

const LAST_NAMES: [&str; 40] = [
    "Okafor",
    "Iyer",
    "Lindqvist",
    "Moreau",
    "Tanaka",
    "Castillo",
    "Weber",
    "Haddad",
    "Nair",
    "Kowalski",
    "Ferreira",
    "Novak",
    "Brennan",
    "Sato",
    "Mendes",
    "Varga",
    "Achebe",
    "Krishnan",
    "Holm",
    "Dubois",
    "Rossi",
    "Petrov",
    "Jensen",
    "Alvarez",
    "Kaur",
    "Fischer",
    "Mwangi",
    "Lefebvre",
    "Suzuki",
    "Rahman",
    "Ortega",
    "Byrne",
    "Eriksen",
    "Desai",
    "Volkov",
    "Pereira",
    "Abiodun",
    "Marchetti",
    "Hughes",
    "Chandran",
];

const SHELVES: [&str; 10] = [
    "favourites",
    "classics",
    "philosophy",
    "history",
    "poetry",
    "book-club",
    "travel",
    "science",
    "gifts",
    "re-read",
];

/// ISO 639-1 codes and their weights: most books are in English.
const LANGUAGES: [(&str, u32); 9] = [
    ("en", 80),
    ("fr", 5),
    ("de", 4),
    ("es", 4),
    ("it", 2),
    ("ta", 2),
    ("ja", 1),
    ("ru", 1),
    ("nl", 1),
];

const COVER_WIDTHS: [(u32, u32); 7] = [
    (600, 10),
    (750, 15),
    (900, 20),
    (1000, 20),
    (1200, 20),
    (1400, 10),
    (1600, 5),
];

/// The shares of the statuses. The rest of the books have no status.
const STATUS_SHARES: [(ReadingStatus, f64); 5] = [
    (ReadingStatus::ToRead, 0.30),
    (ReadingStatus::NextUp, 0.04),
    (ReadingStatus::CurrentlyReading, 0.04),
    (ReadingStatus::Read, 0.30),
    (ReadingStatus::DidNotFinish, 0.04),
];

/// One highlight: a chapter (a fraction of the long chapters), a start (a fraction of
/// the chapter), a length in characters, a colour, and an optional note.
#[derive(Debug, Clone, PartialEq)]
pub struct HighlightPlan {
    pub chapter: f64,
    pub start: f64,
    pub length: u32,
    pub color: HighlightColor,
    pub note: Option<String>,
    pub at: Timestamp,
}

#[derive(Debug, Clone, PartialEq)]
pub struct CoverPlan {
    pub width: u32,
    pub height: u32,
    pub seed: u64,
}

#[derive(Debug, Clone, PartialEq)]
pub struct BookPlan {
    pub index: usize,
    /// The source book whose text it has.
    pub source: usize,
    pub title: String,
    pub authors: Vec<String>,
    pub language: &'static str,
    pub series: Option<(String, u32)>,
    pub pubdate: String,
    pub cover: CoverPlan,
    pub added: Timestamp,
    pub status: Option<ReadingStatus>,
    /// The start of the current or last read.
    pub started: Option<Timestamp>,
    /// The last progress.
    pub last_read: Option<Timestamp>,
    pub progress: Option<f32>,
    pub shelves: Vec<String>,
    pub rating: Option<u8>,
    pub highlights: Vec<HighlightPlan>,
    /// The tags of the book (`--genres`), as calibre tags.
    pub tags: Vec<String>,
    /// The page count of the book (`--genres`): the books of the source files are short,
    /// and the 3D library takes the thickness of a book from its page count.
    pub pages: Option<u32>,
}

/// The genres of the 3D library (`docs/library/3d.md`, "Genres") with their share of a
/// library and their median page count: mostly fiction, as the sample library of the
/// prototype.
const GENRES: [(&str, u32, f64); 25] = [
    ("Literary fiction", 14, 330.0),
    ("Historical fiction", 6, 410.0),
    ("Mystery & thriller", 9, 370.0),
    ("Romance", 5, 360.0),
    ("Myth & legend", 2, 360.0),
    ("Science fiction", 8, 380.0),
    ("Fantasy", 8, 520.0),
    ("Horror", 3, 360.0),
    ("Young adult", 4, 380.0),
    ("Children's", 3, 140.0),
    ("Poetry", 2, 110.0),
    ("Drama", 1, 140.0),
    ("Comics & graphic novels", 2, 180.0),
    ("Manga", 2, 190.0),
    ("Biography & memoir", 5, 380.0),
    ("History", 6, 470.0),
    ("Science & technology", 4, 340.0),
    ("Mind & health", 3, 290.0),
    ("Philosophy & religion", 3, 300.0),
    ("Society & politics", 3, 330.0),
    ("Business & money", 2, 280.0),
    ("Arts & culture", 2, 300.0),
    ("Travel & places", 2, 300.0),
    ("Home, food & hobbies", 2, 260.0),
    ("Reference & learning", 1, 520.0),
];

/// Gives each book a tag from the genres of the 3D library, so that the books fill its
/// sections; one book in fifty gets a tag that maps to no genre and stands in Other. A
/// series stays in the genre of its first book. Each book gets a page count around the
/// median of its genre (a log-normal spread of 0.3), so that the books fill the shelves
/// as a real library does. The random values have their own seed: the rest of the plan
/// does not change.
pub fn with_genres(books: &mut [BookPlan]) {
    let mut rng = Rng::new(0x9e7e_5000 ^ books.len() as u64);
    let weights = GENRES.map(|(_, w, _)| w);
    let mut series: std::collections::HashMap<String, Vec<String>> = Default::default();
    for book in books.iter_mut() {
        let genre = GENRES[rng.weighted(&weights)];
        let tags = if rng.below(50) == 0 {
            vec!["Miscellaneous".to_owned()]
        } else {
            vec![genre.0.to_owned()]
        };
        // A normal value (Box-Muller) for the spread of the page count.
        let (u1, u2) = (rng.unit().max(1e-12), rng.unit());
        let z = (-2.0 * u1.ln()).sqrt() * (std::f64::consts::TAU * u2).cos();
        book.pages = Some((genre.2 * (0.3 * z).exp()).round().clamp(24.0, 1400.0) as u32);
        book.tags = match &book.series {
            Some((name, _)) => series.entry(name.clone()).or_insert(tags).clone(),
            None => tags,
        };
    }
}

fn plural(noun: &str) -> String {
    if let Some(stem) = noun.strip_suffix('y') {
        format!("{stem}ies")
    } else if noun.ends_with('s') || noun.ends_with('h') {
        format!("{noun}es")
    } else {
        format!("{noun}s")
    }
}

fn title(rng: &mut Rng) -> String {
    let adjective = *rng.pick(&ADJECTIVES);
    let noun = *rng.pick(&NOUNS);
    let other = *rng.pick(&NOUNS);
    let place = *rng.pick(&PLACES);
    let name = *rng.pick(&FIRST_NAMES);
    let base = match rng.below(9) {
        0 | 1 => format!("The {adjective} {noun}"),
        2 => format!("{noun} of {place}"),
        3 => format!("A {noun} for {name}"),
        4 => format!("The {noun} and the {other}"),
        5 => format!("{adjective} {}", plural(noun)),
        6 => format!("The {noun} at the Edge of {place}"),
        7 => format!("{name} and the {adjective} {noun}"),
        _ => noun.to_string(),
    };
    match rng.below(10) {
        0 => format!("{base}: A Novel"),
        1 => format!("{base}: A {adjective} History of the {other} in {place}"),
        _ => base,
    }
}

fn person(rng: &mut Rng) -> String {
    format!("{} {}", rng.pick(&FIRST_NAMES), rng.pick(&LAST_NAMES))
}

fn between(rng: &mut Rng, from: i64, to: i64) -> i64 {
    from + rng.below((to - from).max(1) as u64) as i64
}

/// The number of books that get a share of `n`: at least one in a library of 10 books
/// or more.
fn count(n: usize, share: f64) -> usize {
    let c = (n as f64 * share).round() as usize;
    if n >= 10 { c.max(1) } else { c }
}

pub fn plan(n: usize, sources: usize) -> Vec<BookPlan> {
    let mut rng = Rng::new(0x5eed_0000 ^ n as u64);
    let authors: Vec<String> = (0..(n / 3).max(3)).map(|_| person(&mut rng)).collect();
    let series: Vec<String> = (0..(n / 12).max(2))
        .map(|_| match rng.below(3) {
            0 => format!("The {} Cycle", rng.pick(&NOUNS)),
            1 => format!("{} Chronicles", rng.pick(&PLACES)),
            _ => format!("The {} {} Books", rng.pick(&ADJECTIVES), rng.pick(&NOUNS)),
        })
        .collect();
    let mut series_count = vec![0u32; series.len()];
    let span = LAST_ADDED - FIRST_ADDED;
    let mut books: Vec<BookPlan> = (0..n)
        .map(|index| {
            let mut writers = vec![rng.pick(&authors).clone()];
            if rng.below(12) == 0 {
                writers.push(rng.pick(&authors).clone());
                writers.dedup();
            }
            let in_series = (rng.below(4) == 0).then(|| {
                let s = rng.below(series.len() as u64) as usize;
                series_count[s] += 1;
                (series[s].clone(), series_count[s])
            });
            let width = COVER_WIDTHS[rng.weighted(&COVER_WIDTHS.map(|(_, w)| w))].0;
            let height = (width as f64 * (1.45 + rng.unit() * 0.15)) as u32;
            // Books come in order: book `index` was added at its share of the span.
            let step = span / n.max(1) as i64;
            let added = FIRST_ADDED + step * index as i64 + rng.below(step as u64) as i64;
            BookPlan {
                index,
                source: rng.below(sources as u64) as usize,
                title: title(&mut rng),
                authors: writers,
                language: LANGUAGES[rng.weighted(&LANGUAGES.map(|(_, w)| w))].0,
                series: in_series,
                pubdate: format!(
                    "{}-{:02}-{:02}",
                    1850 + rng.below(176),
                    1 + rng.below(12),
                    1 + rng.below(28)
                ),
                cover: CoverPlan {
                    width,
                    height,
                    seed: rng.next_u64(),
                },
                added: Timestamp(added),
                status: None,
                started: None,
                last_read: None,
                progress: None,
                shelves: Vec::new(),
                rating: None,
                highlights: Vec::new(),
                tags: Vec::new(),
                pages: None,
            }
        })
        .collect();

    let order = rng.permutation(n);
    let mut next = 0;
    for (status, share) in STATUS_SHARES {
        for _ in 0..count(n, share) {
            if next < n {
                books[order[next]].status = Some(status);
                next += 1;
            }
        }
    }
    // The latest book, which the library shows first, is read now.
    if n > 0 && books[n - 1].status != Some(ReadingStatus::CurrentlyReading) {
        if let Some(other) = books
            .iter()
            .position(|b| b.status == Some(ReadingStatus::CurrentlyReading))
        {
            let status = books[n - 1].status;
            books[other].status = status;
        }
        books[n - 1].status = Some(ReadingStatus::CurrentlyReading);
    }

    for book in &mut books {
        let added = book.added.0;
        match book.status {
            None | Some(ReadingStatus::ToRead) | Some(ReadingStatus::NextUp) => {}
            Some(status) => {
                let started = between(&mut rng, added + DAY, (added + 400 * DAY).min(LAST_READ));
                let last = between(&mut rng, started + DAY, (started + 90 * DAY).min(LAST_READ))
                    .min(LAST_READ);
                book.started = Some(Timestamp(started.min(LAST_READ - DAY)));
                book.last_read = Some(Timestamp(last.max(started)));
                book.progress = Some(match status {
                    ReadingStatus::CurrentlyReading => 2. + rng.below(94) as f32,
                    ReadingStatus::DidNotFinish => 5. + rng.below(55) as f32,
                    _ => 30. + rng.below(60) as f32,
                });
            }
        }
        // Quarter stars (`ryn_api::rating`), in steps of a half star: 2 to 5 stars for a
        // read book.
        let half_stars = match book.status {
            Some(ReadingStatus::Read) if rng.below(10) < 8 => Some(4 + rng.below(7) as u8),
            Some(ReadingStatus::DidNotFinish) if rng.below(10) < 3 => Some(1 + rng.below(5) as u8),
            Some(ReadingStatus::CurrentlyReading) if rng.below(10) < 1 => {
                Some(6 + rng.below(5) as u8)
            }
            _ => None,
        };
        book.rating = half_stars.map(|h| h * 2);
    }

    // The perf run opens the latest book (`crates/ryn-app/tests/perf.rs`, `main`). It is
    // the text of the first source at the same place in each size, so the rows of the sizes
    // compare. The random values above stay as they were.
    if let Some(latest) = books.last_mut() {
        latest.source = 0;
        latest.progress = Some(LATEST_PROGRESS);
    }

    // Shelves: about a third of the books are on one to three shelves.
    for book in &mut books {
        if rng.below(100) < 35 {
            let mut shelves: Vec<String> = (0..1 + rng.below(3))
                .map(|_| rng.pick(&SHELVES).to_string())
                .collect();
            shelves.sort();
            shelves.dedup();
            book.shelves = shelves;
        }
    }
    if n >= 10 && books.iter().all(|b| b.shelves.is_empty()) {
        books[0].shelves = vec![SHELVES[0].to_owned()];
    }

    // Highlights: about one book in eight, mostly books that were read. Most have a few;
    // some have many.
    let highlighted: Vec<usize> = {
        let mut chosen: Vec<usize> = (0..n)
            .filter(|&i| {
                let read = books[i].started.is_some();
                rng.below(100) < if read { 30 } else { 4 }
            })
            .collect();
        if n > 0 && !chosen.contains(&(n - 1)) {
            chosen.push(n - 1);
        }
        chosen
    };
    for i in highlighted {
        let count = if i == n - 1 {
            12
        } else {
            match rng.below(10) {
                0..=5 => 1 + rng.below(4),
                6..=8 => 5 + rng.below(16),
                _ => 20 + rng.below(60),
            }
        };
        let from = books[i].started.unwrap_or(books[i].added).0;
        let to = books[i]
            .last_read
            .map_or(from + 30 * DAY, |t| t.0)
            .max(from + DAY);
        let mut highlights: Vec<HighlightPlan> = (0..count)
            .map(|_| HighlightPlan {
                chapter: rng.unit(),
                start: rng.unit(),
                length: 40 + rng.below(260) as u32,
                color: *rng.pick(&[
                    HighlightColor::Yellow,
                    HighlightColor::Yellow,
                    HighlightColor::Yellow,
                    HighlightColor::Pink,
                    HighlightColor::Blue,
                    HighlightColor::Green,
                ]),
                note: (rng.below(4) == 0).then(|| {
                    format!(
                        "The {} here reminds me of the {} in {}.",
                        rng.pick(&NOUNS).to_lowercase(),
                        rng.pick(&NOUNS).to_lowercase(),
                        rng.pick(&PLACES)
                    )
                }),
                at: Timestamp(between(&mut rng, from, to)),
            })
            .collect();
        highlights.sort_by_key(|h| h.at);
        books[i].highlights = highlights;
    }
    books
}

#[cfg(test)]
#[path = "plan_tests.rs"]
mod tests;
