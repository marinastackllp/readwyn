//! A decoder ignores the bytes after the end of an image, so a kept file can carry a whole EPUB or
//! 200 MB of zeros behind it.

use std::io::Read;

/// The most scans of a JPEG: a decoder visits every block in each scan, so millions of scans take
/// hours. An optimized JPEG has rarely more than 20.
pub const MAX_JPEG_SCANS: usize = 100;

const PNG_SIGNATURE: [u8; 8] = [0x89, b'P', b'N', b'G', 0x0D, 0x0A, 0x1A, 0x0A];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ImageEnd {
    End(u64),
    NoEnd,
    TooManyScans,
}

pub fn image_end(bytes: &[u8]) -> ImageEnd {
    let mut scanner = EndScanner::new();
    scanner.feed(bytes).unwrap_or(ImageEnd::NoEnd)
}

pub fn cut_at_image_end(bytes: &mut Vec<u8>) {
    if let ImageEnd::End(end) = image_end(bytes)
        && let Ok(end) = usize::try_from(end)
        && end < bytes.len()
    {
        bytes.truncate(end);
        bytes.shrink_to_fit();
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum State {
    Head,
    Skip { left: u64, then: After },
    JpegMarker,
    JpegCode,
    JpegLengthHigh { marker: u8 },
    JpegLengthLow { marker: u8, high: u8 },
    JpegEntropy,
    JpegEntropyFf,
    PngChunk,
    Done(ImageEnd),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum After {
    JpegMarker,
    JpegEntropy,
    PngChunk,
    End,
}

#[derive(Debug, Clone)]
pub struct EndScanner {
    state: State,
    at: u64,
    scans: usize,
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

    pub fn feed(&mut self, bytes: &[u8]) -> Option<ImageEnd> {
        let mut i = 0;
        while i < bytes.len() {
            match self.state {
                State::Done(outcome) => return Some(outcome),
                State::Skip { left, then } => {
                    let room = (bytes.len() - i) as u64;
                    let n = left.min(room);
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
                    self.skip(u64::from(length - 2), After::JpegEntropy);
                } else {
                    self.skip(u64::from(length - 2), After::JpegMarker);
                }
            }
            State::JpegEntropyFf => match b {
                // A stuffed zero byte or a restart marker: the coded data goes on.
                0x00 | 0xD0..=0xD7 => self.state = State::JpegEntropy,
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
                    self.skip(u64::from(length) + 4, then);
                }
            }
            State::Skip { .. } | State::JpegEntropy | State::Done(_) => {}
        }
    }

    fn jpeg_code(&mut self, code: u8) {
        self.state = match code {
            0xFF => State::JpegCode,
            0xD9 => State::Done(ImageEnd::End(self.at)),
            // TEM and RSTn have no length.
            0x01 | 0xD0..=0xD7 => State::JpegMarker,
            marker => State::JpegLengthHigh { marker },
        };
    }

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
            // The RIFF length counts the bytes after itself, and a chunk of an odd length has a pad
            // byte.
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

fn could_start(head: &[u8]) -> bool {
    let riff = match head.len() {
        0..=4 => b"RIFF".starts_with(head),
        5..=8 => head.starts_with(b"RIFF"),
        _ => head.starts_with(b"RIFF") && b"WEBP".starts_with(&head[8..]),
    };
    riff || [0xFF, 0xD8].starts_with(head) || PNG_SIGNATURE.starts_with(head)
}

pub struct CutAtImageEnd<R> {
    inner: R,
    scanner: EndScanner,
    read: u64,
    end: Option<u64>,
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

    /// Reads the rest of `inner` into a sink, so that its check at its own end runs: the CRC of a
    /// ZIP entry. The caller must bound the length of `inner`.
    pub fn checked(inner: R) -> CutAtImageEnd<R> {
        CutAtImageEnd {
            check_rest: true,
            ..CutAtImageEnd::new(inner)
        }
    }

    pub fn get_ref(&self) -> &R {
        &self.inner
    }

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
            let room = usize::try_from(room).unwrap_or(buf.len());
            let n = self.inner.read(&mut buf[..room])?;
            self.read += n as u64;
            return Ok(n);
        }
        let n = self.inner.read(buf)?;
        if let Some(ImageEnd::End(end)) = self.scanner.feed(&buf[..n]) {
            self.end = Some(end);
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
