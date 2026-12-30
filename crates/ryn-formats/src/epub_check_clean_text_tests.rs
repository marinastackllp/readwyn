use std::io::{Cursor, Write};

use zip::write::SimpleFileOptions;

use super::*;

fn broken(files: &[(&str, &str)]) -> Vec<String> {
    let mut zip = zip::ZipWriter::new(Cursor::new(Vec::new()));
    for (name, body) in files {
        zip.start_file(*name, SimpleFileOptions::default()).unwrap();
        zip.write_all(body.as_bytes()).unwrap();
    }
    let bytes = zip.finish().unwrap().into_inner();
    check_source(Box::new(Cursor::new(bytes))).unwrap().broken
}

#[test]
fn the_names_of_the_files_in_a_problem_lose_their_hidden_characters() {
    let container =
        r#"<container><rootfiles><rootfile full-path="content.opf"/></rootfiles></container>"#;
    let opf = "<package><manifest><item id=\"a\" href=\"lost\u{202E}gpj.exe\"/><item id=\"ncx\" href=\"toc.ncx\" media-type=\"application/x-dtbncx+xml\"/></manifest></package>";
    let ncx = "<ncx><navMap><navPoint><content src=\"dead\u{200B}\u{2066}.xhtml\"/></navPoint></navMap></ncx>";
    assert_eq!(
        broken(&[
            ("META-INF/container.xml", container),
            ("content.opf", opf),
            ("toc.ncx", ncx),
            ("stray\u{202E}\nline.jpg", "x"),
        ]),
        [
            "The manifest lists lostgpj.exe, which is not in the EPUB.",
            "The EPUB holds stray line.jpg, which the manifest does not list.",
            "A link of the contents points to dead.xhtml, which is not in the EPUB.",
        ]
    );
}

#[test]
fn the_name_of_a_missing_package_file_loses_its_hidden_characters() {
    let container = "<container><rootfiles><rootfile full-path=\"con\u{202E}tent.opf\"/></rootfiles></container>";
    assert_eq!(
        broken(&[("META-INF/container.xml", container)]),
        ["The package file content.opf is not in the EPUB."]
    );
}
