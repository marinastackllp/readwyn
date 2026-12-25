use ryn_protocol::local::Listener;

use super::*;

const STOP_CHECK: std::time::Duration = std::time::Duration::from_secs(1);

/// `None`: the listener stops. The wake connection of the stop can fail, for example if the address
/// of the listener left the computer: the flag counts also without it.
pub(super) fn next_connection<L: Listener>(listener: &L, stop: &AtomicBool) -> Option<L::Stream> {
    loop {
        let waited = listener.wait(STOP_CHECK);
        if stop.load(Ordering::SeqCst) {
            return None;
        }
        match waited.and_then(|()| listener.next()) {
            Ok(stream) => return Some(stream),
            Err(error)
                if matches!(
                    error.kind(),
                    std::io::ErrorKind::WouldBlock | std::io::ErrorKind::Interrupted
                ) => {}
            // For example, no file descriptor is free: do not spin.
            Err(_) => thread::sleep(std::time::Duration::from_millis(50)),
        }
    }
}

pub(super) fn bind_tcp(address: &str) -> std::io::Result<TcpListener> {
    let listener = TcpListener::bind(address)?;
    listener.set_nonblocking(true)?;
    Ok(listener)
}

fn bind_unix(path: &Path) -> std::io::Result<UnixListener> {
    let listener = UnixListener::bind(path)?;
    listener.set_nonblocking(true)?;
    Ok(listener)
}

impl Server {
    pub fn start(self: &Arc<Self>) -> ApiResult<()> {
        self.start_unix()?;
        self.open_ports();
        self.watch_networks();
        Ok(())
    }

    /// The networks come first, or a port is open for up to 5 s on a network that the user did not
    /// share on.
    pub(super) fn open_ports(self: &Arc<Self>) {
        self.check_networks();
        self.restart_tcp();
    }

    pub fn stop(&self) {
        if let Some(listening) = self.tcp.lock().take() {
            listening.stop();
        }
        if let Some(listening) = self.opds.lock().take() {
            listening.stop();
        }
        self.stop_unix();
    }

    pub(super) fn stop_unix(&self) {
        if let Some(listening) = self.unix.lock().take() {
            listening.stop();
            let _ = fs::remove_file(socket_path(&self.app_support));
        }
    }

    fn start_unix(self: &Arc<Self>) -> ApiResult<()> {
        let path = socket_path(&self.app_support);
        let private = if cfg!(windows) {
            path.parent().map(Path::to_path_buf)
        } else {
            (path.parent() == Some(user_socket_folder().as_path())).then(user_socket_folder)
        };
        if let Some(folder) = private
            && let Err(reason) = prepare_socket_folder(&folder)
        {
            // The command host has the socket only: without it, no command reaches the libraries.
            if self.command_host {
                log::warn!("the folder of the socket is not private: {reason}");
                return Err(ApiError::other(text!("server-socket-folder-not-private")));
            }
            eprintln!("Readwyn server does not start its Unix socket: {reason}");
            return Ok(());
        }
        let removed = fs::remove_file(&path);
        let listener = bind_unix(&path).map_err(|e| match removed {
            // If an old socket does not go (no access, a read-only folder), the bind fails with
            // "address in use": the error of the removal tells the cause.
            Err(r)
                if e.kind() == std::io::ErrorKind::AddrInUse
                    && r.kind() != std::io::ErrorKind::NotFound =>
            {
                ryn_api::fault::io_error(&path, &r)
            }
            _ => ryn_api::fault::io_error(&path, &e),
        })?;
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
                while let Some(stream) = next_connection(&listener, &flag) {
                    let same_user = ryn_protocol::local::peer_is_this_user(&stream);
                    let server = server.clone();
                    // Count from the accept on, not in the thread: the idle stop of the command
                    // host waits for the connection.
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

    pub fn restart_tcp(self: &Arc<Self>) {
        self.restart_protocol();
        self.restart_opds();
    }

    pub(super) fn restart_protocol(self: &Arc<Self>) {
        if let Some(listening) = self.tcp.lock().take() {
            listening.stop();
        }
        let config = self.config();
        if !self.shares_network(&config)
            || !self.holds_libraries()
            || self.network_paused()
            || self.macs.lock().unread().is_some()
        {
            *self.listen_error.lock() = None;
            return;
        }
        let address = format!("{}:{}", config.listen.ip(), config.port);
        let listener = match bind_tcp(&address) {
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
                while let Some(stream) = next_connection(&listener, &flag) {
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
