//! The metadata and the image records of a converted MOBI book with hostile records:
//! 200,000 authors, a GIF header before an HTML page, and a PNG that claims 10 gigapixels.

use super::*;
use crate::mobi::tests::record0;
use crate::pdb::{Pdb, tests::pdb};

fn png(width: u32, height: u32) -> Vec<u8> {
    let mut out = Vec::new();
    image::RgbImage::new(width, height)
        .write_to(&mut std::io::Cursor::new(&mut out), image::ImageFormat::Png)
        .unwrap();
    out
}

#[test]
fn sec_200000_authors_give_a_bounded_list_in_linear_time() {
    let mut value = String::new();
    for n in 100_000..300_000 {
        value.push_str(&format!("a{n}&"));
    }
    let r0 = record0(1, 4, 1, &[], &[(100, value.as_bytes()), (503, b"Zoo Book")]);
    let data = pdb("Zoo Book", b"BOOKMOBI", &[r0, b"text".to_vec()]);
    let metadata = ryn_test_rules::cpu::within(
        std::time::Duration::from_secs(5),
        "the metadata of 200,000 authors",
        move || {
            let parsed = Pdb::parse(&data).unwrap();
            let section = Section::new(&parsed, 0, parsed.record_count()).unwrap();
            mobi_metadata(&section, &data)
        },
    );
    let creators = metadata.dc.iter().filter(|d| d.name == "creator").count();
    assert!(creators > 0 && creators <= 1_000, "{creators} creators");
    assert_eq!(title_of(&metadata), "Zoo Book");
}

#[test]
fn sec_an_image_record_that_does_not_read_is_no_image() {
    let mut fake_gif = b"GIF89a".to_vec();
    fake_gif.extend([0x01, 0x00, 0x01, 0x00, 0x00, 0x00, 0x00]);
    fake_gif.extend(b"<html><body><script>document.title='ZOOSCRIPT'</script></body></html>");
    let mut claimed = png(16, 16);
    claimed[16..20].copy_from_slice(&100_000u32.to_be_bytes());
    claimed[20..24].copy_from_slice(&100_000u32.to_be_bytes());
    let r0 = record0(1, 4, 1, &[(0x6C, 2)], &[]);
    let data = pdb(
        "Zoo Book",
        b"BOOKMOBI",
        &[r0, b"text".to_vec(), png(16, 16), fake_gif, claimed],
    );
    let parsed = Pdb::parse(&data).unwrap();
    let section = Section::new(&parsed, 0, parsed.record_count()).unwrap();
    let images = image_records(&section, 2);
    // Only the first image record reads; the others keep their numbers but are no images.
    assert_eq!(
        images.iter().map(|(index, _)| *index).collect::<Vec<_>>(),
        [1]
    );
}

#[test]
fn a_language_that_ends_with_a_nul_gives_well_formed_files() {
    let text = b"<html><body><p>Zoo</p></body></html>";
    let r0 = record0(1, text.len(), 1, &[], &[(524, b"en\0"), (503, b"Zoo Book")]);
    let data = pdb("Zoo Book", b"BOOKMOBI", &[r0, text.to_vec()]);
    let conversion = crate::convert(&data).unwrap();
    let mut zip = zip::ZipArchive::new(std::io::Cursor::new(conversion.epub)).unwrap();
    for i in 0..zip.len() {
        let mut file = zip.by_index(i).unwrap();
        let mut text = String::new();
        std::io::Read::read_to_string(&mut file, &mut text).unwrap();
        assert!(
            text.chars().all(ryn_parse::escape::is_xml_char),
            "{}: {text:?}",
            file.name()
        );
    }
}
