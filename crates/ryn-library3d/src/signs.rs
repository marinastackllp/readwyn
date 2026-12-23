use ryn_api::Genre;

use crate::fold::fold;

pub const LINE_CHARS: usize = 40;
pub const SIGN_LINES: usize = 3;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Run {
    pub genre: Genre,
    pub first: String,
    pub last: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Place {
    pub floor: usize,
    /// A place without runs is a reading room.
    pub runs: Vec<Run>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RunLabel {
    pub genre: Genre,
    pub range: Option<String>,
}

impl RunLabel {
    fn text(&self, short: bool) -> String {
        let name = if short {
            short_label(self.genre)
        } else {
            self.genre.label()
        };
        match &self.range {
            Some(range) => format!("{name} {range}"),
            None => name.to_owned(),
        }
    }
}

pub fn short_label(genre: Genre) -> &'static str {
    match genre {
        Genre::MysteryThriller => ryn_text::text!("library3d-short-mystery-thriller"),
        Genre::MythLegend => ryn_text::text!("library3d-short-myth-legend"),
        Genre::Comics => ryn_text::text!("library3d-short-comics"),
        Genre::BiographyMemoir => ryn_text::text!("library3d-short-biography-memoir"),
        Genre::ScienceTechnology => ryn_text::text!("library3d-short-science-technology"),
        Genre::PhilosophyReligion => ryn_text::text!("library3d-short-philosophy-religion"),
        Genre::SocietyPolitics => ryn_text::text!("library3d-short-society-politics"),
        Genre::BusinessMoney => ryn_text::text!("library3d-short-business-money"),
        Genre::ArtsCulture => ryn_text::text!("library3d-short-arts-culture"),
        Genre::TravelPlaces => ryn_text::text!("library3d-short-travel-places"),
        Genre::HomeFoodHobbies => ryn_text::text!("library3d-short-home-food-hobbies"),
        Genre::ReferenceLearning => ryn_text::text!("library3d-short-reference-learning"),
        other => other.label(),
    }
}

fn initial(name: &str, two: bool) -> String {
    let mut letters = fold(name)
        .chars()
        .filter(|c| c.is_alphanumeric())
        .collect::<Vec<_>>()
        .into_iter();
    let mut out: String = letters
        .next()
        .map(|c| c.to_uppercase().collect())
        .unwrap_or_default();
    if two && let Some(c) = letters.next() {
        out.push(c);
    }
    out
}

pub fn run_labels(places: &[Place]) -> Vec<Vec<RunLabel>> {
    let spans = |genre: Genre| {
        places
            .iter()
            .filter(|p| p.runs.iter().any(|r| r.genre == genre))
            .count()
    };
    places
        .iter()
        .enumerate()
        .map(|(k, place)| {
            let prev = k.checked_sub(1).and_then(|i| places[i].runs.last());
            let next = places.get(k + 1).and_then(|p| p.runs.first());
            place
                .runs
                .iter()
                .map(|run| {
                    if spans(run.genre) < 2 {
                        return RunLabel {
                            genre: run.genre,
                            range: None,
                        };
                    }
                    let two_first = prev.is_some_and(|p| {
                        p.genre == run.genre
                            && initial(&p.last, false) == initial(&run.first, false)
                    });
                    let two_last = next.is_some_and(|n| {
                        n.genre == run.genre
                            && initial(&n.first, false) == initial(&run.last, false)
                    });
                    RunLabel {
                        genre: run.genre,
                        range: Some(format!(
                            "{}–{}",
                            initial(&run.first, two_first),
                            initial(&run.last, two_last)
                        )),
                    }
                })
                .collect()
        })
        .collect()
}

fn pack(parts: &[String], max_lines: usize) -> Option<Vec<String>> {
    let mut lines: Vec<String> = Vec::new();
    for part in parts {
        match lines.last_mut() {
            Some(line) if line.chars().count() + 3 + part.chars().count() <= LINE_CHARS => {
                line.push_str(" · ");
                line.push_str(part);
            }
            _ => lines.push(part.clone()),
        }
    }
    (lines.len() <= max_lines).then_some(lines)
}

pub fn sign_lines(labels: &[RunLabel]) -> Vec<String> {
    let (Some(first), Some(last)) = (labels.first(), labels.last()) else {
        return vec![ryn_text::text!("library3d-sign-reading-room").to_owned()];
    };
    for short in [false, true] {
        let parts: Vec<String> = labels.iter().map(|l| l.text(short)).collect();
        if let Some(lines) = pack(&parts, SIGN_LINES) {
            return lines;
        }
    }
    vec![first.text(false), format!("→ {}", last.text(false))]
}

pub fn genres_text(genres: &[Genre]) -> String {
    let fits = |s: &String| s.chars().count() <= LINE_CHARS;
    let join = |names: Vec<&str>| names.join(" · ");
    let full = join(genres.iter().map(|g| g.label()).collect());
    if fits(&full) || genres.len() < 2 {
        return full;
    }
    let short = join(genres.iter().map(|g| short_label(*g)).collect());
    if fits(&short) {
        return short;
    }
    let (a, b) = (genres[0], genres[genres.len() - 1]);
    let candidates = [
        format!("{} → {}", a.label(), b.label()),
        format!("{} → {}", a.label(), short_label(b)),
    ];
    candidates
        .into_iter()
        .find(fits)
        .unwrap_or_else(|| format!("{} → {}", short_label(a), short_label(b)))
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DirectoryLine {
    pub rooms: String,
    pub text: String,
    pub range: Option<String>,
    pub target: usize,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FloorDirectory {
    pub floor: usize,
    pub name: String,
    pub rooms: String,
    pub subtitle: String,
    pub entrance_lines: Vec<DirectoryLine>,
    pub room_lines: Vec<DirectoryLine>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Directory {
    pub subtitle: String,
    pub floors: Vec<FloorDirectory>,
}

pub fn floor_name(floor: usize) -> String {
    ryn_text::text!("library3d-floor", floor = floor)
}

pub fn count_text(n: usize) -> String {
    let digits = n.to_string();
    let mut out = String::new();
    for (i, c) in digits.chars().enumerate() {
        if i > 0 && (digits.len() - i).is_multiple_of(3) {
            out.push(',');
        }
        out.push(c);
    }
    out
}

pub fn reading_line(n: usize) -> &'static str {
    if n == 1 {
        ryn_text::text!("library3d-directory-reading-room")
    } else {
        ryn_text::text!("library3d-directory-reading-rooms")
    }
}

pub fn is_reading_line(text: &str) -> bool {
    text == reading_line(1) || text == reading_line(2)
}

fn room_span(first: usize, last: usize) -> String {
    if first == last {
        format!("{}", first + 1)
    } else {
        format!("{}–{}", first + 1, last + 1)
    }
}

pub const MERGED_ROOMS: usize = 4;
pub const SMALL_GENRE_ROOMS: usize = 2;

/// `places` are the rooms in walking order, rooms with books first. The number of a room is its
/// position plus 1.
pub fn directory(places: &[Place], book_count: usize) -> Directory {
    let labels = run_labels(places);
    let floor_count = places.iter().map(|p| p.floor + 1).max().unwrap_or(1);
    let book_text = ryn_text::text!(
        "library3d-directory-books",
        count = book_count,
        shown = count_text(book_count)
    );
    let subtitle = if floor_count > 1 {
        ryn_text::text!(
            "library3d-directory-books-floors",
            books = book_text,
            floors = floor_count
        )
    } else {
        book_text
    };
    let floors = (0..floor_count)
        .map(|floor| {
            let stocked: Vec<usize> = (0..places.len())
                .filter(|&i| places[i].floor == floor && !places[i].runs.is_empty())
                .collect();
            let reading: Vec<usize> = (0..places.len())
                .filter(|&i| places[i].floor == floor && places[i].runs.is_empty())
                .collect();
            let rooms = match (stocked.first(), stocked.last()) {
                (Some(&a), Some(&b)) if a == b => ryn_text::text!("library3d-room", number = a + 1),
                (Some(&a), Some(&b)) => ryn_text::text!("library3d-rooms", span = room_span(a, b)),
                _ => String::new(),
            };
            let reading_span = match (reading.first(), reading.last()) {
                (Some(&a), Some(&b)) => Some((room_span(a, b), a, reading.len())),
                _ => None,
            };
            let subtitle = match &reading_span {
                Some((span, _, 1)) if rooms.is_empty() => {
                    ryn_text::text!("library3d-floor-reading-room", span = span.as_str())
                }
                Some((span, _, _)) if rooms.is_empty() => {
                    ryn_text::text!("library3d-floor-reading-rooms", span = span.as_str())
                }
                Some((span, _, 1)) => ryn_text::text!(
                    "library3d-floor-rooms-reading-room",
                    rooms = rooms.as_str(),
                    span = span.as_str()
                ),
                Some((span, _, _)) => ryn_text::text!(
                    "library3d-floor-rooms-reading-rooms",
                    rooms = rooms.as_str(),
                    span = span.as_str()
                ),
                None => rooms.clone(),
            };
            let mut entrance_lines = entrance_runs(places, &stocked);
            if let Some((span, target, n)) = reading_span {
                entrance_lines.push(DirectoryLine {
                    rooms: span,
                    text: reading_line(n).to_owned(),
                    range: None,
                    target,
                });
            }
            let room_lines = stocked
                .iter()
                .map(|&i| {
                    let genres: Vec<Genre> = places[i].runs.iter().map(|r| r.genre).collect();
                    let ranges: Vec<String> =
                        labels[i].iter().filter_map(|l| l.range.clone()).collect();
                    DirectoryLine {
                        rooms: room_span(i, i),
                        text: genres_text(&genres),
                        range: (!ranges.is_empty()).then(|| ranges.join(" · ")),
                        target: i,
                    }
                })
                .collect();
            FloorDirectory {
                floor,
                name: floor_name(floor),
                rooms,
                subtitle,
                entrance_lines,
                room_lines,
            }
        })
        .collect();
    Directory { subtitle, floors }
}

fn entrance_runs(places: &[Place], stocked: &[usize]) -> Vec<DirectoryLine> {
    let mut spans: Vec<(Genre, usize, usize)> = Vec::new();
    for &i in stocked {
        for run in &places[i].runs {
            match spans.iter_mut().find(|s| s.0 == run.genre) {
                Some(span) => span.2 = i,
                None => spans.push((run.genre, i, i)),
            }
        }
    }
    struct Line {
        genres: Vec<Genre>,
        first: usize,
        last: usize,
    }
    let mut lines: Vec<Line> = Vec::new();
    for (genre, first, last) in spans {
        if let Some(line) = lines.last_mut() {
            let family = line.genres[0].family() == genre.family();
            let small = last - first < SMALL_GENRE_ROOMS;
            let adjacent = first <= line.last + 1;
            let in_last_room = first == line.last && last == line.last;
            let short_enough = last.max(line.last) - line.first < MERGED_ROOMS;
            if family && small && adjacent && (short_enough || in_last_room) {
                line.genres.push(genre);
                line.last = line.last.max(last);
                continue;
            }
        }
        lines.push(Line {
            genres: vec![genre],
            first,
            last,
        });
    }
    lines
        .into_iter()
        .map(|line| DirectoryLine {
            rooms: room_span(line.first, line.last),
            text: genres_text(&line.genres),
            range: None,
            target: line.first,
        })
        .collect()
}

#[cfg(test)]
#[path = "signs_tests.rs"]
mod tests;
