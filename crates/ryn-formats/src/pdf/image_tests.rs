use super::*;

fn decode(source: &str) -> Result<PdfImage, FormatError> {
    let doc = Document::load(source.as_bytes()).unwrap();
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
fn unpacks_indexed_and_gray_images() {
    let image = decode(
        "%PDF-1.4\n1 0 obj << /Subtype /Image /Width 3 /Height 1 /BitsPerComponent 2 \
             /ColorSpace [/Indexed /DeviceRGB 2 <FF000000FF000000FF>] /Length 1 >>\nstream\n\u{0}\nendstream endobj",
    );
    assert!(image.is_ok());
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
    let PdfImage::Pixels { data, .. } = image else {
        panic!("pixels: {image:?}");
    };
    assert_eq!(data.len(), 4);
    assert_eq!(data[0], 127);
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

fn lzw_of_noise(data: &[u8]) -> Vec<u8> {
    let (mut out, mut buffer, mut count) = (Vec::new(), 0u32, 0);
    let mut table = 258;
    for (i, &byte) in data.iter().enumerate() {
        let width = match table + 1 {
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

#[test]
fn a_photo_whose_lzw_data_is_larger_than_its_pixels_decodes() {
    const SIDE: usize = 1600;
    let mut state = 7u32;
    let pixels: Vec<u8> = (0..SIDE * SIDE)
        .map(|_| {
            state = state.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
            (state >> 24) as u8
        })
        .collect();
    let data = ascii85(&lzw_of_noise(&pixels));
    let mut file = format!(
        "%PDF-1.4\n1 0 obj << /Subtype /Image /Width {SIDE} /Height {SIDE} \
         /BitsPerComponent 8 /ColorSpace /DeviceGray \
         /Filter [/ASCII85Decode /LZWDecode] /Length {} >>\nstream\n",
        data.len()
    )
    .into_bytes();
    file.extend_from_slice(&data);
    file.extend_from_slice(b"\nendstream endobj\n");
    let doc = Document::load(&file).unwrap();
    let Object::Stream(stream) = doc.resolve(&Object::Ref(1, 0)) else {
        panic!("object 1 must load as a stream");
    };
    let Ok(PdfImage::Pixels { data, .. }) = doc.image(stream, &mut 0) else {
        panic!("the image must decode");
    };
    assert!(data == pixels, "the pixels differ");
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
