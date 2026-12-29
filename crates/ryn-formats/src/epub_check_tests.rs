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
fn sec_many_missing_targets_of_the_contents_take_linear_time() {
    let names: Vec<String> = (0..20_000).map(|i| format!("m{i}.xhtml")).collect();
    let links: String = names[..MAX_PROBLEMS + 50]
        .iter()
        .map(|name| format!("<content src=\"text/{name}\"/>"))
        .collect();
    let ncx = format!("<ncx><navMap>{links}{links}</navMap></ncx>");
    let opf = opf(r#"<item id="ncx" href="toc.ncx" media-type="application/x-dtbncx+xml"/>"#);
    let file = epub(&[
        ("mimetype", "application/epub+zip"),
        ("META-INF/container.xml", CONTAINER),
        ("OEBPS/content.opf", &opf),
        ("OEBPS/toc.ncx", &ncx),
    ]);
    let health = check(file.path()).unwrap();
    assert_eq!(health.broken.len(), MAX_PROBLEMS + 1);
    assert_eq!(
        health.broken.last().map(String::as_str),
        Some("And 50 more problems.")
    );

    let twice = [names.clone(), names.clone()].concat();
    let targets = ryn_test_rules::cpu::within(
        std::time::Duration::from_millis(500),
        "20,000 missing targets, each of two links",
        move || {
            let mut targets = DistinctPaths::default();
            twice.into_iter().for_each(|path| targets.push(path));
            targets.paths
        },
    );
    assert_eq!(targets, names);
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
    assert!(check(files(&encrypted(1024 * 1024)).path()).unwrap().drm);
    let past = 16 * 1024 * 1024;
    assert!(!check(files(&encrypted(past)).path()).unwrap().drm);
}

#[test]
fn the_package_is_the_first_rootfile_with_a_path_and_its_media_type() {
    let opf = opf(r#"<item id="c" href="c1.xhtml" media-type="application/xhtml+xml"/>"#);
    for (case, rootfile) in [
        (
            "a PDF rendition",
            r#"<rootfile full-path="book.pdf" media-type="application/pdf"/>"#,
        ),
        (
            "a PDF rendition without a path",
            r#"<rootfile media-type="application/pdf"/>"#,
        ),
        (
            "a package without a path",
            r#"<rootfile media-type="application/oebps-package+xml"/>"#,
        ),
    ] {
        let container = format!(
            r#"<container><rootfiles>{rootfile}<rootfile full-path="OEBPS/content.opf" media-type="application/oebps-package+xml"/></rootfiles></container>"#
        );
        let mut files = vec![
            ("mimetype", "application/epub+zip"),
            ("META-INF/container.xml", container.as_str()),
            ("OEBPS/content.opf", &opf),
            ("OEBPS/c1.xhtml", "<html/>"),
        ];
        if rootfile.contains("book.pdf") {
            files.push(("book.pdf", "%PDF-1.4"));
        }
        let health = check(epub(&files).path()).unwrap();
        assert_eq!(health, EpubHealth::default(), "{case}");
    }
}

#[test]
fn an_epub_whose_utf8_names_have_no_utf8_flag_is_not_broken() {
    let opf = opf(
        r#"<item id="c" href="text/chapitre-%C3%A9.xhtml" media-type="application/xhtml+xml"/>"#,
    );
    let flagged = epub(&[
        ("mimetype", "application/epub+zip"),
        ("META-INF/container.xml", CONTAINER),
        ("OEBPS/content.opf", &opf),
        ("OEBPS/text/chapitre-é.xhtml", "<html/>"),
    ]);
    let bytes = ryn_fixtures::without_utf8_flags(std::fs::read(flagged.path()).unwrap());
    std::fs::write(flagged.path(), bytes).unwrap();
    assert_eq!(check(flagged.path()).unwrap(), EpubHealth::default());
}
