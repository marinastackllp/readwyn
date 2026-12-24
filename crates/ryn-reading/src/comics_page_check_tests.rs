use std::io::Write;

use super::*;

fn png(width: u32, height: u32, depth: u8) -> Vec<u8> {
    let mut png = b"\x89PNG\r\n\x1a\n\0\0\0\rIHDR".to_vec();
    png.extend(width.to_be_bytes());
    png.extend(height.to_be_bytes());
    png.extend([depth, 6, 0, 0, 0, 0, 0, 0, 0]);
    png
}

fn gif(screen: (u16, u16), frame: (u16, u16)) -> Vec<u8> {
    let mut b = b"GIF89a".to_vec();
    b.extend(screen.0.to_le_bytes());
    b.extend(screen.1.to_le_bytes());
    b.extend([0x00, 0x00, 0x00, 0x2C, 0, 0, 0, 0]);
    b.extend(frame.0.to_le_bytes());
    b.extend(frame.1.to_le_bytes());
    b.extend([0x00, 0x02, 0x02, 0x4C, 0x01, 0x00, 0x3B]);
    b
}

fn message(result: ApiResult<()>) -> String {
    result.unwrap_err().message
}

#[test]
fn a_gif_frame_larger_than_its_screen_is_damaged() {
    assert!(check_page(&gif((100, 150), (100, 150))).is_ok());
    let error = message(check_page(&gif((100, 150), (8000, 8000))));
    assert_eq!(error, text!("core-page-damaged"));
}

#[test]
fn a_deep_png_over_the_decoded_bytes_is_too_large() {
    let error = message(check_page(&png(8000, 8000, 16)));
    let side = 8000u32;
    assert_eq!(
        error,
        text!("core-page-too-large", width = side, height = side)
    );
    assert!(check_page(&png(8000, 8000, 8)).is_ok());
}

#[test]
fn an_svg_page_with_heavy_filters_is_too_complex() {
    let svg = b"<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"800\" height=\"1200\">\
        <filter id=\"t\"><feTurbulence baseFrequency=\"0.9\" numOctaves=\"1000000\"/></filter>\
        <rect width=\"800\" height=\"1200\" filter=\"url(#t)\"/></svg>";
    assert_eq!(message(check_page(svg)), text!("core-page-too-complex"));
    let plain = b"<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"800\" height=\"1200\">\
        <rect width=\"800\" height=\"1200\"/></svg>";
    assert!(check_page(plain).is_ok());
}

#[test]
fn bytes_that_are_no_picture_are_damaged() {
    assert_eq!(
        message(check_page(&[0x13, 0x37, 0x00, 0xFF, 0x42])),
        text!("core-page-damaged")
    );
}

#[test]
fn the_pages_folder_keeps_the_newest_page_files() {
    let dir = tempfile::tempdir().unwrap();
    let cbz = dir.path().join("many.cbz");
    {
        let mut zip = zip::ZipWriter::new(std::fs::File::create(&cbz).unwrap());
        let stored = zip::write::SimpleFileOptions::default()
            .compression_method(zip::CompressionMethod::Stored);
        for i in 0..(MAX_PAGE_FILES + 10) {
            zip.start_file(format!("p{i:03}.png"), stored).unwrap();
            zip.write_all(&png(16, 24, 8)).unwrap();
        }
        zip.finish().unwrap();
    }
    let scan = ryn_formats::comic::scan(&cbz, Format::Cbz).unwrap();
    let table = ComicTable::of(&scan);
    let archive = Mutex::new(ZipPages::open(&cbz).unwrap());
    let folder = dir.path().join("pages");
    let mut last = PathBuf::new();
    for index in 0..table.pages.len() as u32 {
        last = extract_page(&table, &archive, &folder, index).unwrap();
    }
    let files = std::fs::read_dir(&folder).unwrap().count();
    assert_eq!(files, MAX_PAGE_FILES);
    assert!(
        last.is_file(),
        "the page that the reader asked for last stays"
    );
    let first = extract_page(&table, &archive, &folder, 0).unwrap();
    assert!(first.is_file());
    assert_eq!(std::fs::read(first).unwrap(), png(16, 24, 8));
}

fn animated_gif(width: u32, height: u32, frames: u8) -> Vec<u8> {
    use image::codecs::gif::GifEncoder;
    use image::{Delay, Frame, Rgba, RgbaImage};
    let mut out = Vec::new();
    {
        let mut encoder = GifEncoder::new(&mut out);
        let frames = (0..frames).map(|k| {
            let buffer = RgbaImage::from_pixel(width, height, Rgba([k, 0, 0, 255]));
            Frame::from_parts(buffer, 0, 0, Delay::from_numer_denom_ms(100, 1))
        });
        encoder.encode_frames(frames).unwrap();
    }
    out
}

#[test]
fn sec_an_animated_page_is_kept_as_the_still_picture_of_its_first_frame() {
    let dir = tempfile::tempdir().unwrap();
    let cbz = dir.path().join("flicker.cbz");
    let still = png(16, 24, 8);
    {
        let mut zip = zip::ZipWriter::new(std::fs::File::create(&cbz).unwrap());
        let stored = zip::write::SimpleFileOptions::default()
            .compression_method(zip::CompressionMethod::Stored);
        zip.start_file("001.gif", stored).unwrap();
        zip.write_all(&animated_gif(40, 60, 25)).unwrap();
        zip.start_file("002.png", stored).unwrap();
        zip.write_all(&still).unwrap();
        zip.finish().unwrap();
    }
    let scan = ryn_formats::comic::scan(&cbz, Format::Cbz).unwrap();
    let table = ComicTable::of(&scan);
    let archive = Mutex::new(ZipPages::open(&cbz).unwrap());
    let folder = dir.path().join("pages");

    let first = extract_page(&table, &archive, &folder, 0).unwrap();
    assert_eq!(first, folder.join("0.png"));
    let bytes = std::fs::read(&first).unwrap();
    assert!(bytes.starts_with(b"\x89PNG"), "a PNG");
    assert!(!ryn_formats::comic::is_animated(&bytes));
    let decoded = image::load_from_memory(&bytes).unwrap();
    assert_eq!((decoded.width(), decoded.height()), (40, 60));
    assert_eq!(extract_page(&table, &archive, &folder, 0).unwrap(), first);

    let second = extract_page(&table, &archive, &folder, 1).unwrap();
    assert_eq!(std::fs::read(second).unwrap(), still);
}

#[test]
fn an_animated_page_counts_the_memory_of_its_first_frame_only() {
    let mut gif = animated_gif(1000, 1000, 1);
    assert_eq!(gif.pop(), Some(0x3B));
    for _ in 0..100 {
        gif.extend([0x2C, 0, 0, 0, 0, 1, 0, 1, 0, 0]);
        gif.extend([0x02, 0x02, 0x4C, 0x01, 0x00]);
    }
    gif.push(0x3B);
    let dir = tempfile::tempdir().unwrap();
    let cbz = dir.path().join("long.cbz");
    {
        let mut zip = zip::ZipWriter::new(std::fs::File::create(&cbz).unwrap());
        zip.start_file("001.gif", zip::write::SimpleFileOptions::default())
            .unwrap();
        zip.write_all(&gif).unwrap();
        zip.finish().unwrap();
    }
    let scan = ryn_formats::comic::scan(&cbz, Format::Cbz).unwrap();
    let table = ComicTable::of(&scan);
    let archive = Mutex::new(ZipPages::open(&cbz).unwrap());

    let page = extract_page(&table, &archive, &dir.path().join("pages"), 0).unwrap();
    let bytes = std::fs::read(page).unwrap();
    assert!(bytes.starts_with(b"\x89PNG"), "a still picture");
    let decoded = image::load_from_memory(&bytes).unwrap();
    assert_eq!((decoded.width(), decoded.height()), (1000, 1000));
}

#[test]
fn sec_an_svg_page_that_names_files_shows_the_placeholder() {
    let svg = b"<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"800\" height=\"1200\">\
        <image href=\"/dev/zero\" width=\"800\" height=\"400\"/>\
        <image href=\"file:///etc/passwd\" y=\"400\" width=\"800\" height=\"400\"/></svg>";
    assert_eq!(message(check_page(svg)), text!("core-page-names-files"));
}

#[test]
fn a_page_over_the_largest_side_of_the_window_is_kept_smaller() {
    let strip = image::GrayImage::from_fn(100, 20_000, |_, y| {
        image::Luma([if y < 10_000 { 40 } else { 200 }])
    });
    let mut tall = std::io::Cursor::new(Vec::new());
    strip.write_to(&mut tall, image::ImageFormat::Png).unwrap();
    let wide = image::RgbImage::from_pixel(20_000, 50, image::Rgb([9, 90, 200]));
    let mut gif = Vec::new();
    image::codecs::gif::GifEncoder::new(&mut gif)
        .encode_frame(image::Frame::new(
            image::DynamicImage::ImageRgb8(wide).into_rgba8(),
        ))
        .unwrap();
    let dir = tempfile::tempdir().unwrap();
    let cbz = dir.path().join("strip.cbz");
    {
        let mut zip = zip::ZipWriter::new(std::fs::File::create(&cbz).unwrap());
        let options = zip::write::SimpleFileOptions::default();
        zip.start_file("001.png", options).unwrap();
        zip.write_all(tall.get_ref()).unwrap();
        zip.start_file("002.gif", options).unwrap();
        zip.write_all(&gif).unwrap();
        zip.finish().unwrap();
    }
    let scan = ryn_formats::comic::scan(&cbz, Format::Cbz).unwrap();
    let table = ComicTable::of(&scan);
    let archive = Mutex::new(ZipPages::open(&cbz).unwrap());
    let folder = dir.path().join("pages");

    let first = extract_page(&table, &archive, &folder, 0).unwrap();
    let shown = image::open(&first).unwrap().into_luma8();
    assert_eq!(shown.dimensions(), (82, 16_384));
    assert_eq!(shown.get_pixel(40, 8_000).0, [40]);
    assert_eq!(shown.get_pixel(40, 8_400).0, [200]);
    let second = extract_page(&table, &archive, &folder, 1).unwrap();
    assert_eq!(second, folder.join("1.png"));
    let shown = image::open(&second).unwrap();
    assert_eq!((shown.width(), shown.height()), (16_384, 41));
    assert_eq!(extract_page(&table, &archive, &folder, 1).unwrap(), second);
}

#[test]
fn an_svg_page_over_the_largest_side_of_the_window_is_too_large() {
    let svg = b"<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"100\" height=\"10000\">\
        <rect width=\"100\" height=\"10000\"/></svg>";
    assert_eq!(
        message(check_page(svg)),
        text!("core-page-too-large", width = 200, height = 20_000)
    );
}
