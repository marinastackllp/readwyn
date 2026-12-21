//! The end of the image in the bytes of an image file (`docs/security.md`). Bytes after
//! the end are not part of the picture: a decoder stops at the end. A file that keeps an
//! image keeps it only up to this end, so bytes after it (a whole EPUB behind a fetched
//! cover, 200 MB of zeros behind a comic page) never reach the disk.
//!
//! - A JPEG ends after its end marker (EOI). The walk reads the segments, skips the
//!   entropy-coded data of each scan to its next marker, and counts the scans: more than
//!   [`MAX_JPEG_SCANS`] is [`ImageEnd::TooManyScans`].
//! - A PNG ends after its `IEND` chunk.
//! - A WebP ends after the length that its RIFF header gives.
//! - Other bytes, and an image whose structure has no clean end, have no end
//!   ([`ImageEnd::NoEnd`]).
//!
//! [`EndScanner`] reads the bytes as a stream, so a reader can stop at the end of the
//! image without the bytes after it in memory ([`CutAtImageEnd`]). The time is linear in
//! the bytes up to the end.

use std::io::Read;

/// The most scans of a JPEG. A decoder visits every block of the image in each scan, so
/// a JPEG of millions of scans takes hours to decode. A progressive JPEG of libjpeg has
/// 10 scans, and an optimized one rarely more than 20.
pub const MAX_JPEG_SCANS: usize = 100;

const PNG_SIGNATURE: [u8; 8] = [0x89, b'P', b'N', b'G', 0x0D, 0x0A, 0x1A, 0x0A];

/// Where the image of some bytes ends.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ImageEnd {
    /// The image ends after this many bytes.
    End(u64),
    /// The bytes are no JPEG, PNG, or WebP, or the structure of the image has no clean
    /// end.
    NoEnd,
    /// A JPEG with more than [`MAX_JPEG_SCANS`] scans.
    TooManyScans,
}

/// The end of the image in `bytes` ([`ImageEnd`]).
pub fn image_end(bytes: &[u8]) -> ImageEnd {
    let mut scanner = EndScanner::new();
    scanner.feed(bytes).unwrap_or(ImageEnd::NoEnd)
}

/// Cuts `bytes` after the end of their image. Bytes without an end stay as they are.
pub fn cut_at_image_end(bytes: &mut Vec<u8>) {
    if let ImageEnd::End(end) = image_end(bytes)
        && let Ok(end) = usize::try_from(end)
        && end < bytes.len()
    {
        bytes.truncate(end);
        bytes.shrink_to_fit();
    }
}

/// What the scanner expects next.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum State {
    /// The first bytes, which tell the format: at most 12.
    Head,
    /// Bytes that the structure skips, then the next state.
    Skip {
        left: u64,
        then: After,
    },
    /// The `0xFF` of a JPEG marker.
    JpegMarker,
    /// The code of a JPEG marker, after its `0xFF`.
    JpegCode,
    /// The first byte of the length of a JPEG segment.
    JpegLengthHigh {
        marker: u8,
    },
    /// The second byte of the length of a JPEG segment.
    JpegLengthLow {
        marker: u8,
        high: u8,
    },
    /// The entropy-coded data of a JPEG scan, up to a `0xFF`.
    JpegEntropy,
    /// The byte after a `0xFF` in the entropy-coded data.
    JpegEntropyFf,
    /// The 8 bytes of the length and the type of a PNG chunk.
    PngChunk,
    Done(ImageEnd),
}

/// The state after a skip.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum After {
    JpegMarker,
    JpegEntropy,
    PngChunk,
    /// The image ends after the skip.
    End,
}

/// Finds the end of an image in bytes that come in parts ([`EndScanner::feed`]).
#[derive(Debug, Clone)]
pub struct EndScanner {
    state: State,
    /// The bytes read so far.
    at: u64,
    scans: usize,
    /// The first bytes of the file, or the head of a PNG chunk.
    head: [u8; 12],
    got: usize,
}

impl Default for EndScanner {
    fn default() -> Self {
        Self::new()
    }
}

impl EndScanner {
    pub fn new() -> EndScanner {
        EndScanner {
            state: State::Head,
            at: 0,
            scans: 0,
            head: [0; 12],
            got: 0,
        }
    }

    /// Reads `bytes`, the next bytes of the file. Returns the end of the image once the
    /// bytes tell it; `None` while the image goes on. After an outcome, each call returns
    /// it again. At the end of the file, an image that gave no outcome has no end.
    pub fn feed(&mut self, bytes: &[u8]) -> Option<ImageEnd> {
        let mut i = 0;
        while i < bytes.len() {
            match self.state {
                State::Done(outcome) => return Some(outcome),
                State::Skip { left, then } => {
                    let room = (bytes.len() - i) as u64;
                    let n = left.min(room);
                    // `n` is at most `room`, a length of a slice.
                    i += usize::try_from(n).unwrap_or(bytes.len() - i);
                    self.at += n;
                    self.skip(left - n, then);
                }
                State::JpegEntropy => match bytes[i..].iter().position(|&b| b == 0xFF) {
                    Some(k) => {
                        i += k + 1;
                        self.at += (k + 1) as u64;
                        self.state = State::JpegEntropyFf;
                    }
                    None => {
                        self.at += (bytes.len() - i) as u64;
                        i = bytes.len();
                    }
                },
                _ => {
                    let b = bytes[i];
                    i += 1;
                    self.at += 1;
                    self.byte(b);
                }
            }
        }
        match self.state {
            State::Done(outcome) => Some(outcome),
            _ => None,
        }
    }

    /// Skips `left` more bytes, then goes on with `then`.
    fn skip(&mut self, left: u64, then: After) {
        self.state = if left > 0 {
            State::Skip { left, then }
        } else {
            match then {
                After::JpegMarker => State::JpegMarker,
                After::JpegEntropy => State::JpegEntropy,
                After::PngChunk => {
                    self.got = 0;
                    State::PngChunk
                }
                After::End => State::Done(ImageEnd::End(self.at)),
            }
        };
    }

    fn byte(&mut self, b: u8) {
        match self.state {
            State::Head => self.head_byte(b),
            State::JpegMarker => {
                self.state = if b == 0xFF {
                    State::JpegCode
                } else {
                    State::Done(ImageEnd::NoEnd)
                };
            }
            State::JpegCode => self.jpeg_code(b),
            State::JpegLengthHigh { marker } => {
                self.state = State::JpegLengthLow { marker, high: b };
            }
            State::JpegLengthLow { marker, high } => {
                let length = u16::from_be_bytes([high, b]);
                if length < 2 {
                    self.state = State::Done(ImageEnd::NoEnd);
                    return;
                }
                if marker == 0xDA {
                    self.scans += 1;
                    if self.scans > MAX_JPEG_SCANS {
                        self.state = State::Done(ImageEnd::TooManyScans);
                        return;
                    }
                    // The coded data of the scan runs to its next marker.
                    self.skip(u64::from(length - 2), After::JpegEntropy);
                } else {
                    self.skip(u64::from(length - 2), After::JpegMarker);
                }
            }
            State::JpegEntropyFf => match b {
                // A stuffed zero byte or a restart marker: the coded data goes on.
                0x00 | 0xD0..=0xD7 => self.state = State::JpegEntropy,
                // A fill byte before a marker.
                0xFF => {}
                _ => self.jpeg_code(b),
            },
            State::PngChunk => {
                self.head[self.got] = b;
                self.got += 1;
                if self.got == 8 {
                    let h = self.head;
                    let length = u32::from_be_bytes([h[0], h[1], h[2], h[3]]);
                    let then = if &h[4..8] == b"IEND" {
                        After::End
                    } else {
                        After::PngChunk
                    };
                    // The data of the chunk and its CRC.
                    self.skip(u64::from(length) + 4, then);
                }
            }
            State::Skip { .. } | State::JpegEntropy | State::Done(_) => {}
        }
    }

    /// The code of a JPEG marker.
    fn jpeg_code(&mut self, code: u8) {
        self.state = match code {
            // A fill byte before a marker.
            0xFF => State::JpegCode,
            0xD9 => State::Done(ImageEnd::End(self.at)),
            // Markers without a length: TEM and RSTn.
            0x01 | 0xD0..=0xD7 => State::JpegMarker,
            marker => State::JpegLengthHigh { marker },
        };
    }

    /// A byte of the first bytes, which tell the format.
    fn head_byte(&mut self, b: u8) {
        self.head[self.got] = b;
        self.got += 1;
        let head = &self.head[..self.got];
        if head == [0xFF, 0xD8] {
            self.state = State::JpegMarker;
        } else if head == PNG_SIGNATURE {
            self.got = 0;
            self.state = State::PngChunk;
        } else if self.got == 12 && head.starts_with(b"RIFF") && head.ends_with(b"WEBP") {
            // The RIFF length counts the bytes after itself, and a RIFF chunk of an odd
            // length has a pad byte. 12 bytes are read: 8 of the header and `WEBP`.
            let length = u32::from_le_bytes([head[4], head[5], head[6], head[7]]);
            let end = 8 + u64::from(length) + u64::from(length & 1);
            if length < 4 {
                self.state = State::Done(ImageEnd::NoEnd);
            } else {
                self.skip(end - 12, After::End);
            }
        } else if !could_start(head) {
            self.state = State::Done(ImageEnd::NoEnd);
        }
    }
}

/// True if `head` can still be the start of a JPEG, a PNG, or a WebP.
fn could_start(head: &[u8]) -> bool {
    let riff = match head.len() {
        0..=4 => b"RIFF".starts_with(head),
        5..=8 => head.starts_with(b"RIFF"),
        _ => head.starts_with(b"RIFF") && b"WEBP".starts_with(&head[8..]),
    };
    riff || [0xFF, 0xD8].starts_with(head) || PNG_SIGNATURE.starts_with(head)
}

/// A reader of an image file that ends where the image ends ([`EndScanner`]): the bytes
/// after the end are never given to the caller. A file whose image has no end
/// ([`ImageEnd::NoEnd`], [`ImageEnd::TooManyScans`]) reads in full.
///
/// [`CutAtImageEnd::new`] never reads the bytes after the end. [`CutAtImageEnd::checked`]
/// reads them into a sink before it ends, so that the check of the inner reader at its
/// own end runs: the CRC of a ZIP entry. The bytes after the image then take time, but no
/// memory and no disk.
pub struct CutAtImageEnd<R> {
    inner: R,
    scanner: EndScanner,
    /// The bytes given so far.
    read: u64,
    /// The end of the image, once the scanner found it.
    end: Option<u64>,
    /// True until the bytes after the end are read into a sink ([`CutAtImageEnd::checked`]).
    check_rest: bool,
}

impl<R: Read> CutAtImageEnd<R> {
    pub fn new(inner: R) -> CutAtImageEnd<R> {
        CutAtImageEnd {
            inner,
            scanner: EndScanner::new(),
            read: 0,
            end: None,
            check_rest: false,
        }
    }

    /// A reader that ends where the image ends, and reads the rest of `inner` into a sink
    /// before it ends. An error of the rest (a CRC that fails, more bytes than the entry
    /// declares) is an error of the read. The caller bounds the length of `inner`.
    pub fn checked(inner: R) -> CutAtImageEnd<R> {
        CutAtImageEnd {
            check_rest: true,
            ..CutAtImageEnd::new(inner)
        }
    }

    pub fn get_ref(&self) -> &R {
        &self.inner
    }

    /// Reads the rest of the inner reader into a sink, once, if the reader is checked.
    fn finish(&mut self) -> std::io::Result<()> {
        if self.check_rest {
            self.check_rest = false;
            std::io::copy(&mut self.inner, &mut std::io::sink())?;
        }
        Ok(())
    }
}

impl<R: Read> Read for CutAtImageEnd<R> {
    fn read(&mut self, buf: &mut [u8]) -> std::io::Result<usize> {
        if let Some(end) = self.end {
            let room = end.saturating_sub(self.read).min(buf.len() as u64);
            if room == 0 {
                if !buf.is_empty() {
                    self.finish()?;
                }
                return Ok(0);
            }
            // `room` is at most the length of `buf`.
            let room = usize::try_from(room).unwrap_or(buf.len());
            let n = self.inner.read(&mut buf[..room])?;
            self.read += n as u64;
            return Ok(n);
        }
        let n = self.inner.read(buf)?;
        if let Some(ImageEnd::End(end)) = self.scanner.feed(&buf[..n]) {
            self.end = Some(end);
            // The end lies in these bytes: the scanner had no outcome before them.
            let keep = end.saturating_sub(self.read).min(n as u64);
            self.read += keep;
            if keep == 0 {
                self.finish()?;
            }
            return Ok(usize::try_from(keep).unwrap_or(n));
        }
        self.read += n as u64;
        Ok(n)
    }
}

#[cfg(test)]
#[path = "image_end_tests.rs"]
mod tests;
