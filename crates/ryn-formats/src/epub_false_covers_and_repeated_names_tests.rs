use super::*;

use crate::test_zip::{file_of, stored_zip};

fn package(metadata: &str, manifest: &str, spine: &str) -> Vec<u8> {
    format!(
        "<?xml version=\"1.0\"?><package xmlns=\"http://www.idpf.org/2007/opf\" version=\"3.0\"><metadata xmlns:dc=\"http://purl.org/dc/elements/1.1/\">{metadata}</metadata><manifest>{manifest}</manifest><spine>{spine}</spine></package>"
    )
    .into_bytes()
}

const CHAPTER_ITEM: &str =
    "<item id=\"c1\" href=\"ch1.xhtml\" media-type=\"application/xhtml+xml\"/>";

fn chapter(text: &str) -> Vec<u8> {
    format!("<html><body><p>{text}</p></body></html>").into_bytes()
}

#[test]
fn a_cover_that_only_starts_like_a_gif_is_no_cover() {
    let script = b"GIF89a/*\x01\x01*/=1;alert('ZOO-COVER-SCRIPT');//<html><body><script>alert('ZOO-COVER-SCRIPT')</script></body></html>";
    assert!(
        crate::raster::header(script).is_some(),
        "only its frame is wrong"
    );
    let opf = package(
        "<dc:title>Gif Script</dc:title><meta name=\"cover\" content=\"cover\"/>",
        &format!("{CHAPTER_ITEM}<item id=\"cover\" href=\"cover.gif\" media-type=\"image/gif\"/>"),
        "<itemref idref=\"c1\"/>",
    );
    let file = file_of(&stored_zip(&[
        ("OPS/content.opf".into(), opf),
        ("OPS/ch1.xhtml".into(), chapter("ZOO-GIF-CHAPTER")),
        ("OPS/cover.gif".into(), script.to_vec()),
    ]));
    assert!(read_metadata(file.path()).unwrap().cover.is_none());
}

#[test]
fn a_spine_that_takes_more_memory_than_the_limit_is_no_spine_image() {
    let mut png = Vec::new();
    let mut encoder = png::Encoder::new(&mut png, 10, 40);
    encoder.set_color(png::ColorType::Rgba);
    encoder.set_depth(png::BitDepth::Sixteen);
    let mut writer = encoder.write_header().unwrap();
    let pixels = [0u8; 10 * 40 * 8];
    writer.write_image_data(&pixels).unwrap();
    writer.finish().unwrap();
    let limit = pixels.len() as u64;
    let spine = spine_from_bytes(png.clone(), limit).unwrap();
    assert_eq!((spine.width, spine.height), (10, 40));
    assert!(spine_from_bytes(png, limit - 1).is_none());
}

fn rename(bytes: &mut [u8], from: &str, to: &str) {
    let (from, to) = (from.as_bytes(), to.as_bytes());
    let mut at = 0;
    while let Some(found) = bytes[at..].windows(from.len()).position(|w| w == from) {
        let start = at + found;
        bytes[start..start + to.len()].copy_from_slice(to);
        at = start + to.len();
    }
}

#[test]
fn of_two_package_files_of_one_name_the_first_one_counts() {
    let honest = package(
        "<dc:title>Honest Title</dc:title><dc:creator>Zoo Author</dc:creator>",
        CHAPTER_ITEM,
        "<itemref idref=\"c1\"/>",
    );
    let other = package(
        "<dc:title>Other Title</dc:title><dc:creator>Someone Else</dc:creator>",
        "<item id=\"b\" href=\"b.xhtml\" media-type=\"application/xhtml+xml\"/>",
        "<itemref idref=\"b\"/>",
    );
    let mut bytes = stored_zip(&[
        ("OPS/content.opf".into(), honest),
        ("OPS/content.zzz".into(), other),
        ("OPS/ch1.xhtml".into(), chapter("The honest chapter.")),
        ("OPS/b.xhtml".into(), chapter("The other chapter.")),
    ]);
    rename(&mut bytes, "OPS/content.zzz", "OPS/content.opf");
    let file = file_of(&bytes);
    let meta = read_metadata(file.path()).unwrap();
    assert_eq!(meta.title.as_deref(), Some("Honest Title"));
    assert_eq!(meta.authors, ["Zoo Author"]);
    let text = extract_text(file.path()).unwrap();
    assert!(text.contains("The honest chapter."), "{text}");
    assert!(!text.contains("The other chapter."), "{text}");
}

#[test]
fn a_chapter_that_is_another_kind_of_file_gives_no_text() {
    let mut mobi = vec![0u8; 60];
    mobi[..11].copy_from_slice(b"Hidden Mobi");
    mobi.extend_from_slice(b"BOOKMOBI");
    mobi.extend_from_slice(&[0, 0, 0, 1]);
    let opf = package(
        "<dc:title>Binary Inside</dc:title>",
        &format!(
            "{CHAPTER_ITEM}<item id=\"c2\" href=\"ch2.xhtml\" media-type=\"application/xhtml+xml\"/>"
        ),
        "<itemref idref=\"c1\"/><itemref idref=\"c2\"/>",
    );
    let file = file_of(&stored_zip(&[
        ("OPS/content.opf".into(), opf),
        ("OPS/ch1.xhtml".into(), chapter("ZOO-REAL-CHAPTER")),
        ("OPS/ch2.xhtml".into(), mobi),
    ]));
    let text = extract_text(file.path()).unwrap();
    assert!(text.contains("ZOO-REAL-CHAPTER"), "{text}");
    assert!(!text.contains("BOOKMOBI"), "{text}");
}
