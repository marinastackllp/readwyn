//! The actions of Settings › Other devices: Readwyn server, the connection to another
//! device, the requests, the paired devices, and the pairing code.

use ryn_api::{
    AccessRequest, ApiResult, Backend, ConnectedMacs, Connection, Level, LinkState, ListenAddress,
    PairRequest, PairingCode, ServerStatus, Target, Timestamp,
};

use super::state::{Confirm, SettingsState};

/// The answer to a request to pair that the list shows.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RequestAnswer {
    pub id: String,
    pub at: Timestamp,
    pub allow: bool,
    pub level: Level,
}

/// The answer to an access request that the list shows.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AccessAnswer {
    pub id: String,
    pub allow: bool,
    pub level: Level,
    pub at: Timestamp,
}

/// Where the server of this Mac listens.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ListenRequest {
    pub address: ListenAddress,
    pub port: u16,
}

pub fn set_server_enabled(backend: &dyn Backend, on: bool) -> ApiResult<()> {
    backend.set_server_enabled(on)
}

pub fn set_menu_bar_icon(backend: &dyn Backend, on: bool) -> ApiResult<()> {
    backend.set_menu_bar_icon(on)
}

pub fn set_listen(backend: &dyn Backend, request: ListenRequest) -> ApiResult<()> {
    backend.set_listen(request.address, request.port)
}

pub fn set_mac_level(backend: &dyn Backend, id: &str, level: Level) -> ApiResult<()> {
    backend.set_mac_level(id, level)
}

pub fn answer_request(backend: &dyn Backend, answer: &RequestAnswer) -> ApiResult<()> {
    backend.answer_request(&answer.id, answer.at, answer.allow, answer.level)
}

pub fn answer_access_request(backend: &dyn Backend, answer: &AccessAnswer) -> ApiResult<()> {
    backend.answer_access_request(&answer.id, answer.allow, answer.level, answer.at)
}

pub fn connect_to(backend: &dyn Backend, address: &str) -> ApiResult<Connection> {
    backend.connect_to(address)
}

pub fn pair_with_code(backend: &dyn Backend, code: &str) -> ApiResult<Connection> {
    backend.pair_with_code(code)
}

pub fn ask_to_pair(backend: &dyn Backend) -> ApiResult<Connection> {
    backend.ask_to_pair()
}

pub fn check_connection(backend: &dyn Backend) -> ApiResult<Connection> {
    backend.check_connection()
}

pub fn ask_for_level(backend: &dyn Backend, level: Level) -> ApiResult<Connection> {
    backend.ask_for_level(level)
}

pub fn forget_server(backend: &dyn Backend, id: &str) -> ApiResult<Connection> {
    backend.forget_server(id)
}

pub fn use_this_mac(backend: &dyn Backend) -> ApiResult<Connection> {
    backend.use_this_mac()
}

pub fn new_pairing_code(backend: &dyn Backend, level: Level) -> ApiResult<PairingCode> {
    backend.new_pairing_code(level)
}

/// The address to connect to from the text of the field. `None` while the field is empty.
pub fn typed_address(text: &str) -> Option<String> {
    let address = text.trim();
    (!address.is_empty()).then(|| address.to_owned())
}

/// The digits of the pairing code in the text of the field.
pub fn typed_code(text: &str) -> String {
    text.chars().filter(char::is_ascii_digit).collect()
}

/// True if the button Connect can start a connection to the address `typed`: the field
/// is not empty, and the connection does not already show that address. An address where
/// nothing answered can be tried again.
pub fn can_connect(connection: &Connection, typed: &str) -> bool {
    let typed = typed.trim();
    let shown = match &connection.target {
        Target::AnotherMac { address } => Some(address.as_str()),
        Target::ThisMac => None,
    };
    let found =
        connection.is_remote() && connection.state != LinkState::NoAnswer && shown == Some(typed);
    !typed.is_empty() && !found
}

/// The kind of a Mac, which chooses the icon of the Mac.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MacKind {
    MacBook,
    MacMini,
    /// An iMac or a display.
    Display,
    /// Another Mac, or a name that gives no kind.
    Mac,
}

/// The kind of a Mac with the name `name`, from the words of the name.
pub fn mac_kind(name: &str) -> MacKind {
    let lower = name.to_lowercase();
    if lower.contains("macbook") {
        MacKind::MacBook
    } else if lower.contains(ryn_text::text!("settings-devices-mac-mini")) {
        MacKind::MacMini
    } else if lower.contains("imac") || lower.contains("display") {
        MacKind::Display
    } else {
        MacKind::Mac
    }
}

/// True if the text of the code field holds the 6 digits of a pairing code: the pairing
/// starts without a press of Pair.
pub fn code_complete(text: &str) -> bool {
    text.chars().filter(char::is_ascii_digit).count() >= 6
}

/// The 6 boxes of the code entry for the text of the code field.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CodeBoxes {
    /// The first 6 digits of the text: box `i` shows digit `i`.
    pub digits: Vec<char>,
    /// The box that takes the next digit. The last box stays current when it is full.
    pub current: usize,
}

pub fn code_boxes(text: &str) -> CodeBoxes {
    let digits: Vec<char> = typed_code(text).chars().take(6).collect();
    let current = digits.len().min(5);
    CodeBoxes { digits, current }
}

pub fn access_answer(request: &AccessRequest, allow: bool) -> AccessAnswer {
    AccessAnswer {
        id: request.id.clone(),
        allow,
        level: request.level,
        at: request.at,
    }
}

/// A choice of the menu of "Network".
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ListenChoice {
    pub text: String,
    /// True if the server listens there now.
    pub chosen: bool,
    /// The request that listens there, on the port of the server.
    pub request: ListenRequest,
}

/// The choices of "Network": this Mac only, all networks, then each network of `status`.
pub fn listen_choices(status: &ServerStatus) -> Vec<ListenChoice> {
    [
        (
            ryn_text::text!("settings-devices-this-mac-only").to_owned(),
            ListenAddress::ThisMac,
        ),
        (
            ryn_text::text!("settings-devices-all-networks").to_owned(),
            ListenAddress::AllNetworks,
        ),
    ]
    .into_iter()
    .chain(
        status
            .networks
            .iter()
            .map(|n| (n.label(), ListenAddress::Network(n.ip.clone()))),
    )
    .map(|(text, address)| ListenChoice {
        text,
        chosen: address == status.listen,
        request: ListenRequest {
            address,
            port: status.port,
        },
    })
    .collect()
}

/// The second line of "Your access": "Set on Sid’s iMac".
pub fn access_set_on(name: &str) -> String {
    ryn_text::text!("settings-devices-set-on", name = name)
}

/// The line under the address when the other device does not know this Mac yet.
pub fn found_line(name: &str) -> String {
    ryn_text::text!("settings-devices-found", name = name)
}

/// The button that forgets the pinned key of a device that refused it.
pub fn forget_label(name: &str) -> String {
    ryn_text::text!("settings-devices-forget-device", name = name)
}

/// The link that asks the other device to allow this Mac without a code.
pub fn ask_to_pair_label(name: &str) -> String {
    ryn_text::text!("settings-devices-ask-to-pair", name = name)
}

/// The title of the well while this Mac waits for Allow on the other device.
pub fn waiting_title(name: &str) -> String {
    ryn_text::text!("settings-devices-waiting-for", name = name)
}

/// The state line of the card of the other device, with its address.
pub fn remote_line(connection: &Connection) -> String {
    let address = match &connection.target {
        Target::AnotherMac { address } => address.clone(),
        Target::ThisMac => String::new(),
    };
    if connection.is_unreachable() {
        ryn_text::text!("settings-devices-unreachable-at", address = address)
    } else {
        ryn_text::text!("settings-devices-connected-at", address = address)
    }
}

/// The state of the other device for a screen reader: the description of "Disconnect…" of
/// its card. It has no address: the card says the address once, and a second time it means
/// nothing to the reader.
pub fn remote_state_spoken(connection: &Connection) -> &'static str {
    if connection.is_unreachable() {
        ryn_text::text!("settings-devices-unreachable-spoken")
    } else {
        ryn_text::text!("settings-devices-connected-spoken")
    }
}

/// The line after a request for the level `asked` to the device `name`.
pub fn asked_line(name: &str, asked: Level) -> String {
    ryn_text::text!(
        "settings-devices-asked",
        name = name,
        access = asked.access()
    )
}

/// The note under the offline books of the device `name`.
pub fn offline_note(name: &str) -> String {
    ryn_text::text!("settings-devices-offline-note", name = name)
}

/// The text after the name in the row of an access request, for example "asks for
/// Admin access". It starts with a no-break space.
pub fn asks_for_line(request: &AccessRequest) -> String {
    ryn_text::text!("settings-devices-asks-for", access = request.level.access())
}

/// The second line of the row of an access request: the level now, and when it asked.
pub fn access_request_line(request: &AccessRequest, now: Timestamp) -> String {
    ryn_text::text!(
        "settings-devices-access-request",
        level = request.current.label(),
        when = super::state::requested_when(request.at, now)
    )
}

/// What a screen reader hears of the row of a request to pair: "Sid’s MacBook Air asks to
/// connect. Just now." The drawn name and its words are two short texts, and Orca reads
/// only the words, without the name.
pub fn request_row_spoken(request: &PairRequest, now: Timestamp) -> String {
    ryn_text::text!(
        "settings-devices-request-row-spoken",
        name = request.name.as_str(),
        when = super::state::requested_when(request.at, now)
    )
}

/// The description of Allow of a request to pair, for a screen reader: the pairing number
/// and what to check, which Tab reaches nowhere else.
pub fn allow_request_spoken(request: &PairRequest) -> String {
    ryn_text::text!(
        "settings-devices-allow-request-spoken",
        number = request.grouped_number(),
        check = request.same_number()
    )
}

/// What a screen reader hears of the row of an access request: "Sid’s iPad asks for Admin
/// access. 5 min ago. Its access now: Read."
pub fn access_request_row_spoken(request: &AccessRequest, now: Timestamp) -> String {
    ryn_text::text!(
        "settings-devices-access-request-row-spoken",
        name = request.name.as_str(),
        access = request.level.access(),
        level = request.current.label(),
        when = super::state::requested_when(request.at, now)
    )
}

/// What a screen reader hears of "Your access": the level and what it allows, "Your access:
/// Read. Read, keep your place, …". The drawn level is one word, which Orca does not read.
pub fn your_access_spoken(level: Level) -> String {
    ryn_text::text!(
        "settings-devices-your-access-spoken",
        level = level.label(),
        allows = level.your_access()
    )
}

/// A request that the owner answered with Allow or Deny, until a new answer. Its row goes
/// with the button that had the focus: the focus then goes to a control that stays
/// ([`SettingsState::answer_focus`]), and a live status says the answer
/// ([`answered_spoken`]).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Answered {
    /// The id of the row: the request to pair, or the paired device of an access request.
    pub id: String,
    /// The name of the device.
    pub name: String,
    /// A request to pair, else an access request.
    pub pairing: bool,
    pub allow: bool,
    /// The level that the device has after the answer.
    pub level: Level,
    /// True once the row of the request left the list.
    pub gone: bool,
    /// True once the answer came back without an error: the live status says it.
    pub done: bool,
}

impl Answered {
    /// The answer `allow` to the request to pair `request`, with the level of its menu.
    pub fn pairing(request: &PairRequest, allow: bool, level: Level) -> Answered {
        Answered {
            id: request.id.clone(),
            name: request.name.clone(),
            pairing: true,
            allow,
            level,
            gone: false,
            done: false,
        }
    }

    /// The answer `allow` to the access request `request`.
    pub fn access(request: &AccessRequest, allow: bool) -> Answered {
        Answered {
            id: request.id.clone(),
            name: request.name.clone(),
            pairing: false,
            allow,
            level: if allow {
                request.level
            } else {
                request.current
            },
            gone: false,
            done: false,
        }
    }

    /// True while the list `macs` still shows the row of the request.
    fn shown_in(&self, macs: &ConnectedMacs) -> bool {
        if self.pairing {
            macs.requests.iter().any(|r| r.id == self.id)
        } else {
            macs.access_requests.iter().any(|r| r.id == self.id)
        }
    }
}

/// The live status after an answer: "Sid’s MacBook Air is paired, with Read access.", "Sid’s
/// MacBook Air is not paired.", "Sid’s iPad now has Admin access.", "Sid’s iPad keeps Read
/// access."
pub fn answered_spoken(answered: &Answered) -> String {
    let name = answered.name.as_str();
    let access = answered.level.access();
    match (answered.pairing, answered.allow) {
        (true, true) => ryn_text::text!(
            "settings-devices-answer-paired-spoken",
            name = name,
            access = access
        ),
        (true, false) => ryn_text::text!("settings-devices-answer-not-paired-spoken", name = name),
        (false, true) => ryn_text::text!(
            "settings-devices-answer-access-spoken",
            name = name,
            access = access
        ),
        (false, false) => ryn_text::text!(
            "settings-devices-answer-access-kept-spoken",
            name = name,
            access = access
        ),
    }
}

/// The control that gets the focus once the row of an answered request went.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AnswerFocus {
    /// The access button of the paired device with this name.
    Device(String),
    /// "Pair a device…".
    PairButton,
}

/// The line and the note of the row "Readwyn server" while the app shows the libraries of
/// another device. The setting keeps its state then (`docs/engine/server.md`): a server that is on
/// still shares the libraries of this Mac, and the line says so
/// (`SettingsRemoteServerOn.dc.html`). `status` is `None` before the status loads.
pub fn server_while_remote(status: Option<&ServerStatus>) -> (&'static str, &'static str) {
    if status.is_some_and(|s| s.enabled) {
        (
            ryn_text::text!("settings-devices-on-while-mac-shows-another"),
            ryn_text::text!("settings-devices-server-shares-libraries-mac-turn-off"),
        )
    } else {
        (
            ryn_text::text!("settings-devices-off-while-mac-shows-another"),
            ryn_text::text!("settings-devices-server-shares-libraries-mac-choose"),
        )
    }
}

/// The foot of the pairing sheet after the device `name` paired.
pub fn paired_line(name: &str) -> String {
    ryn_text::text!("settings-devices-paired", name = name)
}

/// What "Show libraries from" shows for "Another device".
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AnotherDevice {
    /// The option is not chosen. `line` shows under it.
    Option { line: &'static str },
    /// The card of the other device. While the device cannot be reached, `pending` says
    /// what waits to go to it. While it is connected, `fault` is the message of a fault of
    /// this Mac that stopped the changes kept offline (`SettingsRemoteFlushStopped.dc.html`).
    Card {
        pending: Option<String>,
        fault: Option<String>,
    },
    /// The address field, then the code entry if `code`, then the well of the wait for
    /// Allow if `waiting`.
    Entry { code: bool, waiting: bool },
}

/// A change of the switch "Readwyn server" that the status of the server does not show
/// yet. The switch shows the chosen state at once, and the state line says "Starting…" or
/// "Stopping…" (`SettingsMacsStarting.dc.html`). The change ends when a status of the
/// server shows the chosen setting, or when the call fails.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ServerSwitch {
    /// The state that the user chose.
    pub on: bool,
}

/// The parts of the group "Readwyn server" under its switch line, from top to bottom, while
/// the window shows the libraries of this Mac (`SettingsMacs.dc.html`). The group also holds
/// the line "Network" and the checkbox of the icon in the menu bar or the tray: the tab has
/// four groups.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ServerParts {
    /// The note of the server, the note "Only this Mac can reach the server", and "This Mac:
    /// name · address": while the server is on and the switch does not change.
    pub status: bool,
    /// The line "No other device can open the libraries": while the server is off and the
    /// switch does not change.
    pub off_note: bool,
    /// The line "Network": the network menu and the port. It shows once the status loaded.
    pub network: bool,
    /// The message of a failure to listen, under the line "Network", while the switch does
    /// not change.
    pub listen_error: Option<String>,
    /// "Reset…" under the message: the file of the message reads but does not parse
    /// (`SettingsMacsDamaged.dc.html`, `SettingsMacsKeyDamaged.dc.html`). Its alert says
    /// what goes ([`Confirm::ResetFile`]).
    pub reset: Option<ryn_api::DamagedFile>,
    /// The warning of the network, under the line "Network": while the setting is on and
    /// other devices can reach the server.
    pub warning: Option<String>,
    /// The note "Sharing is paused" with the button "Share on this network", under the line
    /// "Network", in place of the warning: while the setting is on, the switch does not
    /// change, and this Mac is on a network that the user did not share on
    /// (`SettingsMacsPaused.dc.html`).
    pub paused: bool,
    /// The checkbox of the icon in the menu bar or the tray: while the setting is on.
    pub tray_icon: bool,
}

/// What a click on "This Mac" in "Show libraries from" does.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ThisMacChoice {
    /// The window shows another device: an alert asks before it disconnects.
    Confirm(Confirm),
    /// The connection to another device ends at once: it did not show its libraries yet.
    UseThisMac,
    /// The window stops the choice of another device. Nothing else changes.
    Chosen,
}

impl SettingsState {
    /// The level that request `id` gets with Allow: the level of its menu, or the level
    /// of a request.
    pub fn request_level(&self, id: &str) -> Level {
        self.request_levels
            .iter()
            .find(|(r, _)| r == id)
            .map_or(Level::OF_A_REQUEST, |(_, level)| *level)
    }

    pub fn set_request_level(&mut self, id: String, level: Level) {
        self.request_levels.retain(|(r, _)| r != &id);
        self.request_levels.push((id, level));
    }

    /// The answer to request `id`, with the level that its menu shows now.
    pub fn request_answer(&self, id: String, at: Timestamp, allow: bool) -> RequestAnswer {
        let level = self.request_level(&id);
        RequestAnswer {
            id,
            at,
            allow,
            level,
        }
    }

    /// Ends an answer to a request. The server refuses an answer if another request
    /// replaced the shown one: its message shows, and the front end loads the requests
    /// again in every case. An answer without an error is said ([`Self::answered`]).
    pub fn apply_answer(&mut self, answer: ApiResult<()>) {
        match answer {
            Ok(()) => {
                if let Some(answered) = &mut self.answered {
                    answered.done = true;
                }
            }
            Err(error) => self.message = Some(error.message),
        }
    }

    /// Notes the row whose request the owner answers now.
    pub fn answer_asked(&mut self, answered: Answered) {
        self.answered = Some(answered);
    }

    /// The live status of the last answer, once it came back without an error.
    pub fn answer_spoken(&self) -> Option<String> {
        self.answered
            .as_ref()
            .filter(|answered| answered.done)
            .map(answered_spoken)
    }

    /// The control that gets the focus once the row of the answered request left the list:
    /// the access button of the device, else "Pair a device…". `None` while the row shows.
    pub fn answer_focus(&self) -> Option<AnswerFocus> {
        let answered = self.answered.as_ref().filter(|answered| answered.gone)?;
        if self.macs.macs.iter().any(|mac| mac.name == answered.name) {
            Some(AnswerFocus::Device(answered.name.clone()))
        } else {
            Some(AnswerFocus::PairButton)
        }
    }

    /// Notes whether the answered request left the list that the window shows now.
    pub(crate) fn note_answered_rows(&mut self) {
        if let Some(answered) = &mut self.answered
            && !answered.gone
            && !answered.shown_in(&self.macs)
        {
            answered.gone = true;
        }
    }

    /// The port in the text of a port field. A text that is no port shows the message
    /// of the port, and gives `None`.
    pub fn typed_port(&mut self, text: &str) -> Option<u16> {
        match text.trim().parse::<u16>() {
            Ok(port) => Some(port),
            Err(_) => {
                self.message =
                    Some(ryn_text::text!("settings-devices-port-number-from-1-65535").to_owned());
                None
            }
        }
    }

    /// The request of the port field of the line "Network". The address stays as it is, or is
    /// this Mac while the status of the server has not come yet.
    /// What "Share on this network" sends: the address and the port of now. The server
    /// shares on the networks of now when the user chooses an address
    /// (`docs/engine/server.md`, "Sharing pauses on another network").
    pub fn share_here_request(&self) -> Option<ListenRequest> {
        let status = self.server.as_ref()?;
        Some(ListenRequest {
            address: status.listen.clone(),
            port: status.port,
        })
    }

    pub fn listen_request(&mut self, text: &str) -> Option<ListenRequest> {
        let port = self.typed_port(text)?;
        let address = self
            .server
            .as_ref()
            .map_or(ListenAddress::ThisMac, |s| s.listen.clone());
        Some(ListenRequest { address, port })
    }

    /// Starts the pairing sheet: the level, and the paired devices when it opens. A device
    /// that is not in that list paired while the sheet was open.
    pub fn begin_pairing(&mut self, level: Level) {
        self.pairing_level = level;
        self.paired_before = self.macs.macs.iter().map(|m| m.id.clone()).collect();
        self.newly_paired = None;
    }

    pub fn apply_pairing_code(&mut self, code: PairingCode) {
        self.pairing = Some(code);
    }

    /// Closes the pairing sheet.
    pub fn end_pairing(&mut self) {
        self.pairing = None;
        self.newly_paired = None;
    }

    /// The user turned Readwyn server on or off. The front end then calls
    /// [`set_server_enabled`].
    pub fn begin_server_switch(&mut self, on: bool) {
        self.server_switch = Some(ServerSwitch { on });
    }

    /// The call of the switch returned. An error ends the change and shows its message.
    /// After a success, the change ends with the next status of the server.
    pub fn apply_server_switch(&mut self, result: ApiResult<()>) {
        if let Err(error) = result {
            self.server_switch = None;
            self.message = Some(error.message);
        }
    }

    /// Ends the change of the switch when the status of the server shows the chosen
    /// setting.
    pub fn end_server_switch(&mut self) {
        if let Some(switch) = self.server_switch
            && self.server.as_ref().is_some_and(|s| s.enabled == switch.on)
        {
            self.server_switch = None;
        }
    }

    /// The state that the switch "Readwyn server" shows: the chosen state while a change
    /// runs, else the setting.
    pub fn server_switch_on(&self) -> bool {
        match self.server_switch {
            Some(switch) => switch.on,
            None => self.server.as_ref().is_some_and(|s| s.enabled),
        }
    }

    /// The state line of the switch while a change runs: "Starting…" or "Stopping…".
    pub fn server_switch_line(&self) -> Option<&'static str> {
        self.server_switch.map(|switch| {
            if switch.on {
                ryn_text::text!("settings-devices-starting")
            } else {
                ryn_text::text!("settings-devices-stopping")
            }
        })
    }

    /// True if Other devices shows the parts of the server of this Mac ("Readwyn server",
    /// "Paired devices", "Reader apps"): until the app shows the libraries of another
    /// device, also after a failed Connect and while this Mac pairs, waits for Allow, or was
    /// refused (`PairEnter.dc.html`).
    pub fn shows_server_of_this_mac(&self) -> bool {
        !self.connection.shows_another_mac()
    }

    /// The parts of the group "Readwyn server" under its switch line. None of them shows
    /// before the status of the server loads, or while the window shows the libraries of
    /// another device.
    pub fn server_parts(&self) -> ServerParts {
        let Some(status) = self
            .server
            .as_ref()
            .filter(|_| self.shows_server_of_this_mac())
        else {
            return ServerParts::default();
        };
        let steady = self.server_switch.is_none();
        let on = self.server_switch_on();
        let paused = steady && status.enabled && status.network_paused;
        ServerParts {
            status: steady && on,
            off_note: steady && !on,
            network: true,
            listen_error: status.listen_error.clone().filter(|_| steady),
            reset: status
                .damaged
                .filter(|_| steady && status.listen_error.is_some()),
            warning: status
                .listen_warning()
                .filter(|_| status.enabled && !paused),
            paused,
            tray_icon: status.enabled,
        }
    }

    /// True if the tab Other devices shows its mark: a request waits, and the window shows
    /// the libraries of this Mac.
    pub fn devices_waiting(&self) -> bool {
        !self.connection.shows_another_mac()
            && self
                .server
                .as_ref()
                .is_some_and(|s| s.waiting_requests() > 0)
    }

    /// A click on "This Mac" in "Show libraries from". While the window shows the libraries
    /// of this Mac, the choice of another device stops here.
    pub fn choose_this_mac(&mut self) -> ThisMacChoice {
        if self.connection.is_remote() {
            if self.connection.shows_another_mac() {
                let name = self.connection.name.clone();
                ThisMacChoice::Confirm(Confirm::Disconnect { name })
            } else {
                ThisMacChoice::UseThisMac
            }
        } else {
            self.choosing_another = false;
            ThisMacChoice::Chosen
        }
    }

    /// The line under "This Mac": the number of its libraries, while the window shows
    /// another device.
    pub fn this_mac_line(&self) -> Option<String> {
        if self.connection.is_remote() {
            self.this_mac_libraries
                .map(super::state::this_mac_libraries_line)
        } else {
            None
        }
    }

    /// True if "Another device" is chosen in "Show libraries from".
    pub fn another_chosen(&self) -> bool {
        self.connection.is_remote() || self.choosing_another
    }

    /// What "Show libraries from" shows for "Another device".
    pub fn another_device(&self) -> AnotherDevice {
        let connection = &self.connection;
        let remote = connection.is_remote();
        if !self.another_chosen() {
            let enabled = self.server.as_ref().is_some_and(|s| s.enabled);
            let line = if enabled {
                ryn_text::text!("settings-devices-read-from-device-that-keeps")
            } else {
                ryn_text::text!("settings-devices-works-while-server-off")
            };
            return AnotherDevice::Option { line };
        }
        match connection.state {
            LinkState::Connected | LinkState::Unreachable if remote => AnotherDevice::Card {
                pending: if connection.is_unreachable() {
                    self.pending.sentence(&connection.name)
                } else {
                    None
                },
                fault: connection
                    .message
                    .clone()
                    .filter(|_| !connection.is_unreachable()),
            },
            _ => AnotherDevice::Entry {
                code: connection.must_pair(),
                waiting: remote && connection.state == LinkState::Waiting,
            },
        }
    }
}

#[cfg(test)]
#[path = "devices_tests.rs"]
mod tests;
