use std::io::{BufReader, BufWriter, Write};
use std::net::{TcpListener, TcpStream};
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::mpsc::{Receiver, channel};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use ryn_api::{ApiError, Level};
use ryn_client::Wired;
use ryn_client::conn::{Endpoint, Identity, PairedKey, Pinned, Pool};
use ryn_protocol::keys::HybridKey;
use ryn_protocol::tls::{self, Half};
use ryn_protocol::wire::{
    Admission, Call, Greeting, Hello, MacStatus, Opening, PROTOCOL, Reply, read_frame, write_frame,
};
use serde_json::Value;

use crate::one_computer::WAIT;

pub type Side = Half<rustls::ServerConnection, TcpStream>;

pub fn key() -> &'static HybridKey {
    static KEY: std::sync::OnceLock<HybridKey> = std::sync::OnceLock::new();
    KEY.get_or_init(HybridKey::generate)
}

pub fn tls(stream: TcpStream, server_id: &str) -> std::io::Result<(Side, Side)> {
    let config = tls::server_config(&key().ed25519_seed());
    tls::accept_with_proof(config, key(), server_id, stream).map(|(halves, _)| halves)
}

pub fn greeting(server_id: &str, server_name: &str) -> Greeting {
    Greeting {
        protocol: PROTOCOL,
        server_id: server_id.into(),
        server_name: server_name.into(),
        status: MacStatus::Paired,
        local: false,
        version: String::new(),
        platform: String::new(),
        headless: false,
        build: String::new(),
    }
}

pub fn identity() -> Identity {
    Identity {
        mac_id: "mac-v".into(),
        mac_name: "Mac V".into(),
    }
}

pub enum Answer {
    Value(Value),
    File(&'static [u8]),
    Fault(ApiError),
    HeaderOfBody(u64),
    LastBeforeGone(Value),
}

impl Answer {
    pub fn of(value: &impl serde::Serialize) -> Answer {
        Answer::Value(serde_json::to_value(value).unwrap())
    }

    pub fn nothing() -> Answer {
        Answer::Value(Value::Null)
    }
}

#[derive(Debug, Default, PartialEq)]
pub struct Connection {
    pub got_proof: bool,
    pub said_hello: bool,
    pub opening: Option<String>,
}

#[derive(Default)]
struct Seen {
    connections: AtomicUsize,
    calls: Mutex<Vec<(Call, Vec<u8>)>>,
    is_gone: AtomicBool,
}

pub struct Fake {
    id: String,
    pub address: String,
    ended: Receiver<Connection>,
    seen: Arc<Seen>,
}

impl Fake {
    pub fn serve(
        greeting: Greeting,
        answer: impl Fn(&Call) -> Answer + Send + Sync + 'static,
    ) -> Fake {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let address = listener.local_addr().unwrap().to_string();
        let (end, ended) = channel();
        let seen = Arc::new(Seen::default());
        let fake = Fake {
            id: greeting.server_id.clone(),
            address,
            ended,
            seen: seen.clone(),
        };
        let (greeting, answer) = (Arc::new(greeting), Arc::new(answer));
        std::thread::spawn(move || {
            for stream in listener.incoming().map_while(Result::ok) {
                seen.connections.fetch_add(1, Ordering::SeqCst);
                if seen.is_gone.load(Ordering::SeqCst) {
                    continue;
                }
                let (greeting, answer) = (greeting.clone(), answer.clone());
                let (seen, end) = (seen.clone(), end.clone());
                std::thread::spawn(move || {
                    let mut connection = Connection::default();
                    let _ = converse(stream, &greeting, &mut connection, &seen, &*answer);
                    let _ = end.send(connection);
                });
            }
        });
        fake
    }

    pub fn hostile(answer: impl Fn(&Call) -> Answer + Send + Sync + 'static) -> Fake {
        Fake::serve(greeting("evil", "Evil Mac"), answer)
    }

    pub fn pool(&self) -> Pool {
        let endpoint = Endpoint::Tcp(self.address.clone());
        Pool::new(endpoint, identity(), Some(paired(&self.id)))
    }

    pub fn wired(&self, cache: PathBuf) -> Wired {
        Wired::remote(self.pool(), cache)
    }

    pub fn ended_connection(&self) -> Connection {
        self.ended.recv_timeout(WAIT).expect("a connection ends")
    }

    pub fn connections(&self) -> usize {
        self.seen.connections.load(Ordering::SeqCst)
    }

    pub fn calls<T>(&self, read: impl FnOnce(&[(Call, Vec<u8>)]) -> T) -> T {
        read(&self.seen.calls.lock().unwrap())
    }

    pub fn count(&self, is: impl Fn(&Call) -> bool) -> usize {
        self.calls(|calls| calls.iter().filter(|(call, _)| is(call)).count())
    }
}

fn converse(
    stream: TcpStream,
    greeting: &Greeting,
    connection: &mut Connection,
    seen: &Seen,
    answer: &(impl Fn(&Call) -> Answer + ?Sized),
) -> std::io::Result<()> {
    let (read, write) = tls(stream, &greeting.server_id)?;
    connection.got_proof = true;
    let (mut read, mut write) = (BufReader::new(read), BufWriter::new(write));
    read_frame::<Hello>(&mut read)?;
    connection.said_hello = true;
    write_frame(&mut write, greeting, &[])?;
    let (opening, _) = read_frame::<Opening>(&mut read)?;
    connection.opening = Some(format!("{opening:?}"));
    let level = Level::Admin;
    write_frame(&mut write, &Admission::Welcome { level }, &[])?;
    loop {
        let (call, body) = read_frame::<Call>(&mut read)?;
        let answer = answer(&call);
        seen.calls.lock().unwrap().push((call, body));
        match answer {
            Answer::Value(value) => write_frame(&mut write, &Reply::Ok(value), &[])?,
            Answer::File(bytes) => write_frame(&mut write, &Reply::Ok(Value::Null), bytes)?,
            Answer::Fault(error) => write_frame(&mut write, &Reply::Err(error), &[])?,
            Answer::HeaderOfBody(length) => announce(&mut write, length)?,
            Answer::LastBeforeGone(value) => {
                seen.is_gone.store(true, Ordering::SeqCst);
                return write_frame(&mut write, &Reply::Ok(value), &[]);
            }
        }
    }
}

fn announce(write: &mut impl Write, body_len: u64) -> std::io::Result<()> {
    let json = serde_json::to_vec(&Reply::Ok(Value::Null))?;
    write.write_all(&(json.len() as u32).to_be_bytes())?;
    write.write_all(&json)?;
    write.write_all(&body_len.to_be_bytes())?;
    write.flush()
}

/// Less than the time (4 s) after which a client gives a silent server up, so a client that waits
/// for a body that never comes gives `None`.
pub fn before_the_client_gives_up<T: Send + 'static>(
    call: impl FnOnce() -> T + Send + 'static,
) -> Option<T> {
    let (send, receive) = channel();
    std::thread::spawn(move || {
        let _ = send.send(call());
    });
    receive.recv_timeout(Duration::from_secs(3)).ok()
}

pub fn paired(server_id: &str) -> PairedKey {
    PairedKey {
        server_id: server_id.into(),
        mac: HybridKey::generate(),
        pinned: Pinned {
            key: key().public(),
            name: "Fake Mac".into(),
        },
    }
}
