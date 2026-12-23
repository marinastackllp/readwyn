//! The limits of connections that have not signed in yet: on the protocol port before
//! the handshake ends, and on the catalogue before a request of a reader app signs in.
//! The comment of each constant gives its value and its reason.

use std::cell::Cell;
use std::collections::{HashMap, VecDeque};
use std::io::{self, Read};
use std::net::{IpAddr, Shutdown, TcpStream};
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::{Duration, Instant};

use parking_lot::Mutex;
use ryn_protocol::local::UnixStream;

// The TCP keepalive of an accepted protocol connection is `ryn_protocol::local::keep_alive`,
// with the timings of the client.

pub trait Timeout {
    fn set_read_timeout(&self, timeout: Option<Duration>) -> io::Result<()>;

    /// The time that each write of the stream may wait. Set it on the handle that writes:
    /// Windows keeps it for each handle of a socket. A stream without writes has nothing to
    /// set.
    fn set_write_timeout(&self, _timeout: Option<Duration>) -> io::Result<()> {
        Ok(())
    }
}

impl Timeout for TcpStream {
    fn set_read_timeout(&self, timeout: Option<Duration>) -> io::Result<()> {
        TcpStream::set_read_timeout(self, timeout)
    }

    fn set_write_timeout(&self, timeout: Option<Duration>) -> io::Result<()> {
        TcpStream::set_write_timeout(self, timeout)
    }
}

impl Timeout for UnixStream {
    fn set_read_timeout(&self, timeout: Option<Duration>) -> io::Result<()> {
        UnixStream::set_read_timeout(self, timeout)
    }

    fn set_write_timeout(&self, timeout: Option<Duration>) -> io::Result<()> {
        UnixStream::set_write_timeout(self, timeout)
    }
}

/// A stream whose reads end at a deadline: each read waits only for the time that is
/// left, so a peer that sends one byte at a time cannot hold the stream past it. After
/// [`Deadline::clear`], reads wait without a limit.
pub struct Deadline<S> {
    stream: S,
    at: Cell<Option<Instant>>,
    /// True while the stream has a read timeout of this wrapper.
    timed: Cell<bool>,
    /// True while the stream has the read timeout [`WAKE`].
    waking: Cell<bool>,
}

/// The read timeout of a stream after its deadline, on Windows. A `shutdown` of the
/// socket from another thread (the server closes the connections of a Mac that the owner
/// removed) does not wake a `recv` that waits on Windows, as it does on Unix. With this
/// timeout the read starts again each second, and a new `recv` of a socket that was shut
/// down fails at once: the thread of the connection ends, and the cleanup of the last
/// connection runs.
pub const WAKE: Option<Duration> = if cfg!(windows) {
    Some(Duration::from_secs(1))
} else {
    None
};

impl<S: Timeout> Deadline<S> {
    pub fn new(stream: S, at: Instant) -> Deadline<S> {
        Deadline {
            stream,
            at: Cell::new(Some(at)),
            timed: Cell::new(false),
            waking: Cell::new(false),
        }
    }

    pub fn clear(&self) {
        self.at.set(None);
    }
}

impl<S: Read + Timeout> Read for Deadline<S> {
    fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
        match self.at.get() {
            Some(at) => {
                let left = at.saturating_duration_since(Instant::now());
                if left.is_zero() {
                    return Err(io::Error::new(
                        io::ErrorKind::TimedOut,
                        // Not UI text: an error of the connection, for developers.
                        "the deadline passed",
                    ));
                }
                self.stream
                    .set_read_timeout(Some(left.max(Duration::from_millis(1))))?;
                self.timed.set(true);
            }
            None if WAKE.is_some() => {
                if !self.waking.get() {
                    self.stream.set_read_timeout(WAKE)?;
                    self.waking.set(true);
                    self.timed.set(false);
                }
                // The end of the timeout is not the end of the read: it starts again.
                loop {
                    match self.stream.read(buf) {
                        Err(e) if ryn_protocol::local::is_read_timeout(&e) => continue,
                        read => return read,
                    }
                }
            }
            None if self.timed.get() => {
                self.stream.set_read_timeout(None)?;
                self.timed.set(false);
            }
            None => {}
        }
        self.stream.read(buf)
    }
}

/// The connections that wait to sign in: at most `limit`, and at most `per_address` of
/// one address. A new connection never waits behind them:
///
/// - If its address has `per_address` waiting connections, the oldest of them closes.
/// - Else, if the gate is full, the oldest connection of the address with the most
///   waiting connections closes.
///
/// So a device that holds or opens connections without signing in closes only its own
/// connections while the gate has room. In a full gate, a client with `k` waiting
/// connections loses one only if no other address has more than `k`: the other
/// addresses then number at least `(limit - k) / k` (for a client with 1 waiting
/// connection, `limit - 1`; with 4 of 32, 7).
pub struct Gate {
    limit: usize,
    per_address: usize,
    waiting: Mutex<Waiting>,
}

#[derive(Default)]
struct Waiting {
    next: u64,
    streams: VecDeque<(u64, IpAddr, TcpStream)>,
}

impl Waiting {
    fn of(&self, address: IpAddr) -> usize {
        self.streams
            .iter()
            .filter(|(_, a, _)| *a == address)
            .count()
    }

    /// The address with the most waiting connections; of two with as many, the one
    /// whose oldest connection waited longer.
    fn busiest(&self) -> Option<IpAddr> {
        let mut best: Option<(usize, IpAddr)> = None;
        for (_, address, _) in &self.streams {
            let count = self.of(*address);
            if best.is_none_or(|(most, _)| count > most) {
                best = Some((count, *address));
            }
        }
        best.map(|(_, address)| address)
    }

    /// Closes the connection of `address` that waited longest. Its thread reads the end
    /// of the stream and ends.
    fn close_oldest_of(&mut self, address: IpAddr) {
        if let Some(at) = self.streams.iter().position(|(_, a, _)| *a == address) {
            let (_, _, stream) = self
                .streams
                .remove(at)
                .expect("the position is in the list");
            let _ = stream.shutdown(Shutdown::Both);
        }
    }
}

/// The place of one connection in a [`Gate`]. It leaves the gate when the connection
/// signs in ([`Ticket::pass`]) or ends (drop).
pub struct Ticket {
    gate: Arc<Gate>,
    id: u64,
}

impl Gate {
    pub fn new(limit: usize, per_address: usize) -> Arc<Gate> {
        Arc::new(Gate {
            limit,
            per_address,
            waiting: Mutex::new(Waiting::default()),
        })
    }

    /// Adds `stream` to the connections that wait. `None` if the stream cannot be
    /// copied: the caller drops it.
    pub fn admit(self: &Arc<Self>, stream: &TcpStream, address: IpAddr) -> Option<Ticket> {
        let copy = stream.try_clone().ok()?;
        let mut waiting = self.waiting.lock();
        let own = waiting.of(address);
        if own >= self.per_address.max(1) {
            waiting.close_oldest_of(address);
        } else if waiting.streams.len() >= self.limit.max(1) {
            let busiest = waiting.busiest().unwrap_or(address);
            waiting.close_oldest_of(busiest);
        }
        let id = waiting.next;
        waiting.next += 1;
        waiting.streams.push_back((id, address, copy));
        Some(Ticket {
            gate: self.clone(),
            id,
        })
    }

    pub fn close_all(&self) {
        for (_, _, stream) in self.waiting.lock().streams.drain(..) {
            let _ = stream.shutdown(Shutdown::Both);
        }
    }

    pub fn waiting(&self) -> usize {
        self.waiting.lock().streams.len()
    }

    fn leave(&self, id: u64) {
        self.waiting
            .lock()
            .streams
            .retain(|(other, _, _)| *other != id);
    }
}

impl Ticket {
    /// The connection signed in: it leaves the gate, and no new connection closes it.
    pub fn pass(self) {}
}

impl Drop for Ticket {
    fn drop(&mut self) {
        self.gate.leave(self.id);
    }
}

/// One of at most `limit` places, counted in a shared counter. The place is free again
/// when the value drops.
pub struct Place {
    count: Arc<AtomicUsize>,
}

impl Place {
    pub fn take(count: &Arc<AtomicUsize>, limit: usize) -> Option<Place> {
        if count.fetch_add(1, Ordering::SeqCst) >= limit {
            count.fetch_sub(1, Ordering::SeqCst);
            return None;
        }
        Some(Place {
            count: count.clone(),
        })
    }
}

impl Drop for Place {
    fn drop(&mut self) {
        self.count.fetch_sub(1, Ordering::SeqCst);
    }
}

/// One of at most `limit` places of one key (for example a reader app), counted in a map
/// that the keys share. The place is free again when the value drops.
pub struct KeyPlace {
    counts: Arc<Mutex<HashMap<String, usize>>>,
    key: String,
}

impl KeyPlace {
    pub fn take(
        counts: &Arc<Mutex<HashMap<String, usize>>>,
        key: &str,
        limit: usize,
    ) -> Option<KeyPlace> {
        let mut map = counts.lock();
        let count = map.entry(key.to_owned()).or_default();
        if *count >= limit {
            return None;
        }
        *count += 1;
        Some(KeyPlace {
            counts: counts.clone(),
            key: key.to_owned(),
        })
    }

    pub fn key(&self) -> &str {
        &self.key
    }
}

impl Drop for KeyPlace {
    fn drop(&mut self) {
        let mut map = self.counts.lock();
        if let Some(count) = map.get_mut(&self.key) {
            *count = count.saturating_sub(1);
            if *count == 0 {
                map.remove(&self.key);
            }
        }
    }
}

/// The writer of a session with another device: a write that waited `limit` and sent only a
/// part of its bytes, or a write that failed, ends the writes. The socket gives each write
/// at most `limit` (`SO_SNDTIMEO`), and a write returns a part only when it waited that
/// long without room.
/// Without this writer, `write_all` would wait `limit` again for each part: a peer that
/// reads no answer held a connection for twice the limit and more.
/// `None` lets each write wait: the app of this Mac.
pub struct WriteStall<W> {
    inner: W,
    limit: Option<Duration>,
    stalled: bool,
}

impl<W> WriteStall<W> {
    pub fn new(inner: W, limit: Option<Duration>) -> WriteStall<W> {
        WriteStall {
            inner,
            limit,
            stalled: false,
        }
    }

    pub fn get_ref(&self) -> &W {
        &self.inner
    }
}

impl<W: io::Write> io::Write for WriteStall<W> {
    fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
        if self.stalled {
            return Err(stalled());
        }
        let start = Instant::now();
        // A failed write ends the writes too: TLS takes the bytes of an answer before it
        // sends them, and drops the error of that send, so the next write would wait the
        // whole limit again.
        let written = match self.inner.write(buf) {
            Ok(written) => written,
            Err(error) => {
                if self.limit.is_some() && error.kind() != io::ErrorKind::Interrupted {
                    self.stalled = true;
                }
                return Err(error);
            }
        };
        // The clock of the socket and this clock can differ by a little: nine tenths of the
        // limit count as the limit.
        if written < buf.len()
            && self
                .limit
                .is_some_and(|limit| start.elapsed() >= limit * 9 / 10)
        {
            self.stalled = true;
        }
        Ok(written)
    }

    fn flush(&mut self) -> io::Result<()> {
        if self.stalled {
            return Err(stalled());
        }
        self.inner.flush()
    }
}

fn stalled() -> io::Error {
    io::Error::new(
        io::ErrorKind::TimedOut,
        // Not UI text: an error of the connection, for developers.
        "the other device takes no answer",
    )
}

#[cfg(test)]
#[path = "limits_tests.rs"]
mod tests;

#[cfg(test)]
#[path = "limits_write_stall_tests.rs"]
mod write_stall_tests;
