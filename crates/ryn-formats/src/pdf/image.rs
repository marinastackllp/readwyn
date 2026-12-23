//! Decodes the images of a PDF: a JPEG (`DCTDecode`) stays as it is; other images
//! become 8-bit pixels (gray or RGB, with alpha from a soft mask or a stencil mask).

use super::document::{Decoded, Document};
use super::object::{Dict, Object, Stream};
use crate::FormatError;

/// The largest image, in pixels, that the decoder accepts. The CCITT decoder applies
/// it to the `Columns` and `Rows` of its parameters too.
pub(super) const MAX_PIXELS: u64 = 64 * 1024 * 1024;

/// The most components that a colour space can have: ISO 32000 allows at most 32
/// colorants in a `DeviceN` space.
const MAX_COMPONENTS: usize = 32;

/// The most 8-bit samples that the decoder unpacks for one image: the samples of the
/// largest CMYK image (`MAX_PIXELS` × 4). A `DeviceN` image of more colorants must be
/// smaller, so that a hostile file cannot make the decoder fill gigabytes.
const MAX_SAMPLES: u64 = MAX_PIXELS * 4;

/// The share of its declared data that a pixel image must hold: at least one
/// `MIN_DATA_SHARE`th. A shorter image is an error and is not padded to its declared
/// size. Each image without a JPEG, JPEG 2000, or CCITT filter of `corpus/` holds all of
/// its data; padding an empty stream to 64 million pixels costs a hostile file nothing
/// and the decoder hundreds of megabytes.
const MIN_DATA_SHARE: u64 = 16;

/// The declared data, in bytes, up to which a short image is still padded: a small
/// image with a few missing bytes stays an image.
const MAX_PADDED_IMAGE: u64 = 64 * 1024;

/// The bytes that the filters of the lookup stream of an `Indexed` colour space may give
/// together: 64 KiB. The table holds at most 256 colours of at most `MAX_COMPONENTS`
/// components, 8 KiB. A lookup stream that decodes to more gives no table. Many images
/// can share one lookup stream, and each image decodes it again: 1,000 images of one
/// pixel that shared a stream of 250 MiB inflated 250 GB.
const MAX_LOOKUP_BYTES: u64 = 64 * 1024;

/// The bytes that the filters of a pixel image or a CCITT image may give together above
/// what its declared size needs.
const DATA_MARGIN: u64 = 1 << 20;

/// The data of a JPEG holds at most the larger of this many bytes...
const MIN_JPEG_LIMIT: u64 = 8 << 20;
/// ...and this many bytes for each pixel of its declared size. A JPEG of `corpus/pdf/`
/// holds at most 0.7 bytes a pixel.
const JPEG_BYTES_PER_PIXEL: u64 = 8;

#[derive(Debug, Clone, PartialEq)]
pub enum PdfImage {
    /// The JPEG data of a `DCTDecode` image, byte for byte. `soft_mask` holds the alpha
    /// channel of a soft mask, if the image has one.
    Jpeg {
        data: Vec<u8>,
        width: u32,
        height: u32,
        /// The JPEG holds CMYK data (Adobe JPEGs are often inverted).
        cmyk: bool,
    },
    /// 8-bit pixels, row by row: 1 (gray), 2 (gray and alpha), 3 (RGB), or 4 (RGB and
    /// alpha) bytes each.
    Pixels {
        width: u32,
        height: u32,
        channels: u8,
        data: Vec<u8>,
    },
    /// Palette indices, packed as the PDF stores them: `bits` bits a pixel (1, 2, 4, or
    /// 8), each row starting on a new byte. `palette` holds the color of every possible
    /// index, `channels` bytes each (1 for gray, 3 for RGB).
    Indexed {
        width: u32,
        height: u32,
        bits: u8,
        channels: u8,
        palette: Vec<u8>,
        data: Vec<u8>,
    },
}

impl PdfImage {
    /// The image as 8-bit pixels: an indexed image becomes the colors of its indices.
    pub fn into_pixels(self) -> PdfImage {
        let PdfImage::Indexed {
            width,
            height,
            bits,
            channels,
            palette,
            data,
        } = self
        else {
            return self;
        };
        let samples = unpack(
            &data,
            width as usize,
            height as usize,
            1,
            usize::from(bits),
            true,
        );
        let n = usize::from(channels);
        let mut pixels = Vec::with_capacity(samples.data.len() * n);
        for &v in &samples.data {
            let i = usize::from(v) * n;
            for k in 0..n {
                pixels.push(palette.get(i + k).copied().unwrap_or(0));
            }
        }
        PdfImage::Pixels {
            width,
            height,
            channels,
            data: pixels,
        }
    }
}

/// A color space, reduced to how its components become RGB or gray.
#[derive(Debug, Clone)]
enum ColorSpace {
    Gray,
    Rgb,
    Cmyk,
    Lab,
    /// A base space and a lookup table of base components.
    Indexed(Box<ColorSpace>, Vec<u8>, usize),
    /// A space with `n` components that is shown with its alternate space; without an
    /// alternate, as gray from the first component (inverted: ink).
    Other(usize, Option<Box<ColorSpace>>),
}

impl ColorSpace {
    fn components(&self) -> usize {
        match self {
            ColorSpace::Gray => 1,
            ColorSpace::Rgb | ColorSpace::Lab => 3,
            ColorSpace::Cmyk => 4,
            ColorSpace::Indexed(..) => 1,
            ColorSpace::Other(n, _) => *n,
        }
    }

    /// The space and every space under it have between 1 and `MAX_COMPONENTS`
    /// components. A `DeviceN` space without colorants has no first component to show,
    /// and one with too many colorants makes the samples of an image too large.
    fn is_valid(&self) -> bool {
        match self {
            ColorSpace::Gray | ColorSpace::Rgb | ColorSpace::Cmyk | ColorSpace::Lab => true,
            ColorSpace::Indexed(base, ..) => base.is_valid(),
            ColorSpace::Other(n, alt) => {
                (1..=MAX_COMPONENTS).contains(n) && alt.as_ref().is_none_or(|a| a.is_valid())
            }
        }
    }

    fn is_gray(&self) -> bool {
        match self {
            ColorSpace::Gray => true,
            ColorSpace::Indexed(base, ..) => base.is_gray(),
            ColorSpace::Other(_, Some(alt)) => alt.is_gray(),
            ColorSpace::Other(_, None) => true,
            _ => false,
        }
    }

    /// Writes the color of 8-bit components `c` as gray (1 byte) or RGB (3 bytes).
    fn write(&self, c: &[u8], out: &mut Vec<u8>) {
        match self {
            ColorSpace::Gray => out.push(c[0]),
            ColorSpace::Rgb => out.extend_from_slice(&c[..3]),
            ColorSpace::Cmyk => {
                let k = u16::from(c[3]);
                for &v in &c[..3] {
                    out.push((255 - (u16::from(v) + k).min(255)) as u8);
                }
            }
            ColorSpace::Lab => {
                // A rough L*a*b* to sRGB conversion (D65 white point).
                let l = f64::from(c[0]) * 100.0 / 255.0;
                let a = f64::from(c[1]) - 128.0;
                let b = f64::from(c[2]) - 128.0;
                let fy = (l + 16.0) / 116.0;
                let fx = fy + a / 500.0;
                let fz = fy - b / 200.0;
                let f = |t: f64| {
                    if t > 6.0 / 29.0 {
                        t * t * t
                    } else {
                        3.0 * (6.0f64 / 29.0).powi(2) * (t - 4.0 / 29.0)
                    }
                };
                let (x, y, z) = (0.9505 * f(fx), f(fy), 1.089 * f(fz));
                let rgb = [
                    3.2406 * x - 1.5372 * y - 0.4986 * z,
                    -0.9689 * x + 1.8758 * y + 0.0415 * z,
                    0.0557 * x - 0.2040 * y + 1.0570 * z,
                ];
                for v in rgb {
                    let v = if v <= 0.0031308 {
                        12.92 * v
                    } else {
                        1.055 * v.powf(1.0 / 2.4) - 0.055
                    };
                    out.push((v.clamp(0.0, 1.0) * 255.0).round() as u8);
                }
            }
            ColorSpace::Indexed(base, table, n) => {
                let start = usize::from(c[0]) * n;
                let mut entry = [0u8; 4];
                for (i, slot) in entry.iter_mut().enumerate().take((*n).min(4)) {
                    *slot = table.get(start + i).copied().unwrap_or(0);
                }
                base.write(&entry[..(*n).min(4)], out);
            }
            ColorSpace::Other(n, Some(alt)) if alt.components() == *n => alt.write(c, out),
            ColorSpace::Other(_, Some(alt)) => {
                // A tint: the first component as ink in the alternate space.
                let ink = 255 - c[0];
                match alt.components() {
                    1 => alt.write(&[ink], out),
                    3 => alt.write(&[ink, ink, ink], out),
                    _ => alt.write(&[0, 0, 0, c[0]], out),
                }
            }
            ColorSpace::Other(_, None) => out.push(255 - c[0]),
        }
    }
}

/// `spent` gets the bytes that the filters of the lookup streams gave, added to it.
fn color_space(
    doc: &Document,
    object: Option<&Object>,
    depth: usize,
    spent: &mut u64,
) -> ColorSpace {
    let Some(object) = object.map(|o| doc.resolve(o)) else {
        return ColorSpace::Gray;
    };
    if depth > 8 {
        return ColorSpace::Gray;
    }
    let named = |name: &[u8]| match name {
        b"DeviceGray" | b"G" | b"CalGray" => Some(ColorSpace::Gray),
        b"DeviceRGB" | b"RGB" | b"CalRGB" => Some(ColorSpace::Rgb),
        b"DeviceCMYK" | b"CMYK" => Some(ColorSpace::Cmyk),
        _ => None,
    };
    match object {
        Object::Name(name) => named(name).unwrap_or(ColorSpace::Gray),
        Object::Array(items) => {
            let family = items
                .first()
                .map(|o| doc.resolve(o))
                .and_then(Object::as_name);
            match family {
                Some(b"ICCBased") => {
                    let stream = items
                        .get(1)
                        .map(|o| doc.resolve(o))
                        .and_then(Object::as_dict);
                    let n = stream
                        .and_then(|d| doc.get(d, b"N"))
                        .and_then(Object::as_int)
                        .unwrap_or(3);
                    match n {
                        1 => ColorSpace::Gray,
                        4 => ColorSpace::Cmyk,
                        _ => ColorSpace::Rgb,
                    }
                }
                Some(b"Indexed" | b"I") => {
                    let base = color_space(doc, items.get(1), depth + 1, spent);
                    let table = match items.get(3).map(|o| doc.resolve(o)) {
                        Some(Object::String(s)) => s.clone(),
                        // Only the bytes of the table: a lookup stream that decodes to
                        // more is no table, and each image that uses it decodes it again.
                        Some(Object::Stream(s)) => doc
                            .decode_stream_within(s, MAX_LOOKUP_BYTES, spent)
                            .unwrap_or_default(),
                        _ => Vec::new(),
                    };
                    let n = base.components();
                    ColorSpace::Indexed(Box::new(base), table, n)
                }
                Some(b"Lab") => ColorSpace::Lab,
                Some(b"Separation") => ColorSpace::Other(
                    1,
                    Some(Box::new(color_space(doc, items.get(2), depth + 1, spent))),
                ),
                Some(b"DeviceN") => {
                    let n = items
                        .get(1)
                        .map(|o| doc.resolve(o))
                        .and_then(Object::as_array)
                        .map_or(1, <[Object]>::len);
                    ColorSpace::Other(
                        n,
                        Some(Box::new(color_space(doc, items.get(2), depth + 1, spent))),
                    )
                }
                Some(name) => named(name).unwrap_or(ColorSpace::Gray),
                None => ColorSpace::Gray,
            }
        }
        _ => ColorSpace::Gray,
    }
}

/// Reads `bits`-wide samples from `row` and scales them to 8 bits.
fn samples(row: &[u8], bits: usize, count: usize, out: &mut Vec<u8>, raw: bool) {
    match bits {
        8 => out.extend_from_slice(&row[..count.min(row.len())]),
        16 => out.extend(row.chunks(2).take(count).map(|p| p[0])),
        1 => {
            // Eight samples a byte, without a division for each.
            let one = if raw { 1 } else { 255 };
            let full = count / 8;
            for b in 0..full {
                let byte = row.get(b).copied().unwrap_or(0);
                for k in (0..8).rev() {
                    out.push(if (byte >> k) & 1 == 1 { one } else { 0 });
                }
            }
            for i in full * 8..count {
                let byte = row.get(i / 8).copied().unwrap_or(0);
                out.push(if (byte >> (7 - i % 8)) & 1 == 1 {
                    one
                } else {
                    0
                });
            }
        }
        2 | 4 => {
            let max = (1u16 << bits) - 1;
            for i in 0..count {
                let bit = i * bits;
                let byte = row.get(bit / 8).copied().unwrap_or(0);
                let value = u16::from(byte >> (8 - bits - bit % 8)) & max;
                // An index (raw) keeps its value; a color scales to 0..255.
                out.push(if raw {
                    value as u8
                } else {
                    (value * 255 / max) as u8
                });
            }
        }
        _ => out.extend(std::iter::repeat_n(0, count)),
    }
}

/// An image dictionary key, also in the abbreviated form of inline images.
fn key<'d>(doc: &'d Document, dict: &'d Dict, long: &[u8], short: &[u8]) -> Option<&'d Object> {
    doc.get(dict, long).or_else(|| doc.get(dict, short))
}

/// The unpacked samples of an image: one 8-bit value per component.
struct Samples {
    data: Vec<u8>,
}

fn unpack(
    data: &[u8],
    width: usize,
    height: usize,
    components: usize,
    bits: usize,
    raw: bool,
) -> Samples {
    let row = (width * components * bits).div_ceil(8);
    let mut out = Vec::with_capacity(width * height * components);
    for y in 0..height {
        let start = y * row;
        let line = data
            .get(start..(start + row).min(data.len()))
            .unwrap_or_default();
        let mut padded;
        let line = if line.len() < row {
            padded = line.to_vec();
            padded.resize(row, 0);
            &padded[..]
        } else {
            line
        };
        samples(line, bits, width * components, &mut out, raw);
    }
    Samples { data: out }
}

/// Applies a `Decode` array to 8-bit samples (only an inverted range matters here).
fn apply_decode(doc: &Document, dict: &Dict, samples: &mut Samples, components: usize) {
    let Some(decode) = key(doc, dict, b"Decode", b"D").and_then(Object::as_array) else {
        return;
    };
    let values: Vec<f64> = decode
        .iter()
        .filter_map(|o| doc.resolve(o).as_f64())
        .collect();
    for c in 0..components {
        if let (Some(&lo), Some(&hi)) = (values.get(2 * c), values.get(2 * c + 1))
            && lo > hi
        {
            for v in samples.data.iter_mut().skip(c).step_by(components) {
                *v = 255 - *v;
            }
        }
    }
}

impl Document {
    /// Decodes an image. `spent` gets the bytes that its filters gave, added to it, also
    /// on an error.
    pub fn image(&self, stream: &Stream, spent: &mut u64) -> Result<PdfImage, FormatError> {
        self.decode_image(&stream.dict, stream, true, spent)
    }

    /// Decodes an inline image: its dictionary (abbreviated keys allowed) and its raw
    /// data. `spent` is as in [`Document::image`].
    pub fn inline_image(
        &self,
        dict: &Dict,
        data: &[u8],
        spent: &mut u64,
    ) -> Result<PdfImage, FormatError> {
        let mut expanded = Dict::default();
        for (k, v) in &dict.0 {
            let long: &[u8] = match k.as_slice() {
                b"F" => b"Filter",
                b"DP" => b"DecodeParms",
                other => other,
            };
            let value = match v {
                Object::Name(n) => Object::Name(match n.as_slice() {
                    b"AHx" => b"ASCIIHexDecode".to_vec(),
                    b"A85" => b"ASCII85Decode".to_vec(),
                    b"LZW" => b"LZWDecode".to_vec(),
                    b"Fl" => b"FlateDecode".to_vec(),
                    b"RL" => b"RunLengthDecode".to_vec(),
                    b"CCF" => b"CCITTFaxDecode".to_vec(),
                    b"DCT" => b"DCTDecode".to_vec(),
                    other => other.to_vec(),
                }),
                other => other.clone(),
            };
            expanded.0.push((long.to_vec(), value));
        }
        let stream = Stream {
            dict: expanded.clone(),
            data: data.to_vec(),
        };
        self.decode_image(&expanded, &stream, false, spent)
    }

    fn decode_image(
        &self,
        dict: &Dict,
        stream: &Stream,
        allow_mask: bool,
        spent: &mut u64,
    ) -> Result<PdfImage, FormatError> {
        let int = |long: &[u8], short: &[u8]| key(self, dict, long, short).and_then(Object::as_int);
        let width = int(b"Width", b"W")
            .filter(|w| *w > 0)
            // Not UI text: an error of the reader of the file format, for developers.
            .ok_or_else(|| FormatError::Malformed("an image has no width".into()))?
            as usize;
        let height = int(b"Height", b"H")
            .filter(|h| *h > 0)
            // Not UI text: an error of the reader of the file format, for developers.
            .ok_or_else(|| FormatError::Malformed("an image has no height".into()))?
            as usize;
        // An overflow of the product is larger than the limit too.
        if (width as u64)
            .checked_mul(height as u64)
            .is_none_or(|pixels| pixels > MAX_PIXELS)
        {
            return Err(FormatError::Unsupported(
                // Not UI text: an error of the reader of the file format, for developers.
                "an image larger than the limit".into(),
            ));
        }
        let stencil = matches!(
            key(self, dict, b"ImageMask", b"IM"),
            Some(Object::Bool(true))
        );
        let pixels = width as u64 * height as u64;
        let space = if stencil {
            ColorSpace::Gray
        } else {
            color_space(self, key(self, dict, b"ColorSpace", b"CS"), 0, spent)
        };
        // Each limit applies while the filters run: a few bytes can inflate to hundreds of
        // megabytes, whatever size the image declares.
        if let Some(filter) = self.image_filter(&stream.dict)? {
            match filter {
                b"DCTDecode" => {
                    let limit = MIN_JPEG_LIMIT.max(JPEG_BYTES_PER_PIXEL * pixels);
                    let data = self.decode_chain_adding(stream, limit, spent)?.data;
                    if data.len() as u64 > limit {
                        return Err(FormatError::Malformed(format!(
                            // Not UI text: an error of the reader of the file format, for developers.
                            "{} bytes of JPEG data for an image of {width} x {height} pixels",
                            data.len()
                        )));
                    }
                    let cmyk = matches!(space, ColorSpace::Cmyk);
                    return Ok(PdfImage::Jpeg {
                        data,
                        width: width as u32,
                        height: height as u32,
                        cmyk,
                    });
                }
                b"CCITTFaxDecode" => {
                    let Decoded { data, image_filter } =
                        self.decode_chain_adding(stream, pixels + DATA_MARGIN, spent)?;
                    let params = image_filter.and_then(|(_, params)| params);
                    let decoded =
                        super::ccitt::decode(self, &data, params.as_ref(), width, height)?;
                    // `Columns` and `Rows` can be far larger than the declared size.
                    *spent = spent.saturating_add(decoded.len() as u64);
                    let mut samples = unpack(&decoded, width, height, 1, 1, false);
                    if stencil {
                        let inverted = key(self, dict, b"Decode", b"D")
                            .and_then(Object::as_array)
                            .and_then(|d| d.first())
                            .and_then(|o| self.resolve(o).as_f64())
                            .is_some_and(|v| v > 0.5);
                        let mut out = Vec::with_capacity(width * height * 2);
                        for &v in &samples.data {
                            let paint = (v == 0) != inverted;
                            out.push(0);
                            out.push(if paint { 255 } else { 0 });
                        }
                        return Ok(PdfImage::Pixels {
                            width: width as u32,
                            height: height as u32,
                            channels: 2,
                            data: out,
                        });
                    }
                    apply_decode(self, dict, &mut samples, 1);
                    return Ok(PdfImage::Pixels {
                        width: width as u32,
                        height: height as u32,
                        channels: 1,
                        data: samples.data,
                    });
                }
                other => {
                    return Err(FormatError::Unsupported(format!(
                        // Not UI text: an error of the reader of the file format, for developers.
                        "PDF image filter {}",
                        String::from_utf8_lossy(other)
                    )));
                }
            }
        }
        let bits = if stencil {
            1
        } else {
            int(b"BitsPerComponent", b"BPC").unwrap_or(8).clamp(1, 16) as usize
        };
        if !space.is_valid() {
            return Err(FormatError::Unsupported(
                // Not UI text: an error of the reader of the file format, for developers.
                "an image colour space without components or with more than 32".into(),
            ));
        }
        let components = space.components();
        // `MAX_PIXELS` and `MAX_COMPONENTS` keep the product far below `u64::MAX`.
        if pixels * (components as u64) > MAX_SAMPLES {
            return Err(FormatError::Unsupported(
                // Not UI text: an error of the reader of the file format, for developers.
                "an image with more samples than the limit".into(),
            ));
        }
        // The declared data: whole rows of `bits` bits a sample. `MAX_SAMPLES` and the
        // limit of 16 bits keep the product far below `u64::MAX`.
        let declared = (width as u64 * components as u64 * bits as u64).div_ceil(8) * height as u64;
        // LZW makes data without repeats up to 1.5 times larger, and an ASCII85 filter before
        // it gives that data too.
        let data = self
            .decode_chain_adding(stream, 3 * declared + DATA_MARGIN, spent)?
            .data;
        if declared > MAX_PADDED_IMAGE
            && (data.len() as u64).saturating_mul(MIN_DATA_SHARE) < declared
        {
            return Err(FormatError::Malformed(format!(
                // Not UI text: an error of the reader of the file format, for developers.
                "an image holds {} of its {declared} bytes of data",
                data.len()
            )));
        }
        let raw = matches!(space, ColorSpace::Indexed(..));
        // An indexed image without a soft mask stays packed: a scanned page of two
        // colors takes one bit a pixel, not three bytes.
        let soft_mask = allow_mask && matches!(self.get(dict, b"SMask"), Some(Object::Stream(_)));
        if raw && !stencil && !soft_mask && matches!(bits, 1 | 2 | 4 | 8) {
            let mut palette = Vec::with_capacity(3 << bits);
            for v in 0..1usize << bits {
                space.write(&[v as u8], &mut palette);
            }
            let mut data = data;
            data.resize((width * bits).div_ceil(8) * height, 0);
            return Ok(PdfImage::Indexed {
                width: width as u32,
                height: height as u32,
                bits: bits as u8,
                channels: if space.is_gray() { 1 } else { 3 },
                palette,
                data,
            });
        }
        let mut samples = unpack(&data, width, height, components, bits, raw);
        // The decoded data is not needed after the unpack: an image at the pixel limit
        // must not hold its data, its samples, and its pixels at one time.
        drop(data);
        if stencil {
            // A stencil mask: sample 0 paints (black) unless Decode is [1 0].
            let inverted = key(self, dict, b"Decode", b"D")
                .and_then(Object::as_array)
                .and_then(|d| d.first())
                .and_then(|o| self.resolve(o).as_f64())
                .is_some_and(|v| v > 0.5);
            let mut out = Vec::with_capacity(width * height * 2);
            for &v in &samples.data {
                let paint = (v == 0) != inverted;
                out.push(0);
                out.push(if paint { 255 } else { 0 });
            }
            return Ok(PdfImage::Pixels {
                width: width as u32,
                height: height as u32,
                channels: 2,
                data: out,
            });
        }
        if !raw {
            apply_decode(self, dict, &mut samples, components);
        }
        let gray = space.is_gray();
        let samples = samples.data;
        let mut pixels = match &space {
            ColorSpace::Gray | ColorSpace::Rgb => samples,
            ColorSpace::Indexed(..) | ColorSpace::Other(1, _) => {
                let mut table = Vec::with_capacity(256 * 3);
                for v in 0..=255u8 {
                    space.write(&[v], &mut table);
                }
                let mut pixels = Vec::with_capacity(width * height * if gray { 1 } else { 3 });
                if gray {
                    pixels.extend(samples.iter().map(|&v| table[usize::from(v)]));
                } else {
                    for &v in &samples {
                        let i = usize::from(v) * 3;
                        pixels.push(table[i]);
                        pixels.push(table[i + 1]);
                        pixels.push(table[i + 2]);
                    }
                }
                drop(samples);
                pixels
            }
            _ => {
                let mut pixels = Vec::with_capacity(width * height * if gray { 1 } else { 3 });
                for c in samples.chunks(components) {
                    if c.len() == components {
                        space.write(c, &mut pixels);
                    }
                }
                drop(samples);
                pixels
            }
        };
        let mut channels: u8 = if gray { 1 } else { 3 };
        // A soft mask of the same size becomes the alpha channel. A mask of another
        // declared size is not decoded: many small images can share one large mask.
        if allow_mask
            && let Some(Object::Stream(mask)) = self.get(dict, b"SMask")
            && self.declared_size(&mask.dict) == Some((width, height))
            && let Ok(PdfImage::Pixels {
                width: mw,
                height: mh,
                channels: 1,
                data: alpha,
            }) = self.decode_image(&mask.dict, mask, false, spent)
            && mw as usize == width
            && mh as usize == height
        {
            let n = usize::from(channels);
            let mut with_alpha = Vec::with_capacity(width * height * (n + 1));
            for (pixel, a) in pixels.chunks(n).zip(alpha) {
                for &c in pixel {
                    with_alpha.push(c);
                }
                with_alpha.push(a);
            }
            pixels = with_alpha;
            channels += 1;
        }
        Ok(PdfImage::Pixels {
            width: width as u32,
            height: height as u32,
            channels,
            data: pixels,
        })
    }

    /// The declared width and height of an image dictionary (abbreviated keys allowed),
    /// if both are positive.
    fn declared_size(&self, dict: &Dict) -> Option<(usize, usize)> {
        let side = |long: &[u8], short: &[u8]| {
            key(self, dict, long, short)
                .and_then(Object::as_int)
                .filter(|v| *v > 0)
                .and_then(|v| usize::try_from(v).ok())
        };
        Some((side(b"Width", b"W")?, side(b"Height", b"H")?))
    }

    /// The pixels that the decode of an image of this dictionary makes at most, from its
    /// declared size: the pixels of the image, and of its soft mask if the mask has the
    /// same size. The decode itself refuses an image over [`MAX_PIXELS`]: such an image
    /// counts as [`MAX_PIXELS`]. A caller that decodes many images at one time keeps
    /// their memory within a limit with this count.
    pub(super) fn declared_pixels(&self, dict: &Dict) -> u64 {
        let Some((width, height)) = self.declared_size(dict) else {
            return 0;
        };
        let pixels = (width as u64).saturating_mul(height as u64).min(MAX_PIXELS);
        let masked = match self.get(dict, b"SMask") {
            Some(Object::Stream(mask)) => self.declared_size(&mask.dict) == Some((width, height)),
            _ => false,
        };
        if masked { pixels * 2 } else { pixels }
    }
}

#[cfg(test)]
#[path = "image_tests.rs"]
mod tests;

#[cfg(test)]
#[path = "image_bad_color_spaces_and_sizes_tests.rs"]
mod image_bad_color_spaces_and_sizes_tests;

#[cfg(test)]
#[path = "image_devicen_colorant_limit_tests.rs"]
mod image_devicen_colorant_limit_tests;

#[cfg(test)]
#[path = "image_lookup_and_mask_limits_tests.rs"]
mod image_lookup_and_mask_limits_tests;
