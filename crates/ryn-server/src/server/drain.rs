use std::time::{Duration, Instant};

use super::*;

pub const DRAIN_LIMIT: Duration = Duration::from_secs(10);

pub(super) struct Calls {
    running: Vec<thread::ThreadId>,
    draining: bool,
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

pub(super) struct LocalConnection {
    server: Arc<Server>,
}

impl Drop for LocalConnection {
    fn drop(&mut self) {
        self.server.local_connections.fetch_sub(1, Ordering::SeqCst);
        self.server.calls.lock().last = Instant::now();
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Activity {
    pub connections: usize,
    pub calls: usize,
    pub quiet: Duration,
}

impl Server {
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

    pub(super) fn local_connection(self: &Arc<Self>) -> LocalConnection {
        self.local_connections.fetch_add(1, Ordering::SeqCst);
        LocalConnection {
            server: self.clone(),
        }
    }

    /// A call of this thread does not count: the background server drains inside the call
    /// `StopServer`.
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

    pub fn activity(&self) -> Activity {
        let calls = self.calls.lock();
        Activity {
            connections: self.local_connections.load(Ordering::SeqCst),
            calls: calls.running.len(),
            quiet: calls.last.elapsed(),
        }
    }
}
