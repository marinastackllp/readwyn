//! The reader apps of [`Server`]: the OPDS catalogue, its address, and its apps.

use super::*;

impl Server {
    /// Starts the OPDS catalogue on the configured address and port again, or stops it.
    /// It listens only while Readwyn server and "Share with reader apps" are on, while
    /// this process holds the libraries, and while sharing does not pause. When it starts,
    /// it opens the store of each library in the background, so the first request of a
    /// reader app does not wait for it.
    pub fn restart_opds(self: &Arc<Self>) {
        // The connections of the old listener end at their next request.
        let generation = self.opds_generation.fetch_add(1, Ordering::SeqCst) + 1;
        if let Some(listening) = self.opds.lock().take() {
            listening.stop();
        }
        let config = self.config();
        if !self.shares_network(&config)
            || !config.opds
            || !self.holds_libraries()
            || self.network_paused()
        {
            *self.opds_error.lock() = None;
            return;
        }
        let address = format!("{}:{}", config.listen.ip(), config.opds_port);
        let listener = match TcpListener::bind(&address) {
            Ok(listener) => listener,
            Err(error) => {
                log::warn!("the catalogue cannot listen on {address}: {error}");
                *self.opds_error.lock() = Some(text!(
                    "server-catalogue-cannot-listen",
                    port = config.opds_port
                ));
                return;
            }
        };
        *self.opds_error.lock() = None;
        let local = match listener.local_addr() {
            Ok(local) => local,
            Err(error) => {
                log::warn!("the catalogue cannot listen on {address}: {error}");
                *self.opds_error.lock() = Some(text!(
                    "server-catalogue-cannot-listen",
                    port = config.opds_port
                ));
                return;
            }
        };
        let wake = if local.ip().is_unspecified() {
            SocketAddr::from(([127, 0, 0, 1], local.port()))
        } else {
            local
        };
        let stop = Arc::new(AtomicBool::new(false));
        let flag = stop.clone();
        let server = self.clone();
        let waiting = self.opds_waiting.clone();
        // The accept loop reads nothing: each connection gets its thread at once, and a
        // connection over the limit of those that wait closes the one that waited
        // longest.
        let thread = thread::Builder::new()
            .name("ryn-opds".into())
            .spawn(move || {
                for stream in listener.incoming() {
                    if flag.load(Ordering::SeqCst) {
                        break;
                    }
                    let Ok(stream) = stream else {
                        // For example, no file descriptor is free: wait, do not spin.
                        thread::sleep(std::time::Duration::from_millis(50));
                        continue;
                    };
                    let Ok(peer) = stream.peer_addr() else {
                        continue;
                    };
                    let Some(ticket) = waiting.admit(&stream, peer.ip()) else {
                        continue;
                    };
                    let server = server.clone();
                    let _ = thread::Builder::new()
                        .name("ryn-opds-app".into())
                        .spawn(move || crate::opds::serve(server, stream, generation, ticket));
                }
            });
        // The first request of a reader app opens the store of each library (60,000
        // books: about 300 ms in a VM). Do that now, in the background.
        let core = self.core.clone();
        let _ = thread::Builder::new()
            .name("ryn-opds-warm".into())
            .spawn(move || {
                for library in core.libraries().unwrap_or_default() {
                    let _ = core.catalogue_count(&library.id, &ryn_api::Filter::default());
                }
            });
        match thread {
            Ok(thread) => {
                *self.opds.lock() = Some(Listening {
                    stop,
                    wake: WakeAddress::Tcp(wake),
                    thread: Some(thread),
                })
            }
            Err(error) => *self.opds_error.lock() = Some(error.to_string()),
        }
    }

    pub fn opds_address(&self) -> Option<SocketAddr> {
        self.opds.lock().as_ref().and_then(Listening::tcp_address)
    }

    /// A place of a connection of the catalogue that signed in as reader app `app`, if
    /// one is free: one of the [`crate::opds::MAX_CONNECTIONS`] places, and one of the
    /// [`crate::opds::MAX_CONNECTIONS_PER_APP`] places of the app.
    pub fn opds_place(&self, app: &str) -> Option<crate::opds::OpdsPlace> {
        let of_app = crate::limits::KeyPlace::take(
            &self.opds_by_app,
            app,
            crate::opds::MAX_CONNECTIONS_PER_APP,
        )?;
        let all = crate::limits::Place::take(&self.opds_connections, crate::opds::MAX_CONNECTIONS)?;
        Some(crate::opds::OpdsPlace { _all: all, of_app })
    }

    pub fn opds_generation(&self) -> u64 {
        self.opds_generation.load(Ordering::SeqCst)
    }

    /// True while the catalogue answers: both settings are on and this process holds the
    /// libraries. A connection that a reader app keeps open ends when this turns false.
    pub fn catalogue_open(&self) -> bool {
        let config = self.config();
        config.enabled && config.opds && self.holds_libraries()
    }

    pub fn sign_in_reader_app(&self, user: &str, password: &str) -> Option<ryn_api::ReaderApp> {
        let now = self.clock.now();
        self.reader_apps.lock().sign_in(user, password, now)
    }

    pub fn now(&self) -> ryn_api::Timestamp {
        self.clock.now()
    }

    pub fn reader_apps(&self) -> ryn_api::ReaderApps {
        let config = self.config();
        let bound = self.opds_address();
        let listening = bound.is_some();
        // The port that the catalogue holds: the setting, or the free port that the
        // system gave for the setting 0.
        let port = bound.map_or(config.opds_port, |a| a.port());
        let networks = if listening {
            config::networks()
        } else {
            Vec::new()
        };
        ryn_api::ReaderApps {
            sharing: config.opds,
            server_enabled: config.enabled,
            addresses: if listening {
                config::catalogue_addresses(&config.listen, port, &networks)
            } else {
                Vec::new()
            },
            listen: config.listen,
            port: config.opds_port,
            listen_error: self.opds_error.lock().clone(),
            apps: self.reader_apps.lock().list(),
            names: config.opds_names,
        }
    }

    /// True if the catalogue answers a request with the `Host` header `host`
    /// (`opds::names::host_allowed`).
    pub fn opds_host_allowed(&self, host: Option<&str>) -> bool {
        crate::opds::names::host_allowed(host, &self.config.lock().opds_names)
    }

    /// Stores the other names of this Mac that the catalogue answers. The next request
    /// uses them: the catalogue does not restart.
    pub fn set_reader_app_names(self: &Arc<Self>, names: &[String]) -> ApiResult<()> {
        let names = crate::opds::names::clean_names(names)?;
        self.change_config(|config| config.opds_names = names)?;
        self.changed();
        Ok(())
    }

    /// Stores "Share with reader apps (OPDS)" and opens or closes the catalogue.
    pub fn set_reader_app_sharing(self: &Arc<Self>, on: bool) -> ApiResult<()> {
        self.change_config(|config| config.opds = on)?;
        self.restart_opds();
        self.changed();
        Ok(())
    }

    pub fn set_reader_app_port(self: &Arc<Self>, port: u16) -> ApiResult<()> {
        if port == 0 {
            return Err(ApiError::invalid(text!("server-port-range")));
        }
        self.change_config(|config| config.opds_port = port)?;
        self.restart_opds();
        self.changed();
        match self.opds_error.lock().clone() {
            Some(error) => Err(ApiError::other(error)),
            None => Ok(()),
        }
    }

    pub fn add_reader_app(
        &self,
        name: &str,
        currently_reading: bool,
    ) -> ApiResult<ryn_api::NewReaderApp> {
        let now = self.clock.now();
        let (app, password) = self.reader_apps.lock().add(name, currently_reading, now)?;
        self.changed();
        Ok(ryn_api::NewReaderApp {
            app,
            address: self.reader_apps().address().map(str::to_owned),
            password,
        })
    }

    pub fn set_reader_app_currently_reading(&self, id: &str, on: bool) -> ApiResult<()> {
        let result = self.reader_apps.lock().set_currently_reading(id, on);
        self.changed();
        result
    }

    /// Removes reader app `id`: its next request gets HTTP 401.
    pub fn remove_reader_app(&self, id: &str) -> ApiResult<()> {
        let result = self.reader_apps.lock().remove(id);
        self.changed();
        result
    }
}
