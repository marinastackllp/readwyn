//! The driver never opens an SSH connection of its own: each new connection asks the owner to
//! approve a key. It uses the master that runs.

use std::net::TcpListener;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

use crate::incus::Result;

pub fn pick_socket(names: &[String], remote: &str) -> Option<String> {
    let prefix = format!("{remote}-");
    let mut found = names.iter().filter(|n| n.starts_with(&prefix));
    let first = found.next()?;
    if found.next().is_some() {
        return None;
    }
    Some(first.clone())
}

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
            "the SSH master connection of {} does not run; open it again",
            socket.display()
        ));
    }
    Ok(socket)
}

/// ssh needs a host name on its command line, and the master answers whatever it is.
fn master(socket: &Path, args: &[&str]) -> Command {
    let mut c = Command::new("ssh");
    c.arg("-S").arg(socket).args(args).arg("box");
    c.stdin(Stdio::null());
    c
}

pub fn forward_spec(local: u16, address: &str, port: u16) -> String {
    format!("127.0.0.1:{local}:{address}:{port}")
}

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

pub enum VncRoute {
    Direct(String),
    Forward(Forward),
}

impl VncRoute {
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
