#![cfg(unix)]

use std::ffi::CString;
use std::fs;
use std::os::unix::ffi::OsStrExt;
use std::sync::mpsc;
use std::time::Duration;

use ryn_device::identity::{DEVICE_ID_FILE, read_device_id};

#[test]
fn sec_device_id_of_a_fifo_does_not_block() {
    let root = std::env::temp_dir().join(format!("ryn-kobo-sec-s28-0-{}-fifo", std::process::id()));
    let mount = root.join("KOBOeReader");
    let id_file = mount.join(DEVICE_ID_FILE);
    fs::create_dir_all(id_file.parent().unwrap()).unwrap();
    let _ = fs::remove_file(&id_file);
    let path = CString::new(id_file.as_os_str().as_bytes()).unwrap();
    // SAFETY: `path` is a valid C string that lives across the call.
    let made = unsafe { libc::mkfifo(path.as_ptr(), 0o600) };
    assert_eq!(
        made,
        0,
        "mkfifo failed: {}",
        std::io::Error::last_os_error()
    );

    let (tx, rx) = mpsc::channel();
    let thread_mount = mount.clone();
    std::thread::spawn(move || {
        let _ = tx.send(read_device_id(&thread_mount));
    });
    let result = rx.recv_timeout(Duration::from_secs(10));

    if result.is_err() {
        // Free the blocked reader: open the FIFO for writing and close it at once, so
        // that the reader sees the end of the file.
        // SAFETY: `path` is a valid C string; the descriptor is closed at once.
        unsafe {
            let fd = libc::open(path.as_ptr(), libc::O_WRONLY | libc::O_NONBLOCK);
            if fd >= 0 {
                libc::close(fd);
            }
        }
    }

    match result {
        Ok(id) => assert_eq!(id, None, "a FIFO is no device ID file"),
        Err(_) => panic!(
            "read_device_id blocked for 10 s on a FIFO at {DEVICE_ID_FILE}: \
             the device watcher would never return"
        ),
    }
}
