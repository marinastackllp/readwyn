pub mod actions;
pub mod option_orders;
pub mod service_review;
pub mod state;

pub use service_review::{
    GoodreadsImportRequest, GoodreadsPreviewReply, GoodreadsPreviewRequest, ServiceChangeRow,
    ServicePreviewReply, ServicePreviewRequest, ServiceReview, ServiceSyncRequest, ServiceTab,
};

pub use state::{
    AppliedSummary, ApplySyncRequest, ConnectFinished, DeviceIdentity, DeviceOption,
    DeviceOptionsApplied, DeviceOptionsRequest, DeviceRename, DevicesApplied, EjectRequest,
    EreadersChanged, EreadersReloaded, ServiceRequest, ServiceSynced, SyncApplied, SyncLoadRequest,
    SyncLoaded, SyncPreviewReply, SyncPreviewRequest, SyncState,
};

use std::path::PathBuf;

use ryn_api::{
    ChangeCount, ChangeKind, DeviceBookInfo, DeviceFeature, DeviceFileFormat, DeviceInfo,
    DeviceOptions, HighlightColor, HighlightVersion, KnownDevice, LeftOutKind, LibraryId,
    RegisteredDevice, ServiceInfo, SyncCounts, SyncDirection, SyncItem, SyncPreview, SyncRecord,
    SyncRow, Timestamp,
};

use crate::format::short_date_on_clock;
use crate::state::{ago, day_month_year, percent, short_date};

#[derive(Debug, Clone, PartialEq)]
pub struct AppliedSync {
    pub library: LibraryId,
    pub device: PathBuf,
    pub direction: SyncDirection,
    pub changes: usize,
    pub unticked: usize,
    pub placed_highlights: u32,
    pub at: Timestamp,
    pub forward: Vec<String>,
}

pub fn direction_title(direction: SyncDirection) -> &'static str {
    match direction {
        SyncDirection::FromDevice => ryn_text::text!("sync-rules-device-app"),
        SyncDirection::ToDevice => ryn_text::text!("sync-rules-app-device"),
    }
}

fn direction_titles() -> [&'static str; 2] {
    [
        direction_title(SyncDirection::FromDevice),
        direction_title(SyncDirection::ToDevice),
    ]
}

/// The no-break spaces beside "→" are not enough: Japanese and Chinese break inside the words of
/// the name.
/// Each message that names a direction goes through this function.
pub fn directions_whole(text: &str) -> String {
    direction_titles()
        .into_iter()
        .fold(text.to_owned(), |text, name| {
            ryn_api::text_units::joined_in(&text, name)
        })
}

pub fn directions_whole_message(text: &'static str) -> &'static str {
    ryn_api::text_units::joined_in_message(text, &direction_titles())
}

pub fn other(direction: SyncDirection) -> SyncDirection {
    match direction {
        SyncDirection::FromDevice => SyncDirection::ToDevice,
        SyncDirection::ToDevice => SyncDirection::FromDevice,
    }
}

pub fn maker_of(device: &DeviceInfo) -> String {
    named_maker(device).unwrap_or_else(|| ryn_text::text!("sync-device").to_owned())
}

/// `None`: take the message for "this device". With the word `sync-device` in the place of a name,
/// Traditional Chinese writes "這台 裝置", with a wrong space.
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

pub fn blocked_message(device: &DeviceInfo) -> Option<(String, String)> {
    let blocked = device.blocked.as_ref()?;
    let maker = maker_of(device);
    let title = match blocked.reason {
        ryn_api::DeviceBlockReason::Busy => ryn_text::text!("sync-blocked-busy", maker = maker),
        ryn_api::DeviceBlockReason::HeldByAnotherProgram => {
            ryn_text::text!("sync-blocked-held", maker = maker)
        }
        ryn_api::DeviceBlockReason::NoPermission | ryn_api::DeviceBlockReason::Failed => {
            ryn_text::text!("sync-blocked-no-permission", maker = maker)
        }
    };
    Some((title, blocked.message.clone()))
}

pub fn blocked_card_line(blocked: &ryn_api::DeviceBlocked) -> String {
    match blocked.reason {
        ryn_api::DeviceBlockReason::Busy => ryn_text::text!("sync-rules-connected-busy"),
        ryn_api::DeviceBlockReason::HeldByAnotherProgram => {
            ryn_text::text!("sync-rules-connected-in-use")
        }
        ryn_api::DeviceBlockReason::NoPermission => {
            ryn_text::text!("sync-rules-connected-no-permission")
        }
        ryn_api::DeviceBlockReason::Failed => ryn_text::text!("sync-rules-connected"),
    }
    .to_owned()
}
pub fn unavailable_title(device: &DeviceInfo) -> String {
    match named_maker(device) {
        Some(maker) => ryn_text::text!("sync-not-available", maker = maker),
        None => ryn_text::text!("sync-not-available-device").to_owned(),
    }
}

pub fn pick_once_text(device: &DeviceInfo) -> String {
    match named_maker(device) {
        Some(maker) => ryn_text::text!("sync-screen-pick-once", maker = maker),
        None => ryn_text::text!("sync-screen-pick-once-device").to_owned(),
    }
}

pub fn changes_text(n: u32) -> String {
    ryn_text::text!("sync-changes", count = n)
}

pub fn in_books_text(n: u32) -> String {
    ryn_text::text!("sync-in-books", count = n)
}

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

pub fn books_synced(n: u32) -> String {
    ryn_text::text!("sync-books-synced", count = n)
}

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

pub fn send_offers_eject(report: &ryn_api::SendReport) -> bool {
    report.skipped.is_empty() && !report.copied.is_empty()
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DirectionCard {
    pub direction: SyncDirection,
    pub title: &'static str,
    pub text: String,
    pub count: Option<ChangeCount>,
    pub count_failed: Option<String>,
    pub done: bool,
    pub next: bool,
    pub carries_nothing: bool,
    pub none_shared: bool,
    pub places: Option<String>,
    pub button: String,
    pub waits: Option<EjectNotice>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EjectNotice {
    pub title: String,
    pub text: String,
}

pub fn eject_notice(books: u32, maker: &str) -> EjectNotice {
    EjectNotice {
        title: ryn_text::text!("sync-eject-to-add", count = books),
        text: ryn_text::text!("sync-device-adding", maker = maker),
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CardFacts<'a> {
    pub maker: &'a str,
    pub known_maker: bool,
    pub kind: ryn_api::DeviceKind,
    pub lacks: &'a [DeviceFeature],
    pub library: &'a str,
    pub books_to_add: u32,
    pub shares_no_book: bool,
    pub placed_highlights: u32,
    pub count_failed: Option<&'a str>,
}

pub fn direction_cards(
    counts: Option<SyncCounts>,
    last: Option<&AppliedSync>,
    facts: &CardFacts,
    now: Timestamp,
) -> [DirectionCard; 2] {
    [SyncDirection::FromDevice, SyncDirection::ToDevice].map(|direction| {
        let count = counts.map(|c| c.of(direction));
        let finds_places = direction == SyncDirection::FromDevice && facts.placed_highlights > 0;
        let applied = last.filter(|l| {
            l.direction == direction
                && !finds_places
                && count.is_none_or(|c| c.changes as usize <= l.unticked)
        });
        let no_changes = count.is_some_and(|c| c.changes == 0);
        let empty = no_changes && !finds_places;
        let carries_nothing = applied.is_none()
            && ryn_api::devices::direction_carries(direction, facts.lacks).is_empty();
        let none_shared = facts.shares_no_book && !carries_nothing && applied.is_none() && empty;
        let failed = facts.count_failed.filter(|_| !carries_nothing);
        let done =
            !carries_nothing && !none_shared && failed.is_none() && (applied.is_some() || empty);
        let next = !done
            && !carries_nothing
            && !none_shared
            && last.is_some_and(|l| l.direction != direction);
        // A Kobo refuses a write while it adds books.
        let blocked = direction == SyncDirection::ToDevice
            && facts.books_to_add > 0
            && applied.is_none()
            && count.is_some_and(|c| c.changes > 0);
        let text = match applied {
            Some(applied) => applied_text(applied, now),
            None if carries_nothing => description(direction, facts),
            None if blocked => description(direction, facts),
            None if next && failed.is_none() => counted_again(last.map_or(&[][..], |l| &l.forward)),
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
            count_failed: failed.map(str::to_owned),
            done,
            next: next && !blocked,
            carries_nothing,
            none_shared,
            places: (no_changes && finds_places).then(|| places_text(facts.placed_highlights)),
            button,
            waits: blocked.then(|| eject_notice(facts.books_to_add, facts.maker)),
        }
    })
}

pub fn offers_a_first_send(cards: &[DirectionCard], library_books: u32) -> bool {
    library_books > 0
        && cards.iter().any(|c| c.none_shared)
        && cards.iter().all(|c| c.none_shared || c.carries_nothing)
}

pub fn direction_to_review(cards: &[DirectionCard]) -> Option<SyncDirection> {
    cards
        .iter()
        .find(|card| {
            card.waits.is_none()
                && !card.done
                && !card.carries_nothing
                && (card.places.is_some() || card.count.is_none_or(|c| c.changes > 0))
        })
        .map(|card| card.direction)
}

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

pub fn places_text(count: u32) -> String {
    ryn_text::text!("sync-review-places", count = count)
}

fn applied_text(applied: &AppliedSync, now: Timestamp) -> String {
    let text = if applied.changes == 0 && applied.placed_highlights > 0 {
        ryn_text::text!("sync-places-found", count = applied.placed_highlights)
    } else {
        ryn_text::text!(
            "sync-applied-ago",
            changes = changes_text(applied.changes as u32),
            when = ago(applied.at, now)
        )
    };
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

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DeviceWell {
    pub title: String,
    pub connection: String,
    pub facts: String,
    /// Not the drawn facts: spoken, "syncing since 2 Dec 2026" sounds like a sync that still runs.
    pub spoken_facts: String,
    pub art: Option<String>,
}

pub fn device_name(
    device: &DeviceInfo,
    registered: Option<&RegisteredDevice>,
    known: Option<&KnownDevice>,
) -> String {
    device.shown_name(registered, known)
}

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

fn clock(at: Timestamp, offset_at: fn(i64) -> i64) -> String {
    let seconds = shift(at, offset_at).0.div_euclid(1000).rem_euclid(86_400);
    format!("{:02}:{:02}", seconds / 3600, (seconds % 3600) / 60)
}

fn shift(t: Timestamp, offset_at: fn(i64) -> i64) -> Timestamp {
    let offset = offset_at(t.0.div_euclid(1000));
    Timestamp(t.0.saturating_add(offset.saturating_mul(1000)))
}

pub fn sync_time(at: Timestamp, now: Timestamp, offset_at: fn(i64) -> i64) -> String {
    match days_before(at, now, offset_at) {
        0 => ryn_text::text!("sync-today-at", time = clock(at, offset_at)),
        1 => ryn_text::text!("sync-yesterday-at", time = clock(at, offset_at)),
        _ => short_date_on_clock(Some(shift(at, offset_at)), shift(now, offset_at)),
    }
}

fn sync_time_in_line(at: Timestamp, now: Timestamp, offset_at: fn(i64) -> i64) -> String {
    match days_before(at, now, offset_at) {
        0 => ryn_text::text!("sync-today-at-in-line", time = clock(at, offset_at)),
        1 => ryn_text::text!("sync-yesterday-at-in-line", time = clock(at, offset_at)),
        _ => short_date_on_clock(Some(shift(at, offset_at)), shift(now, offset_at)),
    }
}

pub fn day_and_time(
    at: Timestamp,
    now: Timestamp,
    offset_at: fn(i64) -> i64,
    in_line: bool,
) -> String {
    match days_before(at, now, offset_at) {
        0 | 1 if in_line => sync_time_in_line(at, now, offset_at),
        0 | 1 => sync_time(at, now, offset_at),
        _ => ryn_text::text!(
            "sync-date-at",
            date = short_date_on_clock(Some(shift(at, offset_at)), shift(now, offset_at)),
            time = clock(at, offset_at)
        ),
    }
}

pub fn sync_day(at: Timestamp, now: Timestamp, offset_at: fn(i64) -> i64) -> String {
    match days_before(at, now, offset_at) {
        0 => ryn_text::text!("sync-today").to_owned(),
        1 => ryn_text::text!("sync-yesterday").to_owned(),
        _ => short_date_on_clock(Some(shift(at, offset_at)), shift(now, offset_at)),
    }
}

fn days_before(at: Timestamp, now: Timestamp, offset_at: fn(i64) -> i64) -> i64 {
    const DAY: i64 = 86_400_000;
    shift(now, offset_at).0.div_euclid(DAY) - shift(at, offset_at).0.div_euclid(DAY)
}

pub fn known_device_line(
    device: &KnownDevice,
    now: Timestamp,
    offset_at: fn(i64) -> i64,
) -> String {
    let mut parts = vec![books_synced(device.books)];
    parts.push(ryn_text::text!(
        "sync-since",
        date = day_month_year(device.first_synced)
    ));
    if let Some(last) = device.last_synced {
        let when = sync_time_in_line(last, now, offset_at);
        parts.push(ryn_text::text!("sync-last-synced", when = when));
    }
    parts.join(" · ")
}

pub fn service_line(
    last_synced: Option<Timestamp>,
    now: Timestamp,
    offset_at: fn(i64) -> i64,
) -> String {
    let what = ryn_text::text!("sync-rules-shelves-ratings-reviews-progress-dates");
    match last_synced {
        Some(at) => ryn_text::text!(
            "sync-service-line",
            what = what,
            when = sync_day(at, now, offset_at)
        ),
        None => what.to_owned(),
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DeviceOptionRow {
    pub option: DeviceOption,
    pub title: &'static str,
    pub hint: &'static str,
    pub on: bool,
    pub ready: bool,
}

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

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ServiceRow {
    pub line: String,
    pub label: String,
}

pub fn service_row(
    service: &ServiceInfo,
    connecting: bool,
    now: Timestamp,
    offset_at: fn(i64) -> i64,
) -> ServiceRow {
    let needs_key = !service.connected && service.developer_key.is_missing();
    let unreadable = crate::settings::state::unreadable_service_line(service);
    let line = if service.connected {
        service_line(service.last_synced, now, offset_at)
    } else if let Some(line) = unreadable.filter(|_| needs_key || !connecting) {
        line.to_owned()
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

pub fn recent_row(
    record: &SyncRecord,
    now: Timestamp,
    offset_at: fn(i64) -> i64,
) -> (String, String, String) {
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
    (sync_time(record.at, now, offset_at), record.title(), result)
}

/// The backend counts with these two options only.
pub fn counts_differ(before: DeviceOptions, after: DeviceOptions) -> bool {
    before.skip_finished_when_reopened != after.skip_finished_when_reopened
        || before.merge != after.merge
}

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

pub fn device_card_button(counts: Option<SyncCounts>) -> &'static str {
    match counts.map(|c| c.total()) {
        Some(0) => ryn_text::text!("window-device-open-sync"),
        _ => ryn_text::text!("window-device-review"),
    }
}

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
    Values {
        old: String,
        new: String,
        stars: bool,
    },
    Quote {
        text: String,
        color: HighlightColor,
        note: Option<String>,
        quiet: bool,
    },
    Note(String),
    Word {
        word: String,
        struck: bool,
    },
    DatedWord {
        word: String,
        old: String,
        new: String,
    },
    Shelf {
        name: String,
        tail: String,
    },
    Kept(String),
    KeptNote(String),
    Value {
        text: String,
        stars: bool,
        struck: bool,
    },
    Review {
        old: Option<String>,
        new: Option<String>,
    },
    WholeReview {
        text: String,
        note: String,
    },
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RowChange {
    pub kind: ChangeKind,
    pub field: &'static str,
    pub content: RowContent,
}

pub fn row_changes(
    row: &SyncRow,
    merge: bool,
    direction: SyncDirection,
    maker: &str,
) -> Vec<RowChange> {
    let (kind, field) = row.change(merge);
    let mut changes = vec![RowChange {
        kind,
        field,
        content: row_content(row, merge, direction, maker),
    }];
    changes.extend(more_changes(row, merge));
    changes
}

pub fn more_changes(row: &SyncRow, merge: bool) -> Vec<RowChange> {
    let mut more = Vec::new();
    let SyncItem::UpdateHighlight {
        text,
        from,
        to,
        new_words,
    } = &row.item
    else {
        return more;
    };
    let note = changes_note(from, to, merge);
    if note && *new_words {
        more.push(RowChange {
            kind: ChangeKind::Update,
            field: ryn_text::text!("sync-item-highlight"),
            content: words_content(text, to.color),
        });
    }
    if (note || *new_words) && from.color != to.color {
        more.push(RowChange {
            kind: ChangeKind::Update,
            field: ryn_text::text!("sync-item-colour"),
            content: colour_content(from.color, to.color),
        });
    }
    more
}

fn changes_note(from: &HighlightVersion, to: &HighlightVersion, merge: bool) -> bool {
    from.note != to.note && !ryn_api::keeps_note(&from.note, &to.note, merge)
}

fn words_content(text: &str, color: HighlightColor) -> RowContent {
    RowContent::Quote {
        text: text.to_owned(),
        color,
        note: None,
        quiet: false,
    }
}

fn colour_content(from: HighlightColor, to: HighlightColor) -> RowContent {
    RowContent::Values {
        old: from.label().to_owned(),
        new: to.label().to_owned(),
        stars: false,
    }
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
        SyncItem::UpdateHighlight { from, to, .. } if changes_note(from, to, merge) => {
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
        SyncItem::UpdateHighlight {
            text,
            to,
            new_words: true,
            ..
        } => words_content(text, to.color),
        SyncItem::UpdateHighlight { from, to, .. } => colour_content(from.color, to.color),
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
        SyncItem::UpdateWord { word, from, to } => RowContent::DatedWord {
            word: word.clone(),
            old: day_month_year(*from),
            new: day_month_year(*to),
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
    After(String),
    Warn(String),
    Under(String),
}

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
                LeftOutKind::AllHighlights => {
                    ryn_text::text!("sync-left-out-all-highlights").to_owned()
                }
                LeftOutKind::AllRatings => ryn_text::text!("sync-left-out-all-ratings").to_owned(),
                LeftOutKind::AllReading => ryn_text::text!("sync-left-out-all-reading").to_owned(),
                LeftOutKind::AllCollections => {
                    ryn_text::text!("sync-left-out-all-collections").to_owned()
                }
                LeftOutKind::AllWords => ryn_text::text!("sync-left-out-all-words").to_owned(),
            };
            (label, row.reason.clone())
        })
        .collect()
}

/// A row without a book names what no sync covers. But a file with a `device_path` can be of a book
/// of the library.
pub fn sides_agree(preview: &SyncPreview) -> bool {
    preview.rows.is_empty()
        && preview.placed_highlights == 0
        && preview.notes.is_empty()
        && preview.left_out_rows.iter().all(|row| {
            let of_one = matches!(
                row.kind,
                LeftOutKind::Word | LeftOutKind::Book | LeftOutKind::Highlight | LeftOutKind::Shelf
            );
            of_one && row.book.is_none() && row.device_path.is_none()
        })
}

pub fn applied_message(
    direction: SyncDirection,
    changes: usize,
    placed_highlights: u32,
    device: &str,
    backed_up: Option<ryn_api::DeviceKind>,
    notice: Option<&str>,
) -> String {
    let only_places = changes == 0 && placed_highlights > 0;
    let changes = changes_text(changes as u32);
    let mut message = match direction {
        _ if only_places => ryn_text::text!("sync-places-found", count = placed_highlights),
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

pub fn review_subtitle(device: &str) -> String {
    ryn_text::text!("sync-review-subtitle", device = device)
}

pub fn change_label(kind: ChangeKind, field: &str) -> String {
    format!("{} · {field}", kind.word())
}

pub fn quote_note_line(note: &str) -> String {
    ryn_text::text!("sync-quote-note", note = note)
}

pub fn writing_alert_title(maker: &str) -> String {
    ryn_text::text!("sync-still-writing", maker = maker)
}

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

pub fn keep_finished_spoken(maker: &str) -> String {
    ryn_text::text!("sync-keep-finished-spoken", maker = maker)
}

pub fn group_kinds_spoken(rows: &[&SyncRow], merge: bool) -> String {
    kinds_spoken(change_kinds(rows.iter().copied(), merge))
}

pub fn review_kinds_spoken(rows: &[SyncRow], merge: bool) -> String {
    let mut kinds = change_kinds(rows.iter(), merge);
    kinds.sort_by_key(|(_, count)| std::cmp::Reverse(*count));
    kinds_spoken(kinds)
}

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
            SyncItem::UpdateHighlight { from, to, .. } if changes_note(from, to, merge) => {
                ChangeWhat::Note
            }
            SyncItem::UpdateHighlight {
                new_words: true, ..
            } => ChangeWhat::Highlight,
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

pub fn direction_spoken(card: &DirectionCard) -> String {
    let text = card.waits.as_ref().map_or(&card.text, |waits| &waits.text);
    if let Some(places) = &card.places {
        return ryn_text::text!(
            "sync-direction-spoken-places",
            places = places.as_str(),
            text = text.as_str()
        );
    }
    if let Some(reason) = &card.count_failed {
        return ryn_text::text!(
            "sync-direction-spoken-count-failed",
            reason = reason.as_str(),
            text = text.as_str()
        );
    }
    match (card.done, card.count) {
        _ if card.carries_nothing => {
            ryn_text::text!("sync-direction-spoken-nothing", text = text.as_str())
        }
        _ if card.none_shared => {
            ryn_text::text!("sync-direction-spoken-none-shared", text = text.as_str())
        }
        (true, _) => ryn_text::text!("sync-direction-spoken-done", text = text.as_str()),
        (false, Some(count)) => ryn_text::text!(
            "sync-direction-spoken-count",
            changes = changes_text(count.changes),
            books = in_books_text(count.books),
            text = text.as_str()
        ),
        (false, None) => {
            ryn_text::text!("sync-direction-spoken-counting", text = text.as_str())
        }
    }
}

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

pub fn device_only_spoken(count: usize, device: &str) -> String {
    ryn_text::text!("sync-device-only-spoken", count = count, device = device)
}

pub fn review_book_spoken(title: &str, summary: &str) -> String {
    if summary.is_empty() {
        return title.to_owned();
    }
    ryn_text::text!("sync-review-book-spoken", title = title, summary = summary)
}

pub fn review_row_spoken(changes: &[RowChange], hint: Option<&RowHint>) -> String {
    let mut spoken = String::new();
    let mut after = hint.cloned();
    for change in changes.iter().rev() {
        spoken = review_change_spoken(change.kind, change.field, &change.content, after.as_ref());
        after = Some(RowHint::Under(spoken.clone()));
    }
    spoken
}

fn review_change_spoken(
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
        RowContent::DatedWord { word, old, new } => {
            let dates = ryn_text::text!(
                "sync-review-values-spoken",
                old = old.as_str(),
                new = new.as_str()
            );
            ryn_text::join_list([word, &dates])
        }
        RowContent::Shelf { name, tail } => ryn_text::text!(
            "sync-review-shelf-spoken",
            name = name.as_str(),
            tail = tail.as_str()
        ),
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

/// A screen reader says "dot" and "tilde p" for "· ~p.".
fn value_spoken(value: &str) -> String {
    ryn_text::join_list(value.split(" · ").map(page_spoken))
}

const PAGE_MARK: char = '\u{E000}';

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

fn filled<'a>(pattern: &str, part: &'a str) -> Option<&'a str> {
    let (before, after) = pattern.split_once(PAGE_MARK)?;
    let page = part.strip_prefix(before)?.strip_suffix(after)?;
    (!page.is_empty() && !page.contains(char::is_whitespace)).then_some(page)
}

fn stars_spoken(value: &str) -> String {
    let (filled, part, empty) = stars(value);
    if filled + empty == 0 && part == 0 {
        return value.to_owned();
    }
    if part > 0 {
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
#[path = "mod_new_words_row_tests.rs"]
mod new_words_row_tests;
#[cfg(test)]
#[path = "mod_note_and_colour_tests.rs"]
mod note_and_colour_tests;
#[cfg(test)]
#[path = "mod_panic_tests.rs"]
mod panic_tests;
#[cfg(test)]
#[path = "mod_review_words_tests.rs"]
mod review_words_tests;
#[cfg(test)]
#[path = "mod_sides_agree_tests.rs"]
mod sides_agree_tests;
#[cfg(test)]
#[path = "mod_tests.rs"]
mod tests;
#[cfg(test)]
#[path = "mod_time_zone_tests.rs"]
pub(crate) mod time_zone_tests;
#[cfg(test)]
#[path = "mod_visible_texts_tests.rs"]
mod visible_texts_tests;
#[cfg(test)]
#[path = "mod_word_dates_tests.rs"]
mod word_dates_tests;
