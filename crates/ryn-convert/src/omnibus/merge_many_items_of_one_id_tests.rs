use std::collections::HashSet;
use std::io::{Cursor, Write};
use std::time::Duration;

use super::*;

const FILES: usize = 20_000;

fn book(files: usize) -> MergeBook {
    let mut zip = zip::ZipWriter::new(Cursor::new(Vec::new()));
    let stored =
        zip::write::SimpleFileOptions::default().compression_method(zip::CompressionMethod::Stored);
    let mut add = |name: &str, data: &str| {
        zip.start_file(name, stored).unwrap();
        zip.write_all(data.as_bytes()).unwrap();
    };
    add(
        "META-INF/container.xml",
        r#"<container><rootfiles><rootfile full-path="content.opf" media-type="application/oebps-package+xml"/></rootfiles></container>"#,
    );
    add("c.xhtml", "<html><body><p>Zoo</p></body></html>");
    let mut items =
        r#"<item id="c" href="c.xhtml" media-type="application/xhtml+xml"/>"#.to_owned();
    for n in 0..files {
        add(&format!("s{n}.css"), "p {}");
        items.push_str(&format!(
            r#"<item id="s" href="s{n}.css" media-type="text/css"/>"#
        ));
    }
    add(
        "content.opf",
        &format!(
            r#"<package version="3.0"><metadata/><manifest>{items}</manifest><spine><itemref idref="c"/></spine></package>"#
        ),
    );
    MergeBook {
        epub: zip.finish().unwrap().into_inner(),
        title: "Zoo".into(),
        cover: None,
    }
}

#[test]
fn many_files_of_one_id_merge_in_linear_time() {
    let books = [book(FILES), book(1)];
    let merged = ryn_test_rules::cpu::within(
        Duration::from_secs(20),
        "the merge of 20,000 files of one ID",
        move || merge(&books, &MergeOptions::default()).unwrap(),
    );
    let files = crate::opf::read_zip(&merged).unwrap();
    let package = crate::xml::parse(&decode_text_file(&files["content.opf"]));
    let ids: HashSet<&str> = package
        .descendants()
        .into_iter()
        .filter(|e| e.is_local("item"))
        .filter(|e| e.attr("media-type") == Some("text/css"))
        .filter_map(|e| e.attr("id"))
        .collect();
    assert_eq!(ids.len(), FILES + 1);
}
