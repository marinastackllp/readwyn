use std::cell::Cell;
use std::collections::{HashMap, VecDeque};
use std::io::{self, Read};
use std::net::{IpAddr, Shutdown, TcpStream};
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::{Duration, Instant};

use parking_lot::Mutex;
use ryn_protocol::local::UnixStream;

pub trait Timeout {
    fn set_read_timeout(&self, timeout: Option<Duration>) -> io::Result<()>;

    /// Set it on the handle that writes: Windows keeps it for each handle of a socket.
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

/// Each read waits only for the time that is left, so a peer that sends one byte at a time cannot
/// hold the stream.
pub struct Deadline<S> {
    stream: S,
    at: Cell<Option<Instant>>,
    timed: Cell<bool>,
    waking: Cell<bool>,
}

/// On Windows, a `shutdown` from another thread does not wake a `recv` that waits. A new `recv`
/// fails at once, so the read starts again each second.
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
    pub fn pass(self) {}
}

impl Drop for Ticket {
    fn drop(&mut self) {
        self.gate.leave(self.id);
    }
}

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

/// The socket limits each write (`SO_SNDTIMEO`), but `write_all` would wait `limit` again for each
/// part that a slow peer takes.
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
        // TLS takes the bytes before it sends them and drops the error of that send, so the next
        // write would wait the whole limit again.
        let written = match self.inner.write(buf) {
            Ok(written) => written,
            Err(error) => {
                if self.limit.is_some() && error.kind() != io::ErrorKind::Interrupted {
                    self.stalled = true;
                }
                return Err(error);
            }
        };
        // The clock of the socket and this clock can differ by a little.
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
