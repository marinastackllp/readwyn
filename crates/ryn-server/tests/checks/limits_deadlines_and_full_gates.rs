use std::cell::RefCell;
use std::io::{self, Read};
use std::net::{IpAddr, TcpListener, TcpStream};
use std::rc::Rc;
use std::sync::mpsc;
use std::time::{Duration, Instant};

use ryn_protocol::local::UnixStream;
use ryn_server::limits::{Deadline, Gate, Timeout, WAKE};

fn timed_out(result: &io::Result<usize>) -> bool {
    matches!(result, Err(e)
        if e.kind() == io::ErrorKind::WouldBlock || e.kind() == io::ErrorKind::TimedOut)
}

/// Reads once from `stream` behind a deadline 200 ms away, on another thread, while the
/// other end sends nothing. The result of the read, or `None` if the read did not end
/// within 5 s.
fn read_past_deadline<S: Read + Timeout + Send + 'static>(stream: S) -> Option<io::Result<usize>> {
    let (tx, rx) = mpsc::channel();
    std::thread::spawn(move || {
        let mut deadline = Deadline::new(stream, Instant::now() + Duration::from_millis(200));
        let _ = tx.send(deadline.read(&mut [0u8; 8]));
    });
    rx.recv_timeout(Duration::from_secs(5)).ok()
}

#[test]
fn mut_a_tcp_read_ends_at_the_deadline() {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let client = TcpStream::connect(listener.local_addr().unwrap()).unwrap();
    let (server, _) = listener.accept().unwrap();
    let result = read_past_deadline(server).expect("the TCP read waited past the deadline");
    assert!(timed_out(&result), "{result:?}");
    drop(client);
}

#[test]
fn mut_a_unix_read_ends_at_the_deadline() {
    let (client, server) = UnixStream::pair().unwrap();
    let result = read_past_deadline(server).expect("the Unix read waited past the deadline");
    assert!(timed_out(&result), "{result:?}");
    drop(client);
}

struct Fake {
    data: io::Cursor<Vec<u8>>,
    timeouts: Rc<RefCell<Vec<Option<Duration>>>>,
}

impl Fake {
    fn new(data: &[u8]) -> (Fake, Rc<RefCell<Vec<Option<Duration>>>>) {
        let timeouts = Rc::new(RefCell::new(Vec::new()));
        (
            Fake {
                data: io::Cursor::new(data.to_vec()),
                timeouts: timeouts.clone(),
            },
            timeouts,
        )
    }
}

impl Read for Fake {
    fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
        self.data.read(buf)
    }
}

impl Timeout for Fake {
    fn set_read_timeout(&self, timeout: Option<Duration>) -> io::Result<()> {
        self.timeouts.borrow_mut().push(timeout);
        Ok(())
    }
}

#[test]
fn mut_a_cleared_deadline_reads_after_its_time() {
    let (fake, _) = Fake::new(b"abc");
    let mut deadline = Deadline::new(fake, Instant::now() + Duration::from_millis(50));
    deadline.clear();
    std::thread::sleep(Duration::from_millis(150));
    let mut buf = [0u8; 3];
    assert_eq!(deadline.read(&mut buf).unwrap(), 3);
    assert_eq!(&buf, b"abc");
}

#[test]
fn mut_a_cleared_deadline_turns_the_timeout_off_once() {
    let (fake, timeouts) = Fake::new(b"abcdef");
    let mut deadline = Deadline::new(fake, Instant::now() + Duration::from_secs(60));
    let mut buf = [0u8; 1];
    assert_eq!(deadline.read(&mut buf).unwrap(), 1);
    assert_eq!(timeouts.borrow().len(), 1);
    assert!(timeouts.borrow()[0].is_some());
    deadline.clear();
    assert_eq!(deadline.read(&mut buf).unwrap(), 1);
    assert_eq!(deadline.read(&mut buf).unwrap(), 1);
    let seen = timeouts.borrow().clone();
    assert_eq!(seen.len(), 2, "{seen:?}");
    // No timeout, or on Windows the timeout that wakes the read (`limits::WAKE`).
    assert_eq!(seen[1], WAKE, "{seen:?}");
}

#[test]
fn mut_a_deadline_cleared_before_its_first_read_sets_no_timeout() {
    let (fake, timeouts) = Fake::new(b"ab");
    let mut deadline = Deadline::new(fake, Instant::now() + Duration::from_secs(60));
    deadline.clear();
    let mut buf = [0u8; 1];
    assert_eq!(deadline.read(&mut buf).unwrap(), 1);
    assert_eq!(deadline.read(&mut buf).unwrap(), 1);
    // On Windows, only the timeout that wakes the read (`limits::WAKE`), once.
    let expected: Vec<Option<Duration>> = WAKE.into_iter().map(Some).collect();
    assert_eq!(*timeouts.borrow(), expected);
}

/// An address of the home network; the streams of a test all come from 127.0.0.1.
fn ip(n: u8) -> IpAddr {
    IpAddr::from([192, 168, 1, n])
}

fn pair(listener: &TcpListener) -> (TcpStream, TcpStream) {
    let client = TcpStream::connect(listener.local_addr().unwrap()).unwrap();
    let (server, _) = listener.accept().unwrap();
    (client, server)
}

fn closed(client: &mut TcpStream) -> bool {
    // On macOS, a socket that the peer reset refuses its options.
    if client
        .set_read_timeout(Some(Duration::from_millis(50)))
        .is_err()
    {
        return true;
    }
    !matches!(client.read(&mut [0u8; 8]), Err(e)
        if e.kind() == io::ErrorKind::WouldBlock || e.kind() == io::ErrorKind::TimedOut)
}

#[test]
fn mut_of_two_busiest_addresses_the_one_that_waited_longer_loses_a_connection() {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let gate = Gate::new(4, 3);
    let mut held = Vec::new();
    for n in [5, 6, 5, 6] {
        let (client, server) = pair(&listener);
        held.push((client, gate.admit(&server, ip(n)).unwrap()));
    }
    // 192.168.1.7 comes to a full gate. 192.168.1.5 and 192.168.1.6 have 2 waiting
    // connections each; the oldest connection of 192.168.1.5 waited longer.
    let (mut newest, server) = pair(&listener);
    let _ticket = gate.admit(&server, ip(7)).unwrap();
    assert_eq!(gate.waiting(), 4);
    assert!(
        closed(&mut held[0].0),
        "the oldest connection of 192.168.1.5"
    );
    assert!(
        !closed(&mut held[1].0),
        "the oldest connection of 192.168.1.6"
    );
    assert!(!closed(&mut held[2].0));
    assert!(!closed(&mut held[3].0));
    assert!(!closed(&mut newest));
}
