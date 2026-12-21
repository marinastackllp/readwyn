use std::net::TcpStream;

use ryn_protocol::keys::HybridKey;
use ryn_protocol::tls::{self, Half};
use ryn_protocol::wire::{Greeting, MacStatus, PROTOCOL};

use super::{PairedKey, Pinned};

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

/// Runs TLS and sends the `ServerProof` of [`key`] for `server_id` on `stream`.
pub fn tls(stream: TcpStream, server_id: &str) -> std::io::Result<(Side, Side)> {
    let config = tls::server_config(&key().ed25519_seed());
    tls::accept_with_proof(config, key(), server_id, stream).map(|(halves, _)| halves)
}

/// The greeting of the fake server `server_id` to a Mac that paired with it over TCP:
/// the status `Paired`, not local. The Mac then proves its key with `Opening::Prove`.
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

/// The key of a Mac that paired with the fake server `server_id`: its pinned key is
/// [`key`], so the Mac sends Hello to the fake server and proves its own key.
pub fn paired(server_id: &str) -> PairedKey {
    PairedKey {
        server_id: server_id.into(),
        mac: HybridKey::generate(),
        pinned: pinned("Fake Mac"),
    }
}
