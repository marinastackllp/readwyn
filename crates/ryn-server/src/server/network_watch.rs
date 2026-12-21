//! The watch of the networks of [`Server`] (`docs/engine/server.md`, "Sharing pauses on
//! another network", and "A listener that did not start"): every 5 s, the server checks
//! the networks of this computer. Sharing pauses on a network that the user did not share
//! on, and a listener that did not start tries again.
//!
//! The watch runs on a thread of the server that holds the libraries. The command host has
//! no watch: it listens on no network.
//!
//! A listener that did not start: if the TCP port or the OPDS catalogue did not start
//! (`ServerStatus::listen_error`, `ReaderApps::listen_error`), the watch starts it again,
//! for example when the Mac started before its Wi-Fi had its address, or another program
//! held the port for a time. When the listener starts, the error goes, and Settings shows
//! the address. While the error stays, the watch tries again every 5 s, the message stays
//! the same, and Settings shows no change.
//!
//! Sharing pauses: if Readwyn server is on and "Network" is "All networks" or one network,
//! sharing pauses when the Mac joins a network that the user did not share on, for example
//! a café after the home Wi-Fi. The Mac can get the same address in the café
//! (`192.168.1.20`), so the address does not tell the networks apart: the mark of a network
//! does (`crate::network_marks`).
//! - `server.json` keeps the marks of the shared networks (`ServerConfig::shared_networks`,
//!   at most `MAX_SHARED_NETWORKS`, 32: a new mark pushes out the oldest). The server adds
//!   the marks of the networks of "Network" when the user chooses "Network" or the port
//!   (`Server::set_listen`), and when the user turns Readwyn server on
//!   (`Server::save_enabled`).
//! - With "All networks", each network of the Mac counts. With one network, only the
//!   network of its address counts.
//! - On a network that is not shared, the server closes the TCP port and the OPDS
//!   catalogue, and the signed-in connections of the paired devices end.
//!   `ServerStatus::network_paused` is true, and `ServerStatus::addresses` is empty. When
//!   the Mac is on a shared network again, the listeners start again.
//! - A `server.json` without marks (no network of the address was up when the user chose
//!   "Network" or turned Readwyn server on): the first check takes the networks of now as
//!   shared.
//! - "This Mac only" never pauses. The headless server never pauses: it has no window that
//!   can share on a new network.
//! - Limits: a VPN that starts gives a new network, and "All networks" pauses. A router of
//!   the same hardware address on two networks gives one mark.

use super::*;
use crate::network_marks::Attached;

/// The time between two checks of the networks.
const NETWORK_WATCH: std::time::Duration = std::time::Duration::from_secs(5);

/// The most marks that `server.json` keeps. A new mark pushes out the oldest. So the list
/// of shared networks, and `server.json` with it, does not grow each time the user shares
/// on one more network.
const MAX_SHARED_NETWORKS: usize = 32;

impl Server {
    /// Starts the thread that checks the networks every 5 s ([`Server::check_networks`]).
    /// The thread ends when the server ends or gives up the libraries.
    pub(super) fn watch_networks(self: &Arc<Self>) {
        if self.command_host || self.network_watch.swap(true, Ordering::SeqCst) {
            return;
        }
        let server = Arc::downgrade(self);
        let spawned = thread::Builder::new()
            .name("ryn-server-networks".into())
            .spawn(move || {
                loop {
                    thread::sleep(NETWORK_WATCH);
                    let Some(server) = server.upgrade() else {
                        return;
                    };
                    if !server.holds_libraries() {
                        server.network_watch.store(false, Ordering::SeqCst);
                        return;
                    }
                    server.check_networks();
                }
            });
        if spawned.is_err() {
            self.network_watch.store(false, Ordering::SeqCst);
        }
    }

    /// Gives the server the networks of a test in place of the networks of this computer.
    pub fn set_attached_networks(&self, f: impl Fn() -> Vec<Attached> + Send + Sync + 'static) {
        *self.attached_networks.lock() = Arc::new(f);
    }

    fn attached_networks(&self) -> Vec<Attached> {
        let attached = self.attached_networks.lock().clone();
        attached()
    }

    /// True while sharing pauses on a network that the user did not share on.
    pub fn network_paused(&self) -> bool {
        self.network_paused.load(Ordering::SeqCst)
    }

    /// Checks the networks of this computer once. Sharing pauses if this computer is on a
    /// network of the listening address that the user did not share on, and goes on when
    /// it is back on a shared network. While sharing goes on, a listener that did not start
    /// (the address is not up yet, the port is in use) tries again.
    pub fn check_networks(self: &Arc<Self>) {
        let config = self.config();
        if !self.shares_network(&config) || !self.holds_libraries() {
            return;
        }
        let paused = if self.is_headless() || config.listen == ListenAddress::ThisMac {
            // A headless server is for the other devices: it has no window that can share
            // on a new network, so it always listens. "This Mac only" is on no network.
            false
        } else {
            let attached = self.attached_networks();
            if config.shared_networks.is_empty() {
                // No shared network yet (no network of the address was up when the user
                // chose it or turned the server on): sharing goes on, on the networks of
                // now. The settings change only if a network of the address is up.
                let mut shared = config.clone();
                share_on(&mut shared, &attached);
                if !shared.shared_networks.is_empty() {
                    let _ = self.change_config(|config| share_on(config, &attached));
                }
                false
            } else {
                pauses(&config.listen, &config.shared_networks, &attached)
            }
        };
        if self.network_paused.swap(paused, Ordering::SeqCst) != paused {
            self.restart_tcp();
            if paused {
                // No other device keeps a connection that came from the network before.
                self.close_signed_in(None);
            }
            self.changed();
            return;
        }
        if paused {
            return;
        }
        if self.listen_error.lock().is_some() {
            self.restart_protocol();
            if self.listen_error.lock().is_none() {
                self.changed();
            }
        }
        if self.opds_error.lock().is_some() {
            self.restart_opds();
            if self.opds_error.lock().is_none() {
                self.changed();
            }
        }
    }

    /// The networks of this computer now, for [`share_on`]. None for the command host: it
    /// listens on no network.
    pub(super) fn networks_now(&self) -> Vec<Attached> {
        if self.command_host {
            Vec::new()
        } else {
            self.attached_networks()
        }
    }

    /// Sharing goes on: the user shared on the networks of now ([`share_on`]).
    pub(super) fn share_goes_on(&self) {
        self.network_paused.store(false, Ordering::SeqCst);
    }
}

/// Adds the marks of the networks of `config.listen` in `attached` to the networks that
/// the user shares on. `server.json` keeps the newest [`MAX_SHARED_NETWORKS`].
pub(super) fn share_on(config: &mut ServerConfig, attached: &[Attached]) {
    for network in attached {
        if on_listen(&config.listen, network) && !config.shared_networks.contains(&network.mark) {
            config.shared_networks.push(network.mark.clone());
        }
    }
    let over = config
        .shared_networks
        .len()
        .saturating_sub(MAX_SHARED_NETWORKS);
    config.shared_networks.drain(..over);
}

/// True if a network of `listen` in `attached` is not a network that the user shares on.
fn pauses(listen: &ListenAddress, shared: &[String], attached: &[Attached]) -> bool {
    attached
        .iter()
        .any(|network| on_listen(listen, network) && !shared.contains(&network.mark))
}

/// True if the server listens on `network` at `listen`.
fn on_listen(listen: &ListenAddress, network: &Attached) -> bool {
    match listen {
        ListenAddress::ThisMac => false,
        ListenAddress::AllNetworks => true,
        ListenAddress::Network(ip) => network.ip == *ip,
    }
}

#[cfg(test)]
#[path = "network_watch_tests.rs"]
mod tests;
