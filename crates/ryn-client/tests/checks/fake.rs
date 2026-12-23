use std::net::TcpStream;

use ryn_api::Level;
use ryn_client::conn::{PairedKey, Pinned};
use ryn_protocol::keys::HybridKey;
use ryn_protocol::tls::{self, Half};
use ryn_protocol::wire::{Admission, Greeting, MacStatus, PROTOCOL};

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

pub fn welcome() -> Admission {
    Admission::Welcome {
        level: Level::Admin,
    }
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
