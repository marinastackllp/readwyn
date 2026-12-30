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

fn book(chapters: usize) -> (Vec<(String, String)>, Source) {
    let mut source = Source::read(&many_chapters(1)).unwrap();
    let names: Vec<(String, String)> = (1..chapters)
        .map(|i| (format!("c{i}"), format!("C{i}.XHTML")))
        .collect();
    for (id, name) in &names {
        source.items.push(SourceItem {
            id: id.clone(),
            full: name.to_ascii_lowercase(),
            ..source.items[0].clone()
        });
        source.spine.push(SourceSpine {
            idref: id.clone(),
            linear: true,
            properties: None,
        });
    }
    source.index_items();
    (names, source)
}

#[test]
fn a_book_of_many_chapters_finds_each_item_in_linear_time() {
    const CHAPTERS: usize = 160;
    let (few, many) = (book(CHAPTERS), book(4 * CHAPTERS));
    ryn_test_rules::cpu::assert_linear(
        "the lookups of each chapter",
        CHAPTERS,
        |chapters| if chapters == CHAPTERS { &few } else { &many },
        |(names, source)| {
            for (i, (id, name)) in (1..).zip(names) {
                assert_eq!(source.item_at(name).map(|item| &item.id), Some(id));
                assert_eq!(source.position(id), Some(i));
            }
            assert_eq!(source.spine_items().len(), names.len() + 1);
        },
    );
}
