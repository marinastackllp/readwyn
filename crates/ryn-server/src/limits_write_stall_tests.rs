use super::*;
use std::io::Write;

struct Slow {
    wait: Duration,
    taken: usize,
}

impl Write for Slow {
    fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
        std::thread::sleep(self.wait);
        self.taken += 1;
        Ok(buf.len().min(1))
    }

    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

#[test]
fn sec_a_write_after_a_part_sent_at_the_limit_fails_at_once() {
    let limit = Duration::from_millis(100);
    let mut write = WriteStall::new(
        Slow {
            wait: limit,
            taken: 0,
        },
        Some(limit),
    );
    let start = Instant::now();
    let error = write.write_all(&[7; 100]).unwrap_err();
    assert_eq!(error.kind(), io::ErrorKind::TimedOut);
    assert_eq!(write.get_ref().taken, 1);
    assert!(start.elapsed() < limit * 5, "{:?}", start.elapsed());
}

#[test]
fn a_peer_that_takes_parts_quickly_gets_the_whole_answer() {
    let mut write = WriteStall::new(
        Slow {
            wait: Duration::ZERO,
            taken: 0,
        },
        Some(Duration::from_millis(100)),
    );
    write.write_all(&[7; 100]).unwrap();
    assert_eq!(write.get_ref().taken, 100);
}

#[test]
fn without_a_limit_each_write_waits() {
    let mut write = WriteStall::new(
        Slow {
            wait: Duration::from_millis(5),
            taken: 0,
        },
        None,
    );
    write.write_all(&[7; 10]).unwrap();
    assert_eq!(write.get_ref().taken, 10);
}

struct TimedOut {
    wait: Duration,
    calls: usize,
}

impl Write for TimedOut {
    fn write(&mut self, _buf: &[u8]) -> io::Result<usize> {
        std::thread::sleep(self.wait);
        self.calls += 1;
        Err(io::ErrorKind::WouldBlock.into())
    }

    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

#[test]
fn sec_after_a_failed_write_the_next_write_fails_at_once() {
    let limit = Duration::from_millis(100);
    let mut write = WriteStall::new(
        TimedOut {
            wait: limit,
            calls: 0,
        },
        Some(limit),
    );
    assert!(write.write(&[7; 10]).is_err());
    let start = Instant::now();
    assert_eq!(
        write.write(&[7; 10]).unwrap_err().kind(),
        io::ErrorKind::TimedOut
    );
    assert!(start.elapsed() < limit / 2, "{:?}", start.elapsed());
    assert_eq!(write.get_ref().calls, 1);
}
