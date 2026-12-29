use std::io::BufReader;

use super::*;

/// A reader without `read_buf` gets each buffer cleared, so `offered` counts the work of the reads.
struct Records {
    left: usize,
    offered: usize,
}

impl Read for Records {
    fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
        self.offered += buf.len();
        let n = buf.len().min(16 << 10).min(self.left);
        buf[..n].fill(b' ');
        self.left -= n;
        Ok(n)
    }
}

#[test]
fn sec_a_header_of_megabytes_reads_in_linear_time() {
    let work = |len: usize| {
        let mut records = Records {
            left: len,
            offered: 0,
        };
        let read = read_header_bytes(&mut BufReader::new(&mut records), len as u32).unwrap();
        assert_eq!(read.len(), len);
        records.offered
    };
    let (small, large) = (work(2 << 20), work(8 << 20));
    assert!(
        large <= small * 5,
        "4 times the header took {large} bytes of buffers against {small}"
    );
}
