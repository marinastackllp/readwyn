use std::ops::Range;

use ryn_api::{Genre, Level, Library3dBook, Library3dState, ReadingStatus};
use ryn_library3d::Tier;
use ryn_library3d::layout::{Edge, Location, PlaceKind};
use ryn_library3d::movement::Pose;
use ryn_library3d::search::{Field, Results};
use ryn_library3d::tier::{TierChange, automatic_of, chosen_larger};
use ryn_text::text;

use crate::state::{PrimaryAction, grouped};

pub fn enter_name() -> &'static str {
    text!("library3d-enter")
}

pub fn enter_tip(shortcut: &str) -> String {
    text!("library3d-enter-tip", shortcut = shortcut)
}

pub fn empty_tip() -> &'static str {
    text!("library3d-empty-tip")
}

pub fn can_enter(books: u32) -> bool {
    books > 0
}

pub fn entry_tip(books: u32, shortcut: &str) -> String {
    if can_enter(books) {
        enter_tip(shortcut)
    } else {
        empty_tip().to_owned()
    }
}

pub fn book_count(books: usize) -> String {
    text!(
        "library3d-books",
        count = books,
        shown = grouped(books as u64)
    )
}

pub fn controls_title() -> &'static str {
    text!("library3d-controls-title")
}

pub fn controls_walk() -> &'static str {
    text!("library3d-controls-walk")
}

pub fn controls_look() -> &'static str {
    text!("library3d-controls-look")
}

pub fn controls_take() -> &'static str {
    text!("library3d-controls-take")
}

pub fn controls_search() -> &'static str {
    text!("library3d-controls-search")
}

pub fn controls_note() -> &'static str {
    text!("library3d-controls-note")
}

pub fn controls_again() -> (&'static str, &'static str) {
    (
        text!("library3d-controls-again-before"),
        text!("library3d-controls-again-after"),
    )
}

pub fn settings_moving() -> &'static str {
    text!("library3d-settings-moving")
}

pub fn search_hint() -> &'static str {
    text!("library3d-search-hint")
}

pub fn put_back_hint() -> &'static str {
    text!("library3d-put-back-hint")
}

pub fn opening() -> &'static str {
    text!("library3d-opening")
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Failure {
    Renderer,
    Load,
}

pub fn failed_title() -> &'static str {
    text!("library3d-failed-title")
}

pub fn failed_text(failure: Failure) -> &'static str {
    match failure {
        Failure::Renderer => text!("library3d-failed-renderer"),
        Failure::Load => text!("library3d-failed-load"),
    }
}

pub fn failed_back() -> &'static str {
    text!("library3d-back")
}

/// The limit of an opening with 10,000 books is 2 s, and a long wait on a spinner is worse than a
/// room without the baked light.
pub const OPENING_WAIT: std::time::Duration = std::time::Duration::from_millis(1500);

pub fn opening_ends(
    frames: u64,
    light_settled: bool,
    since_first_frame: Option<std::time::Duration>,
) -> bool {
    frames >= 2 && (light_settled || since_first_frame.is_some_and(|t| t >= OPENING_WAIT))
}

/// The view asks for the next frame only while one of these holds. Each other event that can change
/// the picture (a key, a click, a cover that came) asks for a frame itself.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Motion {
    pub opening: bool,
    pub renderer: bool,
    pub animation: bool,
    pub keys: bool,
    pub stance: bool,
    pub camera: bool,
    pub run: bool,
}

impl Motion {
    pub fn draws_next_frame(&self) -> bool {
        let Motion {
            opening,
            renderer,
            animation,
            keys,
            stance,
            camera,
            run,
        } = *self;
        opening || renderer || animation || keys || stance || camera || run
    }
}

/// 0.01 mm of the eye, or 0.000 01 rad of the yaw or the pitch: the springs of the player come to
/// rest closer than that, and no pixel shows it.
const CAMERA_STILL: f64 = 1e-5;

pub fn camera_moved(before: &Pose, after: &Pose) -> bool {
    before.eye.distance(after.eye) > CAMERA_STILL
        || (before.yaw - after.yaw).abs() > CAMERA_STILL
        || (before.pitch - after.pitch).abs() > CAMERA_STILL
}

pub const FAILED_FRAMES: u32 = 10;

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct FrameErrors {
    in_a_row: u32,
}

impl FrameErrors {
    pub fn failed(&mut self) -> bool {
        self.in_a_row += 1;
        self.in_a_row >= FAILED_FRAMES
    }

    pub fn drawn(&mut self) {
        self.in_a_row = 0;
    }

    pub fn retries(&self) -> bool {
        self.in_a_row > 0
    }
}

pub use ryn_library3d::tier::{Visit, tier_choice, visit};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Card {
    Tier { count: String, message: String },
    Controls,
}

pub fn cards(controls_shown: bool, change: Option<TierChange>, books: usize) -> Vec<Card> {
    let mut cards = Vec::new();
    if let Some(change) = change {
        cards.push(Card::Tier {
            count: book_count(books),
            message: change.message(),
        });
    }
    if !controls_shown {
        cards.push(Card::Controls);
    }
    cards
}

#[derive(Debug, Clone, PartialEq)]
pub struct Panel {
    pub kicker: String,
    pub title: String,
    pub authors: Option<String>,
    pub rows: Vec<(&'static str, String)>,
    pub progress: Option<f32>,
    pub progress_row: Option<usize>,
    pub primary: PrimaryAction,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ReadOpens {
    OtherApp,
    Reader { private: bool },
}

pub fn read_opens(action: PrimaryAction) -> ReadOpens {
    match action {
        PrimaryAction::Open => ReadOpens::OtherApp,
        PrimaryAction::ReadPrivately => ReadOpens::Reader { private: true },
        PrimaryAction::Read | PrimaryAction::ContinueReading | PrimaryAction::ReadAgain => {
            ReadOpens::Reader { private: false }
        }
    }
}

fn series_line(name: &str, index: f64) -> String {
    if index.fract() == 0.0 {
        format!("{name} · {}", index as i64)
    } else {
        format!("{name} · {index}")
    }
}

fn status_line(status: ReadingStatus, percent: Option<f32>) -> String {
    match (status, percent) {
        (ReadingStatus::CurrentlyReading | ReadingStatus::DidNotFinish, Some(p)) if p > 0.0 => {
            format!(
                "{} · {}",
                status.label(),
                ryn_text::percent(p.round() as i64)
            )
        }
        _ => status.label().to_owned(),
    }
}

pub fn panel(book: &Library3dBook, section: Genre, level: Level) -> Panel {
    let mut rows = Vec::new();
    if let Some(series) = &book.series {
        rows.push((
            text!("library3d-row-series"),
            series_line(&series.name, series.index),
        ));
    }
    if let Some(year) = book.year {
        rows.push((text!("library3d-row-year"), year.to_string()));
    }
    if let Some(pages) = book.pages {
        rows.push((text!("library3d-row-pages"), grouped(u64::from(pages))));
    }
    let reading = level.can_save();
    let mut progress = None;
    let mut progress_row = None;
    if let Some(status) = book.status {
        progress_row = Some(rows.len());
        rows.push((
            text!("library3d-row-status"),
            status_line(status, book.percent_read),
        ));
        if status == ReadingStatus::CurrentlyReading {
            progress = book.percent_read.map(|p| (p / 100.0).clamp(0.0, 1.0));
        }
    }
    let authors = (!book.authors.is_empty()).then(|| ryn_text::join_list(&book.authors));
    Panel {
        kicker: section.path(),
        title: book.title.clone(),
        authors,
        rows,
        progress,
        progress_row,
        primary: PrimaryAction::of(
            book.readable,
            reading,
            if reading { book.percent_read } else { None },
        ),
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Line {
    Title,
    Sub,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SearchRow {
    pub slot: usize,
    pub title: String,
    pub sub: String,
    pub section: String,
    pub highlight: Option<(Line, Range<usize>)>,
}

pub fn search_rows(results: &Results, books: &[Library3dBook]) -> Vec<SearchRow> {
    results
        .matches
        .iter()
        .map(|m| {
            let book = &books[m.book];
            let mut sub = String::new();
            let mut highlight = None;
            for (i, author) in book.authors.iter().enumerate() {
                if i > 0 {
                    sub.push_str(ryn_text::list_separator());
                }
                if m.field == Field::Author(i) {
                    let at = sub.len();
                    highlight = Some((Line::Sub, at + m.range.start..at + m.range.end));
                }
                sub.push_str(author);
            }
            match m.field {
                Field::Title => highlight = Some((Line::Title, m.range.clone())),
                Field::Series => {
                    if let Some(series) = &book.series {
                        if !sub.is_empty() {
                            sub.push_str(" · ");
                        }
                        let at = sub.len();
                        highlight = Some((Line::Sub, at + m.range.start..at + m.range.end));
                        sub.push_str(&series.name);
                        let n = series.index;
                        if n.fract() == 0.0 {
                            sub.push_str(&format!(", {}", n as i64));
                        } else {
                            sub.push_str(&format!(", {n}"));
                        }
                    }
                }
                Field::Author(_) => {}
            }
            SearchRow {
                slot: m.position,
                title: book.title.clone(),
                sub,
                section: m.genre.path(),
                highlight,
            }
        })
        .collect()
}

pub fn matches_text(results: &Results) -> String {
    book_count(results.total)
}

pub fn walk_keys() -> [(Vec<&'static str>, &'static str); 5] {
    [
        (vec!["←", "→"], text!("library3d-walk-book")),
        (vec!["↑", "↓"], text!("library3d-walk-shelf")),
        (
            vec![text!("library3d-key-return")],
            text!("library3d-walk-take-out"),
        ),
        (vec!["L"], text!("library3d-walk-where")),
        (
            vec![text!("library3d-key-esc")],
            text!("library3d-walk-library"),
        ),
    ]
}

pub fn screen_name() -> &'static str {
    text!("library3d-screen")
}
pub fn back_name() -> &'static str {
    text!("library3d-back")
}

pub fn entered(tier: Tier, books: usize) -> String {
    text!(
        "library3d-entered",
        tier = tier.label(),
        books = book_count(books)
    )
}

pub fn entered_with_card(tier: Tier, books: usize) -> String {
    text!(
        "library3d-entered-card",
        tier = tier.label(),
        books = book_count(books)
    )
}

pub fn entered_with_question(tier: Tier, books: usize) -> String {
    text!(
        "library3d-entered-question",
        tier = tier.label(),
        books = book_count(books),
        question = text!("library3d-materials-ask"),
        answer = ryn_text::quoted(text!("library3d-materials-not-now"))
    )
}

pub fn card_closed(next: Option<&Card>, book_out: bool) -> &'static str {
    if next.is_some() {
        text!("library3d-card-closed-next")
    } else if book_out {
        text!("library3d-card-closed-book")
    } else {
        text!("library3d-card-closed")
    }
}

pub fn enter_description() -> &'static str {
    text!("library3d-enter-description")
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PlaceLine {
    pub place: String,
    pub title: String,
    pub by: Option<String>,
}

fn place_parts(loc: &Location) -> Vec<String> {
    let mut parts = Vec::new();
    match loc.place {
        Some((PlaceKind::Run, n)) => parts.push(text!("library3d-place-run", number = n)),
        Some((PlaceKind::Room | PlaceKind::ReadingRoom, n)) => {
            parts.push(text!("library3d-place-room", number = n))
        }
        None => {}
    }
    parts.push(if loc.families {
        loc.section.family().label().to_owned()
    } else {
        loc.section.label().to_owned()
    });
    if let Some(bay) = loc.bay {
        let letter = char::from(b'A' + (bay.index % 26) as u8).to_string();
        parts.push(if bay.upper {
            text!("library3d-place-upper-bay", letter = letter)
        } else {
            text!("library3d-place-bay", letter = letter)
        });
    }
    parts.push(text!("library3d-place-shelf", number = loc.shelf));
    parts.push(text!(
        "library3d-place-book",
        number = loc.book,
        of = loc.of
    ));
    parts
}

pub fn place_line(loc: &Location, book: &Library3dBook) -> PlaceLine {
    PlaceLine {
        place: place_parts(loc).join(" · "),
        title: book.title.clone(),
        by: (!book.authors.is_empty())
            .then(|| text!("library3d-by", authors = ryn_text::join_list(&book.authors))),
    }
}

pub fn spoken_place(loc: &Location, book: &Library3dBook, note: Option<&str>) -> String {
    let place = ryn_text::join_list(place_parts(loc));
    let mut text = if book.authors.is_empty() {
        text!(
            "library3d-spoken-place",
            place = place,
            title = book.title.as_str()
        )
    } else {
        text!(
            "library3d-spoken-place-by",
            place = place,
            title = book.title.as_str(),
            authors = ryn_text::join_list(&book.authors)
        )
    };
    if let Some(note) = note {
        text = ryn_text::join_sentences([note, text.as_str()]);
    }
    text
}

pub fn edge_note(edge: Edge, loc: &Location) -> Option<&'static str> {
    let run = matches!(loc.place, Some((PlaceKind::Run, _)));
    match edge {
        Edge::Crossed | Edge::Door => None,
        Edge::Top => Some(text!("library3d-edge-top")),
        Edge::Bottom => Some(text!("library3d-edge-bottom")),
        Edge::RowEnd => Some(match loc.place {
            None => text!("library3d-edge-shelf-end"),
            Some(_) if run => text!("library3d-edge-run-end"),
            Some(_) => text!("library3d-edge-room-end"),
        }),
        Edge::FirstPlace => Some(if run {
            text!("library3d-edge-first-run")
        } else {
            text!("library3d-edge-first-room")
        }),
        Edge::LastPlace => Some(if run {
            text!("library3d-edge-last-run")
        } else {
            text!("library3d-edge-last-room")
        }),
        Edge::OneRoom => Some(text!("library3d-edge-one-room")),
    }
}

pub fn place_arrival(kind: PlaceKind, number: usize, genres: &[Genre]) -> String {
    let name = match kind {
        PlaceKind::Run => text!("library3d-place-run", number = number),
        PlaceKind::Room | PlaceKind::ReadingRoom => {
            text!("library3d-place-room", number = number)
        }
    };
    if genres.is_empty() {
        return text!("library3d-arrival-reading-room", place = name);
    }
    let genres: Vec<&str> = genres.iter().map(|g| g.label()).collect();
    text!(
        "library3d-arrival",
        place = name,
        genres = ryn_text::join_list(&genres)
    )
}

/// In radians per point. The default (`ryn_api::DEFAULT_LOOK_SPEED`) sits at the middle of their
/// log scale.
pub const LOOK_SPEED_MIN: f64 = 0.0007;
pub const LOOK_SPEED_MAX: f64 = 0.0069;

pub fn look_speed_share(speed: f64) -> f32 {
    let (lo, hi) = (LOOK_SPEED_MIN.ln(), LOOK_SPEED_MAX.ln());
    ((speed.clamp(LOOK_SPEED_MIN, LOOK_SPEED_MAX).ln() - lo) / (hi - lo)) as f32
}

pub fn look_speed_at(share: f32) -> f64 {
    let (lo, hi) = (LOOK_SPEED_MIN.ln(), LOOK_SPEED_MAX.ln());
    (lo + (hi - lo) * f64::from(share.clamp(0.0, 1.0))).exp()
}

pub fn tier_button(stored: &Library3dState, books: usize) -> String {
    let automatic = automatic_of(books, stored);
    match chosen_larger(stored, automatic) {
        Some(tier) => tier.label().to_owned(),
        None => text!("library3d-tier-automatic", tier = automatic.label()),
    }
}

pub fn tier_line(stored: &Library3dState, books: usize) -> String {
    let count = book_count(books);
    let automatic = automatic_of(books, stored);
    match chosen_larger(stored, automatic) {
        Some(_) => text!("library3d-tier-line", books = count, tier = automatic.id()),
        None => count,
    }
}

pub fn tier_menu(stored: &Library3dState, books: usize) -> Vec<(Option<Tier>, String)> {
    let automatic = automatic_of(books, stored);
    let mut items = vec![(
        None,
        text!("library3d-tier-automatic", tier = automatic.label()),
    )];
    for tier in ryn_library3d::tier::tier_choices(automatic).filter(|t| *t > automatic) {
        items.push((Some(tier), tier.label().to_owned()));
    }
    items
}

#[cfg(test)]
#[path = "state_tests.rs"]
mod tests;
