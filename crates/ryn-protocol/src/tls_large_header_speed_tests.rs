//! A header near the limit of an Admin goes through TLS at the speed of the connection,
//! not of a slow read (`docs/security.md`). A call header of 207 MB with 69 million empty
//! terms took more than 30 s to reach the server.

use super::*;
use crate::wire::{CallHead, read_call_head};
use std::io::BufReader;
use std::net::{TcpListener, TcpStream};
use std::time::Duration;

use ryn_test_rules::cpu::work_cpu_time;

const SEED: [u8; 32] = [7; 32];

/// A `words_saved` call of `count` empty terms, as a frame: its header length, the header,
/// and a body length of 0.
fn empty_terms(count: usize) -> Vec<u8> {
    let mut json = br#"{"call":"words_saved","terms":["#.to_vec();
    for _ in 0..count {
        json.extend_from_slice(br#""","#);
    }
    json.extend_from_slice(br#""""]}"#);
    let mut frame = (json.len() as u32).to_be_bytes().to_vec();
    frame.extend_from_slice(&json);
    frame.extend_from_slice(&0u64.to_be_bytes());
    frame
}

/// The CPU time (`ryn_test_rules::cpu`) of the read of the call head of `frame`, read as
/// the server reads a session: a [`Half`] of the TLS stream in a `BufReader`. Under nextest
/// the write of the client counts too. The load of other processes does not move it.
fn server_read_time(frame: Vec<u8>) -> Duration {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let address = listener.local_addr().unwrap();
    let server = std::thread::spawn(move || {
        let (stream, _) = listener.accept().unwrap();
        let tls = accept(server_config(&SEED), stream).unwrap();
        let (read, _write) = Half::pair(tls);
        let mut read = BufReader::new(read);
        let start = work_cpu_time();
        let head = read_call_head(&mut read, || ryn_api::Level::Admin).unwrap();
        assert!(matches!(head, CallHead::TooManyValues { body: 0 }));
        work_cpu_time().saturating_sub(start)
    });
    let mut tls = connect(TcpStream::connect(address).unwrap()).unwrap();
    tls.write_all(&frame).unwrap();
    tls.flush().unwrap();
    server.join().unwrap()
}

#[test]
fn sec_a_header_of_tens_of_megabytes_reads_in_linear_time() {
    // 20 and 40 million terms: 60 MB and 120 MB of header.
    let small = server_read_time(empty_terms(20_000_000));
    let large = server_read_time(empty_terms(40_000_000));
    eprintln!("60 MB: {small:?}, 120 MB: {large:?}");
    assert!(
        large < small * 3 + Duration::from_secs(1),
        "twice the header took {large:?} against {small:?}"
    );
    assert!(large < Duration::from_secs(10), "120 MB took {large:?}");
}
