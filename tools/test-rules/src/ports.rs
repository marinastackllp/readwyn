use std::net::{Ipv4Addr, TcpListener};
use std::sync::atomic::{AtomicU32, Ordering};

/// Linux gives ports from here for port 0 and for each outgoing connection. macOS and Windows start
/// at 49152.
pub const FIRST_GIVEN_PORT: u16 = 32768;

const FIRST: u32 = 12_000;

/// For a server that stops and listens on its port again: another test can get a port of the
/// system in between.
pub fn port_to_use_again() -> u16 {
    static NEXT: AtomicU32 = AtomicU32::new(0);
    let ports = u32::from(FIRST_GIVEN_PORT) - FIRST;
    // nextest runs each test in a process of its own, and their IDs follow each other.
    let of_this_process = std::process::id().wrapping_mul(16);
    for _ in 0..ports {
        let next = of_this_process.wrapping_add(NEXT.fetch_add(1, Ordering::Relaxed));
        let port = (FIRST + next % ports) as u16;
        if TcpListener::bind((Ipv4Addr::LOCALHOST, port)).is_ok() {
            return port;
        }
    }
    panic!("no port from {FIRST} to {FIRST_GIVEN_PORT} is free");
}

#[cfg(test)]
#[path = "ports_tests.rs"]
mod tests;
