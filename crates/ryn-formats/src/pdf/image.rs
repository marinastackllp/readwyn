use std::ops::Range;

use super::document::{Decoded, Document};
use super::object::{Dict, Object, Stream};
use crate::FormatError;
use crate::raster::jpeg_samples;

/// The largest image that the decoder accepts.
pub(super) const MAX_PIXELS: u64 = 64 * 1024 * 1024;

/// ISO 32000 allows at most 32 colorants in a `DeviceN` space.
const MAX_COMPONENTS: usize = 32;

/// The 8-bit samples of the largest CMYK image. A `DeviceN` image of more colorants must be
/// smaller.
const MAX_SAMPLES: u64 = MAX_PIXELS * 4;

/// A large image must hold at least one `MIN_DATA_SHARE`th of its declared data: padding an empty
/// stream costs a hostile file nothing and the decoder hundreds of megabytes.
const MIN_DATA_SHARE: u64 = 16;

/// The declared bytes up to which a short image is still padded: a small image with a few missing
/// bytes stays an image.
const MAX_PADDED_IMAGE: u64 = 64 * 1024;

/// The decoded bytes of one lookup stream. A table needs at most 8 KiB, and many images can share
/// one stream that each decodes again.
const MAX_LOOKUP_BYTES: u64 = 64 * 1024;

const DATA_MARGIN: u64 = 1 << 20;

/// The largest mask of another size than its image. A stencil of an A4 page at 600 dpi has 35 million
/// pixels.
const MAX_SCALED_MASK_PIXELS: u64 = 40 * 1024 * 1024;

const MIN_JPEG_LIMIT: u64 = 8 << 20;
const JPEG_BYTES_PER_PIXEL: u64 = 8;

#[derive(Debug, Clone, PartialEq)]
pub enum PdfImage {
    Jpeg {
        data: Vec<u8>,
        width: u32,
        height: u32,
        cmyk: bool,
    },
    Pixels {
        width: u32,
        height: u32,
        channels: u8,
        data: Vec<u8>,
    },
    /// Each row of `data` starts on a new byte. `palette` holds a color for every possible index.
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

#[derive(Debug, Clone)]
enum ColorSpace {
    Gray,
    Rgb,
    Cmyk,
    Lab,
    Indexed(Box<ColorSpace>, Vec<u8>, usize),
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
            ColorSpace::Other(n, Some(alt)) => {
                let light = 255 - c[0];
                match (&**alt, alt.components()) {
                    (ColorSpace::Cmyk, _) if *n == 4 => alt.write(c, out),
                    (ColorSpace::Rgb, _) if *n == 3 => {
                        alt.write(&[light, 255 - c[1], 255 - c[2]], out)
                    }
                    (ColorSpace::Lab, _) => alt.write(&[light, 128, 128], out),
                    (_, 1) => alt.write(&[light], out),
                    (_, 3) => alt.write(&[light, light, light], out),
                    _ => alt.write(&[0, 0, 0, c[0]], out),
                }
            }
            ColorSpace::Other(_, None) => out.push(255 - c[0]),
        }
    }
}

const UNKNOWN_SPACE: ColorSpace = ColorSpace::Other(0, None);

fn named_space(name: &[u8]) -> Option<ColorSpace> {
    match name {
        b"DeviceGray" | b"G" | b"CalGray" => Some(ColorSpace::Gray),
        b"DeviceRGB" | b"RGB" | b"CalRGB" => Some(ColorSpace::Rgb),
        b"DeviceCMYK" | b"CMYK" => Some(ColorSpace::Cmyk),
        _ => None,
    }
}

pub(super) fn resource_space_name(image: &Dict) -> Option<&[u8]> {
    let name = image
        .get(b"ColorSpace")
        .or_else(|| image.get(b"CS"))?
        .as_name()?;
    named_space(name).is_none().then_some(name)
}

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
    match object {
        Object::Name(name) => named_space(name).unwrap_or(UNKNOWN_SPACE),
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
                Some(name) => named_space(name).unwrap_or(UNKNOWN_SPACE),
                None => ColorSpace::Gray,
            }
        }
        _ => ColorSpace::Gray,
    }
}

fn samples(row: &[u8], bits: usize, count: usize, out: &mut Vec<u8>, raw: bool) {
    match bits {
        8 => out.extend_from_slice(&row[..count.min(row.len())]),
        16 => out.extend(row.chunks(2).take(count).map(|p| p[0])),
        1 => {
            // Without a division for each sample.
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

fn key<'d>(doc: &'d Document, dict: &'d Dict, long: &[u8], short: &[u8]) -> Option<&'d Object> {
    doc.get(dict, long).or_else(|| doc.get(dict, short))
}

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

fn decode_range(doc: &Document, dict: &Dict, component: usize) -> Option<(f64, f64)> {
    let decode = key(doc, dict, b"Decode", b"D").and_then(Object::as_array)?;
    let value = |i: usize| decode.get(i).and_then(|o| doc.resolve(o).as_f64());
    Some((value(2 * component)?, value(2 * component + 1)?))
}

fn is_inverted(doc: &Document, dict: &Dict, component: usize) -> bool {
    decode_range(doc, dict, component).is_some_and(|(lo, hi)| lo > hi)
}

fn palette_index(range: Option<(f64, f64)>, sample: u8, bits: usize) -> u8 {
    let Some((lo, hi)) = range else {
        return sample;
    };
    let max = f64::from((1u16 << bits.min(8)) - 1);
    (lo + f64::from(sample) * (hi - lo) / max).round() as u8
}

fn jpeg_file_shows_its_colours(doc: &Document, dict: &Dict, space: &ColorSpace) -> bool {
    let mut components = 0..space.components();
    match space {
        ColorSpace::Gray | ColorSpace::Rgb => !components.any(|c| is_inverted(doc, dict, c)),
        // In a CMYK JPEG outside a PDF, 255 is no ink.
        ColorSpace::Cmyk => components.all(|c| is_inverted(doc, dict, c)),
        _ => false,
    }
}

enum Mask<'d> {
    Soft(&'d Stream),
    Stencil(&'d Stream),
    ColorKey(&'d [Object]),
}

struct Alpha {
    width: usize,
    height: usize,
    data: Vec<u8>,
}

impl Alpha {
    /// A PDF stretches the mask over the whole image, also if their proportions differ.
    fn scaled(self, width: usize, height: usize) -> Vec<u8> {
        if (self.width, self.height) == (width, height) {
            return self.data;
        }
        let mut out = Vec::with_capacity(width * height);
        let mut last_rows = 0..0;
        for y in 0..height {
            let rows = source_span(y, height, self.height);
            // A hostile image can be as wide as its mask is tall: each block of the mask adds up
            // only once.
            if rows == last_rows {
                out.extend_from_within(out.len() - width..);
                continue;
            }
            let mut last_columns = 0..0;
            let mut average = 0;
            for x in 0..width {
                let columns = source_span(x, width, self.width);
                if columns != last_columns {
                    let sum: u64 = rows
                        .clone()
                        .flat_map(|row| &self.data[row * self.width..][columns.clone()])
                        .map(|&v| u64::from(v))
                        .sum();
                    let count = (rows.len() * columns.len()) as u64;
                    average = ((sum + count / 2) / count) as u8;
                    last_columns = columns;
                }
                out.push(average);
            }
            last_rows = rows;
        }
        out
    }
}

fn source_span(at: usize, length: usize, source: usize) -> Range<usize> {
    let start = at * source / length;
    start..((at + 1) * source / length).max(start + 1)
}

fn apply_decode(doc: &Document, dict: &Dict, samples: &mut Samples, components: usize) {
    for c in 0..components {
        if is_inverted(doc, dict, c) {
            for v in samples.data.iter_mut().skip(c).step_by(components) {
                *v = 255 - *v;
            }
        }
    }
}

impl Document {
    pub fn image(&self, stream: &Stream, spent: &mut u64) -> Result<PdfImage, FormatError> {
        self.decode_image(&stream.dict, stream, true, spent)
    }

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
        let mut width = int(b"Width", b"W")
            .filter(|w| *w > 0)
            // Not UI text: an error of the reader of the file format, for developers.
            .ok_or_else(|| FormatError::Malformed("an image has no width".into()))?
            as usize;
        let mut height = int(b"Height", b"H")
            .filter(|h| *h > 0)
            // Not UI text: an error of the reader of the file format, for developers.
            .ok_or_else(|| FormatError::Malformed("an image has no height".into()))?
            as usize;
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
        let mut kept_jpeg = false;
        let mut alpha = None;
        // Each limit applies while the filters run: a few bytes can inflate to hundreds of
        // megabytes.
        let filtered = match self.image_filter(&stream.dict)? {
            None => None,
            Some(filter) => match filter {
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
                    let readable = !stencil && space.is_valid();
                    kept_jpeg = !readable || jpeg_file_shows_its_colours(self, dict, &space);
                    let mask = self
                        .mask(dict, (width, height))
                        .filter(|_| kept_jpeg && readable && allow_mask);
                    // The samples count in the budget of the images, so a mask that does not decode
                    // must not cost them.
                    let masked = mask.is_some_and(|mask| {
                        alpha = self.mask_alpha(&mask, spent);
                        alpha.is_some() || matches!(mask, Mask::ColorKey(_))
                    });
                    let decoded = if kept_jpeg && !masked {
                        None
                    } else {
                        *spent = spent.saturating_add(pixels * space.components() as u64);
                        let decoded = jpeg_samples(&data, pixels + DATA_MARGIN);
                        if decoded.is_none() && !kept_jpeg {
                            return Err(FormatError::Malformed(
                                // Not UI text: an error of the reader of the file format, for developers.
                                "a JPEG image does not decode".into(),
                            ));
                        }
                        decoded.filter(|jpeg| jpeg.components == space.components())
                    };
                    let Some(jpeg) = decoded else {
                        let cmyk = matches!(space, ColorSpace::Cmyk);
                        return Ok(PdfImage::Jpeg {
                            data,
                            width: width as u32,
                            height: height as u32,
                            cmyk,
                        });
                    };
                    (width, height) = (jpeg.width, jpeg.height);
                    Some((jpeg.data, 8))
                }
                b"CCITTFaxDecode" => {
                    let Decoded { data, image_filter } =
                        self.decode_chain_adding(stream, pixels + DATA_MARGIN, spent)?;
                    let params = image_filter.and_then(|(_, params)| params);
                    let decoded =
                        super::ccitt::decode(self, &data, params.as_ref(), width, height)?;
                    // `Columns` and `Rows` can be far larger than the declared size.
                    *spent = spent.saturating_add(decoded.len() as u64);
                    Some((decoded, 1))
                }
                other => {
                    return Err(FormatError::Unsupported(format!(
                        // Not UI text: an error of the reader of the file format, for developers.
                        "PDF image filter {}",
                        String::from_utf8_lossy(other)
                    )));
                }
            },
        };
        let pixels = width as u64 * height as u64;
        let space = if matches!(filtered, Some((_, 1))) && space.components() != 1 {
            ColorSpace::Gray
        } else {
            space
        };
        let bits = match &filtered {
            Some((_, bits)) => *bits,
            None if stencil => 1,
            None => int(b"BitsPerComponent", b"BPC").unwrap_or(8).clamp(1, 16) as usize,
        };
        if !space.is_valid() {
            return Err(FormatError::Unsupported(
                // Not UI text: an error of the reader of the file format, for developers.
                "an unknown image colour space, or one with more than 32 components".into(),
            ));
        }
        let components = space.components();
        if pixels * (components as u64) > MAX_SAMPLES {
            return Err(FormatError::Unsupported(
                // Not UI text: an error of the reader of the file format, for developers.
                "an image with more samples than the limit".into(),
            ));
        }
        let declared = (width as u64 * components as u64 * bits as u64).div_ceil(8) * height as u64;
        let data = match filtered {
            Some((rows, _)) => rows,
            None => self.pixel_data(stream, declared, DATA_MARGIN, spent)?,
        };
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
        let range = decode_range(self, dict, 0).filter(|_| raw);
        let mask = allow_mask
            .then(|| self.mask(dict, (width, height)))
            .flatten();
        if raw && !stencil && mask.is_none() && matches!(bits, 1 | 2 | 4 | 8) {
            let mut palette = Vec::with_capacity(3 << bits);
            for v in 0..1usize << bits {
                space.write(&[palette_index(range, v as u8, bits)], &mut palette);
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
        // An image at the pixel limit must not hold its data, its samples, and its pixels at one
        // time.
        drop(data);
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
        if let Some(Mask::ColorKey(key)) = &mask {
            alpha = self
                .color_key_alpha(key, &samples.data, components, bits, raw)
                .map(|data| Alpha {
                    width,
                    height,
                    data,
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
                    space.write(&[palette_index(range, v, bits)], &mut table);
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
        if alpha.is_none() {
            alpha = mask.and_then(|mask| self.mask_alpha(&mask, spent));
        }
        if alpha.is_none() && kept_jpeg {
            return self.decode_image(dict, stream, false, spent);
        }
        if let Some(alpha) = alpha {
            let alpha = alpha.scaled(width, height);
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

    /// LZW makes data without repeats up to 1.5 times larger, and an ASCII85 filter before it gives
    /// that data too.
    fn pixel_data(
        &self,
        stream: &Stream,
        declared: u64,
        margin: u64,
        spent: &mut u64,
    ) -> Result<Vec<u8>, FormatError> {
        let decoded = self.decode_chain_adding(stream, 3 * declared + margin, spent)?;
        Ok(decoded.data)
    }

    fn mask<'d>(&'d self, image: &'d Dict, size: (usize, usize)) -> Option<Mask<'d>> {
        let fits = |mask: &Stream| {
            self.declared_size(&mask.dict)
                .is_some_and(|(width, height)| {
                    (width, height) == size
                        || (width as u64).saturating_mul(height as u64) <= MAX_SCALED_MASK_PIXELS
                })
        };
        if let Some(Object::Stream(mask)) = self.get(image, b"SMask") {
            return fits(mask).then_some(Mask::Soft(mask));
        }
        match self.get(image, b"Mask")? {
            Object::Stream(mask) => {
                let stencil = matches!(
                    key(self, &mask.dict, b"ImageMask", b"IM"),
                    Some(Object::Bool(true))
                );
                (stencil && fits(mask)).then_some(Mask::Stencil(mask))
            }
            Object::Array(key) => Some(Mask::ColorKey(key)),
            _ => None,
        }
    }

    fn mask_alpha(&self, mask: &Mask<'_>, spent: &mut u64) -> Option<Alpha> {
        let (mask, soft) = match mask {
            Mask::Soft(mask) => (mask, true),
            Mask::Stencil(mask) => (mask, false),
            Mask::ColorKey(_) => return None,
        };
        let image = self.decode_image(&mask.dict, mask, false, spent).ok()?;
        let (PdfImage::Jpeg { width, height, .. }
        | PdfImage::Pixels { width, height, .. }
        | PdfImage::Indexed { width, height, .. }) = image;
        let pixels = u64::from(width) * u64::from(height);
        *spent = spent.saturating_add(pixels);
        let (width, height) = (width as usize, height as usize);
        match image {
            PdfImage::Pixels { channels, data, .. } => match (soft, channels) {
                (true, 1) => Some(data),
                (false, 2) => Some(data.chunks_exact(2).map(|pixel| pixel[1]).collect()),
                _ => None,
            }
            .map(|data| Alpha {
                width,
                height,
                data,
            }),
            PdfImage::Jpeg { data, .. } if soft => jpeg_samples(&data, pixels)
                .filter(|jpeg| jpeg.components == 1 && !jpeg.data.is_empty())
                .filter(|jpeg| jpeg.data.len() == jpeg.width * jpeg.height)
                .map(|jpeg| Alpha {
                    width: jpeg.width,
                    height: jpeg.height,
                    data: jpeg.data,
                }),
            _ => None,
        }
    }

    /// `samples` are from before the `Decode` array, as the ranges of `key` are.
    fn color_key_alpha(
        &self,
        key: &[Object],
        samples: &[u8],
        components: usize,
        bits: usize,
        raw: bool,
    ) -> Option<Vec<u8>> {
        let sample = |i: usize| {
            let value = self.resolve(key.get(i)?).as_int()?;
            Some(match bits {
                1 | 2 | 4 if !raw => value.saturating_mul(255) / ((1 << bits) - 1),
                16 => value >> 8,
                _ => value,
            })
        };
        let ranges: Vec<_> = (0..components)
            .map(|c| Some(sample(2 * c)?..=sample(2 * c + 1)?))
            .collect::<Option<_>>()?;
        let hidden = |pixel: &[u8]| {
            pixel
                .iter()
                .zip(&ranges)
                .all(|(&v, range)| range.contains(&i64::from(v)))
        };
        Some(
            samples
                .chunks_exact(components)
                .map(|pixel| if hidden(pixel) { 0 } else { 255 })
                .collect(),
        )
    }

    pub(super) fn lost_mask(&self, dict: &Dict, image: &PdfImage) -> bool {
        let opaque = match image {
            PdfImage::Pixels { channels, .. } => channels % 2 == 1,
            PdfImage::Jpeg { .. } | PdfImage::Indexed { .. } => true,
        };
        opaque
            && (matches!(self.get(dict, b"SMask"), Some(Object::Stream(_)))
                || matches!(
                    self.get(dict, b"Mask"),
                    Some(Object::Stream(_) | Object::Array(_))
                ))
    }

    fn declared_size(&self, dict: &Dict) -> Option<(usize, usize)> {
        let side = |long: &[u8], short: &[u8]| {
            key(self, dict, long, short)
                .and_then(Object::as_int)
                .filter(|v| *v > 0)
                .and_then(|v| usize::try_from(v).ok())
        };
        Some((side(b"Width", b"W")?, side(b"Height", b"H")?))
    }

    pub(super) fn declared_pixels(&self, dict: &Dict) -> u64 {
        let Some((width, height)) = self.declared_size(dict) else {
            return 0;
        };
        let pixels = |(width, height): (usize, usize)| {
            (width as u64).saturating_mul(height as u64).min(MAX_PIXELS)
        };
        let size = (width, height);
        let mask = match self.mask(dict, size) {
            Some(Mask::Soft(mask) | Mask::Stencil(mask)) => self.declared_size(&mask.dict),
            Some(Mask::ColorKey(_)) => Some(size),
            None => None,
        };
        pixels(size) + mask.map_or(0, pixels)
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

#[cfg(test)]
#[path = "image_mask_of_another_size_tests.rs"]
mod image_mask_of_another_size_tests;
