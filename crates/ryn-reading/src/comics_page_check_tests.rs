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

pub(super) struct Comic {
    dir: tempfile::TempDir,
    table: ComicTable,
    archive: Mutex<ZipPages>,
}

impl Comic {
    pub(super) fn of(pages: &[(&str, &[u8])]) -> Comic {
        let dir = tempfile::tempdir().unwrap();
        let cbz = dir.path().join("comic.cbz");
        let mut zip = zip::ZipWriter::new(std::fs::File::create(&cbz).unwrap());
        let stored = zip::write::SimpleFileOptions::default()
            .compression_method(zip::CompressionMethod::Stored);
        for (name, bytes) in pages {
            zip.start_file(*name, stored).unwrap();
            zip.write_all(bytes).unwrap();
        }
        zip.finish().unwrap();
        let scan = ryn_formats::comic::scan(&cbz, Format::Cbz).unwrap();
        Comic {
            table: ComicTable::of(&scan),
            archive: Mutex::new(ZipPages::open(&cbz).unwrap()),
            dir,
        }
    }

    fn folder(&self) -> PathBuf {
        self.dir.path().join("pages")
    }

    pub(super) fn page(&self, index: u32) -> PathBuf {
        extract_page(
            &self.table,
            &self.archive,
            &self.folder(),
            index,
            format_error,
        )
        .unwrap()
    }
}

#[test]
fn a_page_that_does_not_show_gives_its_reason() {
    let svg = |width: u32, height: u32, body: &str| {
        format!(
            "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"{width}\" height=\"{height}\">\
             {body}<rect width=\"{width}\" height=\"{height}\"/></svg>"
        )
        .into_bytes()
    };
    let filter = "<filter id=\"t\"><feTurbulence baseFrequency=\"0.9\" numOctaves=\"1000000\"/>\
                  </filter><rect width=\"800\" height=\"1200\" filter=\"url(#t)\"/>";
    let damaged = || Some(text!("core-page-damaged").to_owned());
    let too_large = |width: u32, height: u32| {
        Some(text!("core-page-too-large", width = width, height = height))
    };
    for (page, bytes, reason) in [
        ("a GIF", gif((100, 150), (100, 150)), None),
        (
            "a GIF frame larger than its screen",
            gif((100, 150), (8000, 8000)),
            damaged(),
        ),
        ("no picture", vec![0x13, 0x37, 0x00, 0xFF, 0x42], damaged()),
        ("a large PNG", png(8000, 8000, 8), None),
        (
            "a large PNG of 16 bits for each channel",
            png(8000, 8000, 16),
            too_large(8000, 8000),
        ),
        ("an SVG", svg(800, 1200, ""), None),
        (
            "an SVG over the largest side of the window",
            svg(100, 10_000, ""),
            too_large(200, 20_000),
        ),
        (
            "an SVG with heavy filters",
            svg(800, 1200, filter),
            Some(text!("core-page-too-complex").to_owned()),
        ),
    ] {
        assert_eq!(
            check_page(&bytes).err().map(|e| e.message),
            reason,
            "{page}"
        );
    }
}

#[test]
fn the_pages_folder_keeps_the_newest_page_files() {
    let names: Vec<String> = (0..MAX_PAGE_FILES + 2)
        .map(|i| format!("p{i:03}.png"))
        .collect();
    let bytes = png(16, 24, 8);
    let pages: Vec<(&str, &[u8])> = names.iter().map(|n| (n.as_str(), &bytes[..])).collect();
    let comic = Comic::of(&pages);
    let full = MAX_PAGE_FILES as u32;
    let hour_ago = SystemTime::now() - std::time::Duration::from_secs(3600);
    for index in 0..full {
        let file = std::fs::File::options()
            .write(true)
            .open(comic.page(index))
            .unwrap();
        let later = std::time::Duration::from_secs(u64::from(index));
        file.set_modified(hour_ago + later).unwrap();
    }
    comic.page(0);
    comic.page(full);
    comic.page(full + 1);
    let mut left: Vec<u32> = std::fs::read_dir(comic.folder())
        .unwrap()
        .map(|entry| {
            let name = entry.unwrap().file_name().into_string().unwrap();
            name.strip_suffix(".png").unwrap().parse().unwrap()
        })
        .collect();
    left.sort();
    let kept: Vec<u32> = (0..full + 2).filter(|i| ![1, 2].contains(i)).collect();
    assert_eq!(left, kept);
    assert_eq!(std::fs::read(comic.page(1)).unwrap(), bytes);
}

#[test]
fn an_old_page_file_goes_when_the_page_files_pass_their_bytes() {
    let comic = Comic::of(&[("1.png", &png(16, 24, 8))]);
    let folder = comic.folder();
    std::fs::create_dir(&folder).unwrap();
    let old = folder.join("7.png");
    let file = std::fs::File::create(&old).unwrap();
    file.set_len(MAX_PAGE_FILES_BYTES).unwrap();
    file.set_modified(SystemTime::UNIX_EPOCH).unwrap();
    let page = comic.page(0);
    assert!(page.is_file());
    assert!(!old.exists());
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
    let still = png(16, 24, 8);
    let comic = Comic::of(&[("1.gif", &animated_gif(40, 60, 25)), ("2.png", &still)]);
    let first = comic.page(0);
    assert_eq!(first, comic.folder().join("0.png"));
    let bytes = std::fs::read(&first).unwrap();
    assert!(bytes.starts_with(b"\x89PNG"), "a PNG");
    assert!(!ryn_formats::comic::is_animated(&bytes));
    let decoded = image::load_from_memory(&bytes).unwrap();
    assert_eq!((decoded.width(), decoded.height()), (40, 60));
    assert_eq!(comic.page(0), first);
    assert_eq!(std::fs::read(comic.page(1)).unwrap(), still);
}

#[test]
fn an_animated_page_counts_the_memory_of_its_first_frame_only() {
    let frames = 2_501;
    assert!(200 * 200 * 4 * frames > MAX_PAGE_DECODED_BYTES);
    let mut gif = animated_gif(200, 200, 1);
    assert_eq!(gif.pop(), Some(0x3B));
    for _ in 1..frames {
        gif.extend([0x2C, 0, 0, 0, 0, 1, 0, 1, 0, 0]);
        gif.extend([0x02, 0x02, 0x4C, 0x01, 0x00]);
    }
    gif.push(0x3B);
    let bytes = std::fs::read(Comic::of(&[("1.gif", &gif)]).page(0)).unwrap();
    assert!(bytes.starts_with(b"\x89PNG"), "a still picture");
    let decoded = image::load_from_memory(&bytes).unwrap();
    assert_eq!((decoded.width(), decoded.height()), (200, 200));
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
    let strip = image::GrayImage::from_fn(2, 20_000, |_, y| {
        image::Luma([if y < 10_000 { 40 } else { 200 }])
    });
    let mut tall = std::io::Cursor::new(Vec::new());
    strip.write_to(&mut tall, image::ImageFormat::Png).unwrap();
    let wide = animated_gif(20_000, 2, 1);
    let comic = Comic::of(&[("1.png", tall.get_ref()), ("2.gif", &wide)]);

    let shown = image::open(comic.page(0)).unwrap().into_luma8();
    assert_eq!(shown.dimensions(), (2, 16_384));
    assert_eq!(shown.get_pixel(1, 8_000).0, [40]);
    assert_eq!(shown.get_pixel(1, 8_400).0, [200]);
    let second = comic.page(1);
    assert_eq!(second, comic.folder().join("1.png"));
    let shown = image::open(&second).unwrap();
    assert_eq!((shown.width(), shown.height()), (16_384, 2));
    assert_eq!(comic.page(1), second);
}
