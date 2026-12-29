use ryn_text::text;
use std::path::Path;
use std::sync::Arc;
use std::time::{Duration, Instant};

use ryn_api::{ApiError, ApiResult};
use ryn_core::Core;
use ryn_server::{LibraryLock, Server, ServerConfig};

use crate::conn::Failure;
use crate::{Agent, Endpoint, Host, Identity, Link, Pool, Wired};

const HOLDER_WAIT: Duration = Duration::from_secs(20);

pub fn host_of_this_mac(
    core: &Arc<Core>,
    identity: &Identity,
    agent: &dyn Agent,
) -> ApiResult<Host> {
    host_within(core, identity, agent, HOLDER_WAIT)
}

fn host_within(
    core: &Arc<Core>,
    identity: &Identity,
    agent: &dyn Agent,
    holder_wait: Duration,
) -> ApiResult<Host> {
    let app_support = core.paths().app_support.clone();
    let socket = ryn_server::socket_path(&app_support);
    let enabled = ServerConfig::load(&app_support).enabled;
    // At login, macOS can open the app before it starts the background server. Without the wait,
    // the app takes the libraries, and the background server cannot.
    let wait = match (enabled, enabled && agent.is_loaded()) {
        (true, true) => Duration::from_secs(20),
        (true, false) => Duration::from_secs(5),
        _ => Duration::ZERO,
    };
    let mut deadline = Instant::now() + wait;
    let mut asked: Option<Instant> = None;
    loop {
        let found = background(&socket, identity);
        if let Ok(Some(host)) = found {
            match &host {
                Host::Socket(wired) if stop_command_host_of(wired) => {
                    let first = *asked.get_or_insert_with(Instant::now);
                    if first.elapsed() > holder_wait {
                        return Err(ApiError::other(text!("client-libraries-held")));
                    }
                    deadline = Instant::now();
                    std::thread::sleep(Duration::from_millis(100));
                    continue;
                }
                _ => return Ok(host),
            }
        }
        if Instant::now() >= deadline
            && let Some(lock) = LibraryLock::try_take(&app_support)?
        {
            return in_process(core, lock);
        }
        if Instant::now() > deadline + holder_wait {
            let held = || ApiError::other(text!("client-libraries-held"));
            return Err(found.err().unwrap_or_else(held));
        }
        std::thread::sleep(Duration::from_millis(200));
    }
}

pub fn running_server(core: &Arc<Core>, identity: &Identity) -> Option<Arc<Wired>> {
    find_running_server(core, identity).ok().flatten()
}

/// An error is the answer of a server that runs and refuses this program.
pub fn find_running_server(core: &Arc<Core>, identity: &Identity) -> ApiResult<Option<Arc<Wired>>> {
    let socket = ryn_server::socket_path(&core.paths().app_support);
    Ok(match background(&socket, identity)? {
        Some(Host::Socket(wired)) => Some(wired),
        Some(Host::InProcess(_)) | None => None,
    })
}

pub fn server_answers(app_support: &Path) -> bool {
    let socket = ryn_server::socket_path(app_support);
    socket_of_this_user(&socket) && ryn_protocol::local::UnixStream::connect(socket).is_ok()
}

pub fn stop_command_host(core: &Arc<Core>, identity: &Identity) -> bool {
    running_server(core, identity).is_some_and(|wired| stop_command_host_of(&wired))
}

pub(crate) fn stop_command_host_of(wired: &Wired) -> bool {
    use ryn_api::calls::ServerCalls;
    let command_host = wired
        .server_status()
        .ok()
        .and_then(|status| status.command_host);
    let Some(pid) = command_host else {
        return false;
    };
    // A command host that left between the two calls gives a network error.
    let stopped = match wired.stop_command_host(pid) {
        Ok(()) => true,
        Err(error) => error.kind == ryn_api::ErrorKind::Network,
    };
    wired.pool().close();
    stopped
}

fn background(socket: &Path, identity: &Identity) -> ApiResult<Option<Host>> {
    if !socket_of_this_user(socket) {
        return Ok(None);
    }
    let endpoint = Endpoint::Socket(socket.to_owned());
    let link = match Link::open(&endpoint, identity, None) {
        Ok(link) => link,
        Err(refused @ Failure::Refused { .. }) => return Err(refused.into_error()),
        Err(_) => return Ok(None),
    };
    let pool = Pool::with_link(endpoint, identity.clone(), None, link);
    Ok(Some(Host::Socket(Arc::new(Wired::local(pool)))))
}

/// Another user could make a socket at the path first: the app would send the reading data of this
/// user there.
fn socket_of_this_user(socket: &Path) -> bool {
    ryn_protocol::local::socket_of_this_user(socket)
}

fn in_process(core: &Arc<Core>, lock: LibraryLock) -> ApiResult<Host> {
    let server = Server::with_lock(
        core.clone(),
        Arc::new(ryn_store::SystemClock),
        lock,
        ryn_server::config::mac_name(),
    )?;
    server.start()?;
    Ok(Host::InProcess(server))
}

#[cfg(all(test, unix))]
#[path = "start_socket_owner_tests.rs"]
mod start_socket_owner_tests;

#[cfg(all(test, unix))]
#[path = "start_user_not_recognized_tests.rs"]
mod start_user_not_recognized_tests;
