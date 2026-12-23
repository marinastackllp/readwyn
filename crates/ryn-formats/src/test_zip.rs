use std::io::{Cursor, Error, Read, Result, Seek, SeekFrom, Write};
use std::ops::Range;
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};

pub const CONTAINER: &[u8] = b"<container><rootfiles><rootfile full-path=\"OPS/content.opf\" \
      media-type=\"application/oebps-package+xml\"/></rootfiles></container>";

pub fn stored_zip(entries: &[(String, Vec<u8>)]) -> Vec<u8> {
    let mut zip = zip::ZipWriter::new(std::io::Cursor::new(Vec::new()));
    let stored =
        zip::write::SimpleFileOptions::default().compression_method(zip::CompressionMethod::Stored);
    zip.start_file("META-INF/container.xml", stored).unwrap();
    zip.write_all(CONTAINER).unwrap();
    for (name, content) in entries {
        zip.start_file(name.as_str(), stored).unwrap();
        zip.write_all(content).unwrap();
    }
    zip.finish().unwrap().into_inner()
}

pub fn file_of(bytes: &[u8]) -> tempfile::NamedTempFile {
    let mut file = tempfile::NamedTempFile::new().unwrap();
    file.write_all(bytes).unwrap();
    file.flush().unwrap();
    file
}

pub fn break_checksums(bytes: &mut [u8], marker: &[u8]) {
    let mut from = 0;
    while let Some(at) = bytes[from..]
        .windows(marker.len())
        .position(|window| window == marker)
    {
        let end = from + at + marker.len();
        bytes[end - 1] ^= 0x01;
        from = end;
    }
}

pub fn set_declared_size(bytes: &mut [u8], name: &str, size: u32) {
    let name = name.as_bytes();
    let u16_at =
        |bytes: &[u8], at: usize| usize::from(u16::from_le_bytes([bytes[at], bytes[at + 1]]));
    let mut found = 0;
    for at in 0..bytes.len().saturating_sub(46) {
        let (name_at, length_at, size_at) = match &bytes[at..at + 4] {
            b"PK\x03\x04" => (at + 30, at + 26, at + 22),
            b"PK\x01\x02" => (at + 46, at + 28, at + 24),
            _ => continue,
        };
        if u16_at(bytes, length_at) != name.len() {
            continue;
        }
        if bytes.get(name_at..name_at + name.len()) == Some(name) {
            bytes[size_at..size_at + 4].copy_from_slice(&size.to_le_bytes());
            found += 1;
        }
    }
    assert_eq!(
        found, 2,
        "the local header and the central entry of the name"
    );
}

pub struct FailingRange {
    pub bytes: Cursor<Vec<u8>>,
    pub range: Range<u64>,
    pub faults: Arc<AtomicUsize>,
}

impl Read for FailingRange {
    fn read(&mut self, buf: &mut [u8]) -> Result<usize> {
        let faults = self.faults.load(Ordering::Relaxed);
        if faults > 0 && self.range.contains(&self.bytes.position()) {
            self.faults.store(faults - 1, Ordering::Relaxed);
            return Err(Error::from_raw_os_error(5));
        }
        self.bytes.read(buf)
    }
}

impl Seek for FailingRange {
    fn seek(&mut self, to: SeekFrom) -> Result<u64> {
        self.bytes.seek(to)
    }
}
