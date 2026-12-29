use std::net::{TcpListener, TcpStream};
use std::sync::{Arc, mpsc};

use ryn_api::Level;
use ryn_protocol::keys::HybridKey;
use ryn_protocol::tls::{self, Half};
use ryn_protocol::wire::{
    Admission, Call, Greeting, Hello, MacStatus, Opening, PROTOCOL, Reply, ServerProof, read_frame,
    write_frame,
};

use super::{Endpoint, Identity, PairedKey, Pinned, Pool};

pub type Side = Half<rustls::ServerConnection, TcpStream>;

pub fn key() -> &'static HybridKey {
    static KEY: std::sync::OnceLock<HybridKey> = std::sync::OnceLock::new();
    KEY.get_or_init(HybridKey::generate)
}

pub fn pinned(name: &str) -> Pinned {
    Pinned {
        key: key().public(),
        name: name.to_owned(),
    }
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

pub fn paired(server_id: &str) -> PairedKey {
    PairedKey {
        server_id: server_id.into(),
        mac: HybridKey::generate(),
        pinned: pinned("Fake Mac"),
    }
}

pub fn identity() -> Identity {
    Identity {
        mac_id: "b".into(),
        mac_name: "Mac B".into(),
    }
}

pub fn pool_to(address: String) -> Pool {
    Pool::new(Endpoint::Tcp(address), identity(), Some(paired("a")))
}

pub fn listen() -> (TcpListener, String) {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let address = listener.local_addr().unwrap().to_string();
    (listener, address)
}

/// The handshake of the server "a", which lets the other side in.
pub fn welcome(stream: TcpStream) -> std::io::Result<(Side, Side)> {
    let (mut read, mut write) = tls(stream, "a")?;
    read_frame::<Hello>(&mut read)?;
    write_frame(&mut write, &greeting("a", "Mac A"), &[])?;
    read_frame::<Opening>(&mut read)?;
    let level = Level::Admin;
    write_frame(&mut write, &Admission::Welcome { level }, &[])?;
    Ok((read, write))
}

/// The server "a", which answers each call with `answer`, and a pool that is paired with it.
pub fn serve(answer: impl Fn(Call, Vec<u8>) -> (Reply, Vec<u8>) + Send + Sync + 'static) -> Pool {
    let (listener, address) = listen();
    let answer = Arc::new(answer);
    std::thread::spawn(move || {
        for stream in listener.incoming().flatten() {
            let answer = answer.clone();
            std::thread::spawn(move || -> std::io::Result<()> {
                let (mut read, mut write) = welcome(stream)?;
                loop {
                    let (call, body) = read_frame::<Call>(&mut read)?;
                    let (reply, body) = answer(call, body);
                    write_frame(&mut write, &reply, &body)?;
                }
            });
        }
    });
    pool_to(address)
}

/// A server that gives `proof`. The channel gives `true` for each connection that sent Hello, and
/// `false` for each one that ended before.
pub fn hello_server(
    key: HybridKey,
    proof: impl Fn(&tls::Exporter) -> ServerProof + Send + 'static,
) -> (String, mpsc::Receiver<bool>) {
    let (listener, address) = listen();
    let (send, came) = mpsc::channel();
    std::thread::spawn(move || {
        for stream in listener.incoming().flatten() {
            let config = tls::server_config(&key.ed25519_seed());
            let hello = tls::accept(config, stream).is_ok_and(|mut stream| {
                let exporter = tls::server_exporter(&stream.conn).unwrap();
                let _ = write_frame(&mut stream, &proof(&exporter), &[]);
                read_frame::<Hello>(&mut stream).is_ok()
            });
            let _ = send.send(hello);
        }
    });
    (address, came)
}
