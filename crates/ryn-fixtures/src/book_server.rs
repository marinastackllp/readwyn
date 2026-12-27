//! A server of downloads on this computer, as `downloads.readwyn.com`: it sends the part of a file
//! that a request asks for, and it can fail as a real one does.

use std::collections::HashMap;
use std::io::{BufRead, BufReader, Write};
use std::net::{Shutdown, TcpListener, TcpStream};
use std::sync::{Arc, Condvar, Mutex};
use std::time::Duration;

use ryn_http::{Download, HttpClient, HttpError, Request, Response, UreqClient};

const SOURCE: &str = "https://downloads.readwyn.com";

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
}

#[derive(Default)]
struct Shared {
    state: Mutex<State>,
    mended: Condvar,
}

pub struct BookServer {
    address: String,
    shared: Arc<Shared>,
}

impl Default for BookServer {
    fn default() -> BookServer {
        BookServer::new()
    }
}

impl BookServer {
    pub fn new() -> BookServer {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let address = format!("http://{}", listener.local_addr().unwrap());
        let shared = Arc::new(Shared::default());
        let served = shared.clone();
        std::thread::spawn(move || {
            for stream in listener.incoming().flatten() {
                let shared = served.clone();
                std::thread::spawn(move || shared.answer(stream));
            }
        });
        BookServer { address, shared }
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

    /// Each file comes whole again.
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
            address: self.address.clone(),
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
            (
                state.files.get(&path).cloned(),
                state.faults.get(&path).copied(),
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
        let _ = stream.write_all(&body[..cut]);
        let _ = stream.flush();
        if matches!(fault, Some(ServerFault::Hold(_))) {
            let state = self.state.lock().unwrap();
            let held = |state: &mut State| state.faults.contains_key(&path);
            // A test that fails does not mend the server.
            let (state, _) = self
                .mended
                .wait_timeout_while(state, Duration::from_secs(60), held)
                .unwrap();
            drop(state);
            let _ = stream.write_all(&body[cut..]);
        }
        let _ = stream.shutdown(Shutdown::Write);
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
