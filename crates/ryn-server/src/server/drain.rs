//! The drain of [`Server`] before it gives up the libraries, and the activity that the idle
//! stop of the command host reads (`docs/engine/server.md`, "The drain").

use std::time::{Duration, Instant};

use super::*;

/// How long [`Server::drain`] waits for the calls that run. A call that runs longer (for
/// example `import_calibre`, which ends only when the release stops its import) gets the
/// error of the release instead.
pub const DRAIN_LIMIT: Duration = Duration::from_secs(10);

/// The calls that run now, by the thread that runs each, and the state of the drain.
pub(super) struct Calls {
    running: Vec<thread::ThreadId>,
    draining: bool,
    /// The end of the last call or connection, or the start of the server.
    last: Instant,
}

impl Calls {
    pub(super) fn new() -> Calls {
        Calls {
            running: Vec::new(),
            draining: false,
            last: Instant::now(),
        }
    }
}

/// A call that runs: it counts until its answer is sent.
pub(super) struct Running<'a> {
    server: &'a Server,
}

impl Drop for Running<'_> {
    fn drop(&mut self) {
        let me = thread::current().id();
        let mut calls = self.server.calls.lock();
        if let Some(at) = calls.running.iter().position(|t| *t == me) {
            calls.running.remove(at);
        }
        calls.last = Instant::now();
        self.server.call_ended.notify_all();
    }
}

/// An open connection of the Unix socket.
pub(super) struct LocalConnection {
    server: Arc<Server>,
}

impl Drop for LocalConnection {
    fn drop(&mut self) {
        self.server.local_connections.fetch_sub(1, Ordering::SeqCst);
        self.server.calls.lock().last = Instant::now();
    }
}

/// What the server does now, for the idle stop of the command host.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Activity {
    /// The open connections of the Unix socket.
    pub connections: usize,
    /// The calls that run.
    pub calls: usize,
    /// The time since the last call or connection ended, or since the server started.
    pub quiet: Duration,
}

impl Server {
    /// Counts a call that starts, until the value drops after its answer is sent. `None`
    /// while the server drains: the call must not run.
    pub(super) fn begin_call(&self) -> Option<Running<'_>> {
        let mut calls = self.calls.lock();
        if calls.draining {
            return None;
        }
        calls.running.push(thread::current().id());
        Some(Running { server: self })
    }

    pub(super) fn draining(&self) -> bool {
        self.calls.lock().draining
    }

    /// Counts a connection of the Unix socket until the value drops.
    pub(super) fn local_connection(self: &Arc<Self>) -> LocalConnection {
        self.local_connections.fetch_add(1, Ordering::SeqCst);
        LocalConnection {
            server: self.clone(),
        }
    }

    /// Drains the server before it gives up the libraries: the Unix socket takes no new
    /// connection, a call that comes from now on is refused before it runs (with
    /// `ryn_core::call_not_run`, so its client sends it again to the next holder),
    /// and each call that runs ends and sends its answer. A call counts from its header
    /// until its answer is written and flushed, and while the server drains, each answer
    /// goes out at once (`session.rs`). The wait ends after
    /// [`DRAIN_LIMIT`]. A call of this thread does not count: the background server drains
    /// inside the call `StopServer`. [`Server::release`] drains first.
    pub fn drain(&self) {
        self.calls.lock().draining = true;
        self.stop_unix();
        let me = thread::current().id();
        let deadline = Instant::now() + DRAIN_LIMIT;
        let mut calls = self.calls.lock();
        while calls.running.iter().any(|t| *t != me) {
            if self.call_ended.wait_until(&mut calls, deadline).timed_out() {
                break;
            }
        }
    }

    /// The connections, the calls, and the quiet time of the server now.
    pub fn activity(&self) -> Activity {
        let calls = self.calls.lock();
        Activity {
            connections: self.local_connections.load(Ordering::SeqCst),
            calls: calls.running.len(),
            quiet: calls.last.elapsed(),
        }
    }
}
