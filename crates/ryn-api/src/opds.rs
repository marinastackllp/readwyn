//! The OPDS catalogue of the server of this Mac: the reader apps that may open it, and
//! the strings that Settings › Other devices › Reader apps shows. `docs/engine/server.md`,
//! "Reader apps", gives the rules.

use serde::{Deserialize, Serialize};

use crate::{ListenAddress, Network, Timestamp};

/// The default port of the OPDS catalogue. It is apart from the port of the Readwyn
/// protocol, 7313.
pub const DEFAULT_OPDS_PORT: u16 = 7314;

/// The path of the root of the catalogue.
pub const OPDS_PATH: &str = "/opds";

/// A reader app that may open the catalogue, with its own user name and password.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ReaderApp {
    pub id: String,
    /// The name that the owner gave it, for example "Kindle Scribe KOReader".
    pub name: String,
    /// The user name of HTTP Basic authentication.
    pub user: String,
    pub added_at: Timestamp,
    /// The time of the last request with its user name and password.
    pub last_connected: Option<Timestamp>,
    /// The reader app sees the feed "Currently reading". Off by default.
    #[serde(default)]
    pub currently_reading: bool,
}

/// The catalogue of the server of this Mac and its reader apps.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct ReaderApps {
    /// The setting "Share with reader apps (OPDS)".
    pub sharing: bool,
    /// The setting Readwyn server: the catalogue listens only while both are on.
    pub server_enabled: bool,
    pub listen: ListenAddress,
    pub port: u16,
    /// The address of the catalogue on each network that it listens on, for example
    /// `http://192.168.1.20:7314/opds`. Empty while the catalogue does not listen.
    pub addresses: Vec<String>,
    /// The catalogue could not listen, for example because the port is in use.
    pub listen_error: Option<String>,
    /// The reader apps, in the order that they were added.
    pub apps: Vec<ReaderApp>,
    /// The other names of this Mac that the catalogue answers, besides an IP address,
    /// `localhost`, a `.local` name, and a name without a dot: lower case, in the order
    /// that the owner typed them (`docs/engine/server.md`, "Reader apps").
    #[serde(default)]
    pub names: Vec<String>,
}

impl ReaderApps {
    /// True while the catalogue answers reader apps.
    pub fn listening(&self) -> bool {
        self.sharing && self.server_enabled && self.listen_error.is_none()
    }

    /// The address that Settings shows with Copy, and the sheet of a new reader app.
    pub fn address(&self) -> Option<&str> {
        self.addresses.first().map(String::as_str)
    }

    /// The notice under the address: a warning while other devices can reach the
    /// catalogue, and a note while only this Mac can.
    pub fn notice(&self) -> Option<CatalogueNotice> {
        if !self.listening() {
            return None;
        }
        Some(match &self.listen {
            ListenAddress::ThisMac => CatalogueNotice::ThisMacOnly,
            ListenAddress::AllNetworks => CatalogueNotice::AllNetworks,
            ListenAddress::Network(ip) => CatalogueNotice::Network(ip.clone()),
        })
    }
}

/// The notice under the address of the catalogue.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CatalogueNotice {
    /// The catalogue listens on all the networks of this Mac, so other devices can reach
    /// it. Basic authentication over HTTP sends the password in clear.
    AllNetworks,
    /// The catalogue listens on the network of this address of this Mac, so the other
    /// devices of that network can reach it.
    Network(String),
    /// The catalogue listens on this Mac only, so no reader app on another device can
    /// reach it.
    ThisMacOnly,
}

impl CatalogueNotice {
    /// The text of the notice. A warning names the network of "Network" by its name in
    /// `networks` (`ServerStatus::networks`), as `ServerStatus::listen_warning` does.
    pub fn text(&self, networks: &[Network]) -> String {
        match self {
            CatalogueNotice::AllNetworks => ryn_text::text!("opds-notice-all").to_owned(),
            CatalogueNotice::Network(ip) => match networks.iter().find(|n| n.ip == *ip) {
                Some(network) => {
                    ryn_text::text!("opds-notice-network", network = network.name.as_str())
                }
                None => ryn_text::text!("opds-notice-address", address = ip.as_str()),
            },
            CatalogueNotice::ThisMacOnly => ryn_text::text!("opds-notice-this-mac").to_owned(),
        }
    }

    /// True for the warning (yellow), false for the note.
    pub fn is_warning(&self) -> bool {
        *self != CatalogueNotice::ThisMacOnly
    }
}

/// A reader app that was just added, with its password. The password shows only once:
/// the server keeps only a hash of it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct NewReaderApp {
    pub app: ReaderApp,
    /// The address of the catalogue, if it listens.
    pub address: Option<String>,
    pub password: String,
}

/// The address of the catalogue at `host` and `port`: `http://192.168.1.20:7314/opds`.
/// The paths of the catalogue are under `/opds`.
pub fn catalogue_address(host: &str, port: u16) -> String {
    format!("http://{host}:{port}{OPDS_PATH}")
}

#[cfg(test)]
#[path = "opds_tests.rs"]
mod tests;
