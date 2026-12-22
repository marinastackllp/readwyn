//! Readwyn: the decoder of COMPOUND_TEXT for any bytes (READWYN.md).
//!
//! The rules are those of "Compound Text Encoding" of the X Consortium. A text has two sets of
//! characters at a time: GL gives the bytes 0x21 to 0x7E, and GR the bytes 0xA0 to 0xFF. An
//! escape sequence changes one of them and leaves the other.

use alloc::string::String;
use alloc::vec::Vec;

use encoding_rs::*;

const ESC: u8 = 0x1B;
/// The start of a mark of the direction of the text: `CSI 1 ]`, `CSI 2 ]`, and `CSI ]`.
const CSI: u8 = 0x9B;

/// Why a part of a text is not in the result. It never holds a part of the text: the text is
/// private to the person who types.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Loss {
    /// A set of characters that this decoder does not know.
    UnknownSet,
    /// Bytes that are no COMPOUND_TEXT, or no character of their set.
    Broken,
}

/// The set of characters of GL or GR.
#[derive(Clone, Copy)]
enum Set {
    Ascii,
    /// The left half of JIS X 0201: ASCII with a yen sign and an overline.
    Roman,
    Latin1,
    /// One byte for a character: the right half of this encoding.
    One(&'static Encoding),
    /// Two bytes for a character: an EUC encoding, which has them with the high bit set.
    Two(&'static Encoding),
    JisX0208,
    /// JIS X 0212: EUC-JP writes 0x8F before each character of it.
    JisX0212,
    /// The right half of JIS X 0201: EUC-JP writes 0x8E before each character of it.
    Katakana,
    Unknown,
}

impl Set {
    /// `ESC (` for GL and `ESC )` for GR.
    fn of_94(name: u8) -> Self {
        match name {
            b'B' => Set::Ascii,
            b'I' => Set::Katakana,
            b'J' => Set::Roman,
            _ => Set::Unknown,
        }
    }

    /// `ESC -`, for GR only: the parts of ISO 8859.
    fn of_96(name: u8) -> Self {
        Set::One(match name {
            b'A' => return Set::Latin1,
            b'B' => ISO_8859_2,
            b'C' => ISO_8859_3,
            b'D' => ISO_8859_4,
            b'F' => ISO_8859_7,
            b'G' => ISO_8859_6,
            b'H' => ISO_8859_8,
            b'L' => ISO_8859_5,
            // The bytes from 0xA0 are those of ISO 8859-9.
            b'M' => WINDOWS_1254,
            // The bytes from 0xA0 are those of ISO 8859-11.
            b'T' => WINDOWS_874,
            b'V' => ISO_8859_10,
            b'Y' => ISO_8859_13,
            b'_' => ISO_8859_14,
            b'b' => ISO_8859_15,
            b'f' => ISO_8859_16,
            _ => return Set::Unknown,
        })
    }

    /// `ESC $ (` for GL and `ESC $ )` for GR.
    fn of_94x94(name: u8) -> Self {
        match name {
            b'A' => Set::Two(GBK),
            b'B' => Set::JisX0208,
            b'C' => Set::Two(EUC_KR),
            b'D' => Set::JisX0212,
            _ => Set::Unknown,
        }
    }
}

/// The text of `bytes`, and the first loss in it. A loss drops only its own bytes.
pub(crate) fn decode(bytes: &[u8]) -> (String, Option<Loss>) {
    let mut out = Output::default();
    let (mut gl, mut gr) = (Set::Ascii, Set::Latin1);
    let mut rest = bytes;
    while let Some((&first, after)) = rest.split_first() {
        rest = match first {
            ESC => {
                let (escape, after) = split_escape(after);
                match *escape {
                    [b'%', b'G'] => {
                        let (text, after) = split_while(after, |b| b != ESC);
                        out.push(UTF_8, text);
                        after
                    }
                    [b'%', b'@'] => after,
                    [b'%', b'/', _] => {
                        out.lose(Loss::UnknownSet);
                        after_extended_segment(after)
                    }
                    [b'(', name] => {
                        gl = Set::of_94(name);
                        after
                    }
                    [b')', name] => {
                        gr = Set::of_94(name);
                        after
                    }
                    [b'-', name] => {
                        gr = Set::of_96(name);
                        after
                    }
                    [b'$', b'(', name] => {
                        gl = Set::of_94x94(name);
                        after
                    }
                    [b'$', b')', name] => {
                        gr = Set::of_94x94(name);
                        after
                    }
                    _ => {
                        out.lose(Loss::Broken);
                        after
                    }
                }
            }
            CSI => match *after {
                [b'1' | b'2', b']', ref after @ ..] | [b']', ref after @ ..] => after,
                _ => {
                    out.lose(Loss::Broken);
                    after
                }
            },
            0x00..=0x20 | 0x7F => {
                out.text.push(char::from(first));
                after
            }
            0x80..=0x9F => {
                out.lose(Loss::Broken);
                after
            }
            0x21..=0x7E => {
                let (run, after) = split_while(rest, |b| matches!(b, 0x21..=0x7E));
                out.push_run(gl, run);
                after
            }
            0xA0..=0xFF => {
                let (run, after) = split_while(rest, |b| b >= 0xA0);
                out.push_run(gr, run);
                after
            }
        };
    }
    (out.text, out.loss)
}

/// The bytes of the escape sequence after its ESC, and the bytes after it: any number of bytes
/// from 0x20 to 0x2F, and one from 0x30 to 0x7E. A sequence without that last byte is empty.
fn split_escape(bytes: &[u8]) -> (&[u8], &[u8]) {
    let (middle, after) = split_while(bytes, |b| matches!(b, 0x20..=0x2F));
    match after.first() {
        Some(0x30..=0x7E) => bytes.split_at(middle.len() + 1),
        _ => (&[], after),
    }
}

/// The bytes after an extended segment: two bytes give the length of the name of its encoding
/// and its text. A segment that is longer than the bytes ends with them.
fn after_extended_segment(bytes: &[u8]) -> &[u8] {
    match *bytes {
        [high @ 0x80..=0xFF, low @ 0x80..=0xFF, ref after @ ..] => {
            let length = usize::from(high & 0x7F) * 128 + usize::from(low & 0x7F);
            after.get(length..).unwrap_or_default()
        }
        _ => bytes,
    }
}

fn split_while(bytes: &[u8], of_run: impl Fn(u8) -> bool) -> (&[u8], &[u8]) {
    let end = bytes.iter().position(|&b| !of_run(b));
    bytes.split_at(end.unwrap_or(bytes.len()))
}

#[derive(Default)]
struct Output {
    text: String,
    loss: Option<Loss>,
}

impl Output {
    fn lose(&mut self, loss: Loss) {
        self.loss.get_or_insert(loss);
    }

    /// Adds `run`, the bytes of `set` from GL or from GR.
    fn push_run(&mut self, set: Set, run: &[u8]) {
        let high = |b: &u8| b | 0x80;
        match set {
            Set::Ascii => self.text.extend(run.iter().map(|b| char::from(b & 0x7F))),
            Set::Roman => self.text.extend(run.iter().map(|b| match b & 0x7F {
                b'\\' => '¥',
                b'~' => '‾',
                b => char::from(b),
            })),
            Set::Latin1 => self.text.extend(run.iter().map(|b| char::from(high(b)))),
            Set::One(encoding) => self.push(encoding, run),
            Set::Two(encoding) => {
                self.push(encoding, &run.iter().map(high).collect::<Vec<u8>>());
            }
            Set::JisX0208 => {
                let start = self.text.len();
                self.push(EUC_JP, &run.iter().map(high).collect::<Vec<u8>>());
                // `encoding_rs` has the characters of Microsoft for these three, and Xlib has
                // those of the Unicode table of JIS X 0208.
                let microsoft = self.text.split_off(start);
                self.text.extend(microsoft.chars().map(|c| match c {
                    '～' => '〜',
                    '∥' => '‖',
                    '－' => '−',
                    c => c,
                }));
            }
            Set::JisX0212 => {
                let mut euc = Vec::with_capacity(run.len() * 2);
                for pair in run.chunks(2) {
                    euc.push(0x8F);
                    euc.extend(pair.iter().map(high));
                }
                self.push(EUC_JP, &euc);
            }
            Set::Katakana => {
                let euc: Vec<u8> = run.iter().flat_map(|b| [0x8E, high(b)]).collect();
                self.push(EUC_JP, &euc);
            }
            Set::Unknown => self.lose(Loss::UnknownSet),
        }
    }

    /// Adds the characters of `bytes`, without those that `encoding` does not know.
    fn push(&mut self, encoding: &'static Encoding, bytes: &[u8]) {
        let (text, broken) = encoding.decode_without_bom_handling(bytes);
        if broken {
            self.lose(Loss::Broken);
            self.text
                .extend(text.chars().filter(|&c| c != char::REPLACEMENT_CHARACTER));
        } else {
            self.text.push_str(&text);
        }
    }
}
