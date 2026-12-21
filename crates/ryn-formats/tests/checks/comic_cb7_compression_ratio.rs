//! The test uses 192 MB of pages so that it runs on the host; the same path can take 16 GB
//! (`MAX_ARCHIVE_BYTES`).

use std::fs::File;
use std::io::{BufWriter, Write};
use std::path::{Path, PathBuf};

use ryn_api::Format;
use ryn_formats::comic;

const PAGE_ZEROS: usize = 48 * 1024 * 1024;

const PAGES: usize = 4;

/// A JPEG start of image and a baseline frame header of 1000 by 1500 pixels.
fn jpeg_header() -> Vec<u8> {
    let mut bytes = vec![0xFF, 0xD8, 0xFF, 0xC0, 0x00, 0x11, 0x08];
    bytes.extend_from_slice(&1500u16.to_be_bytes());
    bytes.extend_from_slice(&1000u16.to_be_bytes());
    bytes.extend_from_slice(&[3, 1, 0x22, 0, 2, 0x11, 1, 3, 0x11, 1]);
    bytes
}

/// Makes a CB7 with `7zz` in `dir` from `PAGES` pages, each a JPEG header followed by
/// `PAGE_ZEROS` zeros. `None` if `7zz` is missing.
fn make_bomb_cb7(dir: &Path) -> Option<PathBuf> {
    let src = dir.join("src");
    std::fs::create_dir_all(&src).unwrap();
    let header = jpeg_header();
    let zeros = vec![0u8; 1024 * 1024];
    let mut names = Vec::new();
    for n in 1..=PAGES {
        let name = format!("p{n}.jpg");
        let mut file = BufWriter::new(File::create(src.join(&name)).unwrap());
        file.write_all(&header).unwrap();
        for _ in 0..PAGE_ZEROS / zeros.len() {
            file.write_all(&zeros).unwrap();
        }
        file.flush().unwrap();
        names.push(name);
    }
    let out = dir.join("bomb.cb7");
    let status = std::process::Command::new("7zz")
        .current_dir(&src)
        .args(["a", "-bso0", "-t7z"])
        .arg(&out)
        .args(&names)
        .status()
        .ok()?;
    assert!(status.success());
    for name in &names {
        let _ = std::fs::remove_file(src.join(name));
    }
    Some(out)
}

#[test]
fn sec_a_cb7_with_an_extreme_compression_ratio_makes_no_reading_copy() {
    let dir = std::env::temp_dir().join(format!("ryn-hardening-{}-sec_s11_2", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let Some(path) = make_bomb_cb7(&dir) else {
        ryn_test_rules::skip("7zz is missing: the test does not run");
        return;
    };
    let archive_len = std::fs::metadata(&path).unwrap().len();
    let decompressed = (PAGES * (PAGE_ZEROS + jpeg_header().len())) as u64;
    // The archive is small, and its pages decompress to far more than any real comic
    // page of compressed image data gives (JPEG, PNG, and WebP do not compress again).
    assert!(
        archive_len < 4 * 1024 * 1024,
        "the CB7 is {archive_len} bytes"
    );
    assert!(decompressed / archive_len.max(1) > 50);

    let out = dir.join("copy.cbz");
    let result = comic::write_cbz(&path, Format::Cb7, &out);
    let written = std::fs::metadata(&out).map(|m| m.len()).ok();
    let _ = std::fs::remove_dir_all(&dir);
    // Safe behavior: the copy refuses an archive whose pages decompress to many times
    // its own size, and leaves no file.
    assert!(
        result.is_err() && written.is_none(),
        "a CB7 of {archive_len} bytes made a reading copy of {written:?} bytes \
         ({decompressed} bytes of pages): no limit on the compression ratio"
    );
}
