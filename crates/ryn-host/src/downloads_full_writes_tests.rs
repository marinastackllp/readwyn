//! A download writes its file in whole pieces, whatever pieces the network gives: the
//! number of writes of a file depends only on its size, so a fault at the third write of a
//! file acts in each run. The bytes that wait go to the file at the end, at a stop, and before a lost connection ([`Pending`]).

use super::*;

/// A file that counts its writes and keeps their sizes.
#[derive(Default)]
struct Writes {
    sizes: Vec<usize>,
    bytes: Vec<u8>,
}

impl Write for Writes {
    fn write(&mut self, data: &[u8]) -> io::Result<usize> {
        self.sizes.push(data.len());
        self.bytes.extend_from_slice(data);
        Ok(data.len())
    }

    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

/// The writes of `data` that comes from the network in pieces of `piece` bytes.
fn written(data: &[u8], piece: usize) -> Writes {
    let mut out = Writes::default();
    let mut pending = Pending::new(4096);
    for chunk in data.chunks(piece) {
        pending.add(chunk, &mut out).unwrap();
    }
    pending.flush(&mut out).unwrap();
    out
}

#[test]
fn a_body_in_pieces_of_any_size_gives_the_same_writes() {
    let data: Vec<u8> = (0..10_000u32).map(|i| i as u8).collect();
    for piece in [1, 7, 100, 4095, 4096, 5000, 10_000] {
        let out = written(&data, piece);
        assert_eq!(out.sizes, [4096, 4096, 1808], "pieces of {piece} bytes");
        assert_eq!(out.bytes, data);
    }
}

#[test]
fn the_bytes_that_wait_go_to_the_file_at_a_flush() {
    let mut out = Writes::default();
    let mut pending = Pending::new(4096);
    pending.add(&[1; 20], &mut out).unwrap();
    assert!(out.sizes.is_empty());
    // A stop or a lost connection writes the bytes that arrived: a new try goes on from
    // them.
    pending.flush(&mut out).unwrap();
    assert_eq!(out.bytes, [1; 20]);
    pending.flush(&mut out).unwrap();
    assert_eq!(out.sizes, [20]);
}
