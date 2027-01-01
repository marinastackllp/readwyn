use ryn_api::{
    AccessRequest, ApiResult, Backend, ConnectedMacs, Connection, GuestSees, Level, LinkState,
    ListenAddress, PairRequest, PairingCode, ServerStatus, Target, Timestamp,
};

use super::notices::OpenTry;
use super::state::{CONNECTION_LOAD, Confirm, SettingsState};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RequestAnswer {
    pub id: String,
    pub at: Timestamp,
    pub allow: bool,
    pub level: Level,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AccessAnswer {
    pub id: String,
    pub allow: bool,
    pub level: Level,
    pub at: Timestamp,
}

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

/// It reads the other two values again: another change can come before this window shows it.
pub fn set_guest_sees(backend: &dyn Backend, change: impl FnOnce(&mut GuestSees)) -> ApiResult<()> {
    let mut sees = backend.server_status()?.guest_sees;
    change(&mut sees);
    backend.set_guest_sees(sees)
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

pub fn typed_address(text: &str) -> Option<String> {
    let address = text.trim();
    (!address.is_empty()).then(|| address.to_owned())
}

pub fn typed_code(text: &str) -> String {
    text.chars().filter(char::is_ascii_digit).collect()
}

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

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MacKind {
    MacBook,
    MacMini,
    Display,
    Mac,
}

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

pub fn code_complete(text: &str) -> bool {
    text.chars().filter(char::is_ascii_digit).count() >= 6
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CodeBoxes {
    pub digits: Vec<char>,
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

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ListenChoice {
    pub text: String,
    pub chosen: bool,
    pub request: ListenRequest,
}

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

pub fn access_set_on(name: &str) -> String {
    ryn_text::text!("settings-devices-set-on", name = name)
}

pub fn found_line(name: &str) -> String {
    ryn_text::text!("settings-devices-found", name = name)
}

pub fn forget_label(name: &str) -> String {
    ryn_text::text!("settings-devices-forget-device", name = name)
}

pub fn ask_to_pair_label(name: &str) -> String {
    ryn_text::text!("settings-devices-ask-to-pair", name = name)
}

pub fn waiting_title(name: &str) -> String {
    ryn_text::text!("settings-devices-waiting-for", name = name)
}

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

pub fn remote_state_spoken(connection: &Connection) -> &'static str {
    if connection.is_unreachable() {
        ryn_text::text!("settings-devices-unreachable-spoken")
    } else {
        ryn_text::text!("settings-devices-connected-spoken")
    }
}

pub fn asked_line(name: &str, asked: Level) -> String {
    ryn_text::text!(
        "settings-devices-asked",
        name = name,
        access = asked.access()
    )
}

pub fn offline_note(name: &str) -> String {
    ryn_text::text!("settings-devices-offline-note", name = name)
}

pub fn asks_for_line(request: &AccessRequest) -> String {
    ryn_text::text!("settings-devices-asks-for", access = request.level.access())
}

pub fn access_request_line(request: &AccessRequest, now: Timestamp) -> String {
    ryn_text::text!(
        "settings-devices-access-request",
        level = request.current.label(),
        when = super::state::requested_when(request.at, now)
    )
}

/// The name and its words are drawn as two short texts, and Orca reads only the words.
pub fn request_row_spoken(request: &PairRequest, now: Timestamp) -> String {
    ryn_text::text!(
        "settings-devices-request-row-spoken",
        name = request.name.as_str(),
        when = super::state::requested_when(request.at, now)
    )
}

pub fn allow_request_spoken(request: &PairRequest) -> String {
    ryn_text::text!(
        "settings-devices-allow-request-spoken",
        number = request.grouped_number(),
        check = request.same_number()
    )
}

pub fn access_request_row_spoken(request: &AccessRequest, now: Timestamp) -> String {
    ryn_text::text!(
        "settings-devices-access-request-row-spoken",
        name = request.name.as_str(),
        access = request.level.access(),
        level = request.current.label(),
        when = super::state::requested_when(request.at, now)
    )
}

/// The drawn level is one word, which Orca does not read.
pub fn your_access_spoken(level: Level) -> String {
    ryn_text::text!(
        "settings-devices-your-access-spoken",
        level = level.label(),
        allows = level.your_access()
    )
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Answered {
    pub id: String,
    pub name: String,
    pub pairing: bool,
    pub allow: bool,
    pub level: Level,
    pub gone: bool,
    pub done: bool,
}

impl Answered {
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

    fn shown_in(&self, macs: &ConnectedMacs) -> bool {
        if self.pairing {
            macs.requests.iter().any(|r| r.id == self.id)
        } else {
            macs.access_requests.iter().any(|r| r.id == self.id)
        }
    }
}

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

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AnswerFocus {
    Device(String),
    PairButton,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ServerWhileRemote {
    pub line: String,
    pub fault: bool,
    pub note: &'static str,
}

pub fn server_while_remote(status: Option<&ServerStatus>) -> ServerWhileRemote {
    let row = |line: &str, note| ServerWhileRemote {
        line: line.to_owned(),
        fault: false,
        note,
    };
    let Some(status) = status.filter(|status| status.enabled) else {
        return row(
            ryn_text::text!("settings-devices-off-while-mac-shows-another"),
            ryn_text::text!("settings-devices-server-shares-libraries-mac-choose"),
        );
    };
    let change = ryn_text::text!("settings-devices-server-while-remote-change");
    if let Some(error) = &status.listen_error {
        ServerWhileRemote {
            fault: true,
            ..row(error, change)
        }
    } else if status.network_paused {
        row(
            ryn_text::text!("settings-devices-on-while-remote-paused"),
            change,
        )
    } else if !status.listen.is_open() {
        row(
            ryn_text::text!("settings-devices-on-while-remote-this-mac-only"),
            change,
        )
    } else {
        row(
            ryn_text::text!("settings-devices-on-while-mac-shows-another"),
            ryn_text::text!("settings-devices-server-shares-libraries-mac-turn-off"),
        )
    }
}

pub fn paired_line(name: &str) -> String {
    ryn_text::text!("settings-devices-paired", name = name)
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AnotherDevice {
    Option {
        line: &'static str,
    },
    Card {
        pending: Option<String>,
        fault: Option<String>,
    },
    Entry {
        code: bool,
        waiting: bool,
    },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ServerSwitch {
    pub on: bool,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ServerParts {
    pub status: bool,
    pub off_note: bool,
    pub network: bool,
    pub listen_error: Option<String>,
    pub reset: Option<ryn_api::DamagedFile>,
    pub warning: Option<String>,
    pub paused: bool,
    pub tray_icon: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ThisMacChoice {
    Confirm(Confirm),
    UseThisMac,
    Chosen,
}

impl SettingsState {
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

    pub fn request_answer(&self, id: String, at: Timestamp, allow: bool) -> RequestAnswer {
        let level = self.request_level(&id);
        RequestAnswer {
            id,
            at,
            allow,
            level,
        }
    }

    pub fn apply_answer(&mut self, tried: &OpenTry, answer: ApiResult<()>) {
        match answer {
            Ok(()) => {
                tried.saved();
                if let Some(answered) = &mut self.answered {
                    answered.done = true;
                }
            }
            Err(error) => tried.refused(&error.message),
        }
    }

    pub fn answer_asked(&mut self, answered: Answered) {
        self.answered = Some(answered);
    }

    pub fn answer_spoken(&self) -> Option<String> {
        self.answered
            .as_ref()
            .filter(|answered| answered.done)
            .map(answered_spoken)
    }

    pub fn answer_focus(&self) -> Option<AnswerFocus> {
        let answered = self.answered.as_ref().filter(|answered| answered.gone)?;
        if self.macs.macs.iter().any(|mac| mac.name == answered.name) {
            Some(AnswerFocus::Device(answered.name.clone()))
        } else {
            Some(AnswerFocus::PairButton)
        }
    }

    pub(crate) fn note_answered_rows(&mut self) {
        if let Some(answered) = &mut self.answered
            && !answered.gone
            && !answered.shown_in(&self.macs)
        {
            answered.gone = true;
        }
    }

    pub fn typed_port(&mut self, text: &str) -> Option<u16> {
        match text.trim().parse::<u16>() {
            Ok(port) => Some(port),
            Err(_) => {
                let wrong = ryn_text::text!("settings-devices-port-number-from-1-65535");
                self.message = Some(wrong.to_owned());
                None
            }
        }
    }

    /// The server shares on the networks of now when the user chooses an address, so this sends the
    /// address of now again.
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

    pub fn can_pair(&self, typed: &str) -> bool {
        !self.pairing_runs && code_complete(typed)
    }

    pub fn begin_pair_with_code(&mut self, typed: &str) -> Option<String> {
        if !self.can_pair(typed) {
            return None;
        }
        self.pairing_runs = true;
        Some(typed_code(typed))
    }

    pub fn begin_pairing(&mut self, level: Level) {
        self.pairing_level = level;
        if self.newly_paired.take().is_some() {
            self.pairing_since = None;
        }
    }

    pub fn apply_pairing_code(&mut self, code: PairingCode) {
        self.pairing_since.get_or_insert(code.made());
        self.pairing = Some(code);
    }

    pub fn end_pairing(&mut self) {
        self.pairing = None;
        self.pairing_since = None;
        self.newly_paired = None;
    }

    pub fn begin_server_switch(&mut self, on: bool) {
        self.server_switch = Some(ServerSwitch { on });
    }

    pub fn apply_server_switch(&mut self, tried: &OpenTry, result: ApiResult<()>) {
        match result {
            Ok(()) => tried.saved(),
            Err(error) => {
                self.server_switch = None;
                tried.refused(&error.message);
            }
        }
    }

    pub fn end_server_switch(&mut self) {
        if let Some(switch) = self.server_switch
            && self.server.as_ref().is_some_and(|s| s.enabled == switch.on)
        {
            self.server_switch = None;
        }
    }

    pub fn server_switch_on(&self) -> bool {
        match self.server_switch {
            Some(switch) => switch.on,
            None => self.server.as_ref().is_some_and(|s| s.enabled),
        }
    }

    pub fn server_switch_line(&self) -> Option<&'static str> {
        self.server_switch.map(|switch| {
            if switch.on {
                ryn_text::text!("settings-devices-starting")
            } else {
                ryn_text::text!("settings-devices-stopping")
            }
        })
    }

    pub fn shows_server_of_this_mac(&self) -> bool {
        !self.connection.shows_another_mac()
    }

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

    pub fn offers_offline_books(&self) -> bool {
        self.connection.effective_level().can_save() || self.offline.books > 0
    }

    pub fn devices_waiting(&self) -> bool {
        !self.connection.shows_another_mac()
            && self
                .server
                .as_ref()
                .is_some_and(|s| s.waiting_requests() > 0)
    }

    pub fn connection_unread(&self) -> bool {
        self.load_errors.contains_key(CONNECTION_LOAD)
    }

    pub fn choose_this_mac(&mut self) -> ThisMacChoice {
        if self.connection.shows_another_mac() {
            let name = self.connection.name.clone();
            ThisMacChoice::Confirm(Confirm::Disconnect { name })
        } else if self.connection.is_remote()
            || self.connection_unread()
            || self.running_connects > 0
        {
            ThisMacChoice::UseThisMac
        } else {
            self.choosing_another = false;
            ThisMacChoice::Chosen
        }
    }

    pub fn this_mac_line(&self) -> Option<String> {
        if self.connection.is_remote() {
            self.this_mac_libraries
                .map(super::state::this_mac_libraries_line)
        } else {
            None
        }
    }

    pub fn another_chosen(&self) -> bool {
        self.connection.is_remote() || self.choosing_another
    }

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
