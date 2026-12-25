use serde::{Deserialize, Serialize};

use crate::{DamagedFile, ListenAddress, Network, Timestamp};

pub const DEFAULT_OPDS_PORT: u16 = 7314;

pub const OPDS_PATH: &str = "/opds";

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ReaderApp {
    pub id: String,
    pub name: String,
    pub user: String,
    pub added_at: Timestamp,
    pub last_connected: Option<Timestamp>,
    #[serde(default)]
    pub currently_reading: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct ReaderApps {
    pub sharing: bool,
    pub server_enabled: bool,
    pub listen: ListenAddress,
    pub port: u16,
    pub addresses: Vec<String>,
    pub listen_error: Option<String>,
    pub apps: Vec<ReaderApp>,
    #[serde(default)]
    pub names: Vec<String>,
    #[serde(default)]
    pub network_paused: bool,
    #[serde(default)]
    pub unread: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[serde(deserialize_with = "crate::newer::known_or_none")]
    pub damaged: Option<DamagedFile>,
}

impl ReaderApps {
    pub fn listening(&self) -> bool {
        self.sharing && self.server_enabled && !self.network_paused && self.listen_error.is_none()
    }

    pub fn address(&self) -> Option<&str> {
        self.addresses.first().map(String::as_str)
    }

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

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CatalogueNotice {
    AllNetworks,
    Network(String),
    ThisMacOnly,
}

impl CatalogueNotice {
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

    pub fn is_warning(&self) -> bool {
        *self != CatalogueNotice::ThisMacOnly
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct NewReaderApp {
    pub app: ReaderApp,
    pub address: Option<String>,
    pub password: String,
}

pub fn catalogue_address(host: &str, port: u16) -> String {
    format!("http://{host}:{port}{OPDS_PATH}")
}

#[cfg(test)]
#[path = "opds_tests.rs"]
mod tests;
