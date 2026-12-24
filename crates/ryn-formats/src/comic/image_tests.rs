use super::*;

pub(crate) fn jpeg_header(width: u16, height: u16, sof: u8, app_len: usize) -> Vec<u8> {
    let mut b = vec![0xFF, 0xD8];
    if app_len > 0 {
        b.extend([0xFF, 0xE1]);
        b.extend(((app_len + 2) as u16).to_be_bytes());
        b.extend(std::iter::repeat_n(0xAB, app_len));
    }
    b.extend([0xFF, 0xDB, 0x00, 0x04, 0x00, 0x01]);
    b.extend([0xFF, sof, 0x00, 0x11, 0x08]);
    b.extend(height.to_be_bytes());
    b.extend(width.to_be_bytes());
    b.extend([0x03, 0x01, 0x22, 0x00, 0x02, 0x11, 0x01, 0x03, 0x11, 0x01]);
    b.extend([0xFF, 0xDA, 0x00, 0x02]);
    b
}

#[test]
fn a_jpeg_gives_its_size_from_the_frame_header() {
    assert_eq!(
        image_size(&jpeg_header(1000, 1500, 0xC0, 0)),
        Some((1000, 1500))
    );
    assert_eq!(
        image_size(&jpeg_header(640, 480, 0xC2, 300)),
        Some((640, 480))
    );
    let mut b = jpeg_header(20, 10, 0xC1, 0);
    b.insert(2, 0xFF);
    assert_eq!(image_size(&b), Some((20, 10)));
}

#[test]
fn a_jpeg_without_a_frame_header_gives_no_size() {
    assert_eq!(image_size(&[0xFF, 0xD8, 0xFF, 0xDA, 0x00, 0x02]), None);
    let b = jpeg_header(10, 10, 0xC0, 0);
    assert_eq!(image_size(&b[..12]), None);
    assert_eq!(image_size(&jpeg_header(0, 10, 0xC0, 0)), None);
    assert_eq!(
        image_size(&[0xFF, 0xD8, 0xFF, 0xE0, 0x00, 0x01, 0, 0]),
        None
    );
    assert_eq!(image_size(&[0xFF, 0xD8, 0x12, 0x34, 0, 0, 0, 0]), None);
}

#[test]
fn a_jpeg_with_stray_bytes_between_its_segments_gives_its_size() {
    let mut whole = Vec::new();
    ::image::DynamicImage::new_rgb8(40, 30)
        .write_to(
            &mut std::io::Cursor::new(&mut whole),
            ::image::ImageFormat::Jpeg,
        )
        .unwrap();
    let app0 = 2 + 2 + usize::from(be_u16(&whole, 4).unwrap());
    let long = vec![0x12; 100_000];
    for stray in [&[0x00][..], &[0xFF, 0x00], &[0x12, 0x34, 0x00], &long] {
        let mut bytes = whole.clone();
        bytes.splice(app0..app0, stray.iter().copied());
        let head = &stray[..stray.len().min(4)];
        let decoded = ::image::load_from_memory(&bytes).unwrap();
        assert_eq!((decoded.width(), decoded.height()), (40, 30), "{head:?}");
        assert_eq!(image_size(&bytes), Some((40, 30)), "{head:?}");
        let read = read_size(&mut bytes.as_slice()).unwrap();
        assert_eq!(read, Some((40, 30)), "{head:?}");
    }
}

#[test]
fn a_png_gif_and_webp_give_their_size() {
    let mut png = b"\x89PNG\r\n\x1a\n\x00\x00\x00\x0dIHDR".to_vec();
    png.extend(800u32.to_be_bytes());
    png.extend(1200u32.to_be_bytes());
    png.extend([8, 6, 0, 0, 0]);
    assert_eq!(image_size(&png), Some((800, 1200)));
    assert_eq!(image_size(&png[..20]), None);

    let mut gif = b"GIF89a".to_vec();
    gif.extend(300u16.to_le_bytes());
    gif.extend(200u16.to_le_bytes());
    gif.extend([0, 0, 0]);
    assert_eq!(image_size(&gif), Some((300, 200)));
    let mut gif87 = gif.clone();
    gif87[4] = b'7';
    assert_eq!(image_size(&gif87), Some((300, 200)));

    let riff = |chunk: &[u8; 4], body: &[u8]| {
        let mut b = b"RIFF\x00\x00\x00\x00WEBP".to_vec();
        b.extend(chunk);
        b.extend(((body.len()) as u32).to_le_bytes());
        b.extend(body);
        b.resize(b.len().max(30), 0);
        b
    };
    let mut vp8 = vec![0x10, 0x02, 0x00, 0x9D, 0x01, 0x2A];
    vp8.extend(1000u16.to_le_bytes());
    vp8.extend((1500u16 | 0x4000).to_le_bytes());
    assert_eq!(image_size(&riff(b"VP8 ", &vp8)), Some((1000, 1500)));
    let bits: u32 = (2000 - 1) | ((1500 - 1) << 14);
    let mut vp8l = vec![0x2F];
    vp8l.extend(bits.to_le_bytes());
    assert_eq!(image_size(&riff(b"VP8L", &vp8l)), Some((2000, 1500)));
    let mut vp8x = vec![0x10, 0, 0, 0];
    vp8x.extend(&(4999u32).to_le_bytes()[..3]);
    vp8x.extend(&(2u32).to_le_bytes()[..3]);
    assert_eq!(image_size(&riff(b"VP8X", &vp8x)), Some((5000, 3)));
    assert_eq!(image_size(&riff(b"ALPH", &vp8x)), None);
}

#[test]
fn other_bytes_give_no_size() {
    assert_eq!(image_size(b""), None);
    assert_eq!(image_size(b"hello, world"), None);
    assert_eq!(image_size(b"RIFF\x00\x00\x00\x00WAVEfmt "), None);
}

#[test]
fn a_reader_skips_large_segments() {
    let b = jpeg_header(10, 20, 0xC0, 60_000);
    let mut padded = b.clone();
    padded.extend(vec![0u8; 1_000_000]);
    assert_eq!(read_size(&mut padded.as_slice()).unwrap(), Some((10, 20)));
    let mut big = vec![0xFF, 0xD8];
    for _ in 0..5 {
        big.extend([0xFF, 0xE2, 0xFF, 0xFF]);
        big.extend(vec![0u8; 0xFFFD]);
    }
    big.extend(jpeg_header(10, 20, 0xC0, 0)[2..].to_vec());
    assert_eq!(read_size(&mut big.as_slice()).unwrap(), Some((10, 20)));
    assert_eq!(read_size(&mut &big[..200_000]).unwrap(), None);
    assert_eq!(read_size(&mut &b[..b.len() - 15]).unwrap(), None);
    assert_eq!(read_size(&mut &b""[..]).unwrap(), None);
}

#[test]
fn a_jpeg_header_without_an_end_gives_no_size() {
    let mut endless = (&[0xFF, 0xD8][..]).chain(std::io::repeat(0xFF));
    assert_eq!(read_size(&mut endless).unwrap(), None);
}

pub(crate) fn bmp_header(width: i32, height: i32, dib: u32) -> Vec<u8> {
    let mut b = b"BM".to_vec();
    b.extend(0u32.to_le_bytes());
    b.extend(0u32.to_le_bytes());
    b.extend((14 + dib).to_le_bytes());
    b.extend(dib.to_le_bytes());
    if dib == 12 {
        b.extend((width as u16).to_le_bytes());
        b.extend((height as u16).to_le_bytes());
    } else {
        b.extend(width.to_le_bytes());
        b.extend(height.to_le_bytes());
    }
    b.resize(14 + dib as usize, 0);
    b
}

#[test]
fn a_bmp_gives_its_size_from_its_info_header() {
    for dib in [40, 52, 56, 64, 108, 124] {
        assert_eq!(
            image_size(&bmp_header(600, 900, dib)),
            Some((600, 900)),
            "{dib}"
        );
    }
    assert_eq!(image_size(&bmp_header(600, -900, 40)), Some((600, 900)));
    assert_eq!(image_size(&bmp_header(320, 240, 12)), Some((320, 240)));
    assert_eq!(image_size(&bmp_header(-5, 10, 40)), None);
    assert_eq!(image_size(&bmp_header(0, 10, 40)), None);
    assert_eq!(image_size(&bmp_header(5, 10, 7)), None);
    assert_eq!(image_size(&bmp_header(5, 10, 40)[..20]), None);
}

pub(crate) fn tiff_header(big: bool, ifd: u32, entries: &[(u16, u16, u32)]) -> Vec<u8> {
    let u16b = |v: u16| {
        if big {
            v.to_be_bytes()
        } else {
            v.to_le_bytes()
        }
    };
    let u32b = |v: u32| {
        if big {
            v.to_be_bytes()
        } else {
            v.to_le_bytes()
        }
    };
    let mut b = if big {
        b"MM\x00*".to_vec()
    } else {
        b"II*\x00".to_vec()
    };
    b.extend(u32b(ifd));
    b.resize(ifd as usize, 0);
    let mut all = vec![(273u16, 4u16, 8u32)];
    all.extend_from_slice(entries);
    b.extend(u16b(all.len() as u16));
    for &(tag, kind, value) in &all {
        b.extend(u16b(tag));
        b.extend(u16b(kind));
        b.extend(u32b(1));
        if kind == 3 {
            b.extend(u16b(value as u16));
            b.extend([0, 0]);
        } else {
            b.extend(u32b(value));
        }
    }
    b.extend(u32b(0));
    b
}

#[test]
fn a_tiff_gives_its_size_from_its_first_ifd() {
    let short = [(256, 3, 1200), (257, 3, 1800)];
    assert_eq!(
        image_size(&tiff_header(false, 8, &short)),
        Some((1200, 1800))
    );
    assert_eq!(
        image_size(&tiff_header(true, 8, &short)),
        Some((1200, 1800))
    );
    let long = [(256, 4, 70_000), (257, 4, 3)];
    assert_eq!(
        image_size(&tiff_header(true, 100, &long)),
        Some((70_000, 3))
    );
    let late = tiff_header(false, 5000, &short);
    assert_eq!(image_size(&late), Some((1200, 1800)));
    assert_eq!(image_size(&late[..5010]), None);
    assert_eq!(image_size(&tiff_header(false, 8, &short[..1])), None);
    assert_eq!(
        image_size(&tiff_header(false, 8, &[(256, 3, 0), (257, 3, 9)])),
        None
    );
    assert_eq!(
        image_size(&tiff_header(false, 8, &[(256, 2, 9), (257, 3, 9)])),
        None
    );
}

#[test]
fn a_bigtiff_gives_its_size_from_its_first_ifd() {
    let mut b = b"II+\x00".to_vec();
    b.extend(8u16.to_le_bytes());
    b.extend(0u16.to_le_bytes());
    b.extend(16u64.to_le_bytes());
    b.extend(2u64.to_le_bytes());
    for (tag, kind, value) in [(256u16, 16u16, 4000u64), (257, 3, 3000)] {
        b.extend(tag.to_le_bytes());
        b.extend(kind.to_le_bytes());
        b.extend(1u64.to_le_bytes());
        b.extend(value.to_le_bytes());
    }
    assert_eq!(image_size(&b), Some((4000, 3000)));
    assert_eq!(image_size(&b[..30]), None);
}

#[test]
fn a_reader_finds_a_tiff_ifd_within_the_limit() {
    let short = [(256, 3, 64), (257, 3, 48)];
    let near = tiff_header(false, 200_000, &short);
    assert_eq!(read_size(&mut &near[..]).unwrap(), Some((64, 48)));
    let far = tiff_header(false, HEAD_LIMIT as u32 + 10, &short);
    assert_eq!(read_size(&mut &far[..]).unwrap(), None);
}
