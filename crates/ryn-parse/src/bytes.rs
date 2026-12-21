//! Reads numbers from a slice of bytes. Each reader gives `None` past the end of the
//! slice, also for an offset near `usize::MAX`: no reader panics.

fn array<const N: usize>(data: &[u8], at: usize) -> Option<[u8; N]> {
    data.get(at..at.checked_add(N)?)?.try_into().ok()
}

pub fn be_u16(data: &[u8], at: usize) -> Option<u16> {
    array(data, at).map(u16::from_be_bytes)
}

pub fn be_u32(data: &[u8], at: usize) -> Option<u32> {
    array(data, at).map(u32::from_be_bytes)
}

pub fn le_u16(data: &[u8], at: usize) -> Option<u16> {
    array(data, at).map(u16::from_le_bytes)
}

pub fn le_u24(data: &[u8], at: usize) -> Option<u32> {
    let [low, middle, high] = array(data, at)?;
    Some(u32::from_le_bytes([low, middle, high, 0]))
}

pub fn le_u32(data: &[u8], at: usize) -> Option<u32> {
    array(data, at).map(u32::from_le_bytes)
}

pub fn be_u64(data: &[u8], at: usize) -> Option<u64> {
    array(data, at).map(u64::from_be_bytes)
}

pub fn le_u64(data: &[u8], at: usize) -> Option<u64> {
    array(data, at).map(u64::from_le_bytes)
}

/// Reads a slice from its start to its end. A read past the end gives `None` and leaves
/// the position where it was.
#[derive(Debug, Clone)]
pub struct Cursor<'a> {
    data: &'a [u8],
    at: usize,
}

impl<'a> Cursor<'a> {
    pub fn new(data: &'a [u8]) -> Cursor<'a> {
        Cursor { data, at: 0 }
    }

    pub fn at(data: &'a [u8], at: usize) -> Cursor<'a> {
        Cursor { data, at }
    }

    pub fn peek(&self) -> Option<u8> {
        self.data.get(self.at).copied()
    }

    pub fn take(&mut self, length: usize) -> Option<&'a [u8]> {
        let end = self.at.checked_add(length)?;
        let bytes = self.data.get(self.at..end)?;
        self.at = end;
        Some(bytes)
    }

    pub fn u8(&mut self) -> Option<u8> {
        self.take(1).map(|bytes| bytes[0])
    }

    pub fn be_u16(&mut self) -> Option<u16> {
        self.take(2).and_then(|bytes| be_u16(bytes, 0))
    }

    pub fn le_u32(&mut self) -> Option<u32> {
        self.take(4).and_then(|bytes| le_u32(bytes, 0))
    }
}

/// The bytes after the byte order mark of UTF-8 (`EF BB BF`), or all of them without one.
pub fn without_utf8_bom(data: &[u8]) -> &[u8] {
    after_utf8_bom(data).unwrap_or(data)
}

/// The bytes after the byte order mark of UTF-8 (`EF BB BF`), or `None` without one: for a
/// reader that picks the encoding from the mark.
pub fn after_utf8_bom(data: &[u8]) -> Option<&[u8]> {
    data.strip_prefix(&[0xEF, 0xBB, 0xBF])
}

/// The text after each byte order mark (U+FEFF) at its start. A file that was joined from
/// other files can hold one mark for each of them.
pub fn text_without_boms(text: &str) -> &str {
    text.trim_start_matches('\u{FEFF}')
}

#[cfg(test)]
#[path = "bytes_tests.rs"]
mod tests;
