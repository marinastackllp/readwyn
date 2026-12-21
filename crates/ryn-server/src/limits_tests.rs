use super::*;
use std::net::TcpListener;

fn pair(listener: &TcpListener) -> (TcpStream, TcpStream) {
    let client = TcpStream::connect(listener.local_addr().unwrap()).unwrap();
    let (server, _) = listener.accept().unwrap();
    (client, server)
}

#[test]
fn a_new_connection_over_the_limit_closes_the_oldest() {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let gate = Gate::new(2, 2);
    let (mut first, a) = pair(&listener);
    let (_second, b) = pair(&listener);
    let (_third, c) = pair(&listener);
    let ta = gate.admit(&a, ip(1)).unwrap();
    let tb = gate.admit(&b, ip(1)).unwrap();
    assert_eq!(gate.waiting(), 2);
    let tc = gate.admit(&c, ip(1)).unwrap();
    assert_eq!(gate.waiting(), 2);
    first
        .set_read_timeout(Some(Duration::from_secs(2)))
        .unwrap();
    assert_eq!(first.read(&mut [0u8; 8]).unwrap(), 0);
    drop(ta);
    assert_eq!(gate.waiting(), 2);
    tb.pass();
    assert_eq!(gate.waiting(), 1);
    drop(tc);
    assert_eq!(gate.waiting(), 0);
}

/// An address of the home network; the streams of a test all come from 127.0.0.1.
fn ip(n: u8) -> IpAddr {
    IpAddr::from([192, 168, 1, n])
}

fn closed(client: &mut TcpStream) -> bool {
    client
        .set_read_timeout(Some(Duration::from_millis(20)))
        .unwrap();
    // The end of the timeout is `WouldBlock` on Unix and `TimedOut` on Windows.
    !matches!(client.read(&mut [0u8; 8]), Err(e) if ryn_protocol::local::is_read_timeout(&e))
}

#[test]
fn a_flood_from_one_address_closes_only_its_own_connections() {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let gate = Gate::new(32, 8);
    let (mut app, server) = pair(&listener);
    let _app_ticket = gate.admit(&server, ip(2)).unwrap();
    let mut flood = Vec::new();
    for _ in 0..200 {
        let (client, server) = pair(&listener);
        flood.push((client, gate.admit(&server, ip(66)).unwrap()));
    }
    assert!(!closed(&mut app), "the flood closed the reader app");
    assert_eq!(gate.waiting(), 1 + 8);
    assert!(!closed(&mut flood[199].0));
    assert!(closed(&mut flood[0].0));
}

#[test]
fn a_full_gate_closes_a_connection_of_the_address_with_the_most() {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let gate = Gate::new(4, 3);
    let mut held = Vec::new();
    for n in [2, 9, 9, 9] {
        let (client, server) = pair(&listener);
        held.push((client, gate.admit(&server, ip(n)).unwrap()));
    }
    let (mut third, server) = pair(&listener);
    let _t = gate.admit(&server, ip(3)).unwrap();
    assert_eq!(gate.waiting(), 4);
    assert!(
        !closed(&mut held[0].0),
        "the only connection of 192.168.1.2"
    );
    assert!(closed(&mut held[1].0));
    assert!(!closed(&mut held[2].0));
    assert!(!closed(&mut third));
}

#[test]
fn places_come_back_when_they_drop() {
    let count = Arc::new(AtomicUsize::new(0));
    let one = Place::take(&count, 2).unwrap();
    let _two = Place::take(&count, 2).unwrap();
    assert!(Place::take(&count, 2).is_none());
    drop(one);
    assert!(Place::take(&count, 2).is_some());
}
