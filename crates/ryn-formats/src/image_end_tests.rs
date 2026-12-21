//! The end of the image in the bytes of an image file, also when the bytes come in parts.

use super::*;

fn jpeg(width: u16, height: u16) -> Vec<u8> {
    ryn_fixtures::books::cover_jpeg_sized([200, 120, 40], [20, 20, 80], width, height)
}

fn png(width: u32, height: u32) -> Vec<u8> {
    let image = image::RgbImage::from_pixel(width, height, image::Rgb([30, 90, 160]));
    let mut out = std::io::Cursor::new(Vec::new());
    image.write_to(&mut out, image::ImageFormat::Png).unwrap();
    out.into_inner()
}

fn webp(width: u32, height: u32) -> Vec<u8> {
    let image = image::RgbaImage::from_pixel(width, height, image::Rgba([30, 90, 160, 255]));
    let mut out = std::io::Cursor::new(Vec::new());
    image.write_to(&mut out, image::ImageFormat::WebP).unwrap();
    out.into_inner()
}

/// The end of `bytes` when they come in parts of `part` bytes.
fn end_in_parts(bytes: &[u8], part: usize) -> ImageEnd {
    let mut scanner = EndScanner::new();
    for chunk in bytes.chunks(part) {
        if let Some(outcome) = scanner.feed(chunk) {
            return outcome;
        }
    }
    ImageEnd::NoEnd
}

fn with_tail(image: &[u8], tail: &[u8]) -> Vec<u8> {
    let mut bytes = image.to_vec();
    bytes.extend_from_slice(tail);
    bytes
}

#[test]
fn the_end_of_a_jpeg_a_png_and_a_webp_is_found_before_the_bytes_after_it() {
    for image in [jpeg(60, 90), png(60, 90), webp(60, 90)] {
        let end = ImageEnd::End(image.len() as u64);
        assert_eq!(image_end(&image), end);
        let polyglot = with_tail(&image, b"PK\x03\x04POLYGLOT-HIDDEN-ENTRY");
        assert_eq!(image_end(&polyglot), end);
        let padded = with_tail(&image, &[0; 100_000]);
        for part in [1, 2, 3, 7, 64, 4096] {
            assert_eq!(end_in_parts(&padded, part), end, "part {part}");
        }
        assert_eq!(image_end(&image[..image.len() - 1]), ImageEnd::NoEnd);
    }
}

#[test]
fn other_bytes_have_no_end() {
    assert_eq!(image_end(b""), ImageEnd::NoEnd);
    assert_eq!(
        image_end(b"<svg xmlns='http://www.w3.org/2000/svg'/>"),
        ImageEnd::NoEnd
    );
    assert_eq!(image_end(b"GIF89a\x01\x00\x01\x00"), ImageEnd::NoEnd);
    assert_eq!(image_end(b"RIFF\x04\x00\x00\x00WAVE"), ImageEnd::NoEnd);
    // A JPEG header followed by zeros, without a marker after its frame.
    let mut header = vec![0xFF, 0xD8, 0xFF, 0xDB, 0x00, 0x04, 0x00, 0x01];
    header.extend_from_slice(&[0; 64]);
    assert_eq!(image_end(&header), ImageEnd::NoEnd);
}

#[test]
fn stuffed_bytes_and_restart_markers_stay_inside_a_scan() {
    let mut b = vec![0xFF, 0xD8];
    b.extend_from_slice(&[0xFF, 0xDA, 0x00, 0x02]);
    b.extend_from_slice(&[0x12, 0xFF, 0x00, 0x34, 0xFF, 0xD0, 0x56, 0xFF, 0xFF, 0xD9]);
    b.extend_from_slice(b"after");
    let end = ImageEnd::End((b.len() - 5) as u64);
    assert_eq!(image_end(&b), end);
    assert_eq!(end_in_parts(&b, 1), end);
}

/// A progressive grayscale JPEG of 16 x 16 pixels with `scans` AC scans after its DC scan.
fn jpeg_of_scans(scans: usize) -> Vec<u8> {
    let mut b = vec![0xFF, 0xD8];
    b.extend_from_slice(&[0xFF, 0xDB, 0x00, 0x43, 0x00]);
    b.extend_from_slice(&[1u8; 64]);
    // SOF2: 8 bit, 16 x 16, one component, 1x1, table 0.
    b.extend_from_slice(&[
        0xFF, 0xC2, 0x00, 0x0B, 0x08, 0x00, 0x10, 0x00, 0x10, 0x01, 0x01, 0x11, 0x00,
    ]);
    // DHT DC 0 and AC 0: one code of length 1 each.
    for (class, value) in [(0x00, 0x00), (0x10, 0x00)] {
        b.extend_from_slice(&[0xFF, 0xC4, 0x00, 0x14, class]);
        let mut counts = [0u8; 16];
        counts[0] = 1;
        b.extend_from_slice(&counts);
        b.push(value);
    }
    // The DC scan, then the AC scans: each with one byte of data.
    b.extend_from_slice(&[
        0xFF, 0xDA, 0x00, 0x08, 0x01, 0x01, 0x00, 0x00, 0x00, 0x00, 0x00,
    ]);
    for _ in 0..scans {
        b.extend_from_slice(&[
            0xFF, 0xDA, 0x00, 0x08, 0x01, 0x01, 0x00, 0x01, 0x3F, 0x00, 0x00,
        ]);
    }
    b.extend_from_slice(&[0xFF, 0xD9]);
    b
}

#[test]
fn sec_a_jpeg_of_too_many_scans_has_no_end() {
    let few = jpeg_of_scans(3);
    assert_eq!(image_end(&few), ImageEnd::End(few.len() as u64));
    let many = jpeg_of_scans(4_000);
    assert_eq!(image_end(&many), ImageEnd::TooManyScans);
    // A reader of it gives all of its bytes.
    let mut read = Vec::new();
    CutAtImageEnd::new(&many[..])
        .read_to_end(&mut read)
        .unwrap();
    assert_eq!(read, many);
}

/// A reader that gives at most `part` bytes for each read.
struct Parts<'a> {
    bytes: &'a [u8],
    part: usize,
}

impl Read for Parts<'_> {
    fn read(&mut self, buf: &mut [u8]) -> std::io::Result<usize> {
        let n = self.part.min(buf.len()).min(self.bytes.len());
        buf[..n].copy_from_slice(&self.bytes[..n]);
        self.bytes = &self.bytes[n..];
        Ok(n)
    }
}

#[test]
fn sec_a_reader_of_a_padded_image_stops_at_the_end_of_the_image() {
    let image = jpeg(100, 150);
    let padded = with_tail(&image, &[0; 1 << 20]);
    for part in [1, 5, 4096, 1 << 21] {
        let mut source = Parts {
            bytes: &padded,
            part,
        };
        let mut read = Vec::new();
        CutAtImageEnd::new(&mut source)
            .read_to_end(&mut read)
            .unwrap();
        assert_eq!(read, image, "part {part}");
        // The bytes after the image are not read, but for the rest of the last part.
        assert!(
            source.bytes.len() + part >= padded.len() - image.len(),
            "part {part}: {} bytes left",
            source.bytes.len()
        );
    }
    let mut cut = padded.clone();
    cut_at_image_end(&mut cut);
    assert_eq!(cut, image);
}

#[test]
fn a_reader_of_other_bytes_gives_them_all() {
    let svg = b"<svg xmlns='http://www.w3.org/2000/svg'/>".repeat(100);
    let mut read = Vec::new();
    CutAtImageEnd::new(&svg[..]).read_to_end(&mut read).unwrap();
    assert_eq!(read, svg);
    let mut kept = svg.clone();
    cut_at_image_end(&mut kept);
    assert_eq!(kept, svg);
}

/// A source that gives `bytes` in parts of `part` bytes, then fails at its end, as the
/// reader of a ZIP entry whose CRC fails.
struct FailsAtEnd<'a> {
    bytes: &'a [u8],
    part: usize,
}

impl Read for FailsAtEnd<'_> {
    fn read(&mut self, buf: &mut [u8]) -> std::io::Result<usize> {
        if self.bytes.is_empty() {
            return Err(std::io::Error::new(
                std::io::ErrorKind::InvalidData,
                "invalid checksum",
            ));
        }
        let n = self.part.min(buf.len()).min(self.bytes.len());
        buf[..n].copy_from_slice(&self.bytes[..n]);
        self.bytes = &self.bytes[n..];
        Ok(n)
    }
}

#[test]
fn sec_a_checked_reader_reads_the_rest_into_a_sink_and_fails_with_its_source() {
    let image = jpeg(100, 150);
    let padded = with_tail(&image, &[0; 1 << 16]);
    for part in [1, 5, 4096, 1 << 21] {
        // The plain reader stops at the end of the image and never sees the failure.
        let mut read = Vec::new();
        let source = FailsAtEnd {
            bytes: &padded,
            part,
        };
        CutAtImageEnd::new(source).read_to_end(&mut read).unwrap();
        assert_eq!(read, image, "part {part}");
        // The checked reader reads the rest, and the failure at the end is its failure.
        let source = FailsAtEnd {
            bytes: &padded,
            part,
        };
        let mut read = Vec::new();
        assert!(
            CutAtImageEnd::checked(source)
                .read_to_end(&mut read)
                .is_err(),
            "part {part}"
        );
    }
    // A source that ends cleanly reads the image only.
    let mut read = Vec::new();
    CutAtImageEnd::checked(&padded[..])
        .read_to_end(&mut read)
        .unwrap();
    assert_eq!(read, image);
}
