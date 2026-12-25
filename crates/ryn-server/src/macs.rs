//! If `macs.json` cannot keep what the owner allowed, the request stays open.

use ryn_text::text;
use std::collections::HashMap;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use ryn_api::server::CODE_LIFETIME_MS;
use ryn_api::{
    AccessRequest, ApiError, ApiResult, ConnectedMacs, Level, PairRequest, PairedMac, PairingCode,
    Timestamp,
};
use ryn_protocol::keys::{self, PublicKey, Signature};
use ryn_protocol::tls::Exporter;
use ryn_protocol::wire::{MacStatus, Standing};
use serde::{Deserialize, Serialize};

/// The wrong proofs from one address after which it cannot pair until the owner makes a new code.
pub const MAX_WRONG_CODES_PER_ADDRESS: u32 = 5;
/// The wrong proofs from all addresses after which the open code closes.
pub const MAX_WRONG_CODES: u32 = 50;
pub const REQUEST_LIFETIME_MS: i64 = 24 * 60 * 60 * 1000;
/// A flood of new Mac IDs cannot grow the memory. The last place is for an address that has no
/// request.
pub const MAX_REQUESTS: usize = 20;
/// One device cannot fill the list.
pub const MAX_REQUESTS_PER_ADDRESS: usize = 3;
/// Each stored request has a new random pairing number. A peer in the middle that asks until a
/// number matches gets at most 50 tries of 10^6 for each answer of the owner.
pub const MAX_ASKS: u32 = 50;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MacRecord {
    pub id: String,
    pub name: String,
    pub level: Level,
    pub public_key: PublicKey,
    pub paired_at: Timestamp,
    #[serde(default)]
    pub last_connected: Option<Timestamp>,
}

/// A new pairing of the same Mac is a new record: it does not keep the keys of a newer version.
const MACS_LISTS: ryn_core::kept_json::Lists = ryn_core::kept_json::Lists {
    ids: &["id", "paired_at"],
};

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
struct MacsFile {
    #[serde(default)]
    macs: Vec<MacRecord>,
    #[serde(default)]
    removed: Vec<String>,
}

#[derive(Debug, Clone)]
struct OpenCode {
    code: String,
    level: Level,
    expires: Timestamp,
}

#[derive(Debug, Clone)]
struct Request {
    id: String,
    name: String,
    address: String,
    public_key: PublicKey,
    number: String,
    at: Timestamp,
}

#[derive(Debug, Clone)]
struct AccessAsk {
    id: String,
    level: Level,
    at: Timestamp,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PairError {
    WrongCode,
    NoCode,
    Blocked,
    Save(String),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Asked {
    Waits,
    Full,
    Taken,
}

#[derive(Debug)]
pub struct Macs {
    path: PathBuf,
    file: MacsFile,
    code: Option<OpenCode>,
    wrong_by_address: HashMap<String, u32>,
    wrong_codes: u32,
    runs_by_address: HashMap<String, u32>,
    runs: u32,
    codes_closed: bool,
    requests: Vec<Request>,
    denied: HashMap<String, PublicKey>,
    access: Vec<AccessAsk>,
    access_denied: HashMap<String, Level>,
    sessions: HashMap<String, u32>,
    request_ats: HashMap<String, Timestamp>,
    access_ats: HashMap<String, Timestamp>,
    asks: u32,
    first_ask: Option<Timestamp>,
    closed: bool,
    unread: Option<ApiError>,
}

impl Macs {
    pub fn load(path: &Path) -> ApiResult<Macs> {
        let file: MacsFile = match fs::read(path) {
            Ok(bytes) => serde_json::from_slice(&bytes)
                .map_err(|_| ryn_core::config::unreadable_file_error(path))?,
            Err(e) if e.kind() == io::ErrorKind::NotFound => MacsFile::default(),
            Err(e) => return Err(ryn_api::fault::io_error(path, &e)),
        };
        Ok(Macs::of(path, file, None))
    }

    /// If the file does not read, the list is empty and refuses each change: see [`Macs::unread`].
    pub fn open(path: &Path) -> Macs {
        Macs::load(path).unwrap_or_else(|error| Macs::of(path, MacsFile::default(), Some(error)))
    }

    fn of(path: &Path, file: MacsFile, unread: Option<ApiError>) -> Macs {
        Macs {
            path: path.to_owned(),
            file,
            code: None,
            wrong_by_address: HashMap::new(),
            wrong_codes: 0,
            runs_by_address: HashMap::new(),
            runs: 0,
            codes_closed: false,
            requests: Vec::new(),
            denied: HashMap::new(),
            access: Vec::new(),
            access_denied: HashMap::new(),
            sessions: HashMap::new(),
            request_ats: HashMap::new(),
            access_ats: HashMap::new(),
            asks: 0,
            first_ask: None,
            closed: false,
            unread,
        }
    }

    pub fn unread(&self) -> Option<&ApiError> {
        self.unread.as_ref()
    }

    pub fn read_again(&mut self) -> bool {
        if self.unread.is_some() && !self.closed {
            *self = Macs::open(&self.path.clone());
        }
        self.unread.is_none()
    }

    pub fn reset(&mut self, at: Timestamp) -> ApiResult<()> {
        if self.closed {
            return Err(ryn_core::libraries_closed());
        }
        let done = ryn_core::config::reset_unparsed_file(
            &self.path,
            |bytes| serde_json::from_slice::<MacsFile>(bytes).is_ok(),
            b"{}",
            at,
        );
        self.read_again();
        done.map(|_| ())
    }

    /// The process that takes the libraries reads the file as it is now: a later write of this
    /// process would undo its changes.
    pub fn close(&mut self) {
        self.closed = true;
    }

    fn writable(&self) -> ApiResult<()> {
        if self.closed {
            return Err(ryn_core::libraries_closed());
        }
        self.unread.clone().map_or(Ok(()), Err)
    }

    fn save(&self) -> ApiResult<()> {
        self.write(&self.file, &[])
    }

    fn write(&self, file: &MacsFile, set: &[String]) -> ApiResult<()> {
        self.writable()?;
        let json = ryn_core::kept_json::bytes_over(&self.path, file, MACS_LISTS, set)
            .map_err(|e| ApiError::other(format!("{}: {e}", self.path.display())))?;
        ryn_api::fs_temp::replace(&self.path, &json)
            .map_err(|e| ryn_api::fault::io_error(&self.path, &e))
    }

    fn change_file(&mut self, change: impl FnOnce(&mut MacsFile)) -> ApiResult<()> {
        self.set_in_file(Vec::new(), change)
    }

    fn set_in_file(
        &mut self,
        set: Vec<String>,
        change: impl FnOnce(&mut MacsFile),
    ) -> ApiResult<()> {
        let mut file = self.file.clone();
        change(&mut file);
        self.write(&file, &set)?;
        self.file = file;
        Ok(())
    }

    pub fn get(&self, id: &str) -> Option<&MacRecord> {
        self.file.macs.iter().find(|m| m.id == id)
    }

    fn drop_expired(&mut self, now: Timestamp) {
        if self.code.as_ref().is_some_and(|c| c.expires <= now) {
            self.code = None;
            self.forget_runs();
        }
        self.requests
            .retain(|r| now.0 - r.at.0 < REQUEST_LIFETIME_MS);
        self.access.retain(|r| now.0 - r.at.0 < REQUEST_LIFETIME_MS);
    }

    pub fn status(&mut self, id: &str, now: Timestamp) -> MacStatus {
        self.drop_expired(now);
        if self.get(id).is_some() {
            MacStatus::Paired
        } else if self.requests.iter().any(|r| r.id == id) {
            MacStatus::Waiting
        } else if self.denied.contains_key(id) {
            MacStatus::Denied
        } else if self.file.removed.iter().any(|r| r == id) {
            MacStatus::Removed
        } else {
            MacStatus::Unknown
        }
    }

    pub fn new_code(&mut self, level: Level, now: Timestamp) -> (String, Timestamp) {
        self.drop_expired(now);
        let mut code = keys::random_code();
        while self.code.as_ref().is_some_and(|c| c.code == code) {
            code = keys::random_code();
        }
        let expires = Timestamp(now.0 + CODE_LIFETIME_MS);
        self.code = Some(OpenCode {
            code: code.clone(),
            level,
            expires,
        });
        self.wrong_by_address.clear();
        self.wrong_codes = 0;
        self.forget_runs();
        self.codes_closed = false;
        (code, expires)
    }

    /// The run counts as a wrong proof until [`Macs::wrong_code`], [`Macs::release_code`], or
    /// [`Macs::pair_with_code`] ends it: runs that start at once cannot exceed the limits.
    pub fn code_for(&mut self, address: &str, now: Timestamp) -> Result<String, PairError> {
        let code = self.check_code(address, true, now)?;
        *self.runs_by_address.entry(address.to_owned()).or_default() += 1;
        self.runs = self.runs.saturating_add(1);
        Ok(code)
    }

    fn check_code(
        &mut self,
        address: &str,
        runs: bool,
        now: Timestamp,
    ) -> Result<String, PairError> {
        self.drop_expired(now);
        let code = self.code.as_ref().ok_or(PairError::NoCode)?;
        let (runs_of_address, runs_in_all) = if runs {
            (
                self.runs_by_address.get(address).copied().unwrap_or(0),
                self.runs,
            )
        } else {
            (0, 0)
        };
        let of_address = self
            .wrong_by_address
            .get(address)
            .copied()
            .unwrap_or(0)
            .saturating_add(runs_of_address);
        if of_address >= MAX_WRONG_CODES_PER_ADDRESS
            || self.wrong_codes.saturating_add(runs_in_all) >= MAX_WRONG_CODES
        {
            return Err(PairError::Blocked);
        }
        Ok(code.code.clone())
    }

    fn end_run(&mut self, address: &str, code: &str) {
        if self.code.as_ref().is_none_or(|c| c.code != code) {
            return;
        }
        if let Some(runs) = self.runs_by_address.get_mut(address) {
            *runs = runs.saturating_sub(1);
            if *runs == 0 {
                self.runs_by_address.remove(address);
            }
            self.runs = self.runs.saturating_sub(1);
        }
    }

    fn forget_runs(&mut self) {
        self.runs_by_address.clear();
        self.runs = 0;
    }

    pub fn wrong_code(&mut self, address: &str, code: &str, now: Timestamp) {
        self.drop_expired(now);
        if self.code.as_ref().is_none_or(|c| c.code != code) {
            return;
        }
        self.end_run(address, code);
        let wrong = self.wrong_by_address.entry(address.to_owned()).or_default();
        *wrong = wrong.saturating_add(1);
        self.wrong_codes = self.wrong_codes.saturating_add(1);
        if self.wrong_codes >= MAX_WRONG_CODES {
            self.code = None;
            self.forget_runs();
            self.codes_closed = true;
        }
    }

    pub fn release_code(&mut self, address: &str, code: &str, now: Timestamp) {
        self.drop_expired(now);
        self.end_run(address, code);
    }

    pub fn codes_closed(&self) -> bool {
        self.codes_closed
    }

    pub fn pair_with_code(
        &mut self,
        id: &str,
        name: &str,
        public_key: &PublicKey,
        address: &str,
        code: &str,
        now: Timestamp,
    ) -> Result<Level, PairError> {
        self.drop_expired(now);
        self.end_run(address, code);
        if self.check_code(address, false, now)? != code {
            return Err(PairError::NoCode);
        }
        let level = self
            .code
            .as_ref()
            .map(|c| c.level)
            .ok_or(PairError::NoCode)?;
        self.add(id, name, public_key, level, now, now)
            .map_err(|e| PairError::Save(e.message))?;
        self.code = None;
        self.wrong_by_address.clear();
        self.wrong_codes = 0;
        self.forget_runs();
        Ok(level)
    }

    fn add(
        &mut self,
        id: &str,
        name: &str,
        public_key: &PublicKey,
        level: Level,
        now: Timestamp,
        connected: Timestamp,
    ) -> ApiResult<()> {
        self.change_file(|file| {
            file.macs.retain(|m| m.id != id);
            file.removed.retain(|r| r != id);
            file.macs.push(MacRecord {
                id: id.to_owned(),
                name: shown_name(name, id),
                level,
                public_key: public_key.clone(),
                paired_at: now,
                last_connected: Some(connected),
            });
        })?;
        self.requests.retain(|r| r.id != id);
        self.denied.remove(id);
        // The owner would else allow an access request of an earlier key of this ID for the new
        // key.
        self.access.retain(|r| r.id != id);
        self.access_denied.remove(id);
        Ok(())
    }

    /// A request of the same Mac ID with another key does not replace the waiting one: the owner
    /// may have seen its number.
    pub fn ask(
        &mut self,
        id: &str,
        name: &str,
        address: &str,
        public_key: &PublicKey,
        number: &str,
        now: Timestamp,
    ) -> Asked {
        self.drop_expired(now);
        if self
            .requests
            .iter()
            .any(|r| r.id == id && r.public_key != *public_key)
        {
            return Asked::Taken;
        }
        if self
            .first_ask
            .is_some_and(|first| now.0.saturating_sub(first.0) >= REQUEST_LIFETIME_MS)
        {
            self.asks = 0;
            self.first_ask = None;
        }
        if self.asks >= MAX_ASKS {
            return Asked::Full;
        }
        let again = self.requests.iter().any(|r| r.id == id);
        let from_address = self
            .requests
            .iter()
            .filter(|r| r.id != id && r.address == address)
            .count();
        let replaces = from_address >= MAX_REQUESTS_PER_ADDRESS;
        let places = if from_address > 0 {
            MAX_REQUESTS - 1
        } else {
            MAX_REQUESTS
        };
        if !again && !replaces && self.requests.len() >= places {
            return Asked::Full;
        }
        self.requests.retain(|r| r.id != id);
        if replaces && let Some(oldest) = self.requests.iter().position(|r| r.address == address) {
            self.requests.remove(oldest);
        }
        self.denied.remove(id);
        if self.asks == 0 {
            self.first_ask = Some(now);
        }
        self.asks = self.asks.saturating_add(1);
        let at = next_at(&mut self.request_ats, id, now);
        self.requests.push(Request {
            id: id.to_owned(),
            name: shown_name(name, id),
            address: address.to_owned(),
            public_key: public_key.clone(),
            number: number.to_owned(),
            at,
        });
        Asked::Waits
    }

    pub fn answer(&mut self, id: &str, allow: bool, level: Level, now: Timestamp) -> ApiResult<()> {
        self.writable()?;
        self.drop_expired(now);
        let Some(index) = self.requests.iter().position(|r| r.id == id) else {
            return Err(ApiError::not_found(text!("server-request-not-open")));
        };
        if allow {
            let request = self.requests[index].clone();
            self.add(
                &request.id,
                &request.name,
                &request.public_key,
                level,
                now,
                request.at,
            )?;
        } else {
            let request = self.requests.remove(index);
            self.denied.insert(request.id, request.public_key);
        }
        self.asks = 0;
        self.first_ask = None;
        Ok(())
    }

    pub fn answer_shown(
        &mut self,
        id: &str,
        at: Timestamp,
        allow: bool,
        level: Level,
        now: Timestamp,
    ) -> ApiResult<()> {
        self.writable()?;
        self.drop_expired(now);
        let Some(request) = self.requests.iter().find(|r| r.id == id) else {
            return Err(ApiError::not_found(text!("server-request-not-open")));
        };
        if request.at != at {
            return Err(ApiError::invalid(text!("server-request-changed")));
        }
        self.answer(id, allow, level, now)
    }

    pub fn set_level(&mut self, id: &str, level: Level) -> ApiResult<()> {
        self.writable()?;
        if self.get(id).is_none() {
            return Err(ApiError::not_found(text!("server-mac-not-paired")));
        }
        let set = (self.file.macs.iter().enumerate())
            .filter(|(_, m)| m.id == id)
            .map(|(i, _)| format!("/macs/{i}/level"))
            .collect();
        self.set_in_file(set, |file| {
            for mac in file.macs.iter_mut().filter(|m| m.id == id) {
                mac.level = level;
            }
        })?;
        self.access.retain(|r| r.id != id);
        self.access_denied.remove(id);
        Ok(())
    }

    pub fn remove(&mut self, id: &str) -> ApiResult<()> {
        self.writable()?;
        if self.get(id).is_none() {
            return Err(ApiError::not_found(text!("server-mac-not-paired")));
        }
        self.change_file(|file| {
            file.macs.retain(|m| m.id != id);
            if !file.removed.iter().any(|r| r == id) {
                file.removed.push(id.to_owned());
            }
        })?;
        self.access.retain(|r| r.id != id);
        self.access_denied.remove(id);
        Ok(())
    }

    pub fn ask_access(&mut self, id: &str, level: Level, now: Timestamp) -> ApiResult<()> {
        self.drop_expired(now);
        let current = self
            .level(id)
            .ok_or_else(|| ApiError::not_found(text!("server-mac-not-paired")))?;
        if level <= current {
            return Err(ApiError::invalid(text!(
                "server-has-access-already",
                access = current.access()
            )));
        }
        let at = next_at(&mut self.access_ats, id, now);
        self.access.retain(|r| r.id != id);
        self.access_denied.remove(id);
        self.access.push(AccessAsk {
            id: id.to_owned(),
            level,
            at,
        });
        Ok(())
    }

    pub fn answer_access(&mut self, id: &str, allow: bool, now: Timestamp) -> ApiResult<()> {
        self.writable()?;
        self.drop_expired(now);
        let Some(index) = self.access.iter().position(|r| r.id == id) else {
            return Err(ApiError::not_found(text!("server-request-not-open")));
        };
        if allow {
            self.set_level(id, self.access[index].level)
        } else {
            let ask = self.access.remove(index);
            self.access_denied.insert(ask.id, ask.level);
            Ok(())
        }
    }

    pub fn answer_access_shown(
        &mut self,
        id: &str,
        allow: bool,
        level: Level,
        at: Timestamp,
        now: Timestamp,
    ) -> ApiResult<()> {
        self.writable()?;
        self.drop_expired(now);
        let Some(ask) = self.access.iter().find(|r| r.id == id) else {
            return Err(ApiError::not_found(text!("server-request-not-open")));
        };
        if ask.level != level || ask.at != at {
            return Err(ApiError::invalid(text!("server-request-changed")));
        }
        self.answer_access(id, allow, now)
    }

    pub fn access_request_count(&mut self, now: Timestamp) -> u32 {
        self.drop_expired(now);
        self.access.len() as u32
    }

    pub fn standing(&mut self, id: &str, now: Timestamp) -> Option<Standing> {
        self.drop_expired(now);
        let level = self.level(id)?;
        Some(Standing {
            level,
            asked_for: self.access.iter().find(|r| r.id == id).map(|r| r.level),
            denied: self.access_denied.get(id).copied(),
            guest_sees: Default::default(),
        })
    }

    pub fn verify(
        &self,
        id: &str,
        exporter: &Exporter,
        server_id: &str,
        signature: &Signature,
    ) -> Option<Level> {
        let mac = self.get(id)?;
        keys::verify(
            &mac.public_key,
            &keys::login_message(exporter, server_id, id),
            signature,
        )
        .then_some(mac.level)
    }

    /// Another device can ask with the ID of a paired Mac: only the key tells whose request it is.
    pub fn status_of_request(
        &self,
        id: &str,
        exporter: &Exporter,
        server_id: &str,
        signature: &Signature,
    ) -> Option<MacStatus> {
        let message = keys::login_message(exporter, server_id, id);
        let made_by = |key: &PublicKey| keys::verify(key, &message, signature);
        if (self.requests.iter()).any(|r| r.id == id && made_by(&r.public_key)) {
            Some(MacStatus::Waiting)
        } else if self.denied.get(id).is_some_and(made_by) {
            Some(MacStatus::Denied)
        } else {
            None
        }
    }

    pub fn level(&self, id: &str) -> Option<Level> {
        self.get(id).map(|m| m.level)
    }

    pub fn connected(&mut self, id: &str, now: Timestamp) {
        *self.sessions.entry(id.to_owned()).or_default() += 1;
        if let Some(mac) = self.file.macs.iter_mut().find(|m| m.id == id) {
            mac.last_connected = Some(now);
            let _ = self.save();
        }
    }

    pub fn disconnected(&mut self, id: &str, now: Timestamp) -> bool {
        let mut last = false;
        if let Some(count) = self.sessions.get_mut(id) {
            *count = count.saturating_sub(1);
            if *count == 0 {
                self.sessions.remove(id);
                last = true;
            }
        }
        if let Some(mac) = self.file.macs.iter_mut().find(|m| m.id == id) {
            mac.last_connected = Some(now);
            let _ = self.save();
        }
        last
    }

    pub fn is_connected(&self, id: &str) -> bool {
        self.sessions.contains_key(id)
    }

    pub fn connected_count(&self) -> u32 {
        self.sessions
            .keys()
            .filter(|id| self.get(id).is_some())
            .count() as u32
    }

    pub fn request_count(&mut self, now: Timestamp) -> u32 {
        self.drop_expired(now);
        self.requests.len() as u32
    }

    pub fn list(&mut self, now: Timestamp) -> ConnectedMacs {
        self.drop_expired(now);
        let mut requests: Vec<PairRequest> = self
            .requests
            .iter()
            .map(|r| PairRequest {
                id: r.id.clone(),
                name: r.name.clone(),
                address: r.address.clone(),
                number: r.number.clone(),
                at: r.at,
            })
            .collect();
        requests.sort_by_key(|r| std::cmp::Reverse(r.at));
        let mut macs: Vec<PairedMac> = self
            .file
            .macs
            .iter()
            .map(|m| PairedMac {
                id: m.id.clone(),
                name: m.name.clone(),
                level: m.level,
                connected: self.sessions.contains_key(&m.id),
                last_connected: m.last_connected,
                paired_at: m.paired_at,
            })
            .collect();
        macs.sort_by(|a, b| {
            b.connected
                .cmp(&a.connected)
                .then_with(|| a.name.to_lowercase().cmp(&b.name.to_lowercase()))
        });
        let mut access_requests: Vec<AccessRequest> = self
            .access
            .iter()
            .filter_map(|r| {
                let mac = self.get(&r.id)?;
                Some(AccessRequest {
                    id: r.id.clone(),
                    name: mac.name.clone(),
                    current: mac.level,
                    level: r.level,
                    at: r.at,
                })
            })
            .collect();
        access_requests.sort_by_key(|r| std::cmp::Reverse(r.at));
        ConnectedMacs {
            requests,
            macs,
            access_requests,
            codes_closed: self.codes_closed,
        }
    }

    pub fn pairing_code(
        &mut self,
        level: Level,
        now: Timestamp,
        name: &str,
        addresses: Vec<String>,
    ) -> PairingCode {
        let (code, expires) = self.new_code(level, now);
        PairingCode {
            code,
            level,
            expires,
            name: name.to_owned(),
            addresses,
        }
    }
}

fn shown_name(name: &str, id: &str) -> String {
    ryn_parse::clean::clean_value(name).unwrap_or_else(|| id.to_owned())
}

/// `at` tells the requests of one Mac apart, also in the same millisecond. An `at` before `now`
/// cannot be given again, so the map forgets it.
fn next_at(issued: &mut HashMap<String, Timestamp>, id: &str, now: Timestamp) -> Timestamp {
    issued.retain(|_, at| at.0 >= now.0);
    let at = match issued.get(id) {
        Some(last) => Timestamp(last.0.saturating_add(1)),
        None => now,
    };
    issued.insert(id.to_owned(), at);
    at
}

#[cfg(test)]
#[path = "macs_tests.rs"]
mod tests;

#[cfg(test)]
#[path = "macs_new_pairing_takes_no_access_request_tests.rs"]
mod macs_new_pairing_takes_no_access_request_tests;

#[cfg(test)]
#[path = "macs_allow_grants_the_shown_level_tests.rs"]
mod macs_allow_grants_the_shown_level_tests;

#[cfg(test)]
#[path = "macs_asks_to_pair_since_an_answer_tests.rs"]
mod macs_asks_to_pair_since_an_answer_tests;

#[cfg(test)]
#[path = "macs_code_runs_in_flight_tests.rs"]
mod macs_code_runs_in_flight_tests;

#[cfg(test)]
#[path = "macs_pairing_is_one_write_tests.rs"]
mod macs_pairing_is_one_write_tests;

#[cfg(test)]
#[path = "macs_keeps_a_newer_version_tests.rs"]
mod macs_keeps_a_newer_version_tests;
