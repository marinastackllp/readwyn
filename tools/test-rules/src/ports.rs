use std::fs::{self, File};
use std::net::{Ipv4Addr, TcpListener};
use std::ops::Range;
use std::path::{Path, PathBuf};
use std::sync::Mutex;

/// Linux gives ports from here for port 0 and for each outgoing connection. macOS and Windows start
/// at 49152.
pub const FIRST_GIVEN_PORT: u16 = 32768;

const FIRST: u16 = 12_000;

/// One lock for each port would pass the 256 open files that macOS gives a process.
const PORTS_OF_A_BLOCK: u16 = 32;

/// For a server that stops and listens on its port again: another test can get a port of the
/// system in between.
pub fn port_to_use_again() -> u16 {
    static BLOCKS: Mutex<Vec<Block>> = Mutex::new(Vec::new());
    let mut blocks = BLOCKS.lock().unwrap();
    loop {
        let free = |port: &u16| TcpListener::bind((Ipv4Addr::LOCALHOST, *port)).is_ok();
        if let Some(port) = blocks.last_mut().and_then(|own| own.ports.find(free)) {
            return port;
        }
        blocks.push(Block::reserve(&shared_folder()));
    }
}

struct Block {
    ports: Range<u16>,
    /// The system frees it when the process ends, also after a crash.
    _lock: File,
}

impl Block {
    fn reserve(folder: &Path) -> Block {
        make_for_each_user(folder);
        (FIRST..FIRST_GIVEN_PORT)
            .step_by(PORTS_OF_A_BLOCK.into())
            .find_map(|first| {
                Some(Block {
                    ports: first..first + PORTS_OF_A_BLOCK,
                    _lock: try_lock(&folder.join(first.to_string()))?,
                })
            })
            .unwrap_or_else(|| panic!("no block of ports is free in {}", folder.display()))
    }
}

/// Not `TMPDIR` on Unix: `readwyn-linux box` gives each run its own.
fn shared_folder() -> PathBuf {
    let temporary = if cfg!(unix) {
        PathBuf::from("/tmp")
    } else {
        std::env::temp_dir()
    };
    temporary.join("readwyn-test-ports")
}

fn make_for_each_user(folder: &Path) {
    let made = fs::create_dir(folder).is_ok();
    #[cfg(unix)]
    if made {
        use std::os::unix::fs::PermissionsExt;
        fs::set_permissions(folder, fs::Permissions::from_mode(0o1777)).unwrap();
    }
    #[cfg(not(unix))]
    let _ = made;
}

fn try_lock(path: &Path) -> Option<File> {
    // The file of another user opens only for reading.
    let file = File::open(path).or_else(|_| File::create_new(path)).ok()?;
    file.try_lock().ok()?;
    Some(file)
}

#[cfg(test)]
#[path = "ports_tests.rs"]
mod tests;
