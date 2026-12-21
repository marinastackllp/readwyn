//! The view state of the 3D library: what the entry button, the top bar, the cards, the
//! search, the panel of a book, and Settings show. Each function is pure: `ryn-library3d`
//! decides the tier, the order, and the matches; these functions only word what it gives.
//! The words are messages of `locales/en/library3d.ftl`.

use std::ops::Range;

use ryn_api::{Genre, Level, Library3dBook, Library3dState, ReadingStatus};
use ryn_library3d::Tier;
use ryn_library3d::layout::{Edge, Location, PlaceKind};
use ryn_library3d::movement::Pose;
use ryn_library3d::search::{Field, Results};
use ryn_library3d::tier::{TierChange, automatic_of, chosen_larger};
use ryn_text::text;

use crate::state::{PrimaryAction, grouped};

/// The name of the entry button for a screen reader: a button, not a tab of the view.
pub fn enter_name() -> &'static str {
    text!("library3d-enter")
}

/// The tooltip of the entry button (`Library.dc.html`), with the keys `shortcut` that
/// enter the 3D library on this system.
pub fn enter_tip(shortcut: &str) -> String {
    text!("library3d-enter-tip", shortcut = shortcut)
}

/// The tooltip of the entry button while the library has no books (`Library3dOff.dc.html`).
pub fn empty_tip() -> &'static str {
    text!("library3d-empty-tip")
}

pub fn can_enter(books: u32) -> bool {
    books > 0
}

/// The tooltip of the entry button: `shortcut` are the keys that enter the 3D library.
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

/// The card of the controls (`Library3d.dc.html`).
pub fn controls_title() -> &'static str {
    text!("library3d-controls-title")
}

/// After the keys W A S D.
pub fn controls_walk() -> &'static str {
    text!("library3d-controls-walk")
}

pub fn controls_look() -> &'static str {
    text!("library3d-controls-look")
}

pub fn controls_take() -> &'static str {
    text!("library3d-controls-take")
}

/// After the key of the search.
pub fn controls_search() -> &'static str {
    text!("library3d-controls-search")
}

pub fn controls_note() -> &'static str {
    text!("library3d-controls-note")
}

/// The words before and after the key that shows the card again.
pub fn controls_again() -> (&'static str, &'static str) {
    (
        text!("library3d-controls-again-before"),
        text!("library3d-controls-again-after"),
    )
}

/// The row "Moving" of Settings › 3D library (`Settings3d.dc.html`).
pub fn settings_moving() -> &'static str {
    text!("library3d-settings-moving")
}

/// The foot of the search (`Library3dSearch.dc.html`).
pub fn search_hint() -> &'static str {
    text!("library3d-search-hint")
}

/// The foot of the panel of a book (`Library3dBook.dc.html`).
pub fn put_back_hint() -> &'static str {
    text!("library3d-put-back-hint")
}

/// The text over the first frame (`Library3dOpening.dc.html`).
pub fn opening() -> &'static str {
    text!("library3d-opening")
}

/// Why the 3D library could not open: the state "failed" (`docs/library/3d.md`, "When the
/// 3D library cannot open").
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Failure {
    /// The renderer gave an error: this computer cannot draw the scene.
    Renderer,
    /// The books of the visit did not load.
    Load,
}

/// The title of the state "failed" (`Library3dFailed.dc.html`).
pub fn failed_title() -> &'static str {
    text!("library3d-failed-title")
}

/// The text of the state "failed" under its title.
pub fn failed_text(failure: Failure) -> &'static str {
    match failure {
        Failure::Renderer => text!("library3d-failed-renderer"),
        Failure::Load => text!("library3d-failed-load"),
    }
}

/// The one button of the state "failed": it leaves the 3D library.
pub fn failed_back() -> &'static str {
    text!("library3d-back")
}

/// The longest time that "Opening your library…" waits for the baked light after the
/// first frame (`docs/library/3d.md`, "The light"): 1.5 s. The limit of an opening with
/// 10,000 books is 2 s ("Smoothness"), and a long wait on a spinner is worse than a room
/// that the user can walk in at once.
pub const OPENING_WAIT: std::time::Duration = std::time::Duration::from_millis(1500);

/// True when "Opening your library…" goes away: two frames are on the screen, and the
/// light is ready (`light_settled`: baked, from the cache, failed, or off), or the first
/// frame is [`OPENING_WAIT`] old (`since_first_frame`). After a long wait the scene shows
/// with the light without the bake, and the baked light fades in when it is ready.
pub fn opening_ends(
    frames: u64,
    light_settled: bool,
    since_first_frame: Option<std::time::Duration>,
) -> bool {
    frames >= 2 && (light_settled || since_first_frame.is_some_and(|t| t >= OPENING_WAIT))
}

/// What can change the picture of the 3D library from one frame to the next. The view asks for the
/// next frame only while one of them holds: a scene where nothing moves draws no new frame. A frame
/// is a picture of the camera and of the moved books: the renderer has no effect that changes over
/// time by itself. When none holds, the last frame stays on the screen. The time of the wait is not
/// a step of the movement: the frame that ends the wait has a step of 0 s. Each event that can
/// change the picture asks for a frame: a key, a click, a cover that came, and the first movement
/// of the mouse since the last frame (`Pointer::wake_on_move`).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Motion {
    /// "Opening your library…" shows, or the baked light fades in.
    pub opening: bool,
    /// The renderer has work for the next frames: the titles of the spines, the covers and
    /// the books that changed, a frame that did not encode, or a frame in work.
    pub renderer: bool,
    /// A glide, a fade, a take-out, a put-back, a read, a return, or the wash of the
    /// reader.
    pub animation: bool,
    /// A movement key is down.
    pub keys: bool,
    /// The camera moved in the last frame: the player still moves after its key came up,
    /// or the mouse turned the view.
    pub camera: bool,
    /// A recorded run plays.
    pub run: bool,
}

impl Motion {
    /// True if the view asks for the next frame.
    pub fn draws_next_frame(&self) -> bool {
        let Motion {
            opening,
            renderer,
            animation,
            keys,
            camera,
            run,
        } = *self;
        opening || renderer || animation || keys || camera || run
    }
}

/// The least change of the camera that counts as a movement: 0.01 mm of the eye, or
/// 0.000 01 rad of the yaw or the pitch. The springs of the player come to rest closer than
/// that, and no pixel shows it.
const CAMERA_STILL: f64 = 1e-5;

/// True if the camera moved from `before` to `after` (`Motion::camera`).
pub fn camera_moved(before: &Pose, after: &Pose) -> bool {
    before.eye.distance(after.eye) > CAMERA_STILL
        || (before.yaw - after.yaw).abs() > CAMERA_STILL
        || (before.pitch - after.pitch).abs() > CAMERA_STILL
}

/// The frames in a row that may fail before the renderer counts as failed. At 60 frames
/// per second, a renderer that fails for a sixth of a second ends the visit.
pub const FAILED_FRAMES: u32 = 10;

/// The frames that did not encode, in a row. One frame that fails does not end the visit:
/// the view skips it and draws the next frame. [`FAILED_FRAMES`] in a row give the state
/// "failed".
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct FrameErrors {
    in_a_row: u32,
}

impl FrameErrors {
    /// A frame did not encode. True if the renderer failed: the state "failed" shows.
    pub fn failed(&mut self) -> bool {
        self.in_a_row += 1;
        self.in_a_row >= FAILED_FRAMES
    }

    /// A frame encoded.
    pub fn drawn(&mut self) {
        self.in_a_row = 0;
    }

    /// True after a frame that did not encode: the view draws the next frame again.
    pub fn retries(&self) -> bool {
        self.in_a_row > 0
    }
}

pub use ryn_library3d::tier::{Visit, tier_choice, visit};

/// A card in the middle of the 3D library. One shows at a time; "Got it" closes it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Card {
    /// The card of a change of tier (`Library3dTier.dc.html`): the number of books and
    /// the message.
    Tier { count: String, message: String },
    /// The card of the controls (`Library3d.dc.html`).
    Controls,
}

/// The cards of a visit, in order: the change of tier first, then the controls if the
/// user never closed them.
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

/// The panel of a book that the user took out (`Library3dBook*.dc.html`).
#[derive(Debug, Clone, PartialEq)]
pub struct Panel {
    pub kicker: String,
    pub title: String,
    pub authors: Option<String>,
    pub rows: Vec<(&'static str, String)>,
    pub progress: Option<f32>,
    /// The place in `rows` of the row under which the progress shows: the status.
    pub progress_row: Option<usize>,
    pub primary: PrimaryAction,
}

/// What the main button of a book opens at the end of a read at a table.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ReadOpens {
    /// The book file in another app.
    OtherApp,
    /// The reader. A private reading saves nothing.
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

/// The panel of `book`, which stands in the section of `section`, at `level`: the section
/// of the book ([`Genre::path`]), the title, the authors, the series, the year, and the
/// page count. Except on a Guest Mac, the panel also shows the status. A Guest Mac shows no
/// reading values, and its main button reads privately.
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
    if reading && let Some(status) = book.status {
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

/// One match of the search (`Library3dSearch.dc.html`, `.rr`): the title, the line under
/// it (the authors, and the series if the series matched), the section, and the part to
/// highlight.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SearchRow {
    /// The position of the book in the shelf order: the slot of the scene.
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

/// The key hints of the caption of the shelf navigation (`Library3dKeyboard.dc.html`): the
/// key caps and what they do.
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

/// The name of the 3D library for a screen reader: the root of the view.
pub fn screen_name() -> &'static str {
    text!("library3d-screen")
}
/// The name of "‹ Library" for a screen reader: the way out.
pub fn back_name() -> &'static str {
    text!("library3d-back")
}

/// What a screen reader says when the 3D library opens: the tier, the books, and the keys.
pub fn entered(tier: Tier, books: usize) -> String {
    text!(
        "library3d-entered",
        tier = tier.label(),
        books = book_count(books)
    )
}

/// What a screen reader says when the 3D library opens with a card over it (the controls,
/// or a change of tier). Escape first closes the card: without these words, the first
/// Escape seems to do nothing (`docs/ui/accessibility.md`, "The robots").
pub fn entered_with_card(tier: Tier, books: usize) -> String {
    text!(
        "library3d-entered-card",
        tier = tier.label(),
        books = book_count(books)
    )
}

/// What a screen reader says when a card closes: the next Escape leaves.
pub fn card_closed() -> &'static str {
    text!("library3d-card-closed")
}

/// The description of the entry button for a screen reader: "Enter the library" opens the
/// 3D library, and the name alone read as a step that the user already took.
pub fn enter_description() -> &'static str {
    text!("library3d-enter-description")
}

/// The caption of the shelf navigation: the place in muted text, then the title, then
/// ", by" and the authors (`Library3dKeyboard.dc.html`, `.where`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PlaceLine {
    pub place: String,
    pub title: String,
    pub by: Option<String>,
}

/// The parts of the place line, in this order: the room or the run with its number ("Room
/// 3", "Run 4"; only the gallery library and the grand hall have them); the section (the
/// genre in the gallery library and the grand hall, the genre family in the nook and the
/// home library); the bay with its letter in its place from the left ("bay C", or "upper
/// bay C" for a column of the upper tier of the home library; not in the nook, which has
/// one bay); the shelf, counted from the top of the bay ("shelf 3"); and the book on its
/// shelf, counted from the left ("book 12 of 40").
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

/// The caption of the book at `loc`: "Room 3 · Fiction · bay C · shelf 3 · book 12 of 40",
/// "The Letter’s Garden", ", by Ulrich Kestrel".
pub fn place_line(loc: &Location, book: &Library3dBook) -> PlaceLine {
    PlaceLine {
        place: place_parts(loc).join(" · "),
        title: book.title.clone(),
        by: (!book.authors.is_empty())
            .then(|| text!("library3d-by", authors = ryn_text::join_list(&book.authors))),
    }
}

/// The words that a screen reader speaks for the book at `loc`: the note of an edge, the
/// place with commas, and the title and the authors.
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

/// The note of an edge that a move met, said before the place. `None` for a move that
/// went on: the place names the new bay or room.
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

/// What a screen reader says at the end of a glide to a place (a sign or a line of a
/// directory): "Room 3: Science fiction, Fantasy".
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

/// The slowest and the fastest "Look speed" (Settings › 3D library), in radians per point:
/// 0.0007 and 0.0069. The slider runs on a log scale between them ([`look_speed_share`]),
/// and the default 0.0022 (`ryn_api::DEFAULT_LOOK_SPEED`) sits at the middle.
pub const LOOK_SPEED_MIN: f64 = 0.0007;
pub const LOOK_SPEED_MAX: f64 = 0.0069;

/// The place of the knob of "Look speed" for `speed`: 0 to 1, on a log scale, so that the
/// default sits near the middle.
pub fn look_speed_share(speed: f64) -> f32 {
    let (lo, hi) = (LOOK_SPEED_MIN.ln(), LOOK_SPEED_MAX.ln());
    ((speed.clamp(LOOK_SPEED_MIN, LOOK_SPEED_MAX).ln() - lo) / (hi - lo)) as f32
}

pub fn look_speed_at(share: f32) -> f64 {
    let (lo, hi) = (LOOK_SPEED_MIN.ln(), LOOK_SPEED_MAX.ln());
    (lo + (hi - lo) * f64::from(share.clamp(0.0, 1.0))).exp()
}

/// The label of the menu button of a library in Settings › 3D library: the chosen tier, or
/// "Automatic · `<automatic tier>`". A chosen tier that the library outgrew shows as
/// Automatic ([`chosen_larger`]).
pub fn tier_button(stored: &Library3dState, books: usize) -> String {
    let automatic = automatic_of(books, stored);
    match chosen_larger(stored, automatic) {
        Some(tier) => tier.label().to_owned(),
        None => text!("library3d-tier-automatic", tier = automatic.label()),
    }
}

/// The line under a library in the group "Space" of Settings › 3D library: its books. If
/// the user chose a tier larger than the automatic tier, the line also names the automatic
/// tier (`library3d-tier-line`).
pub fn tier_line(stored: &Library3dState, books: usize) -> String {
    let count = book_count(books);
    let automatic = automatic_of(books, stored);
    match chosen_larger(stored, automatic) {
        Some(_) => text!("library3d-tier-line", books = count, tier = automatic.id()),
        None => count,
    }
}

/// The menu of a library in the group "Space" of Settings › 3D library:
/// "Automatic · `<automatic tier>`" and each larger tier.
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
