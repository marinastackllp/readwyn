//! The listeners of [`Server`]: the start and the stop of the Unix socket and of the TCP
//! port of the protocol.

use super::*;

impl Server {
    /// Starts the Unix socket and the TCP port.
    pub fn start(self: &Arc<Self>) -> ApiResult<()> {
        self.start_unix()?;
        self.open_ports();
        self.watch_networks();
        Ok(())
    }

    /// Opens the ports with settings that this process has just read. The networks come
    /// first: the next check of the watch can be 5 s away, and a port would be open until
    /// then on a network that the user did not share on.
    pub(super) fn open_ports(self: &Arc<Self>) {
        self.check_networks();
        self.restart_tcp();
    }

    /// Stops the listeners. Open connections end when their Mac closes them.
    pub fn stop(&self) {
        if let Some(listening) = self.tcp.lock().take() {
            listening.stop();
        }
        if let Some(listening) = self.opds.lock().take() {
            listening.stop();
        }
        self.stop_unix();
    }

    /// Stops the Unix socket: no new connection comes. The open connections go on.
    pub(super) fn stop_unix(&self) {
        if let Some(listening) = self.unix.lock().take() {
            listening.stop();
            let _ = fs::remove_file(socket_path(&self.app_support));
        }
    }

    fn start_unix(self: &Arc<Self>) -> ApiResult<()> {
        let path = socket_path(&self.app_support);
        // The socket of a long app folder is in the folder of the user. If another user
        // made that folder, or it is open to others, the socket does not start. On
        // Windows, the folder of the socket always gets an ACL for its owner only.
        let private = if cfg!(windows) {
            path.parent().map(Path::to_path_buf)
        } else {
            (path.parent() == Some(user_socket_folder().as_path())).then(user_socket_folder)
        };
        if let Some(folder) = private
            && let Err(reason) = prepare_socket_folder(&folder)
        {
            // The command host has the socket only: without it, no command reaches the
            // libraries, so it fails and gives them up.
            if self.command_host {
                log::warn!("the folder of the socket is not private: {reason}");
                return Err(ApiError::other(text!("server-socket-folder-not-private")));
            }
            eprintln!("Readwyn server does not start its Unix socket: {reason}");
            return Ok(());
        }
        let removed = fs::remove_file(&path);
        let listener = UnixListener::bind(&path).map_err(|e| match removed {
            // An old socket that did not go (no access, a read-only folder, a disk error)
            // makes the bind fail with "address in use": the error of the removal tells
            // the cause.
            Err(r)
                if e.kind() == std::io::ErrorKind::AddrInUse
                    && r.kind() != std::io::ErrorKind::NotFound =>
            {
                ryn_api::fault::io_error(&path, &r)
            }
            _ => ryn_api::fault::io_error(&path, &e),
        })?;
        // Only this user may connect: if the mode does not change, the socket does not
        // start.
        #[cfg(unix)]
        if let Err(error) =
            fs::set_permissions(&path, std::os::unix::fs::PermissionsExt::from_mode(0o600))
        {
            let _ = fs::remove_file(&path);
            return Err(ryn_api::fault::io_error(&path, &error));
        }
        let stop = Arc::new(AtomicBool::new(false));
        let server = self.clone();
        let flag = stop.clone();
        let thread = thread::Builder::new()
            .name("ryn-server-unix".into())
            .spawn(move || {
                for stream in listener.incoming() {
                    if flag.load(Ordering::SeqCst) {
                        break;
                    }
                    let Ok(stream) = stream else { continue };
                    let same_user = ryn_protocol::local::peer_is_this_user(&stream);
                    let server = server.clone();
                    // The connection counts from its accept on: the idle stop of the
                    // command host waits for it.
                    let connection = server.local_connection();
                    let _ = thread::Builder::new()
                        .name("ryn-server-local".into())
                        .spawn(move || {
                            let _connection = connection;
                            let read = match stream.try_clone() {
                                Ok(read) => read,
                                Err(_) => return,
                            };
                            server.serve(read, stream, Peer::Local { same_user });
                        });
                }
            })
            .map_err(|e| ApiError::other(e.to_string()))?;
        *self.unix.lock() = Some(Listening {
            stop,
            wake: WakeAddress::Unix(path),
            thread: Some(thread),
        });
        Ok(())
    }

    /// Starts the TCP port and the OPDS catalogue on the configured address again. An
    /// error goes to the status, and the watch of the networks tries again every 5 s
    /// (`network_watch`). While Readwyn server is off or sharing pauses, both stay closed:
    /// no other device can connect.
    pub fn restart_tcp(self: &Arc<Self>) {
        self.restart_protocol();
        self.restart_opds();
    }

    pub(super) fn restart_protocol(self: &Arc<Self>) {
        if let Some(listening) = self.tcp.lock().take() {
            listening.stop();
        }
        let config = self.config();
        if !self.shares_network(&config) || !self.holds_libraries() || self.network_paused() {
            *self.listen_error.lock() = None;
            return;
        }
        let address = format!("{}:{}", config.listen.ip(), config.port);
        let listener = match TcpListener::bind(&address) {
            Ok(listener) => listener,
            Err(error) => {
                log::warn!("the server cannot listen on {address}: {error}");
                *self.listen_error.lock() = Some(text!("server-cannot-listen", port = config.port));
                return;
            }
        };
        *self.listen_error.lock() = None;
        let local = match listener.local_addr() {
            Ok(local) => local,
            Err(error) => {
                log::warn!("the server cannot listen on {address}: {error}");
                *self.listen_error.lock() = Some(text!("server-cannot-listen", port = config.port));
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
        let thread = thread::Builder::new()
            .name("ryn-server-tcp".into())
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
                    let _ = stream.set_nodelay(true);
                    ryn_protocol::local::keep_alive(&stream);
                    let Some(ticket) = server.handshakes.admit(&stream, peer.ip()) else {
                        continue;
                    };
                    let server = server.clone();
                    let _ = thread::Builder::new()
                        .name("ryn-server-mac".into())
                        .spawn(move || {
                            let (read, closer) = match (stream.try_clone(), stream.try_clone()) {
                                (Ok(read), Ok(closer)) => (read, closer),
                                _ => return,
                            };
                            server.serve_with(
                                read,
                                stream,
                                Peer::Network(peer),
                                Some(ticket),
                                Some(closer),
                            );
                        });
                }
            });
        match thread {
            Ok(thread) => {
                *self.tcp.lock() = Some(Listening {
                    stop,
                    wake: WakeAddress::Tcp(wake),
                    thread: Some(thread),
                })
            }
            Err(error) => *self.listen_error.lock() = Some(error.to_string()),
        }
    }

    pub fn tcp_address(&self) -> Option<SocketAddr> {
        self.tcp.lock().as_ref().and_then(Listening::tcp_address)
    }
}
