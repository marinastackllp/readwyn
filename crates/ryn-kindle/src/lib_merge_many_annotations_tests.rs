//! The annotations of an `.mbp` file merge in linear time: a file with very many
//! annotations, under `MAX_STATE_FILE`, is read in a few seconds (`docs/security.md`, "A
//! lookup in a list of the data uses a map or an index").

use std::fs;
use std::path::PathBuf;
use std::sync::mpsc::{self, RecvTimeoutError};
use std::time::Duration;

use super::{KindleDevice, MAX_STATE_FILE};

/// The highlights of the `.mbp` file, each at its own position.
const ANNOTATIONS: u32 = 200_000;

fn record(tag: &[u8; 4], content: &[u8]) -> Vec<u8> {
    let mut out = tag.to_vec();
    out.extend((content.len() as u32).to_be_bytes());
    out.extend(content);
    out
}

/// An `.mbp` file (a `BPAR` Palm database) with `ANNOTATIONS` highlights. Each highlight
/// is an annotation header (`DATA` with `EBAR`, its position at 0x2C) and its text (`DATA`
/// in UTF-16BE), as `docs/clean-room/kindle-mbp.md` describes them. The record list of the
/// Palm header names the first record; the reader walks the records by their lengths.
fn mbp() -> Vec<u8> {
    let mut out = vec![0u8; 0x4E];
    out[..8].copy_from_slice(b"Odd_PAR\0");
    out[0x3C..0x44].copy_from_slice(b"BPARMOBI");
    out[0x4C..0x4E].copy_from_slice(&1u16.to_be_bytes());
    // The record list: one entry, the first record, after the list and 2 bytes of gap.
    out.extend((0x4Eu32 + 8 + 2).to_be_bytes());
    out.extend(0u32.to_be_bytes());
    out.extend([0, 0]);
    let mut bpar = Vec::new();
    for word in [0xFFFF_FFFFu32, 5, 7, 1] {
        bpar.extend(word.to_be_bytes());
    }
    out.extend(record(b"BPAR", &bpar));
    for i in 0..ANNOTATIONS {
        let mut header = vec![0u8; 0x30];
        header[..4].copy_from_slice(b"EBAR");
        header[0x2C..0x30].copy_from_slice(&(1_000_000 + i).to_be_bytes());
        out.extend(record(b"DATA", &header));
        // The text "a" in UTF-16BE.
        out.extend(record(b"DATA", &[0x00, b'a']));
    }
    out
}

/// A classic Kindle in a new temporary folder, with one book that Readwyn cannot read as
/// MOBI, and its `.mbp` file.
fn kindle() -> (tempfile::TempDir, PathBuf) {
    let root = tempfile::tempdir().unwrap();
    let mount = root.path().join("Kindle");
    fs::create_dir_all(mount.join("documents")).unwrap();
    fs::create_dir_all(mount.join("system")).unwrap();
    fs::write(mount.join("system/userannotlog"), b"").unwrap();
    fs::write(mount.join("documents/Odd.mobi"), b"not a mobi book").unwrap();
    let mbp = mbp();
    assert!(
        mbp.len() < MAX_STATE_FILE as usize,
        "the file is under MAX_STATE_FILE"
    );
    fs::write(mount.join("documents/Odd.mbp"), mbp).unwrap();
    (root, mount)
}

#[test]
fn many_annotations_of_an_mbp_file_are_read_in_time() {
    let (_root, mount) = kindle();
    let device = KindleDevice::at(&mount).expect("the folder is a Kindle");

    let (tx, rx) = mpsc::channel();
    std::thread::spawn(move || {
        let _ = tx.send(device.read_annotations().len());
    });
    match rx.recv_timeout(Duration::from_secs(30)) {
        Ok(count) => assert_eq!(count, ANNOTATIONS as usize, "each highlight is read"),
        Err(RecvTimeoutError::Timeout) => panic!(
            "reading the highlights of a Kindle book whose `.mbp` file has {ANNOTATIONS} \
             highlights did not end in 30 s"
        ),
        Err(RecvTimeoutError::Disconnected) => panic!("the reading thread panicked"),
    }
}
