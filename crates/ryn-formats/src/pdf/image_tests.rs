use super::*;

fn decode(source: &str) -> Result<PdfImage, FormatError> {
    decode_file(source.as_bytes())
}

fn decode_file(source: &[u8]) -> Result<PdfImage, FormatError> {
    let doc = Document::load(source).unwrap();
    let Object::Stream(stream) = doc.resolve(&Object::Ref(1, 0)).clone() else {
        panic!("a stream");
    };
    doc.image(&stream, &mut 0)
}

#[test]
fn passes_jpeg_data_through() {
    let image = decode(
        "%PDF-1.4\n1 0 obj << /Subtype /Image /Width 2 /Height 3 /ColorSpace /DeviceRGB \
             /BitsPerComponent 8 /Filter /DCTDecode /Length 4 >>\nstream\n\u{ff}\u{d8}xy\nendstream endobj",
    )
    .unwrap();
    let PdfImage::Jpeg {
        data,
        width,
        height,
        cmyk,
    } = image
    else {
        panic!("a JPEG");
    };
    assert_eq!(data, "\u{ff}\u{d8}xy".as_bytes());
    assert_eq!((width, height, cmyk), (2, 3, false));
}

#[test]
fn the_decode_array_of_a_gray_image_inverts_it() {
    let image = decode(
        "%PDF-1.4\n1 0 obj << /Subtype /Image /Width 4 /Height 1 /BitsPerComponent 1 \
             /ColorSpace /DeviceGray /Decode [1 0] /Length 1 >>\nstream\n\u{50}\nendstream endobj",
    )
    .unwrap();
    assert_eq!(
        image,
        PdfImage::Pixels {
            width: 4,
            height: 1,
            channels: 1,
            data: vec![255, 0, 255, 0]
        }
    );
}

#[test]
fn keeps_an_indexed_image_packed() {
    let image = decode(
        "%PDF-1.4\n1 0 obj << /Subtype /Image /Width 3 /Height 2 /BitsPerComponent 2 \
             /ColorSpace [/Indexed /DeviceRGB 2 <FF000000FF000000FF>] /Length 2 >>\nstream\n\u{18}\u{24}\nendstream endobj",
    )
    .unwrap();
    let PdfImage::Indexed {
        width: 3,
        height: 2,
        bits: 2,
        channels: 3,
        palette,
        data,
    } = &image
    else {
        panic!("an indexed image: {image:?}");
    };
    assert_eq!(data, &[0x18, 0x24]);
    assert_eq!(palette, &[255, 0, 0, 0, 255, 0, 0, 0, 255, 0, 0, 0]);
    assert_eq!(
        image.into_pixels(),
        PdfImage::Pixels {
            width: 3,
            height: 2,
            channels: 3,
            data: vec![
                255, 0, 0, 0, 255, 0, 0, 0, 255, 255, 0, 0, 0, 0, 255, 0, 255, 0
            ],
        }
    );
}

#[test]
fn refuses_a_large_image_with_far_too_little_data() {
    let image = decode(
        "%PDF-1.4\n1 0 obj << /Subtype /Image /Width 1024 /Height 1024 \
             /ColorSpace /DeviceGray /BitsPerComponent 8 /Length 1 >>\nstream\n\u{0}\nendstream endobj",
    );
    assert!(image.is_err(), "{image:?}");
    let image = decode(
        "%PDF-1.4\n1 0 obj << /Subtype /Image /Width 8192 /Height 8192 /ImageMask true \
             /Length 1 >>\nstream\n\u{0}\nendstream endobj",
    );
    assert!(image.is_err(), "{image:?}");
    let image = decode(
        "%PDF-1.4\n1 0 obj << /Subtype /Image /Width 1024 /Height 1024 /BitsPerComponent 8 \
             /ColorSpace [/Indexed /DeviceRGB 1 <FF000000FF00>] /Length 1 >>\nstream\n\u{0}\nendstream endobj",
    );
    assert!(image.is_err(), "{image:?}");
}

#[test]
fn pads_a_small_short_image() {
    let image = decode(
        "%PDF-1.4\n1 0 obj << /Subtype /Image /Width 2 /Height 2 \
             /ColorSpace /DeviceGray /BitsPerComponent 8 /Length 1 >>\nstream\n\u{7f}\nendstream endobj",
    )
    .unwrap();
    assert_eq!(
        image,
        PdfImage::Pixels {
            width: 2,
            height: 2,
            channels: 1,
            data: vec![127, 0, 0, 0],
        }
    );
}

#[test]
fn writes_indexed_colors() {
    let space = ColorSpace::Indexed(Box::new(ColorSpace::Rgb), vec![255, 0, 0, 0, 0, 255], 3);
    let mut out = Vec::new();
    space.write(&[1], &mut out);
    space.write(&[0], &mut out);
    assert_eq!(out, [0, 0, 255, 255, 0, 0]);
    let mut out = Vec::new();
    ColorSpace::Cmyk.write(&[0, 255, 255, 0], &mut out);
    assert_eq!(out, [255, 0, 0]);
}

pub(super) fn lzw_of_noise(data: &[u8], early_change: bool) -> Vec<u8> {
    let (mut out, mut buffer, mut count) = (Vec::new(), 0u32, 0);
    let mut table = 258;
    for (i, &byte) in data.iter().enumerate() {
        let width = match table + usize::from(early_change) {
            2048.. => 12,
            1024.. => 11,
            512.. => 10,
            _ => 9,
        };
        buffer = buffer << width | u32::from(byte);
        count += width;
        while count >= 8 {
            count -= 8;
            out.push((buffer >> count) as u8);
        }
        if i > 0 && table < 4096 {
            table += 1;
        }
    }
    if count > 0 {
        out.push((buffer << (8 - count)) as u8);
    }
    out
}

fn ascii85(data: &[u8]) -> Vec<u8> {
    let mut out = Vec::new();
    for group in data.chunks(4) {
        let mut bytes = [0; 4];
        bytes[..group.len()].copy_from_slice(group);
        let value = u32::from_be_bytes(bytes);
        let digits = [52_200_625, 614_125, 7_225, 85, 1].map(|place| (value / place % 85) as u8);
        out.extend(digits[..group.len() + 1].iter().map(|digit| digit + b'!'));
    }
    out.extend_from_slice(b"~>");
    out
}

fn noise(len: usize) -> Vec<u8> {
    let mut state = 7u32;
    std::iter::repeat_with(|| {
        state = state.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
        (state >> 24) as u8
    })
    .take(len)
    .collect()
}

#[test]
fn a_photo_whose_lzw_data_is_larger_than_its_pixels_decodes() {
    const WIDTH: usize = 101;
    let pixels = noise(WIDTH * WIDTH);
    for early_change in [true, false] {
        let data = ascii85(&lzw_of_noise(&pixels, early_change));
        let mut file = format!(
            "%PDF-1.4\n1 0 obj << /Subtype /Image /Width {WIDTH} /Height {WIDTH} \
             /BitsPerComponent 8 /ColorSpace /DeviceGray \
             /Filter [/ASCII85Decode /LZWDecode] \
             /DecodeParms [null << /EarlyChange {} >>] /Length {} >>\nstream\n",
            u8::from(early_change),
            data.len()
        )
        .into_bytes();
        file.extend_from_slice(&data);
        file.extend_from_slice(b"\nendstream endobj\n");
        let doc = Document::load(&file).unwrap();
        let Object::Stream(stream) = doc.object(1) else {
            panic!("object 1 must load as a stream");
        };
        let within_the_limit_of_a_large_photo = doc
            .pixel_data(stream, pixels.len() as u64, 0, &mut 0)
            .unwrap();
        assert!(
            within_the_limit_of_a_large_photo == pixels,
            "/EarlyChange {early_change}: the data differs"
        );
        let Ok(PdfImage::Pixels { data, .. }) = doc.image(stream, &mut 0) else {
            panic!("/EarlyChange {early_change}: the image must decode");
        };
        assert!(
            data == pixels,
            "/EarlyChange {early_change}: the pixels differ"
        );
    }
}

#[test]
fn the_rows_that_a_fax_image_does_not_declare_are_not_black() {
    let row = [255, 255, 0, 0, 0, 255, 255, 255];
    for (rows, second) in [(0, row), (1, [255; 8])] {
        let image = decode(&format!(
            "%PDF-1.4\n1 0 obj << /Subtype /Image /Width 8 /Height 2 /BitsPerComponent 1 \
             /ColorSpace /DeviceGray /Filter /CCITTFaxDecode \
             /DecodeParms << /K -1 /Columns 8 /Rows {rows} >> /Length 2 >>\nstream\n/x\nendstream endobj",
        ))
        .unwrap();
        assert_eq!(
            image,
            PdfImage::Pixels {
                width: 8,
                height: 2,
                channels: 1,
                data: [row, second].concat(),
            },
            "Rows {rows}"
        );
    }
}

#[test]
fn full_ink_of_a_separation_over_gray_is_black() {
    let pixels = |space: &str| {
        let source = format!(
            "%PDF-1.4\n1 0 obj << /Subtype /Image /Width 2 /Height 1 /BitsPerComponent 1 \
             /ColorSpace {space} /Length 1 >>\nstream\n\u{40}\nendstream endobj"
        );
        match decode(&source).unwrap().into_pixels() {
            PdfImage::Pixels { data, .. } => data,
            other => panic!("pixels: {other:?}"),
        }
    };
    assert_eq!(pixels("[/Separation /Black /DeviceGray 0]"), [255, 0]);
    assert_eq!(pixels("[/Separation /Black [/CalGray << >>] 0]"), [255, 0]);
    assert_eq!(
        pixels("[/Indexed [/Separation /Black /DeviceGray 0] 1 <00FF>]"),
        [255, 0]
    );
    assert_eq!(
        pixels("[/Indexed [/DeviceN [/Cyan /Magenta /Yellow] /DeviceRGB 0] 1 <000000FF0000>]"),
        [255, 255, 255, 0, 255, 255]
    );
}

#[test]
fn paper_of_a_separation_over_lab_is_white() {
    let image = decode(
        "%PDF-1.4\n1 0 obj << /Subtype /Image /Width 2 /Height 1 /BitsPerComponent 1 \
             /ColorSpace [/Separation /Spot [/Lab << /WhitePoint [0.95 1 1.09] >>] 0] \
             /Length 1 >>\nstream\n\u{40}\nendstream endobj",
    )
    .unwrap();
    let PdfImage::Pixels { data, .. } = image else {
        panic!("pixels: {image:?}");
    };
    let (paper, ink) = data.split_at(3);
    assert!(paper.iter().all(|v| *v >= 250), "the paper: {paper:?}");
    assert!(ink.iter().all(|v| *v <= 5), "the ink: {ink:?}");
}

pub(super) fn jpeg_of_full_samples(count: u8) -> Vec<u8> {
    let mut out = vec![0xFF, 0xD8, 0xFF, 0xDB, 0, 0x43, 0];
    out.extend_from_slice(&[1; 64]);
    out.extend_from_slice(&[0xFF, 0xC0, 0, 8 + 3 * count, 8, 0, 8, 0, 8, count]);
    for id in 1..=count {
        out.extend_from_slice(&[id, 0x11, 0]);
    }
    for (class, symbol) in [(0x00, 10), (0x10, 0)] {
        out.extend_from_slice(&[0xFF, 0xC4, 0, 0x14, class, 1]);
        out.extend_from_slice(&[0; 15]);
        out.push(symbol);
    }
    out.extend_from_slice(&[0xFF, 0xDA, 0, 6 + 2 * count, count]);
    for id in 1..=count {
        out.extend_from_slice(&[id, 0]);
    }
    out.extend_from_slice(&[0, 63, 0]);
    let blocks = [0x7F, 0x07, 0xF0].repeat(usize::from(count.div_ceil(2)));
    out.extend_from_slice(&blocks);
    out.extend_from_slice(&[0xFF, 0xD9]);
    out
}

fn jpeg_image(entries: &str, jpeg: &[u8]) -> PdfImage {
    let mut file = format!(
        "%PDF-1.4\n1 0 obj << /Subtype /Image /Width 8 /Height 8 /BitsPerComponent 8 {entries} \
         /Filter /DCTDecode /Length {} >>\nstream\n",
        jpeg.len()
    )
    .into_bytes();
    file.extend_from_slice(jpeg);
    file.extend_from_slice(b"\nendstream endobj\n");
    decode_file(&file).unwrap()
}

fn shown(image: PdfImage) -> u8 {
    match image.into_pixels() {
        PdfImage::Jpeg { data, .. } => {
            let picture = crate::raster::decode(&data, 1 << 20).unwrap();
            picture.to_luma8().get_pixel(0, 0).0[0]
        }
        PdfImage::Pixels { data, .. } => data[0],
        PdfImage::Indexed { .. } => panic!("a packed image"),
    }
}

#[test]
fn a_jpeg_shows_the_colours_of_the_pdf() {
    let gray = jpeg_of_full_samples(1);
    let white = jpeg_image("/ColorSpace /DeviceGray", &gray);
    assert!(matches!(&white, PdfImage::Jpeg { data, .. } if *data == gray));
    assert_eq!(shown(white), 255);
    for entries in [
        "/ColorSpace /DeviceGray /Decode [1 0]",
        "/ColorSpace [/Separation /Black /DeviceCMYK 0]",
        "/ColorSpace [/Separation /Black /DeviceGray 0]",
        "/ColorSpace [/Indexed /DeviceGray 255 <00>]",
    ] {
        assert_eq!(shown(jpeg_image(entries, &gray)), 0, "{entries}");
    }
    let light = jpeg_image(
        "/ColorSpace [/Separation /Black /DeviceGray 0] /Decode [1 0]",
        &gray,
    );
    assert_eq!(shown(light), 255);
}

#[test]
fn a_cmyk_jpeg_shows_full_ink_as_black() {
    let cmyk = jpeg_of_full_samples(4);
    let ink = jpeg_image("/ColorSpace /DeviceCMYK", &cmyk);
    assert_eq!(shown(ink), 0);
    let paper = jpeg_image("/ColorSpace /DeviceCMYK /Decode [1 0 1 0 1 0 1 0]", &cmyk);
    assert!(matches!(&paper, PdfImage::Jpeg { data, .. } if *data == cmyk));
    assert_eq!(shown(paper), 255);
}

fn masked_jpeg(entries: &str, jpeg: &[u8], mask: &str) -> (PdfImage, u64) {
    let hex: String = jpeg.iter().map(|b| format!("{b:02X}")).collect();
    let source = format!(
        "%PDF-1.4\n1 0 obj << /Subtype /Image /Width 8 /Height 8 /BitsPerComponent 8 {entries} \
         /Filter [/ASCIIHexDecode /DCTDecode] /Length {} >>\nstream\n{hex}\nendstream endobj\n\
         2 0 obj << /Subtype /Image /Height 8 {mask} /Length 8 >>\nstream\n\
         \u{f}\u{f}\u{f}\u{f}\u{f}\u{f}\u{f}\u{f}\nendstream endobj",
        hex.len()
    );
    let doc = Document::load(source.as_bytes()).unwrap();
    let Object::Stream(stream) = doc.object(1) else {
        panic!("a stream");
    };
    let mut spent = 0;
    (doc.image(stream, &mut spent).unwrap(), spent)
}

#[test]
fn the_mask_of_a_jpeg_hides_its_pixels() {
    let soft = "/Width 8 /BitsPerComponent 1 /ColorSpace /DeviceGray";
    let stencil = "/Width 8 /ImageMask true";
    let gray = "/ColorSpace /DeviceGray";
    let ink = "/ColorSpace /DeviceCMYK /Decode [1 0 1 0 1 0 1 0]";
    let pixels = |channels: u8, row: &[u8]| PdfImage::Pixels {
        width: 8,
        height: 8,
        channels,
        data: row.repeat(8),
    };
    let half = |colour: &[u8], left: u8| {
        let pixel = |alpha: u8| [colour, &[alpha]].concat();
        [pixel(left).repeat(4), pixel(255 - left).repeat(4)].concat()
    };
    let (one, four) = (jpeg_of_full_samples(1), jpeg_of_full_samples(4));
    assert_eq!(
        masked_jpeg(&format!("{gray} /SMask 2 0 R"), &one, soft).0,
        pixels(2, &half(&[255], 0))
    );
    assert_eq!(
        masked_jpeg(&format!("{gray} /Mask 2 0 R"), &one, stencil).0,
        pixels(2, &half(&[255], 255))
    );
    assert_eq!(
        masked_jpeg(&format!("{ink} /SMask 2 0 R"), &four, soft).0,
        pixels(4, &half(&[255; 3], 0))
    );
    assert_eq!(
        masked_jpeg(&format!("{gray} /Mask [250 255]"), &one, soft).0,
        pixels(2, &[255, 0].repeat(8))
    );
}

#[test]
fn a_jpeg_with_a_mask_that_does_not_decode_stays_as_it_is() {
    let jpeg = jpeg_of_full_samples(1);
    let gray = "/ColorSpace /DeviceGray /SMask 2 0 R";
    let broken = "/Width 8 /BitsPerComponent 1 /ColorSpace /DeviceGray /Filter /JBIG2Decode";
    let cases = [
        (jpeg.as_slice(), "/Width 100000000 /BitsPerComponent 1"),
        (jpeg.as_slice(), broken),
        (&jpeg[..20], "/Width 8 /BitsPerComponent 1"),
    ];
    for (jpeg, mask) in cases {
        let (image, spent) = masked_jpeg(gray, jpeg, mask);
        assert!(
            matches!(&image, PdfImage::Jpeg { data, .. } if data == jpeg),
            "{mask}: {image:?}"
        );
        if mask == broken {
            let (_, without_mask) = masked_jpeg("/ColorSpace /DeviceGray", jpeg, mask);
            assert_eq!(spent, without_mask);
        }
    }
}

#[test]
fn a_fax_image_shows_the_colours_of_its_space() {
    let row = |entries: &str| {
        let source = format!(
            "%PDF-1.4\n1 0 obj << /Subtype /Image /Width 8 /Height 1 /BitsPerComponent 1 \
             /ColorSpace {entries} /Filter /CCITTFaxDecode \
             /DecodeParms << /K -1 /BlackIs1 true /Columns 8 >> /Length 2 >>\n\
             stream\n\u{2f}\u{40}\nendstream endobj"
        );
        match decode(&source).unwrap().into_pixels() {
            PdfImage::Pixels { channels, data, .. } => (channels, data),
            other => panic!("pixels: {other:?}"),
        }
    };
    let black_on_white = vec![255, 255, 0, 0, 0, 255, 255, 255];
    assert_eq!(
        row("[/Indexed /DeviceGray 1 <FF00>]"),
        (1, black_on_white.clone())
    );
    assert_eq!(
        row("[/Separation /Black /DeviceGray 0]"),
        (1, black_on_white)
    );
    assert_eq!(
        row("[/Indexed /DeviceGray 1 <00FF>] /Decode [1 0]"),
        row("[/Indexed /DeviceGray 1 <FF00>]")
    );
    let (channels, colours) = row("[/Indexed /DeviceRGB 1 <FFFFFFC00000>]");
    assert_eq!(channels, 3);
    assert_eq!(colours[3..9], [255, 255, 255, 192, 0, 0]);
}

#[test]
fn the_decode_array_of_an_indexed_image_picks_its_colours() {
    for mask in ["", "/SMask 2 0 R"] {
        let source = format!(
            "%PDF-1.4\n1 0 obj << /Subtype /Image /Width 2 /Height 1 /BitsPerComponent 1 \
             /ColorSpace [/Indexed /DeviceGray 1 <00FF>] /Decode [1 0] {mask} /Length 1 >>\n\
             stream\n\u{40}\nendstream endobj\n\
             2 0 obj << /Subtype /Image /Width 2 /Height 1 /BitsPerComponent 1 \
             /ColorSpace /DeviceGray /Length 1 >>\nstream\n\u{40}\nendstream endobj"
        );
        let PdfImage::Pixels { data, .. } = decode(&source).unwrap().into_pixels() else {
            panic!("pixels");
        };
        let expected: &[u8] = if mask.is_empty() {
            &[255, 0]
        } else {
            &[255, 0, 0, 255]
        };
        assert_eq!(data, expected, "{mask}");
    }
}

#[test]
fn a_soft_mask_that_is_a_jpeg_becomes_alpha() {
    let jpeg = jpeg_of_full_samples(1);
    let mut file = format!(
        "%PDF-1.4\n1 0 obj << /Subtype /Image /Width 8 /Height 8 /BitsPerComponent 1 \
         /ColorSpace /DeviceGray /SMask 2 0 R /Length 8 >>\nstream\n{}\nendstream endobj\n\
         2 0 obj << /Subtype /Image /Width 8 /Height 8 /BitsPerComponent 8 \
         /ColorSpace /DeviceGray /Filter /DCTDecode /Length {} >>\nstream\n",
        "\0".repeat(8),
        jpeg.len()
    )
    .into_bytes();
    file.extend_from_slice(&jpeg);
    file.extend_from_slice(b"\nendstream endobj\n");
    assert_eq!(
        decode_file(&file).unwrap(),
        PdfImage::Pixels {
            width: 8,
            height: 8,
            channels: 2,
            data: [0, 255].repeat(64),
        }
    );
}
