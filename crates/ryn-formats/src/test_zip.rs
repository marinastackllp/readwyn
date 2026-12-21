//! Archives for the tests of the EPUB readers: stored entries, an entry whose checksum is
//! wrong, and an entry whose headers give a false size.

use std::io::Write;

/// The container of each book of these tests: the package file is `OPS/content.opf`.
pub const CONTAINER: &[u8] = b"<container><rootfiles><rootfile full-path=\"OPS/content.opf\" \
      media-type=\"application/oebps-package+xml\"/></rootfiles></container>";

/// The bytes of a ZIP archive of `entries`, each stored without compression, after
/// `META-INF/container.xml`.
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

/// Writes `bytes` to a new temporary file.
pub fn file_of(bytes: &[u8]) -> tempfile::NamedTempFile {
    let mut file = tempfile::NamedTempFile::new().unwrap();
    file.write_all(bytes).unwrap();
    file.flush().unwrap();
    file
}

/// Changes the last byte of each place of `marker` in a stored archive, after the
/// checksums were written, so that a read of each entry that holds it fails.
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

/// Sets the uncompressed size that the local header and the central directory give for
/// the entry `name`. The data of the entry stays as it is.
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
