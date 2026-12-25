use super::*;
use crate::network_marks::Attached;

const NETWORK_WATCH: std::time::Duration = std::time::Duration::from_secs(5);

/// A new mark pushes out the oldest, so `server.json` does not grow with each shared network.
const MAX_SHARED_NETWORKS: usize = 32;

impl Server {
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

    pub fn set_attached_networks(&self, f: impl Fn() -> Vec<Attached> + Send + Sync + 'static) {
        *self.attached_networks.lock() = Arc::new(f);
    }

    fn attached_networks(&self) -> Vec<Attached> {
        let attached = self.attached_networks.lock().clone();
        attached()
    }

    pub fn network_paused(&self) -> bool {
        self.network_paused.load(Ordering::SeqCst)
    }

    pub fn check_networks(self: &Arc<Self>) {
        self.read_held_lists();
        let config = self.config();
        if !self.shares_network(&config) || !self.holds_libraries() {
            return;
        }
        let paused = if self.is_headless() || config.listen == ListenAddress::ThisMac {
            // A headless server has no window that can share on a new network, so it always
            // listens.
            false
        } else {
            let attached = self.attached_networks();
            if config.shared_networks.is_empty() {
                // No network of the address was up when the user chose it or turned the server on:
                // the networks of now count as shared.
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
                self.close_connections();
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

    /// A file that does not parse stays so, and each read of it writes a line to the log.
    fn read_held_lists(self: &Arc<Self>) {
        let held = |error: &ApiError| error.mark != Some(ryn_api::ErrorMark::FileDoesNotParse);
        let devices = {
            let mut macs = self.macs.lock();
            macs.unread().is_some_and(held) && macs.read_again()
        };
        let apps = {
            let mut apps = self.reader_apps.lock();
            apps.unread().is_some_and(held) && apps.read_again()
        };
        if devices || apps {
            self.restart_tcp();
            self.changed();
        }
    }

    pub(super) fn networks_now(&self) -> Vec<Attached> {
        if self.command_host {
            Vec::new()
        } else {
            self.attached_networks()
        }
    }

    pub(super) fn share_goes_on(&self) {
        self.network_paused.store(false, Ordering::SeqCst);
    }
}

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

fn pauses(listen: &ListenAddress, shared: &[String], attached: &[Attached]) -> bool {
    attached
        .iter()
        .any(|network| on_listen(listen, network) && !shared.contains(&network.mark))
}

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
