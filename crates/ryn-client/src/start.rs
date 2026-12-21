//! Which process holds the libraries of this Mac when the app starts.
//!
//! The background server holds them if it runs (Readwyn server is on); the app then
//! connects to it through its socket. Else the app takes the lock of the libraries and
//! runs the server itself. The app shows no prompt either way.

use ryn_text::text;
use std::path::Path;
use std::sync::Arc;
use std::time::{Duration, Instant};

use ryn_api::{ApiError, ApiResult};
use ryn_core::Core;
use ryn_server::{LibraryLock, Server, ServerConfig};

use crate::{Agent, Endpoint, Host, Identity, Link, Pool, Wired};

/// The server of this Mac: the background server if it runs, else a server in this
/// process.
///
/// The app tries the socket first. If Readwyn server is on and the system has the agent,
/// the app waits up to 20 s for the socket; if Readwyn server is on and the system does not
/// have the agent, it waits 5 s. Then the app takes the lock. If another process holds the
/// lock, the app waits up to 20 s more for its socket; after that, the start fails with
/// `client-libraries-held`. The reason for the 20 s wait: at login, macOS can open the app
/// again before it starts the background server, and without the wait the app takes the
/// libraries, and the background server cannot.
///
/// If the command host of `readwyn-cli` holds the libraries, the app asks it to give them
/// up (`stop_command_host_of`). If the command host does not give up the libraries within
/// 20 s of the first stop, the app gives up with `client-libraries-held`. The app continues
/// the jobs that the command host handed over (`Core::continue_handed_jobs`), and the
/// window shows them.
pub fn host_of_this_mac(
    core: &Arc<Core>,
    identity: &Identity,
    agent: &dyn Agent,
) -> ApiResult<Host> {
    let app_support = core.paths().app_support.clone();
    let socket = ryn_server::socket_path(&app_support);
    let enabled = ServerConfig::load(&app_support).enabled;
    // With Readwyn server on, the background server may still be starting, for example
    // right after login, when macOS opens the app again too. If macOS has it, the app
    // waits for it; else the app holds the libraries after a short wait.
    let wait = match (enabled, enabled && agent.is_loaded()) {
        (true, true) => Duration::from_secs(20),
        (true, false) => Duration::from_secs(5),
        _ => Duration::ZERO,
    };
    let mut deadline = Instant::now() + wait;
    // The first stop of a command host: a command host that does not give up the libraries
    // holds them no longer than 20 s for the app.
    let mut asked: Option<Instant> = None;
    loop {
        if let Some(host) = background(&socket, identity) {
            // The command host of `readwyn-cli` gives the app the libraries at once, with
            // its running jobs (`docs/engine/cli.md`, "The command host"): the loop takes the
            // lock when the command host has released it.
            match &host {
                Host::Socket(wired) if stop_command_host_of(wired) => {
                    let first = *asked.get_or_insert_with(Instant::now);
                    if first.elapsed() > Duration::from_secs(20) {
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
        // Another process holds the libraries: its socket opens soon.
        if Instant::now() > deadline + Duration::from_secs(20) {
            return Err(ApiError::other(text!("client-libraries-held")));
        }
        std::thread::sleep(Duration::from_millis(200));
    }
}

/// The server that holds the libraries of this user, through its Unix socket, if it
/// runs. Unlike `host_of_this_mac`, it never takes the libraries.
pub fn running_server(core: &Arc<Core>, identity: &Identity) -> Option<Arc<Wired>> {
    let socket = ryn_server::socket_path(&core.paths().app_support);
    match background(&socket, identity)? {
        Host::Socket(wired) => Some(wired),
        Host::InProcess(_) => None,
    }
}

/// Asks the command host of `readwyn-cli` to give up the libraries, if it holds them
/// (`docs/engine/cli.md`, "The command host"). The background server asks it while it waits
/// for the libraries. True if a command host held them and was asked.
pub fn stop_command_host(core: &Arc<Core>, identity: &Identity) -> bool {
    running_server(core, identity).is_some_and(|wired| stop_command_host_of(&wired))
}

/// If `wired` reaches the command host, asks it to give up the libraries and closes the
/// connection. The command host drains, hands its running jobs over, releases the
/// libraries, and exits. True if the command host stopped, or left before the stop came.
///
/// The call is `StopCommandHost` with the process ID of `ServerStatus::command_host`. If the
/// server refuses the call with an error other than a network error, it is no command host
/// that stops, and the caller does not wait for it.
pub(crate) fn stop_command_host_of(wired: &Wired) -> bool {
    use ryn_api::calls::ServerCalls;
    let command_host = wired
        .server_status()
        .ok()
        .and_then(|status| status.command_host);
    let Some(pid) = command_host else {
        return false;
    };
    // A command host that left between the two calls gives a network error: the caller
    // waits for the lock. A server that refuses the call (another kind of error) is no
    // command host that stops, so the caller does not wait for it.
    let stopped = match wired.stop_command_host(pid) {
        Ok(()) => true,
        Err(error) => error.kind == ryn_api::ErrorKind::Network,
    };
    wired.pool().close();
    stopped
}

/// The process with the libraries, through its Unix socket, if it runs. A socket of
/// another user is never the server of this Mac (`docs/security.md`).
fn background(socket: &Path, identity: &Identity) -> Option<Host> {
    if !socket_of_this_user(socket) {
        return None;
    }
    let endpoint = Endpoint::Socket(socket.to_owned());
    let link = Link::open(&endpoint, identity, None).ok()?;
    let pool = Pool::with_link(endpoint, identity.clone(), None, link);
    Some(Host::Socket(Arc::new(Wired::local(pool))))
}

/// True if `socket` is a Unix socket that this user made. The socket of a long app folder
/// is in a folder of this user that no other user can write (`docs/engine/server.md`, "The Unix
/// socket"). The check stays for the case that the folder is not private after all: if
/// another user made a socket at the path first, the app must not take the process of
/// the other user as its server, because it would send the reading data of this user
/// there. The owner of a socket file is the user of the process that bound it.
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

#[cfg(test)]
#[path = "start_socket_owner_tests.rs"]
mod start_socket_owner_tests;
