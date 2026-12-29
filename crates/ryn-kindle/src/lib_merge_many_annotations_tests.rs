use std::fs;
use std::path::PathBuf;
use std::time::Duration;

use ryn_api::AnnotationKind;

use super::KindleDevice;

const HIGHLIGHTS: u32 = 20_000;

fn record(tag: &[u8; 4], content: &[u8]) -> Vec<u8> {
    let mut out = tag.to_vec();
    out.extend((content.len() as u32).to_be_bytes());
    out.extend(content);
    out
}

fn utf16(text: &str) -> Vec<u8> {
    text.encode_utf16().flat_map(|u| u.to_be_bytes()).collect()
}

fn mbp() -> Vec<u8> {
    let mut out = vec![0u8; 0x4E];
    out[..8].copy_from_slice(b"Odd_PAR\0");
    out[0x3C..0x44].copy_from_slice(b"BPARMOBI");
    out[0x4C..0x4E].copy_from_slice(&1u16.to_be_bytes());
    out.extend((0x4Eu32 + 8 + 2).to_be_bytes());
    out.extend(0u32.to_be_bytes());
    out.extend([0, 0]);
    let mut bpar = Vec::new();
    for word in [0xFFFF_FFFFu32, 5, 7, 1] {
        bpar.extend(word.to_be_bytes());
    }
    out.extend(record(b"BPAR", &bpar));
    for i in 0..HIGHLIGHTS {
        let mut header = vec![0u8; 0x30];
        header[..4].copy_from_slice(b"EBAR");
        header[0x2C..0x30].copy_from_slice(&(1_000_000 + i).to_be_bytes());
        out.extend(record(b"DATA", &header));
        out.extend(record(b"DATA", &utf16(&format!("mark {i}"))));
        out.extend(record(b"DATA", b""));
        out.extend(record(b"DATA", &utf16(&format!("note {i}"))));
    }
    out
}

fn kindle() -> (tempfile::TempDir, PathBuf) {
    let root = tempfile::tempdir().unwrap();
    let mount = root.path().join("Kindle");
    fs::create_dir_all(mount.join("documents")).unwrap();
    fs::create_dir_all(mount.join("system")).unwrap();
    fs::write(mount.join("system/userannotlog"), b"").unwrap();
    fs::write(mount.join("documents/Odd.mobi"), b"not a mobi book").unwrap();
    fs::write(mount.join("documents/Odd.mbp"), mbp()).unwrap();
    (root, mount)
}

#[test]
fn many_annotations_of_an_mbp_file_are_read_in_time() {
    let (_root, mount) = kindle();
    let device = KindleDevice::at(&mount).expect("the folder is a Kindle");
    let found = ryn_test_rules::cpu::within(
        Duration::from_secs(2),
        &format!("the read of {HIGHLIGHTS} highlights with a note"),
        move || device.read_annotations(),
    );
    assert_eq!(found.len(), HIGHLIGHTS as usize);
    for (i, annotation) in found.iter().enumerate() {
        assert_eq!(annotation.kind, AnnotationKind::Note);
        assert_eq!(annotation.text, format!("mark {i}"));
        assert_eq!(annotation.note, Some(format!("note {i}")));
    }
}
