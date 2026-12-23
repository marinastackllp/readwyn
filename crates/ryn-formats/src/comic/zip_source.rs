//! A damaged end record can give a false offset or count of the central directory. The directory
//! still ends where the end record starts, so its true offset is the offset of the end record minus
//! the size of the directory.

use std::fs::File;
use std::io::{BufReader, Read, Seek, SeekFrom};
use std::path::Path;

use ryn_parse::bytes::{le_u16, le_u32};

use crate::FormatError;

const END_SIGNATURE: &[u8] = b"PK\x05\x06";

const ZIP64_LOCATOR: &[u8] = b"PK\x06\x07";

const CENTRAL_SIGNATURE: &[u8] = b"PK\x01\x02";

const END_LEN: u64 = 22;

const CENTRAL_LEN: usize = 46;

/// The most bytes of a central directory that the repair reads: about a million entries.
const MAX_REPAIRED_DIRECTORY: u64 = 64 * 1024 * 1024;

pub(crate) struct ZipSource {
    inner: BufReader<File>,
    pos: u64,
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
        // The system refuses such an offset with an error that looks like a fault of the disk.
        if matches!(pos, SeekFrom::Start(at) if i64::try_from(at).is_err()) {
            return Err(std::io::ErrorKind::InvalidInput.into());
        }
        self.pos = self.inner.seek(pos)?;
        Ok(self.pos)
    }
}

fn malformed(error: impl std::fmt::Display) -> FormatError {
    // Not UI text: an error of the reader of the file format, for developers.
    FormatError::Malformed(format!("the ZIP archive does not open: {error}"))
}

pub(crate) fn open_archive(path: &Path) -> Result<zip::ZipArchive<ZipSource>, FormatError> {
    let first = match zip::ZipArchive::new(ZipSource::new(File::open(path)?, None)) {
        Ok(archive) => return Ok(archive),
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

fn repair(file: &mut File) -> Result<Option<(u64, Vec<u8>)>, FormatError> {
    let len = file.metadata()?.len();
    let tail_len = len.min(END_LEN + u64::from(u16::MAX));
    file.seek(SeekFrom::Start(len - tail_len))?;
    let mut tail = Vec::with_capacity(tail_len as usize);
    file.by_ref().take(tail_len).read_to_end(&mut tail)?;
    let tail_start = len - tail_len;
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
