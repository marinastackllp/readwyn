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

const LIMIT: Duration = Duration::from_millis(1);

#[test]
fn sec_a_write_after_a_part_sent_at_the_limit_fails_at_once() {
    let slow = Slow {
        wait: LIMIT,
        taken: 0,
    };
    let mut write = WriteStall::new(slow, Some(LIMIT));
    let error = write.write_all(&[7; 100]).unwrap_err();
    assert_eq!(error.kind(), io::ErrorKind::TimedOut);
    assert_eq!(write.get_ref().taken, 1);
}

#[test]
fn a_peer_that_takes_parts_quickly_gets_the_whole_answer() {
    for (wait, limit) in [
        (Duration::ZERO, Some(Duration::from_secs(3600))),
        (LIMIT, None),
    ] {
        let mut write = WriteStall::new(Slow { wait, taken: 0 }, limit);
        write.write_all(&[7; 20]).unwrap();
        assert_eq!(write.get_ref().taken, 20, "the limit {limit:?}");
    }
}

struct TimedOut {
    calls: usize,
}

impl Write for TimedOut {
    fn write(&mut self, _buf: &[u8]) -> io::Result<usize> {
        self.calls += 1;
        Err(io::ErrorKind::WouldBlock.into())
    }

    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

#[test]
fn sec_after_a_failed_write_the_next_write_fails_at_once() {
    let mut write = WriteStall::new(TimedOut { calls: 0 }, Some(LIMIT));
    assert!(write.write(&[7; 10]).is_err());
    assert_eq!(
        write.write(&[7; 10]).unwrap_err().kind(),
        io::ErrorKind::TimedOut
    );
    assert_eq!(write.flush().unwrap_err().kind(), io::ErrorKind::TimedOut);
    assert_eq!(write.get_ref().calls, 1);
}
