use std::io::{Cursor, Write};

use zip::write::SimpleFileOptions;

use super::*;

fn epub(files: &[(&str, &str)]) -> tempfile::NamedTempFile {
    let mut zip = zip::ZipWriter::new(Cursor::new(Vec::new()));
    for (name, body) in files {
        zip.start_file(*name, SimpleFileOptions::default()).unwrap();
        zip.write_all(body.as_bytes()).unwrap();
    }
    let bytes = zip.finish().unwrap().into_inner();
    let mut file = tempfile::Builder::new().suffix(".epub").tempfile().unwrap();
    file.write_all(&bytes).unwrap();
    file
}

const CONTAINER: &str =
    r#"<container><rootfiles><rootfile full-path="OEBPS/content.opf"/></rootfiles></container>"#;

fn opf(items: &str) -> String {
    format!(r#"<package version="3.0"><manifest>{items}</manifest><spine toc="ncx"/></package>"#)
}

#[test]
fn a_whole_epub_is_not_broken() {
    let opf = opf(
        r#"<item id="c" href="text/c1.xhtml" media-type="application/xhtml+xml"/><item id="ncx" href="toc.ncx" media-type="application/x-dtbncx+xml"/>"#,
    );
    let file = epub(&[
        ("mimetype", "application/epub+zip"),
        ("META-INF/container.xml", CONTAINER),
        ("OEBPS/content.opf", &opf),
        ("OEBPS/text/c1.xhtml", "<html/>"),
        (
            "OEBPS/toc.ncx",
            r#"<ncx><navMap><navPoint><content src="text/c1.xhtml#top"/></navPoint></navMap></ncx>"#,
        ),
    ]);
    assert_eq!(check(file.path()).unwrap(), EpubHealth::default());
}

#[test]
fn a_missing_file_an_unlisted_file_and_a_dead_link_break_an_epub() {
    let opf = opf(
        r#"<item id="c" href="text/c1.xhtml" media-type="application/xhtml+xml"/><item id="d" href="text/c2.xhtml" media-type="application/xhtml+xml"/><item id="ncx" href="toc.ncx" media-type="application/x-dtbncx+xml"/>"#,
    );
    let file = epub(&[
        ("mimetype", "application/epub+zip"),
        ("META-INF/container.xml", CONTAINER),
        ("OEBPS/content.opf", &opf),
        ("OEBPS/text/c1.xhtml", "<html/>"),
        ("OEBPS/images/stray.jpg", "x"),
        (
            "OEBPS/toc.ncx",
            r#"<ncx><navMap><navPoint><content src="text/c9.xhtml"/></navPoint></navMap></ncx>"#,
        ),
    ]);
    let health = check(file.path()).unwrap();
    assert!(!health.drm);
    assert_eq!(
        health.broken,
        vec![
            "The manifest lists OEBPS/text/c2.xhtml, which is not in the EPUB.".to_owned(),
            "The EPUB holds OEBPS/images/stray.jpg, which the manifest does not list.".to_owned(),
            "A link of the contents points to OEBPS/text/c9.xhtml, which is not in the EPUB."
                .to_owned(),
        ]
    );
}

#[test]
fn an_obfuscated_font_is_not_drm_and_another_encrypted_file_is() {
    let opf = opf(
        r#"<item id="f" href="f.otf" media-type="font/otf"/><item id="c" href="c.xhtml" media-type="application/xhtml+xml"/>"#,
    );
    let font = r#"<encryption><EncryptedData><EncryptionMethod Algorithm="http://www.idpf.org/2008/embedding"/><CipherData><CipherReference URI="OEBPS/f.otf"/></CipherData></EncryptedData></encryption>"#;
    let files = |encryption: &str| {
        epub(&[
            ("mimetype", "application/epub+zip"),
            ("META-INF/container.xml", CONTAINER),
            ("META-INF/encryption.xml", encryption),
            ("OEBPS/content.opf", &opf),
            ("OEBPS/f.otf", "x"),
            ("OEBPS/c.xhtml", "<html/>"),
        ])
    };
    assert!(!check(files(font).path()).unwrap().drm);
    let aes = font.replace(
        "http://www.idpf.org/2008/embedding",
        "http://www.w3.org/2001/04/xmlenc#aes128-cbc",
    );
    assert!(check(files(&aes).path()).unwrap().drm);
}

#[test]
fn many_problems_keep_their_limit_and_a_count_of_the_rest() {
    let items: String = (0..MAX_PROBLEMS + 50)
        .map(|i| {
            format!(
                r#"<item id="i{i}" href="text/m{i}.xhtml" media-type="application/xhtml+xml"/>"#
            )
        })
        .collect();
    let opf = opf(&items);
    let file = epub(&[
        ("mimetype", "application/epub+zip"),
        ("META-INF/container.xml", CONTAINER),
        ("OEBPS/content.opf", &opf),
    ]);
    let health = check(file.path()).unwrap();
    assert_eq!(health.broken.len(), MAX_PROBLEMS + 1);
    assert_eq!(
        health.broken.last().map(String::as_str),
        Some("And 50 more problems.")
    );
}

#[test]
fn many_missing_targets_of_the_contents_take_linear_time() {
    // 60,000 links of the NCX to files that the archive does not have, each twice. A
    // search of the list for each repeat compares about 3.6 x 10^9 paths.
    let mut ncx = String::from("<ncx><navMap>");
    for round in 0..2 {
        for i in 0..60_000 {
            ncx.push_str(&format!("<content src=\"text/m{i}.xhtml#r{round}\"/>"));
        }
    }
    ncx.push_str("</navMap></ncx>");
    let opf = opf(r#"<item id="ncx" href="toc.ncx" media-type="application/x-dtbncx+xml"/>"#);
    let file = epub(&[
        ("mimetype", "application/epub+zip"),
        ("META-INF/container.xml", CONTAINER),
        ("OEBPS/content.opf", &opf),
        ("OEBPS/toc.ncx", &ncx),
    ]);
    let path = file.path().to_owned();
    let health = ryn_test_rules::cpu::within(
        std::time::Duration::from_secs(10),
        "the check of 120,000 missing targets",
        move || check(&path).unwrap(),
    );
    assert_eq!(health.broken.len(), MAX_PROBLEMS + 1);
    assert_eq!(
        health.broken.last().map(String::as_str),
        Some("And 59,900 more problems.")
    );
}

#[test]
fn the_check_reads_at_most_16_mib_of_an_entry() {
    let opf = opf(r#"<item id="c" href="c.xhtml" media-type="application/xhtml+xml"/>"#);
    let encrypted = |padding: usize| {
        format!(
            r#"<encryption>{}<EncryptedData><EncryptionMethod Algorithm="http://www.w3.org/2001/04/xmlenc#aes128-cbc"/></EncryptedData></encryption>"#,
            " ".repeat(padding)
        )
    };
    let files = |encryption: &str| {
        epub(&[
            ("mimetype", "application/epub+zip"),
            ("META-INF/container.xml", CONTAINER),
            ("META-INF/encryption.xml", encryption),
            ("OEBPS/content.opf", &opf),
            ("OEBPS/c.xhtml", "<html/>"),
        ])
    };
    // A method within the first 16 MiB counts; a method after them is never read.
    assert!(check(files(&encrypted(1024 * 1024)).path()).unwrap().drm);
    let past = 16 * 1024 * 1024;
    assert!(!check(files(&encrypted(past)).path()).unwrap().drm);
}
