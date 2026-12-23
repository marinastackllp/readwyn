#![cfg(unix)]

use super::*;

use std::io::BufReader;
use std::sync::mpsc;

/// The scan has no data: the decoder pads it with zero bits, so every DC difference is 0.
fn progressive_dc_only_jpeg(width: u16, height: u16) -> Vec<u8> {
    let mut b = vec![0xFF, 0xD8];
    b.extend_from_slice(&[0xFF, 0xDB, 0x00, 0x43, 0x00]);
    b.extend_from_slice(&[1u8; 64]);
    b.extend_from_slice(&[0xFF, 0xC2, 0x00, 0x11, 0x08]);
    b.extend_from_slice(&height.to_be_bytes());
    b.extend_from_slice(&width.to_be_bytes());
    b.extend_from_slice(&[0x03, 0x01, 0x11, 0x00, 0x02, 0x11, 0x00, 0x03, 0x11, 0x00]);
    b.extend_from_slice(&[0xFF, 0xC4, 0x00, 0x14, 0x00]);
    let mut counts = [0u8; 16];
    counts[0] = 1;
    b.extend_from_slice(&counts);
    b.push(0x00);
    b.extend_from_slice(&[
        0xFF, 0xDA, 0x00, 0x0C, 0x03, 0x01, 0x00, 0x02, 0x00, 0x03, 0x00, 0x00, 0x00, 0x00,
    ]);
    b.extend_from_slice(&[0xFF, 0xD9]);
    b
}

fn peak_rss_bytes() -> u64 {
    // SAFETY: `rusage` is plain data; getrusage fills it.
    let mut usage: libc::rusage = unsafe { std::mem::zeroed() };
    let rc = unsafe { libc::getrusage(libc::RUSAGE_SELF, &mut usage) };
    assert_eq!(rc, 0, "getrusage failed");
    let max = u64::try_from(usage.ru_maxrss).unwrap_or(0);
    // macOS gives bytes, Linux gives kilobytes.
    if cfg!(target_os = "macos") {
        max
    } else {
        max * 1024
    }
}

#[test]
fn sec_a_huge_progressive_cover_is_refused_without_full_resolution_buffers() {
    let dir = std::env::temp_dir().join(format!(
        "ryn-hardening-sec-s23-0-{}-huge-progressive-cover",
        std::process::id()
    ));
    fs::create_dir_all(&dir).unwrap();
    let cover = dir.join("cover.jpg");
    let (width, height) = (20_000u16, 20_000u16);
    let bytes = progressive_dc_only_jpeg(width, height);
    assert!(
        bytes.len() < 200,
        "the attack file is tiny: {} bytes",
        bytes.len()
    );
    fs::write(&cover, &bytes).unwrap();

    {
        let mut probe = jpeg_decoder::Decoder::new(BufReader::new(fs::File::open(&cover).unwrap()));
        probe.read_info().unwrap();
        let info = probe.info().unwrap();
        assert_eq!((info.width, info.height), (width, height));
    }

    let (w, h) = thumbnail_size(u32::from(width), u32::from(height), GRID).unwrap();

    let before = peak_rss_bytes();
    let (tx, rx) = mpsc::channel();
    let path = cover.clone();
    thread::spawn(move || {
        let decoded = decode_jpeg_scaled(&path, w, h).map(|i| (i.width(), i.height()));
        let _ = tx.send(decoded);
    });
    let decoded = rx
        .recv_timeout(Duration::from_secs(120))
        .expect("the scaled decode of a tiny cover did not finish in 120 s");
    let grown = peak_rss_bytes().saturating_sub(before);
    let _ = fs::remove_dir_all(&dir);

    // A decode at full resolution needs 2.4 GB of coefficients.
    assert!(
        grown < 1 << 30,
        "decoding a {}-byte cover raised the peak resident memory by {} MB",
        bytes.len(),
        grown / (1 << 20)
    );
    assert_eq!(
        decoded, None,
        "a 20000 x 20000 progressive cover must be refused, not decoded"
    );
}
