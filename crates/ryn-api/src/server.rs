//! Readwyn server: the libraries of one Mac, and the other Macs that pair with it.
//!
//! The server of this Mac holds the libraries. The app shows the libraries of one server
//! at a time: by default the server of this Mac, or the server of another Mac that this
//! Mac paired with. Each paired Mac has a level that decides what it can do.

use std::fmt;
use std::str::FromStr;

use serde::{Deserialize, Serialize};

use crate::{ApiError, Timestamp};

/// The TCP port of the protocol of a new server. The default address is
/// [`ListenAddress::ThisMac`].
pub const DEFAULT_PORT: u16 = 7313;

/// The app tries a server that cannot be reached again after this many seconds.
pub const RETRY_SECONDS: u64 = 30;

/// A `readwyn://` link of the background server: it opens Settings › Other devices.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ServerLink {
    /// `readwyn://server`: the tab.
    Server,
    /// `readwyn://server/pair`: the pairing sheet.
    Pair,
    /// `readwyn://server/menu-bar`: the tab tells how to show the icon of the menu bar.
    MenuBar,
}

impl ServerLink {
    /// The link of `url`, without regard to a slash at the end.
    pub fn parse(url: &str) -> Option<ServerLink> {
        match url.strip_prefix("readwyn://")?.trim_end_matches('/') {
            "server" => Some(ServerLink::Server),
            "server/pair" => Some(ServerLink::Pair),
            "server/menu-bar" => Some(ServerLink::MenuBar),
            _ => None,
        }
    }
}

/// What a paired Mac can do on a server. The labels are Guest, Read, and Admin. A level
/// that this version does not know (of a newer version) reads as [`Level::Guest`], the
/// lowest: a file or a message with it reads, and it gives no access that the owner did
/// not give.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum Level {
    /// Opens and reads books. Each book opens in private reading. Nothing is saved.
    Guest,
    /// "Read": also changes the reading data, highlights, notes, and My Words; marks
    /// books available offline; syncs with a Kobo. The stored name is `reading`.
    Reading,
    /// Everything: also adds, removes, and converts books, edits details, imports,
    /// creates libraries, compacts, connects reading services, pairs Macs, and changes
    /// the settings of Readwyn server.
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

    /// The level that a request gets with Allow until the owner picks another.
    pub const OF_A_REQUEST: Level = Level::Reading;

    pub fn label(self) -> &'static str {
        match self {
            Level::Guest => ryn_text::text!("server-level-guest"),
            Level::Reading => ryn_text::text!("server-level-read"),
            Level::Admin => ryn_text::text!("server-level-admin"),
        }
    }

    /// One line of what a device with this level can do, for the level menu.
    pub fn summary(self) -> &'static str {
        match self {
            Level::Guest => ryn_text::text!("server-level-guest-summary"),
            Level::Reading => ryn_text::text!("server-level-read-summary"),
            Level::Admin => ryn_text::text!("server-level-admin-summary"),
        }
    }

    /// What a screen reader hears of the level in the level menu: a sentence that stands
    /// alone. The drawn line of Read starts with "Also", after Guest, but the menu opens on
    /// the chosen level, so Orca would say "Also" first.
    pub fn summary_spoken(self) -> &'static str {
        match self {
            Level::Reading => ryn_text::text!("server-level-read-summary-spoken"),
            Level::Guest | Level::Admin => self.summary(),
        }
    }

    /// A second line of the level menu that warns about the level, if any.
    pub fn caution(self) -> Option<&'static str> {
        match self {
            Level::Admin => Some(ryn_text::text!("server-level-admin-caution")),
            Level::Guest | Level::Reading => None,
        }
    }

    /// The next level up, if any: what a paired Mac can ask for.
    pub fn next(self) -> Option<Level> {
        match self {
            Level::Guest => Some(Level::Reading),
            Level::Reading => Some(Level::Admin),
            Level::Admin => None,
        }
    }

    /// The level as access: "Read access".
    pub fn access(self) -> String {
        ryn_text::text!("server-access", level = self.label())
    }

    /// The action that asks the server for the next level: "Ask for Read access…".
    pub fn ask_for_next(self) -> Option<String> {
        self.next()
            .map(|next| ryn_text::text!("server-ask-for", access = next.access()))
    }

    /// The same action with the name of the other Mac: "Ask Sid’s iMac for Admin
    /// access…".
    pub fn ask_name_for_next(self, name: &str) -> Option<String> {
        self.next()
            .map(|next| ryn_text::text!("server-ask-name-for", name = name, access = next.access()))
    }

    /// What this Mac can do with this level on the other Mac, for "Your access".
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

    /// True if this level can save reading data, highlights, notes, and My Words.
    pub fn can_save(self) -> bool {
        self >= Level::Reading
    }

    /// True if this level can change books, libraries, and the server.
    pub fn is_admin(self) -> bool {
        self == Level::Admin
    }

    /// True if this level sees stats: stats are reading data, and a Guest device does
    /// not see them (`docs/reading/stats.md`).
    pub fn sees_stats(self) -> bool {
        self != Level::Guest
    }

    /// True if each book opens in private reading: a Guest device saves nothing.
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

/// Where the server listens. An address that this version does not know (of a newer
/// version) reads as [`ListenAddress::ThisMac`], the most closed address: `server.json`
/// with it reads, and the server opens to no network that the user did not choose.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Default, Serialize)]
#[serde(rename_all = "kebab-case", tag = "kind", content = "address")]
pub enum ListenAddress {
    /// Only this Mac (127.0.0.1). The default.
    #[default]
    ThisMac,
    /// All the networks of this Mac (0.0.0.0).
    AllNetworks,
    /// One network of this Mac, by its IP address: the server listens on that address.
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

    /// True if other computers can reach the server: the app then shows a warning.
    pub fn is_open(&self) -> bool {
        *self != ListenAddress::ThisMac
    }
}

/// A network of this Mac, for the address menu of "Network".
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Network {
    /// The name of the network as System Settings › Network shows it, for example
    /// "Wi-Fi" or "Ethernet". If macOS gives no name, the interface name, for example
    /// `en0`.
    pub name: String,
    pub ip: String,
}

impl Network {
    /// "Wi-Fi · 192.168.1.20".
    pub fn label(&self) -> String {
        format!("{} · {}", self.name, self.ip)
    }
}

/// The number of paired devices with a connection now: "No devices connected",
/// "1 device connected", "2 devices connected".
pub fn devices_connected(count: u32) -> String {
    ryn_text::text!("server-devices-connected", count = count)
}

/// The state of the server of this Mac, for Settings › Other devices.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct ServerStatus {
    /// The setting "Readwyn server": the server keeps running after the app quits.
    pub enabled: bool,
    /// The server of this Mac runs now, in the app or in the background.
    pub running: bool,
    pub name: String,
    pub listen: ListenAddress,
    pub port: u16,
    /// The addresses that another Mac can enter, `host:port`. Empty while the server
    /// accepts connections from this Mac only.
    pub addresses: Vec<String>,
    /// The networks of this Mac, for the address menu.
    pub networks: Vec<Network>,
    /// The paired Macs that are connected now.
    pub connected_macs: u32,
    /// The setting "Show the menu bar icon".
    pub menu_bar_icon: bool,
    /// The requests to pair that wait for an answer.
    pub requests: u32,
    /// The listener could not start, for example because the port is in use: the server
    /// of a second user of a Mac cannot listen on port 7313 while the server of the first
    /// user holds it, and the second user chooses another port. The watch of the networks
    /// tries again (`crates/ryn-server/src/server/network_watch.rs`).
    pub listen_error: Option<String>,
    /// A page that the menu bar icon asks the app to show, for example
    /// `readwyn://server/pair`. The ID grows with each request.
    pub show: Option<ShowRequest>,
    /// The access requests that wait for an answer: paired Macs that ask for a higher
    /// level.
    pub access_requests: u32,
    /// The server runs in a process of its own (the background server or the headless
    /// server), so it keeps running after the app quits. False for the server in the app.
    pub background: bool,
    /// The process ID of the command host (`readwyn --cli-host`, `docs/engine/cli.md`, "The
    /// command host"), if the command host holds the libraries. `None` for the app, the
    /// background server, and the headless server.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub command_host: Option<u32>,
    /// Sharing pauses: this Mac is on a network that the user did not share on. The
    /// server does not listen on the network until the user shares on it
    /// (`docs/engine/server.md`, "Sharing pauses on another network").
    #[serde(default)]
    pub network_paused: bool,
    /// The file of this Mac whose message `listen_error` gives, if the file reads but does
    /// not parse: Settings offers "Reset…" for it (`docs/storage.md`, "A reset of a file that
    /// does not parse"). A file of a newer version that this version does not know reads
    /// as `None`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[serde(deserialize_with = "crate::newer::known_or_none")]
    pub damaged: Option<DamagedFile>,
}

/// A file of the app of this computer that reads but does not parse (a newer version wrote
/// it, or it is damaged), and that a reset moves aside: the app then starts that part again
/// with the defaults (`docs/storage.md`, "A reset of a file that does not parse").
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum DamagedFile {
    /// `server.json`: the settings of Readwyn server.
    ServerSettings,
    /// The stored key of the server: the secret `server-identity`.
    ServerKey,
    /// `access.json`: the folders and the e-readers that the user allowed in the App
    /// Sandbox.
    FolderAccess,
}

impl ServerStatus {
    /// The requests of both kinds that wait for the owner.
    pub fn waiting_requests(&self) -> u32 {
        self.requests + self.access_requests
    }

    /// The status line of the menu bar icon and of Settings: "2 devices connected · 1
    /// asks to connect".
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

    /// What a screen reader hears of [`Self::summary`]: the parts in sentences, and each
    /// request with its noun ("No devices connected. 1 device asks to connect."). The drawn
    /// "1 asks to connect" names nobody that asks.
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

    /// The network of an address of this Mac, if it is up now.
    pub fn network_of(&self, ip: &str) -> Option<&Network> {
        self.networks.iter().find(|n| n.ip == ip)
    }

    /// The listening address as the menu of "Network" shows it: "This Mac only", "All
    /// networks", or "Wi-Fi · 192.168.1.20".
    pub fn listen_label(&self) -> String {
        match &self.listen {
            ListenAddress::ThisMac => ryn_text::text!("server-listen-this-mac").to_owned(),
            ListenAddress::AllNetworks => ryn_text::text!("server-listen-all").to_owned(),
            ListenAddress::Network(ip) => self
                .network_of(ip)
                .map_or_else(|| ip.clone(), Network::label),
        }
    }

    /// The warning under "Network" while other computers can reach the server.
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

/// A request of the menu bar icon to the app that runs: show a page.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ShowRequest {
    pub id: u64,
    pub url: String,
    /// More URLs of the same request: the other files of a double click on several files.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub more: Vec<String>,
    /// When the menu bar icon asked.
    pub at: Timestamp,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PairedMac {
    /// The ID of the Mac: its device ID.
    pub id: String,
    pub name: String,
    pub level: Level,
    pub connected: bool,
    pub last_connected: Option<Timestamp>,
    pub paired_at: Timestamp,
}

/// A Mac that asks to pair with the server of this Mac.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PairRequest {
    pub id: String,
    pub name: String,
    /// The network address that the request came from.
    pub address: String,
    /// The pairing number: 6 digits that the Mac that asks shows too. The owner allows
    /// the request only if the two numbers match (`docs/engine/server.md`, "Pairing").
    pub number: String,
    pub at: Timestamp,
}

/// A paired Mac that asks the server of this Mac for a higher level: an access request.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AccessRequest {
    /// The ID of the paired Mac, as in [`PairedMac::id`].
    pub id: String,
    pub name: String,
    pub current: Level,
    /// The level that the Mac asks for. Allow gives it this level.
    pub level: Level,
    pub at: Timestamp,
}

#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct ConnectedMacs {
    pub requests: Vec<PairRequest>,
    pub macs: Vec<PairedMac>,
    /// The access requests, newest first.
    pub access_requests: Vec<AccessRequest>,
    /// Set when the pairing code closed after too many wrong codes, until the owner
    /// makes a new code ([`ConnectedMacs::code_message`]).
    pub codes_closed: bool,
}

/// What Settings › Other devices says while the pairing code is closed after too many
/// wrong codes.
pub fn too_many_wrong_codes() -> &'static str {
    ryn_text::text!("server-too-many-wrong-codes")
}

impl ConnectedMacs {
    /// The message of the pairing code: [`too_many_wrong_codes`] while it is closed.
    pub fn code_message(&self) -> Option<&'static str> {
        self.codes_closed.then(too_many_wrong_codes)
    }
}

/// A pairing code that the server of this Mac shows. Another Mac enters it once.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PairingCode {
    /// Six digits.
    pub code: String,
    /// The level that the Mac gets.
    pub level: Level,
    pub expires: Timestamp,
    /// The name of this Mac.
    pub name: String,
    /// The addresses to enter on the other Mac.
    pub addresses: Vec<String>,
}

/// Six digits in two groups of three: "482 913". Other text stays as it is.
pub fn grouped(digits: &str) -> String {
    if digits.len() == 6 && digits.is_ascii() {
        format!("{} {}", &digits[..3], &digits[3..])
    } else {
        digits.to_owned()
    }
}

impl PairingCode {
    pub fn grouped(&self) -> String {
        grouped(&self.code)
    }
}

impl PairRequest {
    pub fn grouped_number(&self) -> String {
        grouped(&self.number)
    }

    /// What the owner checks before Allow: "Allow only if Sid’s MacBook Air shows the
    /// same number." (`SettingsMacs.dc.html`, `LibraryPairRequest.dc.html`).
    pub fn same_number(&self) -> String {
        same_number(&self.name)
    }
}

/// "Allow only if <name> shows the same number.": the check of a pairing number on the
/// Mac that `name` does not name (`docs/engine/server.md`, "Ask to pair").
pub fn same_number(name: &str) -> String {
    ryn_text::text!("server-same-number", name = name)
}

/// The line under the message of a connection that this Mac closed before it sent
/// anything ([`Connection::sent_nothing`], `PairWrongServer.dc.html`).
pub fn sent_nothing() -> &'static str {
    ryn_text::text!("server-sent-nothing")
}

/// The server that the app shows. A target that this version does not know (of a newer
/// version) reads as [`Target::ThisMac`], the safe side: `connection.json` with it reads,
/// and the app connects to no other Mac that it does not know how to reach. The file keeps
/// the target of the newer version until the user chooses a server (`ryn_host::kept_json`).
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize)]
#[serde(rename_all = "kebab-case", tag = "kind")]
pub enum Target {
    /// The server of this Mac. The default.
    #[default]
    ThisMac,
    /// The server of another Mac, by its address `host:port`.
    AnotherMac { address: String },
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

/// The state of the connection to the server of another Mac.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum LinkState {
    /// The app shows the libraries of the server.
    #[default]
    Connected,
    /// The other Mac needs this Mac to pair: with a code or with a request.
    NeedsPairing,
    /// This Mac asked to pair and waits for Allow on the other Mac.
    Waiting,
    /// The other Mac did not allow this Mac.
    Denied,
    /// The other Mac removed this Mac. It must pair again.
    Removed,
    /// The other Mac cannot be reached now. The books available offline still open.
    Unreachable,
    /// Nothing answered at the address that this Mac tried. This Mac did not connect.
    NoAnswer,
}

/// The server that the app shows, and how this Mac reaches it.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct Connection {
    pub target: Target,
    pub state: LinkState,
    /// The name of the Mac with the libraries: this Mac, or the other Mac once known.
    pub name: String,
    /// The level of this Mac on that server. On the server of this Mac, Admin.
    pub level: Option<Level>,
    /// The last error, for example "The code is not right".
    pub message: Option<String>,
    /// The level that this Mac asked the other Mac for, while the access request waits.
    pub asked_for: Option<Level>,
    /// Set if the other server runs without the app (`ryn-server`): its owner makes a
    /// pairing code with `ryn-server code` (`PairHeadless.dc.html`).
    pub headless: bool,
    /// The pairing number of the request to pair that waits (state `Waiting`): 6 digits
    /// that the other Mac shows with the request too (`docs/engine/server.md`, "Pairing").
    pub pairing_number: Option<String>,
    /// Set if this Mac closed the connection before it sent anything: the device at the
    /// address showed another key than the key that this Mac pinned, or than the key of
    /// the server that took the request to pair (`docs/engine/server.md`, "The pinned server
    /// key"). [`Connection::message_note`] says so under the message.
    pub sent_nothing: bool,
    /// The server ID of the pinned key that refused the device at the address: set with
    /// [`Connection::sent_nothing`] if this Mac paired with that server. Settings then
    /// offers "Forget <name>…", which deletes that pin (`Backend::forget_server`,
    /// `PairWrongServer.dc.html`, `docs/engine/server.md`, "The pinned server key").
    pub refused_pin: Option<String>,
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
        }
    }

    /// While the request to pair waits: the pairing number in two groups of three, and
    /// what the owner of the other Mac checks ("Allow only if Sid’s iMac shows the same
    /// number."), as `PairWaiting.dc.html` shows them.
    pub fn waiting_number(&self) -> Option<(String, String)> {
        if self.state != LinkState::Waiting {
            return None;
        }
        let number = self.pairing_number.as_deref()?;
        Some((grouped(number), same_number(&self.name)))
    }

    /// The line under the message: [`sent_nothing`] if this Mac closed the connection
    /// before it sent anything.
    pub fn message_note(&self) -> Option<&'static str> {
        self.sent_nothing.then(sent_nothing)
    }

    /// The heading of the code entry: the app shows the code, `ryn-server` gives it
    /// (`PairEnter.dc.html`, `PairHeadless.dc.html`).
    pub fn pair_title(&self) -> String {
        if self.headless {
            ryn_text::text!("server-pair-title-headless", name = self.name.as_str())
        } else {
            ryn_text::text!("server-pair-title", name = self.name.as_str())
        }
    }

    /// Where the owner of the other server finds the pairing code: the text, and the
    /// command that follows it as code. The app has it in Settings; a server without a
    /// display makes it with `ryn-server code`.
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

    /// True while the app shows the libraries of another Mac.
    pub fn is_remote(&self) -> bool {
        matches!(self.target, Target::AnotherMac { .. })
    }

    /// True while the app shows the libraries of another Mac: after the pairing
    /// succeeded, also while that Mac cannot be reached. While this Mac pairs, waits for
    /// Allow, or is refused, the app shows the libraries of this Mac.
    pub fn shows_another_mac(&self) -> bool {
        self.is_remote() && matches!(self.state, LinkState::Connected | LinkState::Unreachable)
    }

    /// The level that applies to what the app shows: on another Mac, the level that it
    /// gave this Mac (Guest if it gave none); on the libraries of this Mac, Admin.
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

    /// True while the other device asks this Mac for a code: it does not know this Mac, or
    /// it removed this Mac, which pairs again.
    pub fn pairs_with_code(&self) -> bool {
        matches!(self.state, LinkState::NeedsPairing | LinkState::Removed)
    }

    /// True if another device is chosen and it needs this Mac to pair.
    pub fn must_pair(&self) -> bool {
        self.is_remote() && self.pairs_with_code()
    }

    /// True if this Mac can add books: it has Admin, and the Mac with the libraries can be
    /// reached.
    pub fn can_add_books(&self) -> bool {
        self.effective_level().is_admin() && !self.is_unreachable()
    }

    /// True if this Mac converts the books of a library: only an Admin converts books, and
    /// the server of another Mac converts its own.
    pub fn converts_books(&self) -> bool {
        self.effective_level().is_admin() && !self.shows_another_mac()
    }

    /// True if this connection shows another server than `before`: a new server, a server
    /// that can be reached again, or the libraries of this Mac again after the other Mac
    /// refused this Mac.
    pub fn is_other_server_than(&self, before: &Connection) -> bool {
        before.target != self.target
            || before.shows_another_mac() != self.shows_another_mac()
            || (before.state != LinkState::Connected && self.state == LinkState::Connected)
    }

    /// True if tick number `tick` of a poll that ticks each `tick_seconds` checks the link
    /// to the other Mac: a request that waits checks at each tick; a server that cannot be
    /// reached, and a connected one, every [`RETRY_SECONDS`].
    pub fn checks_at(&self, tick: u64, tick_seconds: u64) -> bool {
        let due = tick.is_multiple_of(RETRY_SECONDS / tick_seconds);
        match self.state {
            LinkState::Waiting => true,
            LinkState::Unreachable => due,
            _ => self.shows_another_mac() && due,
        }
    }
}

/// The books that this Mac keeps "Available offline" from the server of another Mac, in
/// all its libraries. The copy of the open book for the reader does not count.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct OfflineBooks {
    pub books: u32,
    /// The size of the copies on this Mac.
    pub bytes: u64,
}

impl OfflineBooks {
    /// "12 books kept on this Mac · 1.1 GB".
    pub fn line(&self) -> String {
        ryn_text::text!(
            "server-offline-books",
            count = self.books,
            size = size_label(self.bytes)
        )
    }
}

/// A size in units of 1000: "12 KB", "0.9 MB", "245 MB", "1.1 GB". From 100 KB, the
/// size is in MB, as the design shows a book of 0.9 MB. Below 10 units, one decimal;
/// else none. A number with a fraction ("0.8 MB") keeps its full stop in each language.
pub fn size_label(bytes: u64) -> String {
    const KB: f64 = 1000.0;
    let bytes = bytes as f64;
    let (value, gb) = if bytes < 100.0 * KB {
        // Finder rounds a small file up to 1 KB.
        let value = ((bytes / KB).round() as u64).max(1);
        return ryn_text::text!("server-size-kb", value = value.to_string());
    } else if bytes < KB * KB * KB {
        (bytes / (KB * KB), false)
    } else {
        (bytes / (KB * KB * KB), true)
    };
    let value = if value < 10.0 {
        format!("{value:.1}")
    } else {
        format!("{value:.0}")
    };
    if gb {
        ryn_text::text!("server-size-gb", value = value)
    } else {
        ryn_text::text!("server-size-mb", value = value)
    }
}

/// The value and the unit of a size label (`size_label`): "40 MB" gives ("40", "MB"). The
/// label splits at its last space or no-break space: Polish keeps a number with its unit
/// ("40\u{a0}MB"). `None` if the label has neither. Code that splits a size label uses it:
/// a translation can join the value and the unit with a no-break space, so do not write
/// `split_once(' ')`.
pub fn size_value_and_unit(label: &str) -> Option<(&str, &str)> {
    label.rsplit_once([' ', '\u{a0}'])
}

/// A book whose queued change the server of another Mac refused for good when the queue
/// went: the book or the highlight is gone, the level of this Mac does not allow the
/// change, or the change is not valid. The change left the queue, so the app loads the book
/// again from the server and names it in one toast (`docs/features.md`, "Optimistic
/// changes").
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RefusedBook {
    pub library: crate::LibraryId,
    pub book: crate::BookId,
    /// The title of the book in the details that this Mac keeps, if it keeps them.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
}

/// The changes that wait for the server of another Mac while it cannot be reached.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct PendingChanges {
    /// The books with a new reading position or progress.
    pub books: u32,
    /// The highlights and notes that are new, changed, or deleted.
    pub highlights: u32,
    /// The bookmarks that are new or removed.
    #[serde(default)]
    pub bookmarks: u32,
    /// The words saved to My Words.
    pub words: u32,
}

impl PendingChanges {
    pub fn is_empty(&self) -> bool {
        self.total() == 0
    }

    pub fn total(&self) -> u32 {
        self.books + self.highlights + self.bookmarks + self.words
    }

    /// "Progress in 1 book and 3 highlights go to Sid’s iMac when it is back." `None`
    /// if nothing waits.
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
        // "Progress" and one item take "goes"; a list or a plural takes "go".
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
