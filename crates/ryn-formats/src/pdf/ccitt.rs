//! Decodes `CCITTFaxDecode` data: ITU-T T.4 (Group 3, one- and two-dimensional) and
//! T.6 (Group 4) fax coding of bilevel images.
//!
//! The output is one bit per pixel, rows padded to whole bytes. A 0 bit is black and a
//! 1 bit is white, unless `BlackIs1` is true.

use super::document::Document;
use super::object::{Dict, Object};
use crate::FormatError;

/// The run-length codes of white runs: `(run, code)`. Terminating codes (0 to 63) and
/// make-up codes (64 to 1728).
const WHITE: [(u16, &str); 91] = [
    (0, "00110101"),
    (1, "000111"),
    (2, "0111"),
    (3, "1000"),
    (4, "1011"),
    (5, "1100"),
    (6, "1110"),
    (7, "1111"),
    (8, "10011"),
    (9, "10100"),
    (10, "00111"),
    (11, "01000"),
    (12, "001000"),
    (13, "000011"),
    (14, "110100"),
    (15, "110101"),
    (16, "101010"),
    (17, "101011"),
    (18, "0100111"),
    (19, "0001100"),
    (20, "0001000"),
    (21, "0010111"),
    (22, "0000011"),
    (23, "0000100"),
    (24, "0101000"),
    (25, "0101011"),
    (26, "0010011"),
    (27, "0100100"),
    (28, "0011000"),
    (29, "00000010"),
    (30, "00000011"),
    (31, "00011010"),
    (32, "00011011"),
    (33, "00010010"),
    (34, "00010011"),
    (35, "00010100"),
    (36, "00010101"),
    (37, "00010110"),
    (38, "00010111"),
    (39, "00101000"),
    (40, "00101001"),
    (41, "00101010"),
    (42, "00101011"),
    (43, "00101100"),
    (44, "00101101"),
    (45, "00000100"),
    (46, "00000101"),
    (47, "00001010"),
    (48, "00001011"),
    (49, "01010010"),
    (50, "01010011"),
    (51, "01010100"),
    (52, "01010101"),
    (53, "00100100"),
    (54, "00100101"),
    (55, "01011000"),
    (56, "01011001"),
    (57, "01011010"),
    (58, "01011011"),
    (59, "01001010"),
    (60, "01001011"),
    (61, "00110010"),
    (62, "00110011"),
    (63, "00110100"),
    (64, "11011"),
    (128, "10010"),
    (192, "010111"),
    (256, "0110111"),
    (320, "00110110"),
    (384, "00110111"),
    (448, "01100100"),
    (512, "01100101"),
    (576, "01101000"),
    (640, "01100111"),
    (704, "011001100"),
    (768, "011001101"),
    (832, "011010010"),
    (896, "011010011"),
    (960, "011010100"),
    (1024, "011010101"),
    (1088, "011010110"),
    (1152, "011010111"),
    (1216, "011011000"),
    (1280, "011011001"),
    (1344, "011011010"),
    (1408, "011011011"),
    (1472, "010011000"),
    (1536, "010011001"),
    (1600, "010011010"),
    (1664, "011000"),
    (1728, "010011011"),
];

const BLACK: [(u16, &str); 91] = [
    (0, "0000110111"),
    (1, "010"),
    (2, "11"),
    (3, "10"),
    (4, "011"),
    (5, "0011"),
    (6, "0010"),
    (7, "00011"),
    (8, "000101"),
    (9, "000100"),
    (10, "0000100"),
    (11, "0000101"),
    (12, "0000111"),
    (13, "00000100"),
    (14, "00000111"),
    (15, "000011000"),
    (16, "0000010111"),
    (17, "0000011000"),
    (18, "0000001000"),
    (19, "00001100111"),
    (20, "00001101000"),
    (21, "00001101100"),
    (22, "00000110111"),
    (23, "00000101000"),
    (24, "00000010111"),
    (25, "00000011000"),
    (26, "000011001010"),
    (27, "000011001011"),
    (28, "000011001100"),
    (29, "000011001101"),
    (30, "000001101000"),
    (31, "000001101001"),
    (32, "000001101010"),
    (33, "000001101011"),
    (34, "000011010010"),
    (35, "000011010011"),
    (36, "000011010100"),
    (37, "000011010101"),
    (38, "000011010110"),
    (39, "000011010111"),
    (40, "000001101100"),
    (41, "000001101101"),
    (42, "000011011010"),
    (43, "000011011011"),
    (44, "000001010100"),
    (45, "000001010101"),
    (46, "000001010110"),
    (47, "000001010111"),
    (48, "000001100100"),
    (49, "000001100101"),
    (50, "000001010010"),
    (51, "000001010011"),
    (52, "000000100100"),
    (53, "000000110111"),
    (54, "000000111000"),
    (55, "000000100111"),
    (56, "000000101000"),
    (57, "000001011000"),
    (58, "000001011001"),
    (59, "000000101011"),
    (60, "000000101100"),
    (61, "000001011010"),
    (62, "000001100110"),
    (63, "000001100111"),
    (64, "0000001111"),
    (128, "000011001000"),
    (192, "000011001001"),
    (256, "000001011011"),
    (320, "000000110011"),
    (384, "000000110100"),
    (448, "000000110101"),
    (512, "0000001101100"),
    (576, "0000001101101"),
    (640, "0000001001010"),
    (704, "0000001001011"),
    (768, "0000001001100"),
    (832, "0000001001101"),
    (896, "0000001110010"),
    (960, "0000001110011"),
    (1024, "0000001110100"),
    (1088, "0000001110101"),
    (1152, "0000001110110"),
    (1216, "0000001110111"),
    (1280, "0000001010010"),
    (1344, "0000001010011"),
    (1408, "0000001010100"),
    (1472, "0000001010101"),
    (1536, "0000001011010"),
    (1600, "0000001011011"),
    (1664, "0000001100100"),
    (1728, "0000001100101"),
];

/// The extended make-up codes, the same for both colors.
const EXTENDED: [(u16, &str); 13] = [
    (1792, "00000001000"),
    (1856, "00000001100"),
    (1920, "00000001101"),
    (1984, "000000010010"),
    (2048, "000000010011"),
    (2112, "000000010100"),
    (2176, "000000010101"),
    (2240, "000000010110"),
    (2304, "000000010111"),
    (2368, "000000011100"),
    (2432, "000000011101"),
    (2496, "000000011110"),
    (2560, "000000011111"),
];

#[derive(Debug, Clone, Copy, PartialEq)]
enum Mode {
    Pass,
    Horizontal,
    Vertical(i32),
    Extension,
}

const MODES: [(Mode, &str); 10] = [
    (Mode::Pass, "0001"),
    (Mode::Horizontal, "001"),
    (Mode::Vertical(0), "1"),
    (Mode::Vertical(1), "011"),
    (Mode::Vertical(2), "000011"),
    (Mode::Vertical(3), "0000011"),
    (Mode::Vertical(-1), "010"),
    (Mode::Vertical(-2), "000010"),
    (Mode::Vertical(-3), "0000010"),
    (Mode::Extension, "0000001"),
];

struct Tree<T: Copy> {
    nodes: Vec<[i32; 2]>,
    leaves: Vec<T>,
}

impl<T: Copy> Tree<T> {
    fn new(codes: impl Iterator<Item = (T, &'static str)>) -> Tree<T> {
        let mut tree = Tree {
            nodes: vec![[0, 0]],
            leaves: Vec::new(),
        };
        for (value, code) in codes {
            let mut node = 0usize;
            let bits: Vec<usize> = code.bytes().map(|b| usize::from(b == b'1')).collect();
            for (i, &bit) in bits.iter().enumerate() {
                if i + 1 == bits.len() {
                    tree.leaves.push(value);
                    tree.nodes[node][bit] = -(tree.leaves.len() as i32);
                } else {
                    if tree.nodes[node][bit] <= 0 {
                        tree.nodes.push([0, 0]);
                        tree.nodes[node][bit] = (tree.nodes.len() - 1) as i32;
                    }
                    node = tree.nodes[node][bit] as usize;
                }
            }
        }
        tree
    }

    fn read(&self, bits: &mut Bits<'_>) -> Option<T> {
        let mut node = 0usize;
        for _ in 0..16 {
            let next = self.nodes[node][usize::from(bits.bit()?)];
            if next < 0 {
                return Some(self.leaves[(-next - 1) as usize]);
            }
            if next == 0 {
                return None;
            }
            node = next as usize;
        }
        None
    }
}

struct Bits<'a> {
    data: &'a [u8],
    position: usize,
}

impl Bits<'_> {
    fn bit(&mut self) -> Option<u8> {
        let byte = *self.data.get(self.position / 8)?;
        let bit = (byte >> (7 - self.position % 8)) & 1;
        self.position += 1;
        Some(bit)
    }

    fn peek(&self, n: usize) -> Option<u32> {
        let mut value = 0;
        for i in 0..n {
            let p = self.position + i;
            let byte = *self.data.get(p / 8)?;
            value = value << 1 | u32::from((byte >> (7 - p % 8)) & 1);
        }
        Some(value)
    }

    fn align(&mut self) {
        self.position = self.position.div_ceil(8) * 8;
    }

    /// Skips end-of-line codes (eleven zeros and a one) and fill bits before them.
    fn skip_eol(&mut self) -> bool {
        let mut skipped = false;
        loop {
            let start = self.position;
            let mut zeros = 0;
            while self.peek(1) == Some(0) && zeros < 64 {
                self.position += 1;
                zeros += 1;
            }
            if zeros >= 11 && self.peek(1) == Some(1) {
                self.position += 1;
                skipped = true;
            } else {
                self.position = start;
                return skipped;
            }
        }
    }
}

struct Tables {
    white: Tree<u16>,
    black: Tree<u16>,
    modes: Tree<Mode>,
}

fn tables() -> &'static Tables {
    static TABLES: std::sync::OnceLock<Tables> = std::sync::OnceLock::new();
    TABLES.get_or_init(|| Tables {
        white: Tree::new(WHITE.iter().chain(&EXTENDED).copied()),
        black: Tree::new(BLACK.iter().chain(&EXTENDED).copied()),
        modes: Tree::new(MODES.iter().copied()),
    })
}

/// Reads a run: make-up codes and a terminating code.
fn run(bits: &mut Bits<'_>, black: bool) -> Option<usize> {
    let tree = if black {
        &tables().black
    } else {
        &tables().white
    };
    let mut total = 0usize;
    loop {
        let value = usize::from(tree.read(bits)?);
        total += value;
        if value < 64 {
            return Some(total);
        }
    }
}

/// Decodes one line of one-dimensional coding into its changing elements.
fn line_1d(bits: &mut Bits<'_>, columns: usize, changes: &mut Vec<usize>) -> Option<()> {
    let mut a0 = 0;
    let mut black = false;
    while a0 < columns {
        a0 = (a0 + run(bits, black)?).min(columns);
        changes.push(a0);
        black = !black;
    }
    Some(())
}

/// Decodes one line of two-dimensional coding against the reference line. Element `i`
/// of a line of changing elements changes the color to black if `i` is even.
fn line_2d(
    bits: &mut Bits<'_>,
    columns: usize,
    reference: &[usize],
    changes: &mut Vec<usize>,
) -> Option<()> {
    // `decode` limits `columns` to `MAX_PIXELS`, and no element is past `columns`, so each
    // cast to `isize` keeps its value.
    let mut a0: isize = -1;
    let mut black = false;
    // The first reference element right of a0.
    let mut k = 0usize;
    while a0 < columns as isize {
        while k < reference.len() && a0 >= 0 && reference[k] as isize <= a0 {
            k += 1;
        }
        // b1 has the color opposite to the current color: black (an even index) on
        // white.
        let k1 = if k.is_multiple_of(2) != black {
            k
        } else {
            k + 1
        };
        let b1 = reference.get(k1).copied().unwrap_or(columns);
        let b2 = reference.get(k1 + 1).copied().unwrap_or(columns);
        match tables().modes.read(bits)? {
            Mode::Pass => a0 = b2 as isize,
            Mode::Horizontal => {
                let start = a0.max(0) as usize;
                let a1 = (start + run(bits, black)?).min(columns);
                let a2 = (a1 + run(bits, !black)?).min(columns);
                changes.push(a1);
                changes.push(a2);
                a0 = a2 as isize;
            }
            Mode::Vertical(d) => {
                let a1 = (b1 as isize + d as isize).clamp(0, columns as isize);
                changes.push(a1 as usize);
                a0 = a1;
                black = !black;
                // b1 of the next step can be left of this b1: search again.
                k = k.saturating_sub(2);
                while k > 0 && reference[k - 1] as isize > a0 {
                    k -= 1;
                }
            }
            Mode::Extension => return None,
        }
    }
    Some(())
}

/// Writes a line of changing elements as bits: white is 1 unless `black_is_1`.
fn write_line(changes: &[usize], columns: usize, black_is_1: bool, out: &mut Vec<u8>) {
    let row = columns.div_ceil(8);
    let start = out.len();
    out.resize(start + row, if black_is_1 { 0 } else { 0xFF });
    let mut black = false;
    let mut x = 0;
    for &c in changes.iter().chain(std::iter::once(&columns)) {
        let c = c.min(columns);
        if black {
            for p in x..c {
                let byte = &mut out[start + p / 8];
                let mask = 0x80 >> (p % 8);
                if black_is_1 {
                    *byte |= mask;
                } else {
                    *byte &= !mask;
                }
            }
        }
        x = x.max(c);
        black = !black;
    }
}

pub fn decode(
    doc: &Document,
    data: &[u8],
    params: Option<&Dict>,
    width: usize,
    height: usize,
) -> Result<Vec<u8>, FormatError> {
    let int = |key: &[u8], default: i64| {
        params
            .and_then(|p| doc.get(p, key))
            .and_then(Object::as_int)
            .unwrap_or(default)
    };
    let flag = |key: &[u8]| {
        matches!(
            params.and_then(|p| doc.get(p, key)),
            Some(Object::Bool(true))
        )
    };
    let k = int(b"K", 0);
    let columns = usize::try_from(int(b"Columns", width as i64))
        .unwrap_or(width)
        .max(1);
    let rows = usize::try_from(int(b"Rows", height as i64))
        .unwrap_or(height)
        .max(1);
    // `Columns` and `Rows` replace the checked Width and Height of the image, so they
    // obey the same pixel limit (`docs/security.md`). An overflow is over the limit too.
    if (columns as u64)
        .checked_mul(rows as u64)
        .is_none_or(|pixels| pixels > super::image::MAX_PIXELS)
    {
        return Err(FormatError::Unsupported(
            // Not UI text: an error of the reader of the file format, for developers.
            "CCITT parameters larger than the image limit".into(),
        ));
    }
    let align = flag(b"EncodedByteAlign");
    let black_is_1 = flag(b"BlackIs1");
    let mut bits = Bits { data, position: 0 };
    let mut out = Vec::with_capacity(columns.div_ceil(8) * rows);
    let mut reference: Vec<usize> = vec![columns, columns];
    for _ in 0..rows {
        let mut changes = Vec::new();
        let ok = if k < 0 {
            if align {
                bits.align();
            }
            line_2d(&mut bits, columns, &reference, &mut changes)
        } else {
            if align {
                bits.align();
            }
            bits.skip_eol();
            let two_d = k > 0 && bits.bit() == Some(0);
            if two_d {
                line_2d(&mut bits, columns, &reference, &mut changes)
            } else {
                line_1d(&mut bits, columns, &mut changes)
            }
        };
        if ok.is_none() {
            break;
        }
        write_line(&changes, columns, black_is_1, &mut out);
        changes.push(columns);
        changes.push(columns);
        reference = changes;
    }
    if out.is_empty() {
        // Not UI text: an error of the reader of the file format, for developers.
        return Err(FormatError::Malformed("CCITT data does not decode".into()));
    }
    // Missing rows are white.
    let row = columns.div_ceil(8);
    out.resize(row * rows, if black_is_1 { 0 } else { 0xFF });
    Ok(out)
}

#[cfg(test)]
#[path = "ccitt_tests.rs"]
mod tests;

#[cfg(test)]
#[path = "ccitt_pixel_limit_tests.rs"]
mod ccitt_pixel_limit_tests;
