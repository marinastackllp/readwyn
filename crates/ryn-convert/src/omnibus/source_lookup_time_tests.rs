use super::*;

use std::io::Write;

fn many_chapters(chapters: usize) -> Vec<u8> {
    let mut zip = zip::ZipWriter::new(std::io::Cursor::new(Vec::new()));
    let stored =
        zip::write::SimpleFileOptions::default().compression_method(zip::CompressionMethod::Stored);
    zip.start_file("META-INF/container.xml", stored).unwrap();
    zip.write_all(
        b"<container><rootfiles><rootfile full-path=\"content.opf\" \
          media-type=\"application/oebps-package+xml\"/></rootfiles></container>",
    )
    .unwrap();
    let mut manifest = String::new();
    let mut spine = String::new();
    for i in 0..chapters {
        manifest.push_str(&format!(
            "<item id=\"c{i}\" href=\"c{i}.xhtml\" media-type=\"application/xhtml+xml\"/>"
        ));
        spine.push_str(&format!("<itemref idref=\"c{i}\"/>"));
        zip.start_file(format!("c{i}.xhtml"), stored).unwrap();
        zip.write_all(b"<html><body><p>x</p></body></html>")
            .unwrap();
    }
    zip.start_file("content.opf", stored).unwrap();
    write!(
        zip,
        "<package version=\"3.0\"><metadata/><manifest>{manifest}</manifest><spine>{spine}</spine></package>"
    )
    .unwrap();
    zip.finish().unwrap().into_inner()
}

#[test]
fn a_book_of_many_chapters_finds_each_item_in_linear_time() {
    ryn_test_rules::cpu::assert_linear(
        "the lookups of each chapter",
        500,
        |chapters| (chapters, Source::read(&many_chapters(chapters)).unwrap()),
        |(chapters, source)| {
            for i in 0..chapters {
                let id = format!("c{i}");
                let item = source.item_at(&format!("C{i}.XHTML")).unwrap();
                assert_eq!(item.id, id);
                assert_eq!(source.position(&id), Some(i));
            }
            assert_eq!(source.spine_items().len(), chapters);
        },
    );
}
