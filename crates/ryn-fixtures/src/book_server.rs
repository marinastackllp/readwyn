//! A server of downloads on this computer, as `downloads.readwyn.com`: it sends the part of a file
//! that a request asks for, and it can fail as a real one does.

use std::collections::HashMap;
use std::io::{BufRead, BufReader, Write};
use std::net::{Shutdown, SocketAddr, TcpListener, TcpStream};
use std::sync::{Arc, Condvar, Mutex};
use std::thread::JoinHandle;
use std::time::{Duration, Instant};

use ryn_http::{Download, HttpClient, HttpError, Request, Response, UreqClient};

const SOURCE: &str = "https://downloads.readwyn.com";

/// The time between two pieces of a file that comes slowly.
const PIECE_TIME: Duration = Duration::from_millis(50);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ServerFault {
    /// The connection ends after so many bytes of the answer.
    Cut(usize),
    /// The rest comes after [`BookServer::mend`].
    Hold(usize),
    Status(u16),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Asked {
    pub path: String,
    /// The first byte of a request for a part.
    pub from: Option<usize>,
}

#[derive(Default)]
struct State {
    files: HashMap<String, Vec<u8>>,
    faults: HashMap<String, ServerFault>,
    asked: Vec<Asked>,
    away: bool,
    /// The bytes of a file in a second.
    pace: Option<usize>,
    limit: Option<RateLimit>,
}

/// After more than `requests` within `period`, each answer of a period is 429.
struct RateLimit {
    requests: usize,
    period: Duration,
    times: Vec<Instant>,
    blocked: Option<Instant>,
}

impl RateLimit {
    fn refuses(&mut self, now: Instant) -> bool {
        if self
            .blocked
            .is_some_and(|since| now.duration_since(since) < self.period)
        {
            return true;
        }
        self.times
            .retain(|time| now.duration_since(*time) < self.period);
        self.times.push(now);
        let refuses = self.times.len() > self.requests;
        self.blocked = refuses.then_some(now);
        refuses
    }
}

#[derive(Default)]
struct Shared {
    state: Mutex<State>,
    mended: Condvar,
}

pub struct BookServer {
    address: SocketAddr,
    shared: Arc<Shared>,
    listens: Mutex<Option<JoinHandle<()>>>,
}

impl Default for BookServer {
    fn default() -> BookServer {
        BookServer::new()
    }
}

impl BookServer {
    pub fn new() -> BookServer {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let server = BookServer {
            address: listener.local_addr().unwrap(),
            shared: Arc::default(),
            listens: Mutex::default(),
        };
        server.listen(listener);
        server
    }

    fn listen(&self, listener: TcpListener) {
        let served = self.shared.clone();
        let thread = std::thread::spawn(move || {
            for stream in listener.incoming().flatten() {
                if served.state.lock().unwrap().away {
                    return;
                }
                let shared = served.clone();
                std::thread::spawn(move || shared.answer(stream));
            }
        });
        *self.listens.lock().unwrap() = Some(thread);
    }

    /// `http://127.0.0.1:PORT`
    pub fn address(&self) -> String {
        format!("http://{}", self.address)
    }

    /// No connection opens after it, and each file on its way ends in the middle.
    pub fn go_away(&self) {
        self.shared.state.lock().unwrap().away = true;
        let Some(thread) = self.listens.lock().unwrap().take() else {
            return;
        };
        // The thread looks at `away` only after a connection.
        let _ = TcpStream::connect(self.address);
        let _ = thread.join();
    }

    /// At the same address.
    pub fn come_back(&self) {
        if self.listens.lock().unwrap().is_some() {
            return;
        }
        self.shared.state.lock().unwrap().away = false;
        self.listen(TcpListener::bind(self.address).unwrap());
    }

    /// The bytes of each file in a second, also of a file on its way. `None`: no limit.
    pub fn pace(&self, bytes: Option<usize>) {
        self.shared.state.lock().unwrap().pace = bytes;
    }

    /// As the rate limiting rule of `downloads.readwyn.com`, which counts the files of `/books/`.
    pub fn limit_requests(&self, requests: usize, period: Duration) {
        self.shared.state.lock().unwrap().limit = Some(RateLimit {
            requests,
            period,
            times: Vec::new(),
            blocked: None,
        });
    }

    /// `path`: for example `/books/<sha256>`.
    pub fn put(&self, path: &str, bytes: Vec<u8>) {
        let mut state = self.shared.state.lock().unwrap();
        state.files.insert(path.to_owned(), bytes);
    }

    pub fn fail(&self, path: &str, fault: ServerFault) {
        let mut state = self.shared.state.lock().unwrap();
        state.faults.insert(path.to_owned(), fault);
    }

    pub fn mend(&self) {
        self.shared.state.lock().unwrap().faults.clear();
        self.shared.mended.notify_all();
    }

    pub fn asked(&self) -> Vec<Asked> {
        self.shared.state.lock().unwrap().asked.clone()
    }

    /// Sends each request for the source of the books to this server.
    pub fn client(&self) -> Arc<dyn HttpClient> {
        Arc::new(ToServer {
            address: self.address(),
            http: UreqClient::allowing_plain_http(),
        })
    }
}

impl Shared {
    fn answer(&self, mut stream: TcpStream) {
        let mut lines = BufReader::new(stream.try_clone().unwrap()).lines();
        let first = lines.next().and_then(Result::ok).unwrap_or_default();
        let path = first.split(' ').nth(1).unwrap_or_default().to_owned();
        let mut from = None;
        for line in lines.map_while(Result::ok).take_while(|l| !l.is_empty()) {
            let line = line.to_ascii_lowercase();
            if let Some(range) = line.strip_prefix("range: bytes=") {
                from = range.trim_end_matches('-').parse().ok();
            }
        }
        let (file, fault) = {
            let mut state = self.state.lock().unwrap();
            state.asked.push(Asked {
                path: path.clone(),
                from,
            });
            let limit = state.limit.as_mut().filter(|_| path.starts_with("/books/"));
            let busy = limit.is_some_and(|limit| limit.refuses(Instant::now()));
            let fault = state.faults.get(&path).copied();
            (
                state.files.get(&path).cloned(),
                if busy {
                    Some(ServerFault::Status(429))
                } else {
                    fault
                },
            )
        };
        let (status, range, body) = match (file, fault, from) {
            (_, Some(ServerFault::Status(status)), _) => (status, None, Vec::new()),
            (None, ..) => (404, None, Vec::new()),
            (Some(file), _, Some(from)) if from >= file.len() => {
                (416, Some(format!("bytes */{}", file.len())), Vec::new())
            }
            (Some(file), _, Some(from)) => {
                let range = format!("bytes {from}-{}/{}", file.len() - 1, file.len());
                (206, Some(range), file[from..].to_vec())
            }
            (Some(file), _, None) => (200, None, file),
        };
        let range = range.map_or(String::new(), |r| format!("Content-Range: {r}\r\n"));
        let head = format!(
            "HTTP/1.1 {status} X\r\nContent-Length: {}\r\n{range}Connection: close\r\n\r\n",
            body.len()
        );
        let cut = match fault {
            Some(ServerFault::Cut(at) | ServerFault::Hold(at)) => at.min(body.len()),
            _ => body.len(),
        };
        let _ = stream.write_all(head.as_bytes());
        self.send(&mut stream, &body[..cut]);
        if matches!(fault, Some(ServerFault::Hold(_))) {
            let state = self.state.lock().unwrap();
            let held = |state: &mut State| state.faults.contains_key(&path);
            // A test that fails does not mend the server.
            let (state, _) = self
                .mended
                .wait_timeout_while(state, Duration::from_secs(60), held)
                .unwrap();
            drop(state);
            self.send(&mut stream, &body[cut..]);
        }
        let _ = stream.shutdown(Shutdown::Write);
    }

    fn send(&self, stream: &mut TcpStream, mut bytes: &[u8]) {
        while !bytes.is_empty() {
            let (away, pace) = {
                let state = self.state.lock().unwrap();
                (state.away, state.pace)
            };
            if away {
                return;
            }
            let pieces = PIECE_TIME.as_millis() as usize;
            let piece = pace.map_or(1 << 16, |pace| (pace * pieces / 1000).max(1));
            let (now, rest) = bytes.split_at(piece.min(bytes.len()));
            if stream.write_all(now).is_err() {
                return;
            }
            bytes = rest;
            if pace.is_some() {
                std::thread::sleep(PIECE_TIME);
            }
        }
    }
}

struct ToServer {
    address: String,
    http: UreqClient,
}

impl ToServer {
    fn here(&self, request: &Request) -> Request {
        let mut request = request.clone();
        assert!(
            request.url.starts_with(SOURCE),
            "a request to another host: {}",
            request.url
        );
        request.url = request.url.replacen(SOURCE, &self.address, 1);
        request
    }
}

impl HttpClient for ToServer {
    fn send(&self, request: &Request) -> Result<Response, HttpError> {
        self.http.send(&self.here(request))
    }

    fn download(&self, request: &Request) -> Result<Download, HttpError> {
        self.http.download(&self.here(request))
    }
}

#[cfg(test)]
#[path = "book_server_tests.rs"]
mod tests;
