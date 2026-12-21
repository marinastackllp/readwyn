//! The paired Macs of a server, the pairing code, the requests to pair, and the access
//! requests.
//!
//! The server stores the paired Macs in `macs.json` in the app folder: the ID, the name,
//! the level, and the public key of each Mac (both parts of its hybrid key), and the IDs
//! of the removed Macs. The code and the requests live in memory only: a code works once,
//! for 10 minutes, and a request waits for 24 hours. An access request is a paired Mac
//! that asks for a higher level.
//!
//! [`Macs`] changes a copy of the list of paired Macs and keeps the copy only after the
//! write of `macs.json`. So after a fault, the server and the file agree: a pairing that the
//! file cannot keep changes nothing, a request stays waiting, and a Mac that the owner
//! removed stays paired. A pairing is one write of `macs.json`. The record holds
//! `last_connected`, the time of the connection that paired or that asked to pair.

use ryn_text::text;
use std::collections::{HashMap, HashSet};
use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use ryn_api::{
    AccessRequest, ApiError, ApiResult, ConnectedMacs, Level, PairRequest, PairedMac, PairingCode,
    Timestamp,
};
use ryn_protocol::keys::{self, PublicKey, Signature};
use ryn_protocol::tls::Exporter;
use ryn_protocol::wire::{MacStatus, Standing};
use serde::{Deserialize, Serialize};

pub const CODE_LIFETIME_MS: i64 = 10 * 60 * 1000;
/// The wrong proofs of a code from one address after which that address cannot pair with
/// a code until the owner makes a new code.
pub const MAX_WRONG_CODES_PER_ADDRESS: u32 = 5;
/// The wrong proofs of a code from all addresses after which the open code closes.
pub const MAX_WRONG_CODES: u32 = 50;
/// How long a request to pair or an access request waits for an answer.
pub const REQUEST_LIFETIME_MS: i64 = 24 * 60 * 60 * 1000;
/// The requests to pair that wait, at most. A request of a new Mac over the limit is
/// refused, so a flood of new Mac IDs cannot grow the memory of the server. The last
/// place is for an address that has no request.
pub const MAX_REQUESTS: usize = 20;
/// The requests to pair from one address, at most. A newer request from the address
/// replaces its oldest one, so one device cannot fill the list.
pub const MAX_REQUESTS_PER_ADDRESS: usize = 3;
/// The requests to pair that the server stores (new or replaced), from any Mac ID and any
/// address, since the owner last answered a request to pair, or since the first of them
/// if that is [`REQUEST_LIFETIME_MS`] old. An ask over the limit does not wait
/// ([`Asked::Full`]). Each stored request has a new random pairing number: a peer in the
/// middle that asks again and again until a number matches the number of the Mac that it
/// holds up gets at most 50 tries of 10^6 for each answer of the owner, as with
/// [`MAX_WRONG_CODES`] (`docs/engine/server.md`, "Ask to pair").
pub const MAX_ASKS: u32 = 50;

/// A paired Mac as `macs.json` stores it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MacRecord {
    pub id: String,
    pub name: String,
    pub level: Level,
    /// The public key of the Mac with its key type and both parts:
    /// `{"type": "ed25519+mldsa65", "ed25519": "<64 hex>", "mldsa65": "<3,904 hex>"}`.
    /// `macs.json` holds no secret.
    pub public_key: PublicKey,
    pub paired_at: Timestamp,
    #[serde(default)]
    pub last_connected: Option<Timestamp>,
}

/// A record of `macs.json` is the same pairing while its Mac ID and the time of the pairing
/// stay: a rewrite keeps the keys of a newer version in it (`ryn_core::kept_json`). A new
/// pairing of the same Mac is a new record.
const MACS_LISTS: ryn_core::kept_json::Lists = ryn_core::kept_json::Lists {
    ids: &["id", "paired_at"],
};

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
struct MacsFile {
    #[serde(default)]
    macs: Vec<MacRecord>,
    /// The Macs that the owner removed. They must pair again.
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
    /// The pairing number that the Mac that asks shows.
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
    /// No code is open: none was made, or it expired, was used, or closed after
    /// [`MAX_WRONG_CODES`] wrong proofs.
    NoCode,
    /// The address made [`MAX_WRONG_CODES_PER_ADDRESS`] wrong proofs since the code was
    /// made.
    Blocked,
    /// `macs.json` could not keep the new Mac: the message of the fault. The code stays
    /// open.
    Save(String),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Asked {
    Waits,
    Full,
    /// A request of the same Mac ID with another key waits, with its pairing number: the
    /// new request does not replace it.
    Taken,
}

#[derive(Debug)]
pub struct Macs {
    path: PathBuf,
    file: MacsFile,
    /// The open pairing code. A new code replaces it: CPace runs with one code.
    code: Option<OpenCode>,
    /// The wrong proofs of each address since the code was made.
    wrong_by_address: HashMap<String, u32>,
    /// The wrong proofs of all addresses since the code was made.
    wrong_codes: u32,
    /// The CPace runs of each address that started ([`Macs::code_for`]) and have not ended:
    /// each counts as a wrong proof until it ends.
    runs_by_address: HashMap<String, u32>,
    /// The same, of all addresses.
    runs: u32,
    /// Set when the code closed after [`MAX_WRONG_CODES`] wrong proofs, until the owner
    /// makes a new code.
    codes_closed: bool,
    requests: Vec<Request>,
    denied: HashSet<String>,
    access: Vec<AccessAsk>,
    /// The level of the last access request that the owner denied, by Mac.
    access_denied: HashMap<String, Level>,
    /// The open connections of each Mac.
    sessions: HashMap<String, u32>,
    /// The last `at` given to a request to pair of each Mac, kept after the request
    /// leaves (answered, replaced, or dropped for its address) while it is not earlier
    /// than now ([`next_at`]).
    request_ats: HashMap<String, Timestamp>,
    /// The same for the access requests.
    access_ats: HashMap<String, Timestamp>,
    /// The requests to pair that the server stored since the owner last answered one
    /// ([`MAX_ASKS`]).
    asks: u32,
    /// The time of the first of [`Macs::asks`].
    first_ask: Option<Timestamp>,
    /// Set when this process gave up the libraries ([`Macs::close`]).
    closed: bool,
}

impl Macs {
    /// Reads `path`. A missing file is a server without paired Macs.
    pub fn load(path: &Path) -> ApiResult<Macs> {
        let file: MacsFile = match fs::read(path) {
            Ok(bytes) => serde_json::from_slice(&bytes)
                .map_err(|e| ApiError::other(format!("{}: {e}", path.display())))?,
            Err(e) if e.kind() == io::ErrorKind::NotFound => MacsFile::default(),
            Err(e) => return Err(ryn_api::fault::io_error(path, &e)),
        };
        Ok(Macs {
            path: path.to_owned(),
            file,
            code: None,
            wrong_by_address: HashMap::new(),
            wrong_codes: 0,
            runs_by_address: HashMap::new(),
            runs: 0,
            codes_closed: false,
            requests: Vec::new(),
            denied: HashSet::new(),
            access: Vec::new(),
            access_denied: HashMap::new(),
            sessions: HashMap::new(),
            request_ats: HashMap::new(),
            access_ats: HashMap::new(),
            asks: 0,
            first_ask: None,
            closed: false,
        })
    }

    /// This process gave up the libraries (`Server::release`): the store writes the file no
    /// more. The process that takes the libraries reads the file as it is now, and a
    /// later write would undo its changes (`docs/engine/server.md`, "Which process holds the
    /// libraries").
    pub fn close(&mut self) {
        self.closed = true;
    }

    /// Fails with the network error of the switch once the store closed: a change of the
    /// owner then changes nothing, also not in memory.
    fn writable(&self) -> ApiResult<()> {
        if self.closed {
            return Err(ryn_core::libraries_closed());
        }
        Ok(())
    }

    fn save(&self) -> ApiResult<()> {
        self.write(&self.file, &[])
    }

    /// Writes `file` to `macs.json`, with the keys of a newer version ([`MACS_LISTS`]). One
    /// step, made durable: a reader sees the old file or
    /// the new one, and a temporary file of a stopped process goes at the next start
    /// (`ryn_api::fs_temp`). The app folder is not made again: if it is gone, the write
    /// fails with its fault. Once the store closed, the write fails ([`Macs::writable`]).
    /// `set` names the values that the owner set (`ryn_core::kept_json::kept`).
    fn write(&self, file: &MacsFile, set: &[String]) -> ApiResult<()> {
        self.writable()?;
        let json = ryn_core::kept_json::bytes_over(&self.path, file, MACS_LISTS, set)
            .map_err(|e| ApiError::other(format!("{}: {e}", self.path.display())))?;
        ryn_api::fs_temp::replace(&self.path, &json)
            .map_err(|e| ryn_api::fault::io_error(&self.path, &e))
    }

    /// Makes `change` to the paired and the removed Macs. The change stays only if
    /// `macs.json` keeps it: after a fault, the server and the file agree.
    fn change_file(&mut self, change: impl FnOnce(&mut MacsFile)) -> ApiResult<()> {
        self.set_in_file(Vec::new(), change)
    }

    /// [`Macs::change_file`] for a change that sets the values at the JSON pointers `set`:
    /// they go into the file also if they are the values that this version read.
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
        } else if self.denied.contains(id) {
            MacStatus::Denied
        } else if self.file.removed.iter().any(|r| r == id) {
            MacStatus::Removed
        } else {
            MacStatus::Unknown
        }
    }

    /// A new pairing code. It replaces the open code, and the counts of wrong proofs
    /// start again.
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

    /// The open code, for a CPace run of a Mac at `address`. The run counts as a wrong
    /// proof of the address from now until it ends: [`Macs::wrong_code`] makes it one,
    /// and [`Macs::release_code`] or [`Macs::pair_with_code`] ends it without one. So
    /// runs that an address starts at once cannot send more wrong proofs than the limits
    /// (`docs/security.md`).
    ///
    /// Fails if no code is open, if the wrong proofs and the runs of the address reach
    /// [`MAX_WRONG_CODES_PER_ADDRESS`], or if those of all addresses reach
    /// [`MAX_WRONG_CODES`].
    pub fn code_for(&mut self, address: &str, now: Timestamp) -> Result<String, PairError> {
        let code = self.check_code(address, true, now)?;
        *self.runs_by_address.entry(address.to_owned()).or_default() += 1;
        self.runs = self.runs.saturating_add(1);
        Ok(code)
    }

    /// The open code if the address is not blocked, without a new run. With `runs`, the
    /// runs that have not ended count as wrong proofs: a new run must fit under the
    /// limits. Without, only the wrong proofs count: a run that proved the code pairs
    /// unless wrong proofs blocked the address.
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

    /// Ends a run of `address` that [`Macs::code_for`] started. A run of a code that is
    /// no longer open ended with it.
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

    /// The Mac at `address` sent a wrong proof of `code` (a failed key confirmation of
    /// CPace): its run ends as a wrong proof. After [`MAX_WRONG_CODES_PER_ADDRESS`] wrong
    /// proofs of one address, that address cannot pair with a code; after
    /// [`MAX_WRONG_CODES`] in all, the code closes until the owner makes a new code. A
    /// proof of a code that is no longer open counts for nothing.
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

    /// A run of `address` with `code` ended without a proof of the code: the Mac sent a
    /// message that is not a point, closed the connection, or sent no key after a right
    /// proof. The run no longer counts.
    pub fn release_code(&mut self, address: &str, code: &str, now: Timestamp) {
        self.drop_expired(now);
        self.end_run(address, code);
    }

    /// True while the code is closed after [`MAX_WRONG_CODES`] wrong proofs: Settings
    /// says "Too many wrong codes. Make a new code."
    pub fn codes_closed(&self) -> bool {
        self.codes_closed
    }

    /// Pairs Mac `id` at `address` with `public_key`, after a correct CPace run with
    /// `code` (its key confirmation and the MAC of the key). The run ends. The code must
    /// still be open, and the address must not be blocked; the code then stops working.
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
        // The Mac is connected while it pairs. If `macs.json` cannot keep it, the code
        // stays open for a new try.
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
        // The record holds the time of the connection that paired, or that asked to pair:
        // one write of `macs.json` holds the whole pairing.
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
        // A new pairing starts with the level of its code or of the owner's answer. An
        // access request of an earlier key of this ID ends: the owner would else allow
        // it for the new key.
        self.access.retain(|r| r.id != id);
        self.access_denied.remove(id);
        Ok(())
    }

    /// Mac `id` asks to pair, with the pairing number `number` of its connection. A
    /// second request of the same Mac with the same key replaces the first. A request of
    /// the same Mac ID with another key does not replace a waiting request: the owner may
    /// have seen its number ([`Asked::Taken`]). A request from an address with
    /// [`MAX_REQUESTS_PER_ADDRESS`] requests replaces the oldest of them. The last of the
    /// [`MAX_REQUESTS`] places is for an address that has no request; a new Mac over the
    /// limit does not wait ([`Asked::Full`]). After [`MAX_ASKS`] stored requests since
    /// the owner last answered one, no request waits ([`Asked::Full`]).
    ///
    /// A request gets a later `at` than every earlier request of the same Mac, also in
    /// the same millisecond, and also if the earlier request left (answered, replaced, or
    /// dropped for its address): `at` tells the requests of one Mac apart, so an answer
    /// to the request that the owner saw ([`Macs::answer_shown`]) never answers another
    /// request.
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
        // At most `MAX_ASKS` new pairing numbers for each answer of the owner, or each
        // request lifetime.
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
        // A Mac that asks again takes the place of its own request: the list does not
        // grow.
        let again = self.requests.iter().any(|r| r.id == id);
        self.requests.retain(|r| r.id != id);
        let from_address = self
            .requests
            .iter()
            .filter(|r| r.address == address)
            .count();
        if from_address >= MAX_REQUESTS_PER_ADDRESS
            && let Some(oldest) = self.requests.iter().position(|r| r.address == address)
        {
            self.requests.remove(oldest);
        }
        let has_request = self.requests.iter().any(|r| r.address == address);
        let places = if has_request {
            MAX_REQUESTS - 1
        } else {
            MAX_REQUESTS
        };
        if !again && self.requests.len() >= places {
            return Asked::Full;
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
            // The request waits until `macs.json` keeps the new Mac. The Mac was connected
            // when it asked.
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
            self.denied.insert(request.id);
        }
        // The owner answered: the count of the asks starts again (`MAX_ASKS`).
        self.asks = 0;
        self.first_ask = None;
        Ok(())
    }

    /// Allows or denies the request of Mac `id` that the owner saw: the request whose
    /// `at` is `at`. If the request of the Mac changed since (another request of the same
    /// Mac ID replaced it, or the request left and the Mac asked again), nothing happens,
    /// and the answer is an `ErrorKind::Invalid` error: the owner did not see the request
    /// that waits now (`docs/security.md`).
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
        // The owner chose a level: an access request of the Mac ends.
        self.access.retain(|r| r.id != id);
        self.access_denied.remove(id);
        Ok(())
    }

    /// Removes Mac `id`. It cannot connect until it pairs again.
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

    /// Paired Mac `id` asks for `level`, a higher level than it has. A second request of
    /// the same Mac replaces the first.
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
        // A later `at` than every earlier access request of this Mac, as in `ask`.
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

    /// Allows or denies the access request of Mac `id`. Allow gives the level that the
    /// Mac asked for.
    pub fn answer_access(&mut self, id: &str, allow: bool, now: Timestamp) -> ApiResult<()> {
        self.writable()?;
        self.drop_expired(now);
        let Some(index) = self.access.iter().position(|r| r.id == id) else {
            return Err(ApiError::not_found(text!("server-request-not-open")));
        };
        let ask = self.access.remove(index);
        if allow {
            self.set_level(id, ask.level)
        } else {
            self.access_denied.insert(ask.id, ask.level);
            Ok(())
        }
    }

    /// Allows or denies the access request of Mac `id` that the owner saw: the request
    /// for `level` whose `at` is `at`. If the access request of the Mac changed since (the
    /// Mac asked again, for example for a higher level), nothing happens, and the answer
    /// is an `ErrorKind::Invalid` error: Allow never gives a level that the owner did not
    /// see (`docs/security.md`).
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
        })
    }

    /// The level of Mac `id` if `signature` proves its key for this connection.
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

    /// A connection of Mac `id` closed. True if it was the last open connection of the
    /// Mac.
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

    /// The requests, newest first, and the paired Macs, connected first, then by name.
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

/// The name of device `id` as the owner sees it in a request, a notification, the list of
/// devices, and `macs.json`: `name` under the clean text rule (`docs/security.md`, "Clean
/// text"), on one line, without a character that hides letters or moves them. A name of
/// only such characters gives the ID.
fn shown_name(name: &str, id: &str) -> String {
    ryn_parse::clean::clean_value(name).unwrap_or_else(|| id.to_owned())
}

/// The `at` of a new request of Mac `id`: `now`, or 1 ms after the last `at` that `issued`
/// gave to a request of the Mac, if that is not earlier than `now`. Records the new `at`.
///
/// `issued` keeps only the `at` values that are not earlier than `now`: an `at` of a new
/// request is never earlier than `now`, so an older value can never be given again. The
/// map therefore holds at most the requests of about one millisecond, however many Mac
/// IDs ask over time (`docs/security.md`).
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
