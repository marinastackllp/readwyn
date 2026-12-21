//! The file of a ZIP archive (a CBZ), as the reader of the archive reads it, and the
//! repair of a false end of central directory record.
//!
//! The end record gives the offset of the central directory and the count of its
//! entries. A damaged or crafted record can give an offset past the end of the file, or
//! a count of 65,535 that asks for a ZIP64 record that the file does not have. The
//! central directory still ends where the end record starts, so its true offset is the
//! offset of the end record minus the size of the directory. If the archive does not
//! open, [`open_archive`] walks the headers of the directory from there. If the walk
//! reaches the end record exactly, the archive opens again with the true offset and
//! count in place of the false ones. The repair allocates nothing by the false values.

use std::fs::File;
use std::io::{BufReader, Read, Seek, SeekFrom};
use std::path::Path;

use ryn_parse::bytes::{le_u16, le_u32};

use crate::FormatError;

/// The signature of the end of central directory record.
const END_SIGNATURE: &[u8] = b"PK\x05\x06";

/// The signature of the locator of a ZIP64 end record, 20 bytes before the end record.
const ZIP64_LOCATOR: &[u8] = b"PK\x06\x07";

/// The signature of a header of the central directory.
const CENTRAL_SIGNATURE: &[u8] = b"PK\x01\x02";

/// The length of the end record without its comment.
const END_LEN: u64 = 22;

/// The length of a header of the central directory without its name, extra field, and
/// comment.
const CENTRAL_LEN: usize = 46;

/// The most bytes of a central directory that the repair reads: about a million entries.
const MAX_REPAIRED_DIRECTORY: u64 = 64 * 1024 * 1024;

/// The bytes of a ZIP file, with the fields of its end record replaced by the repair.
pub(crate) struct ZipSource {
    inner: BufReader<File>,
    /// The position of the next byte that `inner` reads.
    pos: u64,
    /// The offset in the file of the replaced bytes, and the bytes.
    patch: Option<(u64, Vec<u8>)>,
}

impl ZipSource {
    fn new(file: File, patch: Option<(u64, Vec<u8>)>) -> ZipSource {
        ZipSource {
            inner: BufReader::new(file),
            pos: 0,
            patch,
        }
    }
}

impl Read for ZipSource {
    fn read(&mut self, buf: &mut [u8]) -> std::io::Result<usize> {
        let n = self.inner.read(buf)?;
        if let Some((at, bytes)) = &self.patch {
            let end = at.saturating_add(bytes.len() as u64);
            for (i, byte) in buf[..n].iter_mut().enumerate() {
                let offset = self.pos + i as u64;
                if (*at..end).contains(&offset) {
                    *byte = bytes[(offset - at) as usize];
                }
            }
        }
        self.pos += n as u64;
        Ok(n)
    }
}

impl Seek for ZipSource {
    fn seek(&mut self, pos: SeekFrom) -> std::io::Result<u64> {
        self.pos = self.inner.seek(pos)?;
        Ok(self.pos)
    }
}

fn malformed(error: impl std::fmt::Display) -> FormatError {
    // Not UI text: an error of the reader of the file format, for developers.
    FormatError::Malformed(format!("the ZIP archive does not open: {error}"))
}

/// Opens the ZIP archive at `path`. If it does not open, and its end record gives a false
/// offset or count of the central directory, opens it with the true values.
pub(crate) fn open_archive(path: &Path) -> Result<zip::ZipArchive<ZipSource>, FormatError> {
    let first = match zip::ZipArchive::new(ZipSource::new(File::open(path)?, None)) {
        Ok(archive) => return Ok(archive),
        // An error of the system (a disk error) is a fault of the computer, not of the
        // file: no repair (`super::archive::read_failed`).
        Err(zip::result::ZipError::Io(error)) if error.raw_os_error().is_some() => {
            return Err(FormatError::Io(error));
        }
        Err(error) => error,
    };
    let mut file = File::open(path)?;
    let Some(patch) = repair(&mut file)? else {
        return Err(malformed(first));
    };
    zip::ZipArchive::new(ZipSource::new(file, Some(patch))).map_err(|_| malformed(first))
}

/// The bytes 8 to 20 of the end record with the true count and offset of the central
/// directory, and the offset of these bytes in the file. `None` if the file has no end
/// record, has a ZIP64 end record, or its directory does not end at the end record.
fn repair(file: &mut File) -> Result<Option<(u64, Vec<u8>)>, FormatError> {
    let len = file.metadata()?.len();
    let tail_len = len.min(END_LEN + u64::from(u16::MAX));
    file.seek(SeekFrom::Start(len - tail_len))?;
    let mut tail = Vec::with_capacity(tail_len as usize);
    file.by_ref().take(tail_len).read_to_end(&mut tail)?;
    let tail_start = len - tail_len;
    // The last end record whose comment ends at the end of the file.
    let Some(at) = (0..tail.len().saturating_sub(END_LEN as usize - 1))
        .rev()
        .find(|&i| {
            tail[i..].starts_with(END_SIGNATURE)
                && le_u16(&tail, i + 20).is_some_and(|comment| {
                    i + END_LEN as usize + usize::from(comment) == tail.len()
                })
        })
    else {
        return Ok(None);
    };
    let end = tail_start + at as u64;
    if at >= 20 && tail[at - 20..].starts_with(ZIP64_LOCATOR) {
        return Ok(None);
    }
    let Some(size) = le_u32(&tail, at + 12).map(u64::from) else {
        return Ok(None);
    };
    let Some(start) = end.checked_sub(size) else {
        return Ok(None);
    };
    if size > MAX_REPAIRED_DIRECTORY {
        return Ok(None);
    }
    file.seek(SeekFrom::Start(start))?;
    let mut directory = Vec::with_capacity(size as usize);
    file.by_ref().take(size).read_to_end(&mut directory)?;
    let Some(count) = count_headers(&directory) else {
        return Ok(None);
    };
    let Ok(count) = u16::try_from(count) else {
        return Ok(None);
    };
    let Ok(start) = u32::try_from(start) else {
        return Ok(None);
    };
    let mut patch = Vec::with_capacity(12);
    patch.extend_from_slice(&count.to_le_bytes());
    patch.extend_from_slice(&count.to_le_bytes());
    patch.extend_from_slice(&(size as u32).to_le_bytes());
    patch.extend_from_slice(&start.to_le_bytes());
    Ok(Some((end + 8, patch)))
}

/// The count of the headers of a central directory, if the headers fill it exactly.
fn count_headers(directory: &[u8]) -> Option<usize> {
    let mut at = 0usize;
    let mut count = 0usize;
    while at < directory.len() {
        if !directory[at..].starts_with(CENTRAL_SIGNATURE) {
            return None;
        }
        let name = usize::from(le_u16(directory, at + 28)?);
        let extra = usize::from(le_u16(directory, at + 30)?);
        let comment = usize::from(le_u16(directory, at + 32)?);
        at = at.checked_add(CENTRAL_LEN + name + extra + comment)?;
        count += 1;
    }
    (at == directory.len()).then_some(count)
}

#[cfg(test)]
#[path = "zip_source_tests.rs"]
mod tests;
