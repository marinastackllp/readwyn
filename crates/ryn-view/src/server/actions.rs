use ryn_api::{ApiResult, Backend, Connection, DeviceOptions, ErrorKind, Level, LibraryId};

use super::{
    AccessAnswer, AccessAnswered, PairAnswer, PollRequest, ServerLoad, ServerPoll, TriedAgain,
};
use crate::library::actions::read_queue;
use crate::sync::{EreadersChanged, EreadersReloaded};

pub fn load_server(backend: &dyn Backend) -> ApiResult<ServerLoad> {
    Ok(ServerLoad {
        status: backend.server_status().ok(),
        macs: backend.connected_macs().unwrap_or_default(),
        connection: backend.connection()?,
    })
}

pub fn ask_for_next_level(backend: &dyn Backend, level: Level) -> ApiResult<Connection> {
    backend.ask_for_level(level)
}

/// It reads only the options: with the library on another computer, a count of the changes and a
/// read of the device each send a copy of the device.
pub fn load_ereader_options(backend: &dyn Backend, key: Option<&str>) -> ApiResult<DeviceOptions> {
    crate::sync::actions::device_options_of(backend, key)
}

pub fn load_ereaders_changed(backend: &dyn Backend, request: &EreadersChanged) -> EreadersReloaded {
    use crate::sync::actions::{
        device_options_of, load_device_contents, recent_syncs_of, sync_counts_of,
    };
    let load = &request.load;
    EreadersReloaded {
        known: backend.known_devices().ok(),
        contents: request
            .contents
            .as_ref()
            .and_then(|asked| load_device_contents(backend, &asked.library).ok()),
        counts: sync_counts_of(backend, load),
        options: device_options_of(backend, load.key.as_deref()).ok(),
        recent: recent_syncs_of(backend, load).ok(),
    }
}

pub fn try_again(backend: &dyn Backend) -> ApiResult<TriedAgain> {
    let connection = backend.check_connection()?;
    Ok(TriedAgain {
        pending: read_queue(backend, &connection),
        connection,
    })
}

pub fn use_this_mac(backend: &dyn Backend) -> ApiResult<Connection> {
    backend.use_this_mac()
}

/// The outer result is always `Ok`: the requests load again also when the server refuses the
/// answer.
pub fn answer_request(backend: &dyn Backend, answer: &PairAnswer) -> ApiResult<ApiResult<()>> {
    Ok(backend.answer_request(&answer.id, answer.at, answer.allow, answer.level))
}

pub fn answer_access(backend: &dyn Backend, answer: &AccessAnswer) -> ApiResult<AccessAnswered> {
    let result = backend.answer_access_request(&answer.id, answer.allow, answer.level, answer.at);
    Ok(AccessAnswered {
        answer: result,
        macs: backend.connected_macs()?,
    })
}

pub fn poll_server(backend: &dyn Backend, request: PollRequest) -> ServerPoll {
    let PollRequest {
        check,
        remote,
        away,
        asks,
        words,
        library,
    } = request;
    let connection = if check {
        backend.check_connection()
    } else {
        backend.connection()
    }
    .ok();
    // After the check of the connection: it can send the queue of the changes from offline.
    let refused = if remote {
        backend.take_refused_books().unwrap_or_default()
    } else {
        Vec::new()
    };
    // After the take, which can put a refused note into the list.
    let refused_notes = backend.refused_notes().ok();
    let status = backend.server_status().ok();
    let wanted = !remote && (asks || status.as_ref().is_some_and(|s| s.waiting_requests() > 0));
    let macs = wanted.then(|| backend.connected_macs().unwrap_or_default());
    let version = (!away).then(|| backend.version(library.as_ref()));
    let library_gone = matches!(&version, Some(Err(error)) if error.kind == ErrorKind::NotFound)
        && library
            .as_ref()
            .is_some_and(|shown| is_not_listed(backend, shown));
    let dictionaries = words
        .then(|| backend.dictionaries().ok())
        .flatten()
        .map(|list| crate::notebook::state::ready_dictionaries(&list));
    ServerPoll {
        pending: connection
            .as_ref()
            .filter(|_| remote)
            .and_then(|connection| read_queue(backend, connection)),
        connection,
        status,
        macs,
        version: version
            .and_then(Result::ok)
            .map(|version| (library.clone(), version)),
        gone: library.filter(|_| library_gone),
        refused,
        refused_notes,
        dictionaries,
    }
}

fn is_not_listed(backend: &dyn Backend, library: &LibraryId) -> bool {
    backend
        .libraries()
        .is_ok_and(|list| list.iter().all(|listed| &listed.id != library))
}
