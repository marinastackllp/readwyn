//! The backend calls of the connection and of the server of this Mac.

use ryn_api::{ApiResult, Backend, Connection, DeviceOptions, Level};

use super::{AccessAnswer, AccessAnswered, PairAnswer, PollRequest, ServerLoad, ServerPoll};
use crate::sync::{EreadersChanged, EreadersReloaded};

/// Reads the status of the server, the paired Macs, and the connection.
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

/// Reads the e-reader options after another window changed them, or changed the action when
/// an e-reader connects: the options of the device of `key`
/// ([`crate::state::ViewState::ereader_options_request`]). It reads nothing else: with the
/// library on another computer, a count of the changes and a read of the device each send a
/// copy of the device.
pub fn load_ereader_options(backend: &dyn Backend, key: Option<&str>) -> ApiResult<DeviceOptions> {
    crate::sync::actions::device_options_of(backend, key)
}

/// Reads again what the Sync screen and the device card show of the devices after another
/// window renamed or forgot an e-reader
/// ([`crate::state::ViewState::ereaders_changed_request`]). It gives no error: a part that
/// the backend cannot read is `None`, and the Sync screen keeps what it shows of it. The
/// names come from the server's records of the devices.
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

pub fn try_again(backend: &dyn Backend) -> ApiResult<Connection> {
    backend.check_connection()
}

pub fn use_this_mac(backend: &dyn Backend) -> ApiResult<Connection> {
    backend.use_this_mac()
}

/// Answers a request to pair. The outer result is always `Ok`: the inner result goes to the
/// apply method, because the requests load again also when the server refuses the answer.
pub fn answer_request(backend: &dyn Backend, answer: &PairAnswer) -> ApiResult<ApiResult<()>> {
    Ok(backend.answer_request(&answer.id, answer.at, answer.allow, answer.level))
}

/// Answers an access request, and reads the requests after the answer.
pub fn answer_access(backend: &dyn Backend, answer: &AccessAnswer) -> ApiResult<AccessAnswered> {
    let result = backend.answer_access_request(&answer.id, answer.allow, answer.level, answer.at);
    Ok(AccessAnswered {
        answer: result,
        macs: backend.connected_macs()?,
    })
}

/// One check of the server. A check does not fail: a call that fails gives no value. While
/// the app shows another Mac, the check also takes the books whose changes from offline that
/// Mac refused (`Backend::take_refused_books`).
pub fn poll_server(backend: &dyn Backend, request: PollRequest) -> ServerPoll {
    let PollRequest {
        check,
        remote,
        away,
        asks,
        library,
    } = request;
    let connection = if check {
        backend.check_connection()
    } else {
        backend.connection()
    };
    // The check of the connection can send the queue of the changes from offline: the books
    // whose changes the other Mac refused come after it.
    let refused = if remote {
        backend.take_refused_books().unwrap_or_default()
    } else {
        Vec::new()
    };
    let status = backend.server_status().ok();
    let wanted = !remote && (asks || status.as_ref().is_some_and(|s| s.requests > 0));
    let macs = wanted.then(|| backend.connected_macs().unwrap_or_default());
    let version = if away {
        None
    } else {
        backend.version(library.as_ref()).ok()
    };
    ServerPoll {
        connection: connection.ok(),
        status,
        macs,
        version: version.map(|v| (library, v)),
        refused,
    }
}
