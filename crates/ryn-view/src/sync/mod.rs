//! The view state of the Sync screen and of the review sheet (`Sync.dc.html`,
//! `SyncReview.dc.html`, `SyncReviewTo.dc.html`, `SyncDone.dc.html`,
//! `SyncNoDevice.dc.html`, `SyncAccess.dc.html`, `SyncDeviceOnly.dc.html`): pure
//! functions that turn the backend's sync types into the text of the screen.

pub mod actions;
pub mod service_review;
pub mod state;

pub use service_review::{
    GoodreadsImportRequest, GoodreadsPreviewReply, GoodreadsPreviewRequest, ServiceChangeRow,
    ServicePreviewReply, ServicePreviewRequest, ServiceReview, ServiceSyncRequest, ServiceTab,
};

pub use state::{
    AppliedSummary, ApplySyncRequest, ConnectFinished, DeviceOption, DeviceOptionsApplied,
    DeviceOptionsRequest, DeviceRename, DevicesApplied, EjectRequest, EreadersChanged,
    EreadersReloaded, ServiceRequest, ServiceSynced, SyncApplied, SyncLoadRequest, SyncLoaded,
    SyncPreviewReply, SyncPreviewRequest, SyncState,
};

use std::path::PathBuf;

use ryn_api::{
    ChangeCount, ChangeKind, DeviceBookInfo, DeviceFeature, DeviceFileFormat, DeviceInfo,
    DeviceOptions, HighlightColor, KnownDevice, LeftOutKind, LibraryId, RegisteredDevice,
    ServiceInfo, SyncCounts, SyncDirection, SyncItem, SyncPreview, SyncRecord, SyncRow, Timestamp,
};

use crate::format::short_date_on_clock;
use crate::state::{ago, day_month_year, percent, short_date};

/// The last sync that applied in this session. A sync is between a device and a library:
/// the direction cards show it only in its own library
/// ([`crate::state::ViewState::applied_sync`]).
#[derive(Debug, Clone, PartialEq)]
pub struct AppliedSync {
    pub library: LibraryId,
    pub device: PathBuf,
    pub direction: SyncDirection,
    pub changes: usize,
    pub unticked: usize,
    pub at: Timestamp,
    /// The books whose progress the apply brought forward from the device: Readwyn →
    /// Device no longer moves them back.
    pub forward: Vec<String>,
}

pub fn direction_title(direction: SyncDirection) -> &'static str {
    match direction {
        SyncDirection::FromDevice => ryn_text::text!("sync-rules-device-app"),
        SyncDirection::ToDevice => ryn_text::text!("sync-rules-app-device"),
    }
}

/// The names of the two directions: "Device → Readwyn" and "Readwyn → Device".
fn direction_titles() -> [&'static str; 2] {
    [
        direction_title(SyncDirection::FromDevice),
        direction_title(SyncDirection::ToDevice),
    ]
}

/// `text` with the name of each direction in it joined
/// ([`ryn_api::text_units::joined_in`]): a line never breaks inside the name of a direction
/// ("Device → Readwyn", "Readwyn → Device") that a sentence names, in each language. The
/// no-break spaces beside "→" hold only the characters beside them: on 2026-12-16 Japanese
/// broke "デバイ" / "ス → Readwyn", and Traditional Chinese "「裝" / "置 → Readwyn」". The
/// rest of the sentence keeps its places of a break. Each translation names a direction in
/// the words of `sync-rules-device-app` and `sync-rules-app-device`, and a new message that
/// names a direction goes through this helper. English keeps plain spaces beside "→", so the
/// helper changes no English text. The tests `each_direction_in_a_sentence_stays_whole` of
/// `crates/ryn-view/tests/texts_in_japanese_w.rs` and `texts_in_traditional_chinese_w.rs`
/// check each such message.
pub fn directions_whole(text: &str) -> String {
    direction_titles()
        .into_iter()
        .fold(text.to_owned(), |text, name| {
            ryn_api::text_units::joined_in(&text, name)
        })
}

/// [`directions_whole`] of a message without arguments, for the UI that keeps it as
/// `&'static str` ([`DeviceOptionRow::hint`]).
pub fn directions_whole_message(text: &'static str) -> &'static str {
    ryn_api::text_units::joined_in_message(text, &direction_titles())
}

pub fn other(direction: SyncDirection) -> SyncDirection {
    match direction {
        SyncDirection::FromDevice => SyncDirection::ToDevice,
        SyncDirection::ToDevice => SyncDirection::FromDevice,
    }
}

/// The maker of the device ("Kobo", "Kindle"), or `sync-device` ("device") for a Kobo
/// without a model name ([`named_maker`]).
pub fn maker_of(device: &DeviceInfo) -> String {
    named_maker(device).unwrap_or_else(|| ryn_text::text!("sync-device").to_owned())
}

/// The maker of the device as a name ("Kobo", "Kindle"), or `None` for a Kobo without a
/// model name. A text that says "this { $maker }" then takes its own message for "this
/// device" (`sync-not-available-device`): each language writes "this device" in its own
/// form. With the word `sync-device` in the place of a name, Traditional Chinese wrote
/// "這台 裝置", with the space that it writes before a Latin name.
pub fn named_maker(device: &DeviceInfo) -> Option<String> {
    match device.kind {
        ryn_api::DeviceKind::Kindle => Some(ryn_text::text!("sync-rules-kindle").to_owned()),
        ryn_api::DeviceKind::AndroidTolino => Some(ryn_text::text!("sync-rules-tolino").to_owned()),
        ryn_api::DeviceKind::Kobo => device
            .model
            .as_deref()
            .and_then(|m| m.split_whitespace().next())
            .map(str::to_owned),
    }
}

pub fn unavailable_rows(device: &DeviceInfo) -> Vec<(&'static str, String)> {
    device
        .unavailable
        .iter()
        .map(|u| (u.feature.label(), u.reason.clone()))
        .collect()
}

/// The message of an MTP device that Readwyn cannot read now (`SyncMtpBusy.dc.html`,
/// `SyncMtpHeld.dc.html`): the title, and the message of the backend with the steps. `None`
/// for a device that Readwyn can read.
pub fn blocked_message(device: &DeviceInfo) -> Option<(String, String)> {
    let blocked = device.blocked.as_ref()?;
    let maker = maker_of(device);
    let title = match blocked.reason {
        ryn_api::DeviceBlockReason::Busy => ryn_text::text!("sync-blocked-busy", maker = maker),
        ryn_api::DeviceBlockReason::HeldByAnotherProgram => {
            ryn_text::text!("sync-blocked-held", maker = maker)
        }
        ryn_api::DeviceBlockReason::NoPermission => {
            ryn_text::text!("sync-blocked-no-permission", maker = maker)
        }
    };
    Some((title, blocked.message.clone()))
}

/// The line of the device card of the sidebar for an MTP device that Readwyn cannot read
/// now: "Connected · busy".
pub fn blocked_card_line(blocked: &ryn_api::DeviceBlocked) -> String {
    match blocked.reason {
        ryn_api::DeviceBlockReason::Busy => ryn_text::text!("sync-rules-connected-busy"),
        ryn_api::DeviceBlockReason::HeldByAnotherProgram => {
            ryn_text::text!("sync-rules-connected-in-use")
        }
        ryn_api::DeviceBlockReason::NoPermission => {
            ryn_text::text!("sync-rules-connected-no-permission")
        }
    }
    .to_owned()
}
pub fn unavailable_title(device: &DeviceInfo) -> String {
    match named_maker(device) {
        Some(maker) => ryn_text::text!("sync-not-available", maker = maker),
        None => ryn_text::text!("sync-not-available-device").to_owned(),
    }
}

/// The note of the access to a device in the App Sandbox (`ImportSandbox.dc.html`): macOS
/// asks the user to pick the device once.
pub fn pick_once_text(device: &DeviceInfo) -> String {
    match named_maker(device) {
        Some(maker) => ryn_text::text!("sync-screen-pick-once", maker = maker),
        None => ryn_text::text!("sync-screen-pick-once-device").to_owned(),
    }
}

pub fn changes_text(n: u32) -> String {
    ryn_text::text!("sync-changes", count = n)
}

/// The books of a count of changes: "in 1 book", "in 17 books" (`direction_count`).
pub fn in_books_text(n: u32) -> String {
    ryn_text::text!("sync-in-books", count = n)
}

/// The count of a direction card, "245 changes in 17 books", and the place of the changes
/// in it, which the card shows in bold. The count is one message: the words put the space
/// between the changes and the books, or none ("8件の変更（3冊の本）").
pub fn direction_count(changes: u32, books: u32) -> (String, std::ops::Range<usize>) {
    let changes = changes_text(changes);
    let line = ryn_text::text!(
        "sync-direction-count",
        changes = changes.as_str(),
        books = in_books_text(books)
    );
    let bold = line
        .find(&changes)
        .map_or(0..0, |at| at..at + changes.len());
    (line, bold)
}

/// The books that a known device synced with the libraries: "31 books synced". The count is
/// not the count of the books on the device, which "1 book" alone seems to say
/// (`SettingsDevices.dc.html`, `SyncNoDevice.dc.html`).
pub fn books_synced(n: u32) -> String {
    ryn_text::text!("sync-books-synced", count = n)
}

/// The second line of "Sync" in the menu of the device card (`LibraryDeviceMenu.dc.html`):
/// "Choose what to sync · 13 changes", with the changes of both directions, or "· up to
/// date". Before the counts come, the line is "Choose what to sync". The dot stays on the
/// line of the word before it (`ryn_api::text_units::dots_after_words`).
pub fn device_menu_sync_line(counts: Option<SyncCounts>) -> String {
    match counts.map(|c| c.total()) {
        Some(0) => {
            ryn_api::text_units::dots_after_words(ryn_text::text!("sync-menu-sync-up-to-date"))
        }
        Some(n) => ryn_api::text_units::dots_after_words(&ryn_text::text!(
            "sync-menu-sync-changes",
            changes = changes_text(n)
        )),
        None => ryn_text::text!("sync-screen-choose-what-to-sync").to_owned(),
    }
}

/// True if the toast of a send offers "Eject device" (`BookSentEject.dc.html`): the send
/// copied a book and skipped none, and the device adds the book only after an eject.
pub fn send_offers_eject(report: &ryn_api::SendReport) -> bool {
    report.skipped.is_empty() && !report.copied.is_empty()
}

/// What a direction card shows (`.dir`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DirectionCard {
    pub direction: SyncDirection,
    pub title: &'static str,
    pub text: String,
    /// The changes of the direction. `None` while the app counts them.
    pub count: Option<ChangeCount>,
    /// Up to date: the direction applied last in this session, or it has nothing to
    /// change (`.dir.done`).
    pub done: bool,
    /// The direction to run next: the other one after an apply, with changes. Its card
    /// has an `accent` edge and the primary button.
    pub next: bool,
    /// The direction carries nothing to this device: its text says why, its count is "No
    /// changes", and its button is off (`SyncKoboUnknownDatabase.dc.html`).
    pub carries_nothing: bool,
    /// No book is on both sides and nothing changes: the card says so, and is neither up to
    /// date nor next (`SyncNoneShared.dc.html`).
    pub none_shared: bool,
    pub button: String,
    /// False while the card cannot open a review: Readwyn → Device while the device still
    /// adds the books that it got.
    pub enabled: bool,
}

/// What the direction cards need to know of the device and of the library.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CardFacts<'a> {
    /// The maker of the device ("Kobo", "Kindle"), as [`maker_of`] gives it.
    pub maker: &'a str,
    /// False for a device without a model name ([`named_maker`]): `maker` is then
    /// `sync-device`, and a text that says "this { $maker }" takes its own message.
    pub known_maker: bool,
    /// The kind of the device. Readwyn → Device of an Android Tolino carries no change: its
    /// card tells that a send puts the books on the device.
    pub kind: ryn_api::DeviceKind,
    /// What the device lacks ([`DeviceInfo::unavailable`]).
    pub lacks: &'a [DeviceFeature],
    /// The name of the open library: a sync covers only this library.
    pub library: &'a str,
    /// True while the device has book files that it has not added yet
    /// ([`ryn_api::DeviceContents::adding_books`]). A Kobo then refuses a write.
    pub adding: bool,
    /// True if no book of the open library is on the device
    /// ([`state::SyncState::shares_no_book`]).
    pub shares_no_book: bool,
}

/// The two direction cards under "Choose what to sync" (`Sync.dc.html`). A card without
/// changes is up to date, and it still says what it carries. Each card names the open
/// library and what its direction brings, because a sync covers only that library, and
/// counts its changes and books ([`direction_count`]); its button is "Review" with the
/// count.
///
/// After a direction applies, its card says what it applied and how many changes stayed
/// unticked, and has "Review again". The other card counts again, says so, and takes the
/// primary button; after Device → Readwyn, it names the books whose progress or time read
/// came forward ([`AppliedSync`]), so that the device no longer moves back. While a Kobo has
/// book files that it has not added yet, and Readwyn → Device has changes, that card says to
/// eject the Kobo, let it finish, and connect it again, and its button is off.
///
/// If no book is on both sides, a card without changes says so in place of "Up to date"
/// (`SyncNoneShared.dc.html`).
pub fn direction_cards(
    counts: Option<SyncCounts>,
    last: Option<&AppliedSync>,
    facts: &CardFacts,
    now: Timestamp,
) -> [DirectionCard; 2] {
    [SyncDirection::FromDevice, SyncDirection::ToDevice].map(|direction| {
        let applied = last.filter(|l| l.direction == direction);
        let count = counts.map(|c| c.of(direction));
        let empty = count.is_some_and(|c| c.changes == 0);
        // A device that takes nothing in this direction: the card says why, and is never up
        // to date or next.
        let carries_nothing = applied.is_none()
            && ryn_api::devices::direction_carries(direction, facts.lacks).is_empty();
        let none_shared = facts.shares_no_book && !carries_nothing && applied.is_none() && empty;
        let done = !carries_nothing && !none_shared && (applied.is_some() || empty);
        let next = !done
            && !carries_nothing
            && !none_shared
            && last.is_some_and(|l| l.direction != direction);
        // A Kobo refuses a write while it adds books: the card says so first.
        let blocked = direction == SyncDirection::ToDevice
            && facts.adding
            && applied.is_none()
            && count.is_some_and(|c| c.changes > 0);
        let text = match applied {
            Some(applied) => applied_text(applied, now),
            None if carries_nothing => description(direction, facts),
            None if blocked => ryn_text::text!("sync-device-adding", maker = facts.maker),
            None if next => counted_again(last.map_or(&[][..], |l| &l.forward)),
            None => description(direction, facts),
        };
        let button = match (applied, count) {
            (Some(_), _) => ryn_text::text!("sync-rules-review-again").to_owned(),
            (None, Some(c)) if c.changes > 0 => {
                ryn_text::text!("sync-review-changes", changes = changes_text(c.changes))
            }
            _ => ryn_text::text!("sync-rules-review").to_owned(),
        };
        DirectionCard {
            direction,
            title: direction_title(direction),
            text,
            count,
            done,
            next: next && !blocked,
            carries_nothing,
            none_shared,
            button,
            enabled: !blocked,
        }
    })
}

/// True if the Sync screen offers the library to send a first book (`SyncNoneShared.dc.html`):
/// no book is on both sides, no direction has something to sync, and the library has books.
pub fn offers_a_first_send(cards: &[DirectionCard], library_books: u32) -> bool {
    library_books > 0
        && cards.iter().any(|c| c.none_shared)
        && cards.iter().all(|c| c.none_shared || c.carries_nothing)
}

/// The direction whose review "Review changes" of the sidebar opens: the first card with
/// changes to review, Device → Readwyn first. A card that still counts its changes counts
/// as one with changes. A card that cannot open a review ([`DirectionCard::enabled`]) is
/// left out. `None` if both cards are up to date or carry nothing: the Sync screen then
/// shows alone.
pub fn direction_to_review(cards: &[DirectionCard]) -> Option<SyncDirection> {
    cards
        .iter()
        .find(|card| {
            card.enabled
                && !card.done
                && !card.carries_nothing
                && card.count.is_none_or(|c| c.changes > 0)
        })
        .map(|card| card.direction)
}

/// The direction that the button "Review changes" of the device card opens while the
/// Sync screen shows: the direction to run next if it has changes, else the first one
/// with changes. `None` if no direction has changes.
pub fn review_direction(
    counts: Option<SyncCounts>,
    last: Option<&AppliedSync>,
) -> Option<SyncDirection> {
    let counts = counts?;
    let has = |d: SyncDirection| counts.of(d).changes > 0;
    let next = last.map(|l| other(l.direction)).filter(|d| has(*d));
    next.or_else(|| {
        [SyncDirection::FromDevice, SyncDirection::ToDevice]
            .into_iter()
            .find(|d| has(*d))
    })
}

fn counted_again(forward: &[String]) -> String {
    match forward {
        [] => ryn_text::text!("sync-rules-counted-again-after-last-sync").to_owned(),
        [one] => ryn_text::text!("sync-counted-again-one", books = one.as_str()),
        many => ryn_text::text!(
            "sync-counted-again-many",
            books = crate::book::join_and(many)
        ),
    }
}

fn description(direction: SyncDirection, facts: &CardFacts) -> String {
    let maker = facts.maker;
    let library = facts.library;
    let parts = ryn_api::devices::direction_carries(direction, facts.lacks);
    let list = match parts.as_slice() {
        [] if direction == SyncDirection::ToDevice
            && facts.kind == ryn_api::DeviceKind::AndroidTolino =>
        {
            return ryn_text::text!("sync-tolino-send-books").to_owned();
        }
        [] if facts.known_maker => {
            return ryn_text::text!("sync-nothing-goes", maker = maker);
        }
        [] => return ryn_text::text!("sync-nothing-goes-device").to_owned(),
        [one] => (*one).to_owned(),
        [rest @ .., last] => {
            ryn_text::text!(
                "sync-list-and",
                rest = ryn_text::join_list(rest),
                last = *last
            )
        }
    };
    match direction {
        SyncDirection::FromDevice => {
            ryn_text::text!("sync-bring", list = list, maker = maker, library = library)
        }
        SyncDirection::ToDevice => {
            ryn_text::text!("sync-send", list = list, maker = maker, library = library)
        }
    }
}

fn applied_text(applied: &AppliedSync, now: Timestamp) -> String {
    let text = ryn_text::text!(
        "sync-applied-ago",
        changes = changes_text(applied.changes as u32),
        when = ago(applied.at, now)
    );
    if applied.unticked > 0 {
        ryn_text::text!(
            "sync-applied-unticked",
            applied = text,
            count = applied.unticked
        )
    } else {
        text
    }
}

/// The device box of the Sync screen (`.well`): the name, the connection, and one line
/// of facts.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DeviceWell {
    pub title: String,
    pub connection: String,
    pub facts: String,
    /// The facts for a screen reader ([`device_spoken`]): the date of the first sync says
    /// "synced with Readwyn since", not "syncing since". "syncing since 2 Dec 2026" sounds
    /// like a sync that still runs, also right after "Applied 245 changes".
    pub spoken_facts: String,
    /// Which drawing to show (see [`DeviceInfo::art`]).
    pub art: Option<String>,
}

pub fn device_name(
    device: &DeviceInfo,
    registered: Option<&RegisteredDevice>,
    known: Option<&KnownDevice>,
) -> String {
    device.shown_name(registered, known)
}

/// The device box of `device` (`Sync.dc.html`): its name ([`device_name`]), "Connected
/// over USB", and one line: the books on the device, the free space, the short firmware
/// version (4.41.23145 shows as 4.41), and the date of the first sync. A device that never
/// synced has no date of a first sync. `registered` is the library's record of the device and
/// `known` the server's, after the first sync. `waiting` counts the library books that
/// went to the device and that the device adds only after the eject
/// ([`ryn_api::DeviceContents::not_yet_added`]): the books on the device do not count
/// them yet.
pub fn device_well(
    device: &DeviceInfo,
    registered: Option<&RegisteredDevice>,
    known: Option<&KnownDevice>,
    waiting: u32,
) -> DeviceWell {
    let title = device_name(device, registered, known);
    if device.needs_access {
        let facts = ryn_text::text!("sync-rules-app-can-see-model-books").to_owned();
        return DeviceWell {
            title,
            connection: ryn_text::text!("sync-rules-connected").to_owned(),
            spoken_facts: facts.clone(),
            facts,
            art: device.art.clone(),
        };
    }
    let mut facts = Vec::new();
    if let Some(books) = device.book_count {
        facts.push(ryn_text::text!("sync-books-on-device", count = books));
    }
    if waiting > 0 {
        facts.push(ryn_text::text!("sync-waiting-for-eject", count = waiting));
    }
    if let Some(free) = device.free_bytes {
        facts.push(ryn_text::text!("sync-free", size = free_text(free)));
    }
    // Firmware 4.41.23145 shows as 4.41.
    if let Some(firmware) = &device.firmware {
        let short: Vec<&str> = firmware.split('.').take(2).collect();
        facts.push(ryn_text::text!("sync-firmware", version = short.join(".")));
    }
    let mut spoken_facts = facts.clone();
    if let Some(since) = ryn_api::devices::syncing_since(registered, known) {
        let date = day_month_year(since);
        facts.push(ryn_text::text!("sync-since", date = date.as_str()));
        spoken_facts.push(ryn_text::text!("sync-since-spoken", date = date.as_str()));
    }
    DeviceWell {
        title,
        connection: ryn_text::text!(
            "sync-connected-over",
            connection = device.connection.label()
        ),
        facts: facts.join(" · "),
        spoken_facts: spoken_facts.join(" · "),
        art: device.art.clone(),
    }
}

pub fn free_text(bytes: u64) -> String {
    const GB: f64 = 1e9;
    if bytes as f64 >= GB {
        ryn_text::text!(
            "server-size-gb",
            value = format!("{:.1}", bytes as f64 / GB)
        )
    } else {
        ryn_api::server::size_label(bytes)
    }
}

/// The line of the books that only the device has, with the name of the open library
/// `library`, and the place of the count in it, which the screen shows in bold. The line is
/// one message: the words put the space after the count, or none ("3冊がKobo…").
pub fn device_only_head(
    count: usize,
    device: &str,
    library: &str,
) -> (String, std::ops::Range<usize>) {
    let books = ryn_text::text!("sync-books", count = count);
    let line = ryn_text::text!(
        "sync-device-only-line",
        count = count,
        books = books.as_str(),
        device = device,
        library = library
    );
    let bold = line.find(&books).map_or(0..0, |at| at..at + books.len());
    (line, bold)
}

pub fn device_book_facts(book: &DeviceBookInfo) -> String {
    device_book_fact_parts(book).join(" · ")
}

/// A book that only the device has, as an item of its list says it to a screen reader:
/// "Silas Marner, by George Eliot. EPUB, 2.0 MB, not opened". The facts have commas, not
/// the middle dot of the screen. The books are items that the keyboard reaches, not loose
/// texts.
pub fn device_book_spoken(book: &DeviceBookInfo) -> String {
    let facts = ryn_text::join_list(device_book_fact_parts(book));
    match &book.author {
        Some(author) if !author.trim().is_empty() => ryn_text::text!(
            "sync-device-book-spoken",
            title = book.title.as_str(),
            author = author.as_str(),
            facts = facts.as_str()
        ),
        _ => ryn_text::text!(
            "sync-device-book-spoken-no-author",
            title = book.title.as_str(),
            facts = facts.as_str()
        ),
    }
}

fn device_book_fact_parts(book: &DeviceBookInfo) -> Vec<String> {
    let mut facts = Vec::new();
    let format = DeviceFileFormat::of_path(&book.path);
    if format != DeviceFileFormat::Other {
        facts.push(format.label().to_owned());
    }
    if let Some(size) = book.size {
        facts.push(ryn_api::server::size_label(size));
    }
    facts.push(match book.percent_read {
        _ if !book.in_device_database => {
            ryn_text::text!("sync-rules-not-yet-added-by-device").to_owned()
        }
        Some(p) if p > 0. => {
            ryn_text::text!("sync-read-on-device", percent = percent(Some(p.round())))
        }
        _ => ryn_text::text!("sync-rules-not-opened").to_owned(),
    });
    if book.on_card {
        facts.push(ryn_text::text!("sync-rules-on-the-sd-card").to_owned());
    }
    facts
}

pub fn initial(title: &str) -> String {
    title
        .chars()
        .find(|c| c.is_alphanumeric())
        .map(|c| c.to_uppercase().collect())
        .unwrap_or_default()
}

fn clock(at: Timestamp, offset: i64) -> String {
    let seconds = (at.0.div_euclid(1000) + offset).rem_euclid(86_400);
    format!("{:02}:{:02}", seconds / 3600, (seconds % 3600) / 60)
}

fn shift(t: Timestamp, offset: i64) -> Timestamp {
    Timestamp(t.0.saturating_add(offset.saturating_mul(1000)))
}

pub fn sync_time(at: Timestamp, now: Timestamp, offset: i64) -> String {
    match days_before(at, now, offset) {
        0 => ryn_text::text!("sync-today-at", time = clock(at, offset)),
        1 => ryn_text::text!("sync-yesterday-at", time = clock(at, offset)),
        _ => short_date_on_clock(Some(shift(at, offset)), shift(now, offset)),
    }
}

/// [`sync_time`] in the middle of a line: "today, 14:02". Each language gives its own form.
fn sync_time_in_line(at: Timestamp, now: Timestamp, offset: i64) -> String {
    match days_before(at, now, offset) {
        0 => ryn_text::text!("sync-today-at-in-line", time = clock(at, offset)),
        1 => ryn_text::text!("sync-yesterday-at-in-line", time = clock(at, offset)),
        _ => short_date_on_clock(Some(shift(at, offset)), shift(now, offset)),
    }
}

/// The day and the clock time of `at`, also on a day before yesterday: "Today, 14:02",
/// "3 Dec, 20:19", "3 Dec 2025, 20:19". `in_line` gives the form in the middle of a sentence
/// ("today, 14:02"). The backups of an e-reader in Settings show it: two backups of one day
/// differ by their clock time.
pub fn day_and_time(at: Timestamp, now: Timestamp, offset: i64, in_line: bool) -> String {
    match days_before(at, now, offset) {
        0 | 1 if in_line => sync_time_in_line(at, now, offset),
        0 | 1 => sync_time(at, now, offset),
        _ => ryn_text::text!(
            "sync-date-at",
            date = short_date_on_clock(Some(shift(at, offset)), shift(now, offset)),
            time = clock(at, offset)
        ),
    }
}

pub fn sync_day(at: Timestamp, now: Timestamp, offset: i64) -> String {
    match days_before(at, now, offset) {
        0 => ryn_text::text!("sync-today").to_owned(),
        1 => ryn_text::text!("sync-yesterday").to_owned(),
        _ => short_date_on_clock(Some(shift(at, offset)), shift(now, offset)),
    }
}

/// The days from `at` to `now` by the clock of `offset`, as [`short_date_on_clock`] counts them.
fn days_before(at: Timestamp, now: Timestamp, offset: i64) -> i64 {
    const DAY: i64 = 86_400_000;
    shift(now, offset).0.div_euclid(DAY) - shift(at, offset).0.div_euclid(DAY)
}

pub fn known_device_line(device: &KnownDevice, now: Timestamp, offset: i64) -> String {
    let mut parts = vec![books_synced(device.books)];
    parts.push(ryn_text::text!(
        "sync-since",
        date = day_month_year(device.first_synced)
    ));
    if let Some(last) = device.last_synced {
        let when = sync_time_in_line(last, now, offset);
        parts.push(ryn_text::text!("sync-last-synced", when = when));
    }
    parts.join(" · ")
}

pub fn service_line(last_synced: Option<Timestamp>, now: Timestamp, offset: i64) -> String {
    let what = ryn_text::text!("sync-rules-shelves-ratings-reviews-progress-dates");
    match last_synced {
        Some(at) => ryn_text::text!(
            "sync-service-line",
            what = what,
            when = sync_day(at, now, offset)
        ),
        None => what.to_owned(),
    }
}

/// A row of "Options for this device": the option, its title, its hint, and its switch.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DeviceOptionRow {
    pub option: DeviceOption,
    pub title: &'static str,
    pub hint: &'static str,
    pub on: bool,
    /// The switch takes a click. While the options of the device load, it is off and takes
    /// no click ([`crate::sync::state::SyncState::shown_options`]).
    pub ready: bool,
}

/// The rows of "Options for this device", in order. The KEPUB option applies only to a
/// Kobo, and the content type of a sent book only to a Kindle. `options` is `None` while
/// the options of the device load.
pub fn device_option_rows(
    device: &DeviceInfo,
    options: Option<DeviceOptions>,
) -> Vec<DeviceOptionRow> {
    let kobo = device.kind == ryn_api::DeviceKind::Kobo;
    let kindle = device.kind == ryn_api::DeviceKind::Kindle;
    let ready = options.is_some();
    let on = |of: fn(&DeviceOptions) -> bool| options.as_ref().is_some_and(of);
    let rows = [
        DeviceOptionRow {
            option: DeviceOption::Kepub,
            title: ryn_text::text!("sync-rules-convert-epub-kepub-when-sending"),
            hint: ryn_text::text!("sync-rules-kobos-own-format-better-page"),
            on: on(|o| o.convert_to_kepub),
            ready,
        },
        DeviceOptionRow {
            option: DeviceOption::KindlePersonalDocuments,
            title: ryn_text::text!("sync-rules-send-as-personal-documents"),
            hint: ryn_text::text!("sync-rules-kindle-lists-them-under-documents"),
            on: on(|o| o.kindle_content_type == ryn_api::KindleContentType::Pdoc),
            ready,
        },
        DeviceOptionRow {
            option: DeviceOption::KeepFinished,
            title: ryn_text::text!("sync-rules-keep-finished-books"),
            hint: directions_whole_message(ryn_text::text!(
                "sync-rules-device-app-leaves-out-status"
            )),
            on: on(|o| o.skip_finished_when_reopened),
            ready,
        },
        DeviceOptionRow {
            option: DeviceOption::Merge,
            title: ryn_text::text!("sync-rules-merge-highlights-notes-words"),
            hint: ryn_text::text!("sync-rules-off-replaces-them-so-each"),
            on: on(|o| o.merge),
            ready,
        },
    ];
    rows.into_iter()
        .filter(|row| match row.option {
            DeviceOption::Kepub => kobo,
            DeviceOption::KindlePersonalDocuments => kindle,
            DeviceOption::KeepFinished | DeviceOption::Merge => true,
        })
        .collect()
}

/// The text of a row of "Reading services": the muted line and the label of its button.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ServiceRow {
    pub line: String,
    pub label: String,
}

/// The row of `service`. It has three states: connected, connecting (the user allows
/// access in the browser), and not connected.
pub fn service_row(
    service: &ServiceInfo,
    connecting: bool,
    now: Timestamp,
    offset: i64,
) -> ServiceRow {
    let needs_key = !service.connected && service.developer_key.is_missing();
    let line = if service.connected {
        service_line(service.last_synced, now, offset)
    } else if needs_key {
        ryn_text::text!("sync-rules-needs-developer-key").to_owned()
    } else if connecting {
        ryn_text::text!("sync-rules-allow-access-browser-then-finish").to_owned()
    } else {
        ryn_text::text!("sync-rules-not-connected").to_owned()
    };
    let label = if service.connected {
        ryn_text::text!("sync-record-service", name = service.name.as_str())
    } else if needs_key {
        ryn_text::text!("sync-add-key").to_owned()
    } else if connecting {
        ryn_text::text!("sync-finish-connecting", name = service.name.as_str())
    } else {
        ryn_text::text!("sync-connect", name = service.name.as_str())
    };
    ServiceRow { line, label }
}

pub fn recent_row(record: &SyncRecord, now: Timestamp, offset: i64) -> (String, String, String) {
    let result = match record.direction {
        Some(_) => {
            let changes = changes_text(record.changes);
            if record.left_out > 0 {
                ryn_text::text!(
                    "sync-applied-left-out",
                    changes = changes,
                    left_out = record.left_out
                )
            } else {
                ryn_text::text!("sync-applied", changes = changes)
            }
        }
        None => ryn_text::text!("sync-books-changed", count = record.changes),
    };
    (sync_time(record.at, now, offset), record.title(), result)
}

/// True if the change counts with the options `before` and `after` can differ. The backend
/// counts with "Keep finished books" (Device → Readwyn counts no status, progress, or time
/// of a finished book) and with the merge option (a highlight, note, or word that only the
/// target has counts as no change), not with the KEPUB option.
pub fn counts_differ(before: DeviceOptions, after: DeviceOptions) -> bool {
    before.skip_finished_when_reopened != after.skip_finished_when_reopened
        || before.merge != after.merge
}

/// The line of the device card of the sidebar. `not_in_library` counts the books on the
/// device that the open library does not have: a sync skips them, so a device with such
/// books and no changes is not "up to date".
pub fn device_card_line(
    needs_access: bool,
    counts: Option<SyncCounts>,
    not_in_library: usize,
) -> String {
    if needs_access {
        return ryn_text::text!("sync-rules-connected-needs-access").to_owned();
    }
    match counts.map(|c| c.total()) {
        Some(0) if not_in_library > 0 => {
            ryn_text::text!("sync-connected-not-in-library", count = not_in_library)
        }
        Some(0) => ryn_text::text!("sync-rules-connected-up-to-date").to_owned(),
        Some(n) => ryn_text::text!("sync-connected-changes", changes = changes_text(n)),
        None => ryn_text::text!("sync-rules-connected").to_owned(),
    }
}

/// The line of the device card for a screen reader: [`device_card_line`], with the changes
/// of each direction in place of their sum, "Connected · 4 changes from the Kindle, 1
/// change to the Kindle". The card shows the sum of both directions, while the review opens
/// on one direction with "Apply 4 changes": the spoken line says where the fifth change
/// goes. `maker` is [`maker_of`] the device. `not_in_library` is as in [`device_card_line`].
pub fn device_card_spoken(
    needs_access: bool,
    counts: Option<SyncCounts>,
    not_in_library: usize,
    maker: &str,
) -> String {
    let Some(counts) = counts.filter(|c| !needs_access && c.total() > 0) else {
        return device_card_line(needs_access, counts, not_in_library);
    };
    let from = counts.from_device.changes;
    let to = counts.to_device.changes;
    let from_text = ryn_text::text!("sync-changes-from-maker", count = from, maker = maker);
    let to_text = ryn_text::text!("sync-changes-to-maker", count = to, maker = maker);
    let changes = match (from, to) {
        (_, 0) => from_text,
        (0, _) => to_text,
        _ => ryn_text::text!(
            "sync-changes-both-directions",
            from = from_text.as_str(),
            to = to_text.as_str()
        ),
    };
    ryn_text::text!("sync-connected-changes-spoken", changes = changes.as_str())
}

/// The button of the device card of the sidebar: "Review changes" while a direction has
/// changes, else "Open Sync". Before the counts come, the card has changes to review.
pub fn device_card_button(counts: Option<SyncCounts>) -> &'static str {
    match counts.map(|c| c.total()) {
        Some(0) => ryn_text::text!("window-device-open-sync"),
        _ => ryn_text::text!("window-device-review"),
    }
}

/// The line of the device card of the sidebar without a device: the device that synced
/// last and when, else the request to connect an e-reader.
pub fn no_device_line(known: &[KnownDevice], now: Timestamp) -> String {
    ryn_api::devices::last_synced(known).map_or_else(
        || ryn_text::text!("sync-rules-connect-kobo-kindle-usb-cable").to_owned(),
        |(at, d)| ryn_text::text!("sync-last", name = d.name.as_str(), when = ago(at, now)),
    )
}

fn target_place(direction: SyncDirection) -> &'static str {
    match direction {
        SyncDirection::FromDevice => ryn_text::text!("sync-rules-in-app"),
        SyncDirection::ToDevice => ryn_text::text!("sync-rules-on-the-device"),
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RowContent {
    /// The target's value struck through, an arrow, and the new value on `accent-wash`.
    /// `stars` draws the values as rating stars.
    Values {
        old: String,
        new: String,
        stars: bool,
    },
    /// A highlight with its colour bar, and its note under it. A highlight that merging
    /// keeps or that replacing deletes is in `ink-2`.
    Quote {
        text: String,
        color: HighlightColor,
        note: Option<String>,
        quiet: bool,
    },
    Note(String),
    /// A word of My Words in the reader face; struck through when replacing deletes it.
    Word {
        word: String,
        struck: bool,
    },
    Shelf {
        name: String,
        tail: String,
    },
    /// What merging keeps, in the reader face in `ink-2`.
    Kept(String),
    /// What merging keeps, as a sentence in the UI face in `ink-2`.
    KeptNote(String),
    /// One value: a new value on `accent-wash`, or an old value struck through. `stars`
    /// draws the value as rating stars.
    Value {
        text: String,
        stars: bool,
        struck: bool,
    },
    /// A review of a reading service in the reader face: the old text struck through in
    /// `ink-2` over the new text.
    Review {
        old: Option<String>,
        new: Option<String>,
    },
    /// The whole text of a review of which the library has only the start, in the reader
    /// face, with a note under it (`ImportGoodreadsReview.dc.html`).
    WholeReview {
        text: String,
        note: String,
    },
}

pub fn row_content(
    row: &SyncRow,
    merge: bool,
    direction: SyncDirection,
    maker: &str,
) -> RowContent {
    let place = target_place(direction);
    match &row.item {
        SyncItem::Field { field, from, to } => RowContent::Values {
            old: from
                .clone()
                .unwrap_or_else(|| ryn_text::text!("sync-rules-none").to_owned()),
            new: to.clone(),
            stars: *field == ryn_api::SyncField::Rating,
        },
        SyncItem::AddHighlight { text, version } => RowContent::Quote {
            text: text.clone(),
            color: version.color,
            note: ryn_api::notebook::clean_note(version.note.clone()),
            quiet: false,
        },
        SyncItem::UpdateHighlight { text, from, .. }
            if row.action(merge) == ryn_api::SyncAction::Keep =>
        {
            RowContent::Quote {
                text: text.clone(),
                color: from.color,
                note: ryn_api::notebook::clean_note(from.note.clone()),
                quiet: true,
            }
        }
        SyncItem::UpdateHighlight { from, to, .. }
            if from.note != to.note && !ryn_api::keeps_note(&from.note, &to.note, merge) =>
        {
            match (ryn_api::has_note(&from.note), &to.note) {
                (false, Some(note)) => RowContent::Note(ryn_text::quoted(note)),
                _ => RowContent::Values {
                    old: from
                        .note
                        .clone()
                        .unwrap_or_else(|| ryn_text::text!("sync-rules-no-note").to_owned()),
                    new: to
                        .note
                        .clone()
                        .unwrap_or_else(|| ryn_text::text!("sync-rules-no-note").to_owned()),
                    stars: false,
                },
            }
        }
        SyncItem::UpdateHighlight { from, to, .. } => RowContent::Values {
            old: from.color.label().to_owned(),
            new: to.color.label().to_owned(),
            stars: false,
        },
        SyncItem::UpdateHighlightDate { from, to, .. } => RowContent::Values {
            old: from.map_or_else(
                || ryn_text::text!("sync-rules-none").to_owned(),
                day_month_year,
            ),
            new: day_month_year(*to),
            stars: false,
        },
        SyncItem::TargetOnlyHighlight { text, version } => RowContent::Quote {
            text: text.clone(),
            color: version.color,
            note: ryn_api::notebook::clean_note(version.note.clone()),
            quiet: true,
        },
        SyncItem::AddWord { word } => RowContent::Word {
            word: word.clone(),
            struck: false,
        },
        SyncItem::UpdateWord { from, to, .. } => RowContent::Values {
            old: day_month_year(*from),
            new: day_month_year(*to),
            stars: false,
        },
        SyncItem::TargetOnlyWord { word } if merge => RowContent::Kept(ryn_text::text!(
            "sync-word-stays",
            word = word.as_str(),
            place = place
        )),
        SyncItem::TargetOnlyWord { word } => RowContent::Word {
            word: word.clone(),
            struck: true,
        },
        SyncItem::AddShelf { shelf } => RowContent::Shelf {
            name: shelf.clone(),
            tail: shelf_place(direction, maker),
        },
        SyncItem::TargetOnlyShelf { shelf } if merge => {
            let place = match direction {
                SyncDirection::FromDevice => place.to_owned(),
                SyncDirection::ToDevice => ryn_text::text!("sync-on-maker", maker = maker),
            };
            RowContent::KeptNote(ryn_text::text!(
                "sync-shelf-stays",
                shelf = shelf.as_str(),
                place = place
            ))
        }
        SyncItem::TargetOnlyShelf { shelf } => RowContent::Shelf {
            name: shelf.clone(),
            tail: ryn_text::text!("sync-book-leaves", place = shelf_place(direction, maker)),
        },
    }
}

fn shelf_place(direction: SyncDirection, maker: &str) -> String {
    match direction {
        SyncDirection::FromDevice => ryn_text::text!("sync-rules-a-shelf-in-app").to_owned(),
        SyncDirection::ToDevice => ryn_text::text!("sync-collection-on", maker = maker),
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RowHint {
    /// After the values, in `ink-2`: "· changed here later, on 9 Oct".
    After(String),
    /// Under the values, in `warn` with the alert icon.
    Warn(String),
    /// Under the content, in `ink-2`.
    Under(String),
}

/// The hint of a review row. A row that moves the device back says so, and names Device →
/// Readwyn as the way to keep the device value. A row whose target is newer shows the date
/// of the later change.
pub fn row_hint(
    row: &SyncRow,
    merge: bool,
    direction: SyncDirection,
    maker: &str,
    now: Timestamp,
) -> Option<RowHint> {
    if row.moves_back
        && let SyncItem::Field { from, to, .. } = &row.item
    {
        let short = |v: &str| v.split(" · ").next().unwrap_or(v).to_owned();
        let to = short(to);
        let keep = from.as_deref().map(short).unwrap_or_default();
        // The name of the direction stays whole: "デバイス → Readwyn" broke inside
        // "デバイス".
        return Some(RowHint::Warn(directions_whole(&ryn_text::text!(
            "sync-moves-back",
            maker = maker,
            to = to,
            keep = keep
        ))));
    }
    let kept_note = matches!(row.item, SyncItem::UpdateHighlight { .. })
        && row.action(merge) == ryn_api::SyncAction::Keep;
    if row.target_newer && !kept_note {
        let side = match direction {
            SyncDirection::FromDevice => ryn_text::text!("sync-here").to_owned(),
            SyncDirection::ToDevice => ryn_text::text!("sync-on-maker", maker = maker),
        };
        return Some(RowHint::After(match row.target_modified {
            Some(at) => ryn_text::text!(
                "sync-changed-later-on",
                side = side,
                date = short_date(Some(at), now)
            ),
            None => ryn_text::text!("sync-changed-later", side = side),
        }));
    }
    let target_only = matches!(
        row.item,
        SyncItem::TargetOnlyHighlight { .. } | SyncItem::TargetOnlyWord { .. }
    );
    if target_only && !merge {
        return Some(RowHint::Under(match direction {
            SyncDirection::FromDevice => {
                ryn_text::text!("sync-rules-not-device-replacing-deletes-here").to_owned()
            }
            SyncDirection::ToDevice => ryn_text::text!("sync-not-in-app", maker = maker),
        }));
    }
    if kept_note || matches!(row.item, SyncItem::TargetOnlyHighlight { .. }) {
        return Some(RowHint::Under(ryn_text::text!(
            "sync-highlight-stays",
            place = target_place(direction)
        )));
    }
    None
}

/// The stars of a value of a review row such as "★★★¾☆": the full stars, the quarters of
/// the star in part (0 if none), and the empty stars.
pub fn stars(value: &str) -> (usize, u8, usize) {
    let filled = value.chars().filter(|c| *c == '★').count();
    let empty = value.chars().filter(|c| *c == '☆').count();
    let part = value
        .chars()
        .find_map(|c| match c {
            '¼' => Some(1),
            '½' => Some(2),
            '¾' => Some(3),
            _ => None,
        })
        .unwrap_or(0);
    (filled, part, empty)
}

pub fn group_summary(on: usize, all: usize, kept: usize) -> String {
    let mut parts = Vec::new();
    if all > 0 {
        parts.push(changes_text(all as u32));
        if on == 0 {
            parts.push(ryn_text::text!("sync-rules-not-ticked").to_owned());
        } else if on < all {
            parts.push(ryn_text::text!("sync-ticked", on = on));
        }
    }
    if kept > 0 {
        parts.push(ryn_text::text!("sync-kept", kept = kept));
    }
    parts.join(" · ")
}

pub fn ticked_summary(on: usize, all: usize) -> String {
    ryn_text::text!("sync-ticked-of", on = on, all = all)
}

/// The rows under "Left out": the label and the reason. A word names itself, a book its
/// title, and a highlight its book. A preview without structured rows gives its words
/// and its notes.
pub fn left_out(preview: &SyncPreview) -> Vec<(String, String)> {
    preview
        .left_out_rows
        .iter()
        .map(|row| {
            let label = match row.kind {
                LeftOutKind::Word => {
                    ryn_text::text!(
                        "sync-left-out-word",
                        word = row.text.as_deref().unwrap_or_default()
                    )
                }
                LeftOutKind::Book => row.book_title.clone(),
                LeftOutKind::Highlight => {
                    ryn_text::text!("sync-left-out-highlight", title = row.book_title.as_str())
                }
                LeftOutKind::Shelf => ryn_text::text!(
                    "sync-left-out-shelf",
                    shelf = row.text.as_deref().unwrap_or_default()
                ),
            };
            (label, row.reason.clone())
        })
        .collect()
}

/// The toast after an applied sync: "Applied 7 changes to Kobo Clara 2E. The device
/// database is backed up." The second sentence follows only a sync that wrote to the
/// device; `backed_up` is then the kind of the device. A Kindle has files, not a database.
/// `notice` is the sentence of [`ryn_api::SyncReport::notice`], last ("Restart the Kindle
/// to see the collections.").
pub fn applied_message(
    direction: SyncDirection,
    changes: usize,
    device: &str,
    backed_up: Option<ryn_api::DeviceKind>,
    notice: Option<&str>,
) -> String {
    let changes = changes_text(changes as u32);
    let mut message = match direction {
        SyncDirection::FromDevice => {
            ryn_text::text!("sync-applied-from", changes = changes, device = device)
        }
        SyncDirection::ToDevice => {
            ryn_text::text!("sync-applied-to", changes = changes, device = device)
        }
    };
    let backup = match backed_up {
        Some(ryn_api::DeviceKind::Kobo) => Some(ryn_text::text!("sync-backed-up-kobo")),
        Some(ryn_api::DeviceKind::Kindle) => Some(ryn_text::text!("sync-backed-up-kindle")),
        // Readwyn writes nothing to an Android Tolino.
        Some(ryn_api::DeviceKind::AndroidTolino) | None => None,
    };
    if let Some(backup) = backup {
        message.push_str(ryn_text::sentence_separator());
        message.push_str(backup);
    }
    if let Some(notice) = notice {
        message.push_str(ryn_text::sentence_separator());
        message.push_str(notice);
    }
    message
}

/// The line under the title of the review sheet. `device` is the name of the device of
/// the preview.
pub fn review_subtitle(device: &str) -> String {
    ryn_text::text!("sync-review-subtitle", device = device)
}

/// The kind and the field of a change, as the review sheet shows them: "Update ·
/// Progress".
pub fn change_label(kind: ChangeKind, field: &str) -> String {
    format!("{} · {field}", kind.word())
}

/// The note under the quote of a highlight in the review sheet.
pub fn quote_note_line(note: &str) -> String {
    ryn_text::text!("sync-quote-note", note = note)
}

pub fn writing_alert_title(maker: &str) -> String {
    ryn_text::text!("sync-still-writing", maker = maker)
}

// What a screen reader hears beside the name of a control of the Sync screen and of the
// review. A button that says only its verb ("Review", "Show", "Eject device") says in its
// description what it acts on.

/// The device of the device box, for the button "Eject device": "Kobo Libra Colour,
/// Connected over USB. 22 books on the device · 28.8 GB free · firmware 4.45."
pub fn device_spoken(well: &DeviceWell) -> String {
    if well.spoken_facts.is_empty() {
        ryn_text::text!(
            "sync-device-spoken",
            name = well.title.as_str(),
            connection = well.connection.as_str()
        )
    } else {
        ryn_text::text!(
            "sync-device-spoken-facts",
            name = well.title.as_str(),
            connection = well.connection.as_str(),
            facts = well.spoken_facts.as_str()
        )
    }
}

/// What the merge option says to a screen reader after its name, on the Sync screen
/// (`direction` is `None`) and in the review of `direction`: what On and Off do, in the
/// words of the library and of the device (`maker`). The drawn hint says only what Off
/// does, in the words "target" and "source", also while the option is on.
pub fn merge_spoken(direction: Option<SyncDirection>, maker: &str) -> String {
    match direction {
        None => ryn_text::text!("sync-merge-spoken", maker = maker),
        Some(SyncDirection::FromDevice) => {
            ryn_text::text!("sync-merge-spoken-from-device", maker = maker)
        }
        Some(SyncDirection::ToDevice) => {
            ryn_text::text!("sync-merge-spoken-to-device", maker = maker)
        }
    }
}

/// What "Keep finished books" says to a screen reader after its name, on the Sync screen
/// and in the review: what On and Off do, in the words of the library and of the device
/// (`maker`). The drawn hint says what the option leaves out, and not whether that is On or
/// Off: Merge, just before it, says both.
pub fn keep_finished_spoken(maker: &str) -> String {
    ryn_text::text!("sync-keep-finished-spoken", maker = maker)
}

/// The kinds of the changes of a book of the review, with their count, in the order of
/// their first change: "progress, 9 highlights, 6 notes". A change that merging keeps is
/// none. With only "A Little Life, 17 changes", the reader goes through each change to
/// learn what an apply brings.
pub fn group_kinds_spoken(rows: &[&SyncRow], merge: bool) -> String {
    kinds_spoken(change_kinds(rows.iter().copied(), merge))
}

/// The kinds of all the changes of a review, for its tab: [`group_kinds_spoken`] of all its
/// books, the most frequent kind first, "103 words, 92 highlights, 30 notes, …". With only
/// "Device → Readwyn, 245 changes", the reader goes through the books one by one to learn
/// whether the sync brings words. Empty if the review has no change.
pub fn review_kinds_spoken(rows: &[SyncRow], merge: bool) -> String {
    let mut kinds = change_kinds(rows.iter(), merge);
    // A stable sort: kinds of the same count keep the order of their first change.
    kinds.sort_by_key(|(_, count)| std::cmp::Reverse(*count));
    kinds_spoken(kinds)
}

/// The kinds of `rows` with their counts, in the order of their first change. A change
/// that merging keeps is none.
fn change_kinds<'a>(
    rows: impl Iterator<Item = &'a SyncRow>,
    merge: bool,
) -> Vec<(ChangeWhat, u32)> {
    let mut kinds: Vec<(ChangeWhat, u32)> = Vec::new();
    for row in rows.filter(|r| r.action(merge) != ryn_api::SyncAction::Keep) {
        let what = ChangeWhat::of(&row.item, merge);
        match kinds.iter_mut().find(|(w, _)| *w == what) {
            Some((_, count)) => *count += 1,
            None => kinds.push((what, 1)),
        }
    }
    kinds
}

fn kinds_spoken(kinds: Vec<(ChangeWhat, u32)>) -> String {
    ryn_text::join_list(kinds.into_iter().map(|(what, count)| what.spoken(count)))
}

/// What a change of the review changes, as [`SyncRow::change`] names it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum ChangeWhat {
    Field(ryn_api::SyncField),
    Highlight,
    Note,
    Colour,
    Date,
    Word,
    Shelf,
}

impl ChangeWhat {
    fn of(item: &SyncItem, merge: bool) -> ChangeWhat {
        match item {
            SyncItem::AddHighlight { version, .. } if ryn_api::has_note(&version.note) => {
                ChangeWhat::Note
            }
            SyncItem::AddHighlight { .. } | SyncItem::TargetOnlyHighlight { .. } => {
                ChangeWhat::Highlight
            }
            SyncItem::UpdateHighlight { from, to, .. }
                if from.note != to.note && !ryn_api::keeps_note(&from.note, &to.note, merge) =>
            {
                ChangeWhat::Note
            }
            SyncItem::UpdateHighlight { .. } => ChangeWhat::Colour,
            SyncItem::UpdateHighlightDate { .. } => ChangeWhat::Date,
            SyncItem::AddWord { .. }
            | SyncItem::UpdateWord { .. }
            | SyncItem::TargetOnlyWord { .. } => ChangeWhat::Word,
            SyncItem::AddShelf { .. } | SyncItem::TargetOnlyShelf { .. } => ChangeWhat::Shelf,
            SyncItem::Field { field, .. } => ChangeWhat::Field(*field),
        }
    }

    fn spoken(self, count: u32) -> String {
        use ryn_api::SyncField;
        match self {
            ChangeWhat::Field(SyncField::Status) => {
                ryn_text::text!("sync-review-kind-status", count = count)
            }
            ChangeWhat::Field(SyncField::Progress) => {
                ryn_text::text!("sync-review-kind-progress", count = count)
            }
            ChangeWhat::Field(SyncField::Rating) => {
                ryn_text::text!("sync-review-kind-rating", count = count)
            }
            ChangeWhat::Field(SyncField::TimeSpent) => {
                ryn_text::text!("sync-review-kind-time-read", count = count)
            }
            ChangeWhat::Highlight => ryn_text::text!("sync-review-kind-highlight", count = count),
            ChangeWhat::Note => ryn_text::text!("sync-review-kind-note", count = count),
            ChangeWhat::Colour => ryn_text::text!("sync-review-kind-colour", count = count),
            ChangeWhat::Date => ryn_text::text!("sync-review-kind-date", count = count),
            ChangeWhat::Word => ryn_text::text!("sync-review-kind-word", count = count),
            ChangeWhat::Shelf => ryn_text::text!("sync-review-kind-shelf", count = count),
        }
    }
}

/// The name of the head of a book in the review with the kinds of its changes
/// ([`group_kinds_spoken`]): "A Little Life, 17 changes: progress, 9 highlights, 6 notes".
/// Without kinds, [`review_book_spoken`].
pub fn review_book_line_spoken(title: &str, summary: &str, kinds: &str) -> String {
    if summary.is_empty() || kinds.is_empty() {
        return review_book_spoken(title, summary);
    }
    ryn_text::text!(
        "sync-review-book-kinds-spoken",
        title = title,
        summary = summary,
        kinds = kinds
    )
}

/// The state and the text of a direction card, for its button: "245 changes in 17 books.
/// Bring progress, highlights, notes and status from the Kobo into the library."
pub fn direction_spoken(card: &DirectionCard) -> String {
    match (card.done, card.count) {
        _ if card.carries_nothing => {
            ryn_text::text!("sync-direction-spoken-nothing", text = card.text.as_str())
        }
        _ if card.none_shared => {
            ryn_text::text!(
                "sync-direction-spoken-none-shared",
                text = card.text.as_str()
            )
        }
        (true, _) => ryn_text::text!("sync-direction-spoken-done", text = card.text.as_str()),
        (false, Some(count)) => ryn_text::text!(
            "sync-direction-spoken-count",
            changes = changes_text(count.changes),
            books = in_books_text(count.books),
            text = card.text.as_str()
        ),
        (false, None) => {
            ryn_text::text!("sync-direction-spoken-counting", text = card.text.as_str())
        }
    }
}

/// The name of a tab of the review: its direction and its changes, "Device → Readwyn, 245
/// changes". Without a count, the direction alone.
pub fn direction_tab_spoken(direction: SyncDirection, changes: Option<u32>) -> String {
    match changes {
        Some(changes) => ryn_text::text!(
            "sync-review-tab-spoken",
            direction = direction_title(direction),
            changes = changes_text(changes)
        ),
        None => direction_title(direction).to_owned(),
    }
}

/// The books that only the device has, as one sentence, for the button that shows them:
/// "1 book on Kobo Libra Colour is not in this library".
pub fn device_only_spoken(count: usize, device: &str) -> String {
    ryn_text::text!("sync-device-only-spoken", count = count, device = device)
}

/// The name of the head of a book in the review: its title and what its line counts,
/// "Middlemarch, 2 changes · 1 kept".
pub fn review_book_spoken(title: &str, summary: &str) -> String {
    if summary.is_empty() {
        return title.to_owned();
    }
    ryn_text::text!("sync-review-book-spoken", title = title, summary = summary)
}

/// The name of a change in the review: its field and its kind, what changes, and its hint,
/// "Progress, changed: 18% to 22%, about page 196". The whole text of a highlight, which
/// the sheet cuts after two lines. Stars are a count. The signs that the sheet shows short
/// are words: "Add · Progress: None to 0% · ~p. 1" sounds like "dot" and "tilde p".
/// A value that the target does not have yet ("None") is left out: the change says the new
/// value. The kind is a word after the field, not the verb of the sheet: "Add Progress: 1%"
/// sounds as if a progress was added, and "Progress" with its capital like a name.
pub fn review_change_spoken(
    kind: ChangeKind,
    field: &str,
    content: &RowContent,
    hint: Option<&RowHint>,
) -> String {
    let label = match kind {
        ChangeKind::Add => ryn_text::text!("sync-review-change-new-spoken", field = field),
        ChangeKind::Update => ryn_text::text!("sync-review-change-changed-spoken", field = field),
        ChangeKind::Delete => ryn_text::text!("sync-review-change-deleted-spoken", field = field),
        ChangeKind::Keep => ryn_text::text!("sync-review-change-kept-spoken", field = field),
    };
    let label = label.as_str();
    let content = content_spoken(content);
    match hint {
        Some(RowHint::After(hint) | RowHint::Warn(hint) | RowHint::Under(hint)) => {
            ryn_text::text!(
                "sync-review-change-spoken-hint",
                label = label,
                content = content.as_str(),
                hint = hint.trim_start_matches(['·', ' '])
            )
        }
        None => ryn_text::text!(
            "sync-review-change-spoken",
            label = label,
            content = content.as_str()
        ),
    }
}

fn content_spoken(content: &RowContent) -> String {
    match content {
        RowContent::Values { old, new, stars } => {
            let value = |v: &str| {
                if *stars {
                    stars_spoken(v)
                } else {
                    value_spoken(v)
                }
            };
            if old == ryn_text::text!("sync-rules-none") {
                return value(new);
            }
            ryn_text::text!(
                "sync-review-values-spoken",
                old = value(old).as_str(),
                new = value(new).as_str()
            )
        }
        RowContent::Quote {
            text,
            note: Some(note),
            ..
        } if crate::reader::find::ends_sentence(text) => ryn_text::text!(
            "sync-review-quote-spoken-ended",
            text = text.as_str(),
            note = quote_note_line(note).as_str()
        ),
        RowContent::Quote {
            text,
            note: Some(note),
            ..
        } => ryn_text::text!(
            "sync-review-quote-spoken",
            text = text.as_str(),
            note = quote_note_line(note).as_str()
        ),
        RowContent::Quote { text, .. } => text.clone(),
        RowContent::Note(text) | RowContent::Kept(text) | RowContent::KeptNote(text) => {
            text.clone()
        }
        RowContent::Word { word, .. } => word.clone(),
        RowContent::Shelf { name, tail } => ryn_text::text!(
            "sync-review-shelf-spoken",
            name = name.as_str(),
            tail = tail.as_str()
        ),
        // The review of a sync with a reading service: the kind of the change says whether
        // the value is new or goes.
        RowContent::Value { text, stars, .. } => {
            if *stars {
                stars_spoken(text)
            } else {
                value_spoken(text)
            }
        }
        RowContent::Review { old, new } => match (old, new) {
            (Some(old), Some(new)) => ryn_text::text!(
                "sync-review-values-spoken",
                old = old.as_str(),
                new = new.as_str()
            ),
            (Some(text), None) | (None, Some(text)) => text.clone(),
            (None, None) => String::new(),
        },
        RowContent::WholeReview { text, note } => format!("{text} {note}"),
    }
}

/// A value of a change as a screen reader says it: its parts with commas, not with the
/// middle dot, and each page in words, "22%, about page 196" for "22% · ~p. 196".
fn value_spoken(value: &str) -> String {
    ryn_text::join_list(value.split(" · ").map(page_spoken))
}

/// A stand-in for the page in the pattern of a page label: no label holds it.
const PAGE_MARK: char = '\u{E000}';

/// A page label of the app as a screen reader says it: "~p. 196" (an estimated page) is
/// "about page 196", "p. 12" (a printed page) is "page 12". Any other part stays. The
/// patterns come from the messages of the labels ([`ryn_api::PageNumber::label`]), so a
/// translation of a label still matches.
fn page_spoken(part: &str) -> String {
    let mark = PAGE_MARK.to_string();
    let estimated = ryn_text::text!("annotation-page-estimated", page = mark.as_str());
    if let Some(page) = filled(&estimated, part) {
        return ryn_text::text!("sync-review-page-estimated-spoken", page = page);
    }
    let printed = ryn_text::text!("annotation-page", page = mark.as_str());
    if let Some(page) = filled(&printed, part) {
        return ryn_text::text!("sync-review-page-spoken", page = page);
    }
    part.to_owned()
}

/// The text in `part` at the place of [`PAGE_MARK`] in `pattern`, if `part` is the pattern
/// with a page in it.
fn filled<'a>(pattern: &str, part: &'a str) -> Option<&'a str> {
    let (before, after) = pattern.split_once(PAGE_MARK)?;
    let page = part.strip_prefix(before)?.strip_suffix(after)?;
    (!page.is_empty() && !page.contains(char::is_whitespace)).then_some(page)
}

/// A rating as a screen reader says it: "4 stars", not the five star signs.
fn stars_spoken(value: &str) -> String {
    let (filled, part, empty) = stars(value);
    if filled + empty == 0 && part == 0 {
        return value.to_owned();
    }
    if part > 0 {
        // "3.75 of 5 stars".
        let quarters = (filled as u8).saturating_mul(ryn_api::rating::QUARTERS) + part;
        return crate::format::rating_words(Some(quarters));
    }
    ryn_text::text!("sync-review-stars-spoken", count = filled)
}

#[cfg(test)]
#[path = "mod_card_spoken_tests.rs"]
mod card_spoken_tests;
#[cfg(test)]
#[path = "mod_device_words_tests.rs"]
mod device_words_tests;
#[cfg(test)]
#[path = "mod_panic_tests.rs"]
mod panic_tests;
#[cfg(test)]
#[path = "mod_review_words_tests.rs"]
mod review_words_tests;
#[cfg(test)]
#[path = "mod_tests.rs"]
mod tests;
#[cfg(test)]
#[path = "mod_visible_texts_tests.rs"]
mod visible_texts_tests;
