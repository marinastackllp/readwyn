//! The port forwards of the SSH master connection to the build server.
//!
//! The driver never opens an SSH connection of its own: each new connection asks the
//! owner to approve a key. It finds the control socket of the master that runs
//! (`docs/platforms/vm-linux.md`, "The build server: the connection and the leases"), and asks that master for a forward (`ssh -O forward`).
//! The socket is `READWYN_BOX_SOCKET`, or else the one socket of `~/.ssh/sockets/` whose
//! name starts with the name of the Incus remote and a dash.

use std::net::TcpListener;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

use crate::incus::Result;

/// The control socket among the names of a folder: the one name that starts with
/// `<remote>-`. `None` if no name or more than one name matches.
pub fn pick_socket(names: &[String], remote: &str) -> Option<String> {
    let prefix = format!("{remote}-");
    let mut found = names.iter().filter(|n| n.starts_with(&prefix));
    let first = found.next()?;
    if found.next().is_some() {
        return None;
    }
    Some(first.clone())
}

/// The control socket of the master connection, checked with `ssh -O check`. If the master
/// does not run, the driver stops: open the master again, as the guide of the server says.
pub fn control_socket(remote: &str) -> Result<PathBuf> {
    let socket = match std::env::var_os("READWYN_BOX_SOCKET") {
        Some(path) => PathBuf::from(path),
        None => {
            let home = std::env::var_os("HOME").ok_or("no HOME")?;
            let dir = Path::new(&home).join(".ssh/sockets");
            let names: Vec<String> = std::fs::read_dir(&dir)
                .map_err(|e| format!("{}: {e}", dir.display()))?
                .filter_map(|e| e.ok())
                .map(|e| e.file_name().to_string_lossy().into_owned())
                .collect();
            let name = pick_socket(&names, remote).ok_or_else(|| {
                format!(
                    "no single control socket {remote}-* in {}; set READWYN_BOX_SOCKET",
                    dir.display()
                )
            })?;
            dir.join(name)
        }
    };
    let ok = master(&socket, &["-O", "check"])
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()
        .is_ok_and(|s| s.success());
    if !ok {
        return Err(format!(
            "the SSH master connection of {} does not run; open it again (docs/platforms/vm-linux.md, \"The build server: the connection and the leases\")",
            socket.display()
        ));
    }
    Ok(socket)
}

/// `ssh -S SOCKET ARGS box`: a command to the master. The last word is a host name
/// that ssh needs on its command line; the master answers whatever it is.
fn master(socket: &Path, args: &[&str]) -> Command {
    let mut c = Command::new("ssh");
    c.arg("-S").arg(socket).args(args).arg("box");
    c.stdin(Stdio::null());
    c
}

/// The argument of `-L` for a local port to a port of an address behind the server.
pub fn forward_spec(local: u16, address: &str, port: u16) -> String {
    format!("127.0.0.1:{local}:{address}:{port}")
}

/// A forward of a free local port to a port of an address behind the server. The
/// forward ends when the value goes away.
pub struct Forward {
    socket: PathBuf,
    spec: String,
    pub local: u16,
}

impl Forward {
    pub fn open(socket: &Path, address: &str, port: u16) -> Result<Self> {
        let local = TcpListener::bind("127.0.0.1:0")
            .and_then(|l| l.local_addr())
            .map_err(|e| format!("no free local port: {e}"))?
            .port();
        let spec = forward_spec(local, address, port);
        let out = master(socket, &["-O", "forward", "-L", &spec])
            .output()
            .map_err(|e| format!("ssh: {e}"))?;
        if !out.status.success() {
            return Err(format!(
                "the forward {spec} failed: {}",
                String::from_utf8_lossy(&out.stderr).trim()
            ));
        }
        Ok(Self {
            socket: socket.to_path_buf(),
            spec,
            local,
        })
    }

    /// `127.0.0.1:PORT`, the local end.
    pub fn server(&self) -> String {
        format!("127.0.0.1:{}", self.local)
    }
}

impl Drop for Forward {
    fn drop(&mut self) {
        let _ = master(&self.socket, &["-O", "cancel", "-L", &self.spec])
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .status();
    }
}

/// The way to a TCP port of an instance of the server. From an instance on the network of
/// the server (`docs/platforms/vm-linux.md`), the port answers directly. From the Mac it does not, and
/// the route is a forward of the SSH master connection.
pub enum VncRoute {
    Direct(String),
    Forward(Forward),
}

impl VncRoute {
    /// The direct address if the port answers within 2 s, else a forward of the master
    /// connection of `remote`.
    pub fn open(remote: &str, address: &str, port: u16) -> Result<Self> {
        let direct = format!("{address}:{port}");
        let answers = direct.parse::<std::net::SocketAddr>().is_ok_and(|to| {
            std::net::TcpStream::connect_timeout(&to, std::time::Duration::from_secs(2)).is_ok()
        });
        if answers {
            return Ok(VncRoute::Direct(direct));
        }
        let socket = control_socket(remote)?;
        Ok(VncRoute::Forward(Forward::open(&socket, address, port)?))
    }

    /// The address that the client connects to.
    pub fn server(&self) -> String {
        match self {
            VncRoute::Direct(address) => address.clone(),
            VncRoute::Forward(forward) => forward.server(),
        }
    }
}

#[cfg(test)]
#[path = "ssh_tests.rs"]
mod tests;
