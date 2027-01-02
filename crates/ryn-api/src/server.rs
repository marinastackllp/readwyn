use std::fmt;
use std::str::FromStr;

use serde::{Deserialize, Serialize};

use crate::{ApiError, GuestSees, Timestamp};

pub const DEFAULT_PORT: u16 = 7313;

pub const RETRY_SECONDS: u64 = 30;

/// The server that has the libraries at the time of [`ServerCalls::chosen_server`].
///
/// [`ServerCalls::chosen_server`]: crate::calls::ServerCalls::chosen_server
pub trait ChosenServer: Send + Sync {
    /// Each call that `work` makes on this thread goes to this server, also after a switch.
    fn run(&self, work: Box<dyn FnOnce() + '_>);

    /// `None`: not known yet.
    fn computer(&self) -> Option<Computer>;
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ServerLink {
    Server,
    Pair,
    MenuBar,
}

impl ServerLink {
    pub fn parse(url: &str) -> Option<ServerLink> {
        match url.strip_prefix("readwyn://")?.trim_end_matches('/') {
            "server" => Some(ServerLink::Server),
            "server/pair" => Some(ServerLink::Pair),
            "server/menu-bar" => Some(ServerLink::MenuBar),
            _ => None,
        }
    }
}

/// A level of a newer version reads as [`Level::Guest`], so it gives no access that the owner did
/// not give.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum Level {
    Guest,
    Reading,
    Admin,
}

impl<'de> Deserialize<'de> for Level {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Level, D::Error> {
        let name = std::borrow::Cow::<str>::deserialize(deserializer)?;
        Ok(match name.as_ref() {
            "reading" => Level::Reading,
            "admin" => Level::Admin,
            _ => Level::Guest,
        })
    }
}

impl Level {
    pub const ALL: [Level; 3] = [Level::Guest, Level::Reading, Level::Admin];

    pub const OF_A_REQUEST: Level = Level::Reading;

    pub fn label(self) -> &'static str {
        match self {
            Level::Guest => ryn_text::text!("server-level-guest"),
            Level::Reading => ryn_text::text!("server-level-read"),
            Level::Admin => ryn_text::text!("server-level-admin"),
        }
    }

    pub fn summary(self) -> &'static str {
        match self {
            Level::Guest => ryn_text::text!("server-level-guest-summary"),
            Level::Reading => ryn_text::text!("server-level-read-summary"),
            Level::Admin => ryn_text::text!("server-level-admin-summary"),
        }
    }

    /// The drawn line of Read starts with "Also", after Guest. But the menu opens on the chosen
    /// level, so Orca would say "Also" first.
    pub fn summary_spoken(self) -> &'static str {
        match self {
            Level::Reading => ryn_text::text!("server-level-read-summary-spoken"),
            Level::Guest | Level::Admin => self.summary(),
        }
    }

    pub fn caution(self) -> Option<&'static str> {
        match self {
            Level::Admin => Some(ryn_text::text!("server-level-admin-caution")),
            Level::Guest | Level::Reading => None,
        }
    }

    pub fn next(self) -> Option<Level> {
        match self {
            Level::Guest => Some(Level::Reading),
            Level::Reading => Some(Level::Admin),
            Level::Admin => None,
        }
    }

    pub fn access(self) -> String {
        ryn_text::text!("server-access", level = self.label())
    }

    pub fn ask_for_next(self) -> Option<String> {
        self.next()
            .map(|next| ryn_text::text!("server-ask-for", access = next.access()))
    }

    pub fn ask_name_for_next(self, name: &str) -> Option<String> {
        self.next()
            .map(|next| ryn_text::text!("server-ask-name-for", name = name, access = next.access()))
    }

    pub fn your_access(self) -> &'static str {
        match self {
            Level::Guest => ryn_text::text!("server-your-access-guest"),
            Level::Reading => ryn_text::text!("server-your-access-read"),
            Level::Admin => ryn_text::text!("server-your-access-admin"),
        }
    }

    pub fn as_str(self) -> &'static str {
        match self {
            Level::Guest => "guest",
            Level::Reading => "reading",
            Level::Admin => "admin",
        }
    }

    pub fn can_save(self) -> bool {
        self >= Level::Reading
    }

    pub fn is_admin(self) -> bool {
        self == Level::Admin
    }

    pub fn sees_stats(self) -> bool {
        self != Level::Guest
    }

    pub fn reads_privately(self) -> bool {
        self == Level::Guest
    }
}

impl fmt::Display for Level {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.label())
    }
}

impl FromStr for Level {
    type Err = ApiError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        Level::ALL
            .into_iter()
            .find(|level| level.as_str() == s)
            // Not UI text: an error for developers.
            .ok_or_else(|| ApiError::invalid(format!("unknown level `{s}`")))
    }
}

/// An address of a newer version reads as [`ListenAddress::ThisMac`], so the server opens to no
/// network that the user did not choose.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Default, Serialize)]
#[serde(rename_all = "kebab-case", tag = "kind", content = "address")]
pub enum ListenAddress {
    #[default]
    ThisMac,
    AllNetworks,
    Network(String),
}

impl<'de> Deserialize<'de> for ListenAddress {
    fn deserialize<D: serde::Deserializer<'de>>(
        deserializer: D,
    ) -> Result<ListenAddress, D::Error> {
        #[derive(Deserialize)]
        struct Tagged {
            kind: String,
            #[serde(default)]
            address: Option<String>,
        }
        let tagged = Tagged::deserialize(deserializer)?;
        Ok(match (tagged.kind.as_str(), tagged.address) {
            ("all-networks", _) => ListenAddress::AllNetworks,
            ("network", Some(ip)) => ListenAddress::Network(ip),
            _ => ListenAddress::ThisMac,
        })
    }
}

impl ListenAddress {
    pub fn ip(&self) -> &str {
        match self {
            ListenAddress::ThisMac => "127.0.0.1",
            ListenAddress::AllNetworks => "0.0.0.0",
            ListenAddress::Network(ip) => ip,
        }
    }

    pub fn is_open(&self) -> bool {
        *self != ListenAddress::ThisMac
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Network {
    pub name: String,
    pub ip: String,
}

impl Network {
    pub fn label(&self) -> String {
        format!("{} · {}", self.name, self.ip)
    }
}

pub fn devices_connected(count: u32) -> String {
    ryn_text::text!("server-devices-connected", count = count)
}

#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct ServerStatus {
    pub enabled: bool,
    pub running: bool,
    pub name: String,
    pub listen: ListenAddress,
    pub port: u16,
    pub addresses: Vec<String>,
    pub networks: Vec<Network>,
    pub connected_macs: u32,
    pub menu_bar_icon: bool,
    pub requests: u32,
    pub listen_error: Option<String>,
    pub show: Option<ShowRequest>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub earlier_shows: Vec<ShowRequest>,
    pub access_requests: u32,
    pub background: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub command_host: Option<u32>,
    #[serde(default)]
    pub network_paused: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[serde(deserialize_with = "crate::newer::known_or_none")]
    pub damaged: Option<DamagedFile>,
    #[serde(default)]
    pub devices_unread: bool,
    #[serde(default)]
    pub guest_sees: GuestSees,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum DamagedFile {
    ServerSettings,
    ServerKey,
    FolderAccess,
    PairedDevices,
    ReaderApps,
}

impl ServerStatus {
    pub fn waiting_requests(&self) -> u32 {
        self.requests + self.access_requests
    }

    pub fn summary(&self) -> String {
        let mut line = devices_connected(self.connected_macs);
        if self.requests > 0 {
            line.push_str(" · ");
            line.push_str(&ryn_text::text!("server-requests", count = self.requests));
        }
        if self.access_requests > 0 {
            line.push_str(" · ");
            line.push_str(&ryn_text::text!(
                "server-access-requests",
                count = self.access_requests
            ));
        }
        line
    }

    pub fn summary_spoken(&self) -> String {
        let mut parts = vec![devices_connected(self.connected_macs)];
        if self.requests > 0 {
            parts.push(ryn_text::text!(
                "server-requests-spoken",
                count = self.requests
            ));
        }
        if self.access_requests > 0 {
            parts.push(ryn_text::text!(
                "server-access-requests-spoken",
                count = self.access_requests
            ));
        }
        parts
            .into_iter()
            .map(|part| ryn_text::text!("server-part-spoken", part = part.as_str()))
            .collect::<Vec<_>>()
            .join(" ")
    }

    pub fn network_of(&self, ip: &str) -> Option<&Network> {
        self.networks.iter().find(|n| n.ip == ip)
    }

    pub fn listen_label(&self) -> String {
        match &self.listen {
            ListenAddress::ThisMac => ryn_text::text!("server-listen-this-mac").to_owned(),
            ListenAddress::AllNetworks => ryn_text::text!("server-listen-all").to_owned(),
            ListenAddress::Network(ip) => self
                .network_of(ip)
                .map_or_else(|| ip.clone(), Network::label),
        }
    }

    pub fn listen_warning(&self) -> Option<String> {
        Some(match &self.listen {
            ListenAddress::ThisMac => return None,
            ListenAddress::AllNetworks => ryn_text::text!("server-listen-warning-all").to_owned(),
            ListenAddress::Network(ip) => match self.network_of(ip) {
                Some(network) => ryn_text::text!(
                    "server-listen-warning-network",
                    network = network.name.as_str()
                ),
                None => ryn_text::text!("server-listen-warning-address", address = ip.as_str()),
            },
        })
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ShowRequest {
    pub id: u64,
    pub url: String,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub more: Vec<String>,
    pub at: Timestamp,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PairedMac {
    pub id: String,
    pub name: String,
    pub level: Level,
    pub connected: bool,
    pub last_connected: Option<Timestamp>,
    pub paired_at: Timestamp,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PairRequest {
    pub id: String,
    pub name: String,
    pub address: String,
    pub number: String,
    pub at: Timestamp,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AccessRequest {
    pub id: String,
    pub name: String,
    pub current: Level,
    pub level: Level,
    pub at: Timestamp,
}

#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct ConnectedMacs {
    pub requests: Vec<PairRequest>,
    pub macs: Vec<PairedMac>,
    pub access_requests: Vec<AccessRequest>,
    pub codes_closed: bool,
}

pub fn too_many_wrong_codes() -> &'static str {
    ryn_text::text!("server-too-many-wrong-codes")
}

impl ConnectedMacs {
    pub fn code_message(&self) -> Option<&'static str> {
        self.codes_closed.then(too_many_wrong_codes)
    }
}

pub const CODE_LIFETIME_MS: i64 = 10 * 60 * 1000;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PairingCode {
    pub code: String,
    pub level: Level,
    pub expires: Timestamp,
    pub name: String,
    pub addresses: Vec<String>,
}

pub fn grouped(digits: &str) -> String {
    if digits.len() == 6 && digits.is_ascii() {
        format!("{} {}", &digits[..3], &digits[3..])
    } else {
        digits.to_owned()
    }
}

impl PairingCode {
    pub fn made(&self) -> Timestamp {
        Timestamp(self.expires.0.saturating_sub(CODE_LIFETIME_MS))
    }

    pub fn grouped(&self) -> String {
        grouped(&self.code)
    }
}

impl PairRequest {
    pub fn grouped_number(&self) -> String {
        grouped(&self.number)
    }

    pub fn has_number(&self, typed: &str) -> bool {
        typed.split_whitespace().collect::<String>() == self.number
    }

    pub fn same_number(&self) -> String {
        same_number(&self.name)
    }
}

pub fn same_number(name: &str) -> String {
    ryn_text::text!("server-same-number", name = name)
}

pub fn sent_nothing() -> &'static str {
    ryn_text::text!("server-sent-nothing")
}

/// A target of a newer version reads as [`Target::ThisMac`], so the app connects to no other Mac
/// that it does not know how to reach.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize)]
#[serde(rename_all = "kebab-case", tag = "kind")]
pub enum Target {
    #[default]
    ThisMac,
    AnotherMac {
        address: String,
    },
}

impl<'de> Deserialize<'de> for Target {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Target, D::Error> {
        #[derive(Deserialize)]
        struct Tagged {
            kind: String,
            #[serde(default)]
            address: Option<String>,
        }
        #[derive(Deserialize)]
        #[serde(untagged)]
        enum Read {
            Tagged(Tagged),
            Other(serde::de::IgnoredAny),
        }
        Ok(match Read::deserialize(deserializer)? {
            Read::Tagged(Tagged {
                kind,
                address: Some(address),
            }) if kind == "another-mac" => Target::AnotherMac { address },
            Read::Tagged(_) | Read::Other(_) => Target::ThisMac,
        })
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum LinkState {
    #[default]
    Connected,
    NeedsPairing,
    Waiting,
    Denied,
    Removed,
    Unreachable,
    NoAnswer,
}

#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct Connection {
    pub target: Target,
    pub state: LinkState,
    pub name: String,
    pub level: Option<Level>,
    pub message: Option<String>,
    pub asked_for: Option<Level>,
    pub headless: bool,
    pub pairing_number: Option<String>,
    pub sent_nothing: bool,
    pub refused_pin: Option<String>,
    #[serde(default)]
    pub guest_sees: GuestSees,
    /// The other computer that `target` names, while the app shows its libraries.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub computer: Option<Computer>,
}

/// The computer that the calls for a library go to. `None` is this computer.
#[derive(Debug, Clone, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct Computer(Option<String>);

impl Computer {
    /// The ID stays when the address of the other computer changes.
    pub fn with_server(server_id: impl Into<String>) -> Self {
        Self(Some(server_id.into()))
    }
}

impl From<&Connection> for Computer {
    fn from(connection: &Connection) -> Self {
        match &connection.target {
            Target::AnotherMac { address } if connection.shows_another_mac() => {
                let known = connection.computer.clone();
                known.unwrap_or_else(|| Self::with_server(address))
            }
            _ => Self::default(),
        }
    }
}

impl Connection {
    pub fn this_mac(name: impl Into<String>) -> Connection {
        Connection {
            target: Target::ThisMac,
            state: LinkState::Connected,
            name: name.into(),
            level: Some(Level::Admin),
            message: None,
            asked_for: None,
            headless: false,
            pairing_number: None,
            sent_nothing: false,
            refused_pin: None,
            guest_sees: GuestSees::default(),
            computer: None,
        }
    }

    pub fn waiting_number(&self) -> Option<(String, String)> {
        if self.state != LinkState::Waiting {
            return None;
        }
        let number = self.pairing_number.as_deref()?;
        Some((grouped(number), same_number(&self.name)))
    }

    pub fn message_note(&self) -> Option<&'static str> {
        self.sent_nothing.then(sent_nothing)
    }

    pub fn pair_title(&self) -> String {
        if self.headless {
            ryn_text::text!("server-pair-title-headless", name = self.name.as_str())
        } else {
            ryn_text::text!("server-pair-title", name = self.name.as_str())
        }
    }

    pub fn pair_hint(&self) -> (String, Option<&'static str>) {
        if self.headless {
            (
                ryn_text::text!("server-pair-hint-headless", name = self.name.as_str()),
                // Not UI text: a command.
                Some("ryn-server code"),
            )
        } else {
            (
                ryn_text::text!("server-pair-hint", name = self.name.as_str()),
                None,
            )
        }
    }

    pub fn is_remote(&self) -> bool {
        matches!(self.target, Target::AnotherMac { .. })
    }

    pub fn shows_another_mac(&self) -> bool {
        self.is_remote() && matches!(self.state, LinkState::Connected | LinkState::Unreachable)
    }

    pub fn sees(&self) -> GuestSees {
        if self.effective_level().can_save() {
            GuestSees::ALL
        } else {
            self.guest_sees
        }
    }

    pub fn effective_level(&self) -> Level {
        if self.shows_another_mac() {
            self.level.unwrap_or(Level::Guest)
        } else {
            Level::Admin
        }
    }

    pub fn is_unreachable(&self) -> bool {
        self.state == LinkState::Unreachable
    }

    pub fn pairs_with_code(&self) -> bool {
        match self.state {
            LinkState::NeedsPairing | LinkState::Removed => true,
            LinkState::Denied => !self.sent_nothing,
            _ => false,
        }
    }

    pub fn must_pair(&self) -> bool {
        self.is_remote() && self.pairs_with_code()
    }

    pub fn can_add_books(&self) -> bool {
        self.effective_level().is_admin() && !self.is_unreachable()
    }

    pub fn converts_books(&self) -> bool {
        self.effective_level().is_admin() && !self.shows_another_mac()
    }

    pub fn is_other_server_than(&self, before: &Connection) -> bool {
        before.target != self.target || before.shows_another_mac() != self.shows_another_mac()
    }

    pub fn is_back_since(&self, before: &Connection) -> bool {
        before.state != LinkState::Connected && self.state == LinkState::Connected
    }

    pub fn checks_at(&self, tick: u64, tick_seconds: u64) -> bool {
        let due = tick.is_multiple_of(RETRY_SECONDS / tick_seconds);
        match self.state {
            LinkState::Waiting => true,
            LinkState::Unreachable => due,
            _ => self.shows_another_mac() && due,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct OfflineBooks {
    pub books: u32,
    pub bytes: u64,
}

impl OfflineBooks {
    pub fn line(&self) -> String {
        ryn_text::text!(
            "server-offline-books",
            count = self.books,
            size = size_label(self.bytes)
        )
    }
}

#[derive(Clone, Copy, PartialEq)]
enum SizeUnit {
    Kb,
    Mb,
    Gb,
}

impl SizeUnit {
    fn of(bytes: u64) -> SizeUnit {
        match bytes {
            0..100_000 => SizeUnit::Kb,
            100_000..1_000_000_000 => SizeUnit::Mb,
            _ => SizeUnit::Gb,
        }
    }

    fn bytes(self) -> f64 {
        match self {
            SizeUnit::Kb => 1e3,
            SizeUnit::Mb => 1e6,
            SizeUnit::Gb => 1e9,
        }
    }

    fn number(self, bytes: u64, tenths_below: f64) -> String {
        let value = bytes as f64 / self.bytes();
        if self == SizeUnit::Kb || value >= tenths_below {
            format!("{:.0}", value.round())
        } else {
            format!("{value:.1}")
        }
    }

    fn label(self, value: String) -> String {
        match self {
            SizeUnit::Kb => ryn_text::text!("server-size-kb", value = value),
            SizeUnit::Mb => ryn_text::text!("server-size-mb", value = value),
            SizeUnit::Gb => ryn_text::text!("server-size-gb", value = value),
        }
    }
}

fn size_label_with(bytes: u64, tenths_below: f64) -> String {
    let unit = SizeUnit::of(bytes);
    // Finder rounds a small file up to 1 KB.
    let bytes = if unit == SizeUnit::Kb {
        bytes.max(1_000)
    } else {
        bytes
    };
    unit.label(unit.number(bytes, tenths_below))
}

pub fn size_label(bytes: u64) -> String {
    size_label_with(bytes, 10.0)
}

const DOWNLOAD_TENTHS_BELOW: f64 = 100.0;

/// With a tenth up to 100, so that the user sees a download move.
pub fn download_size_label(bytes: u64) -> String {
    size_label_with(bytes, DOWNLOAD_TENTHS_BELOW)
}

/// The number of `done` in the unit of the label of `total`: "7.4" for "22.8 MB".
pub fn download_size_done(done: u64, total: u64) -> String {
    SizeUnit::of(total).number(done.min(total), DOWNLOAD_TENTHS_BELOW)
}

/// A translation can join the value and the unit with a no-break space (Polish: "40\u{a0}MB"), so
/// do not split a size label with `split_once(' ')`.
pub fn size_value_and_unit(label: &str) -> Option<(&str, &str)> {
    label.rsplit_once([' ', '\u{a0}'])
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RefusedBook {
    pub library: crate::LibraryId,
    pub book: crate::BookId,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
    /// Each refused change of the book is in a [`crate::RefusedNote`]: the notes have their own
    /// message.
    #[serde(default)]
    pub only_notes: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct PendingChanges {
    pub books: u32,
    pub highlights: u32,
    #[serde(default)]
    pub bookmarks: u32,
    pub words: u32,
}

impl PendingChanges {
    pub fn is_empty(&self) -> bool {
        self.total() == 0
    }

    pub fn total(&self) -> u32 {
        self.books + self.highlights + self.bookmarks + self.words
    }

    pub fn sentence(&self, name: &str) -> Option<String> {
        let mut parts = Vec::new();
        if self.books > 0 {
            parts.push(ryn_text::text!("server-pending-books", count = self.books));
        }
        if self.highlights > 0 {
            parts.push(ryn_text::text!(
                "server-pending-highlights",
                count = self.highlights
            ));
        }
        if self.bookmarks > 0 {
            parts.push(ryn_text::text!(
                "server-pending-bookmarks",
                count = self.bookmarks
            ));
        }
        if self.words > 0 {
            parts.push(ryn_text::text!("server-pending-words", count = self.words));
        }
        let list = match parts.split_last() {
            None => return None,
            Some((last, [])) => last.clone(),
            Some((last, rest)) => {
                ryn_text::text!(
                    "server-list-and",
                    rest = ryn_text::join_list(rest),
                    last = last.as_str()
                )
            }
        };
        Some(
            if parts.len() == 1 && (self.books > 0 || self.total() == 1) {
                ryn_text::text!("server-pending-one", list = list, name = name)
            } else {
                ryn_text::text!("server-pending-many", list = list, name = name)
            },
        )
    }
}

#[cfg(test)]
#[path = "server_tests.rs"]
mod tests;

#[cfg(test)]
#[path = "server_spoken_tests.rs"]
mod spoken_tests;
