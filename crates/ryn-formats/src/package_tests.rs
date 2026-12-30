use super::*;
use crate::markup::parse_document;

const EPUB2: &str = r#"<?xml version="1.0" encoding="UTF-8"?>
<package xmlns="http://www.idpf.org/2007/opf" version="2.0" unique-identifier="uid">
  <metadata xmlns:dc="http://purl.org/dc/elements/1.1/" xmlns:opf="http://www.idpf.org/2007/opf">
    <dc:title>Piranesi</dc:title>
    <dc:creator opf:role="aut" opf:file-as="Clarke, Susanna">Susanna Clarke</dc:creator>
    <dc:identifier id="uid">urn:uuid:1234</dc:identifier>
    <dc:language>en</dc:language>
    <dc:publisher>Old House</dc:publisher>
    <!-- a comment stays -->
    <meta name="calibre:series" content="Old Series"/>
    <meta name="calibre:series_index" content="1"/>
    <meta name="cover" content="cover-image"/>
  </metadata>
  <manifest>
    <item id="ch1" href="ch1.xhtml" media-type="application/xhtml+xml"/>
  </manifest>
  <spine><itemref idref="ch1"/></spine>
</package>
"#;

const EPUB3: &str = r##"<?xml version="1.0" encoding="UTF-8"?>
<package xmlns="http://www.idpf.org/2007/opf" version="3.0" unique-identifier="uid">
  <metadata xmlns:dc="http://purl.org/dc/elements/1.1/">
    <dc:identifier id="uid">urn:uuid:1234</dc:identifier>
    <dc:title id="t1">Piranesi</dc:title>
    <meta refines="#t1" property="title-type">main</meta>
    <dc:creator id="c1">Susanna Clarke</dc:creator>
    <meta refines="#c1" property="role" scheme="marc:relators">aut</meta>
    <dc:contributor id="c2">An Illustrator</dc:contributor>
    <meta refines="#c2" property="role" scheme="marc:relators">ill</meta>
    <dc:language>en</dc:language>
    <meta property="belongs-to-collection" id="s1">Old Series</meta>
    <meta refines="#s1" property="collection-type">series</meta>
    <meta refines="#s1" property="group-position">1</meta>
    <meta property="dcterms:modified">2020-01-01T00:00:00Z</meta>
  </metadata>
  <manifest/>
  <spine/>
</package>
"##;

fn details() -> PackageDetails {
    PackageDetails {
        title: "Piranesi: A Novel".into(),
        authors: vec!["Susanna Clarke".into(), "A. N. Editor".into()],
        series: Some(SeriesRef {
            name: "House & Halls".into(),
            index: 2.5,
        }),
        publisher: Some("Bloomsbury".into()),
        language: Some("de".into()),
        description: Some("A house of <endless> halls.".into()),
    }
}

fn texts(opf: &str, name: &str) -> Vec<String> {
    let doc = parse_document(opf);
    doc.find("metadata")
        .unwrap()
        .descendants()
        .into_iter()
        .filter(|e| e.name == name)
        .map(|e| e.text())
        .collect()
}

#[test]
fn an_epub_2_package_gets_the_details_and_keeps_the_rest() {
    let out = set_package_details(EPUB2, &details()).unwrap();
    assert_eq!(texts(&out, "title"), ["Piranesi: A Novel"]);
    assert_eq!(texts(&out, "creator"), ["Susanna Clarke", "A. N. Editor"]);
    assert_eq!(texts(&out, "language"), ["de"]);
    assert_eq!(texts(&out, "publisher"), ["Bloomsbury"]);
    assert_eq!(texts(&out, "description"), ["A house of <endless> halls."]);
    assert!(out.contains(r#"<meta name="calibre:series" content="House &amp; Halls"/>"#));
    assert!(out.contains(r#"<meta name="calibre:series_index" content="2.5"/>"#));
    assert!(!out.contains("Old Series") && !out.contains("Old House"));
    assert!(!out.contains("belongs-to-collection"));
    for kept in [
        r#"<dc:identifier id="uid">urn:uuid:1234</dc:identifier>"#,
        r#"<meta name="cover" content="cover-image"/>"#,
        "<!-- a comment stays -->",
        r#"<item id="ch1" href="ch1.xhtml" media-type="application/xhtml+xml"/>"#,
        r#"<spine><itemref idref="ch1"/></spine>"#,
    ] {
        assert!(out.contains(kept), "{kept} is lost:\n{out}");
    }
    assert!(!out.contains("<dc:title xmlns:dc"));
    assert!(
        !out.contains("\n\n"),
        "a removed element leaves an empty line:\n{out}"
    );
}

#[test]
fn an_epub_3_package_drops_the_refinements_of_the_replaced_elements() {
    let out = set_package_details(EPUB3, &details()).unwrap();
    assert_eq!(texts(&out, "title"), ["Piranesi: A Novel"]);
    assert!(!out.contains("#t1") && !out.contains("#c1") && !out.contains("#s1"));
    assert!(out.contains(r#"<dc:contributor id="c2">An Illustrator</dc:contributor>"#));
    assert!(
        out.contains(r##"<meta refines="#c2" property="role" scheme="marc:relators">ill</meta>"##)
    );
    assert!(out.contains(r#"<meta property="dcterms:modified">2020-01-01T00:00:00Z</meta>"#));
    assert!(out.contains(
        r##"<meta refines="#readwyn-creator-2" property="role" scheme="marc:relators">aut</meta>"##
    ));
    assert!(
        out.contains(r##"<meta refines="#readwyn-series" property="group-position">2.5</meta>"##)
    );
    let (_dir, path) = write_epub(&out);
    let meta = crate::epub::read_metadata(&path).unwrap();
    assert_eq!(meta.title.as_deref(), Some("Piranesi: A Novel"));
    assert_eq!(meta.authors, ["Susanna Clarke", "A. N. Editor"]);
    assert_eq!(
        meta.series.map(|s| (s.name, s.index)),
        Some(("House & Halls".to_owned(), 2.5))
    );
}

#[test]
fn details_without_a_language_keep_the_languages_and_drop_what_the_library_removed() {
    let details = PackageDetails {
        title: "Piranesi".into(),
        authors: Vec::new(),
        series: None,
        publisher: None,
        language: None,
        description: None,
    };
    let out = set_package_details(EPUB2, &details).unwrap();
    assert_eq!(texts(&out, "language"), ["en"]);
    assert!(texts(&out, "creator").is_empty());
    assert!(texts(&out, "publisher").is_empty());
    assert!(!out.contains("calibre:series"));
}

#[test]
fn a_package_that_does_not_bind_the_dc_prefix_gets_the_declaration_on_each_element() {
    let opf = r#"<package version="2.0"><opf:metadata xmlns:opf="http://www.idpf.org/2007/opf"><title xmlns="http://purl.org/dc/elements/1.1/">Old</title></opf:metadata></package>"#;
    let out = set_package_details(opf, &details()).unwrap();
    assert!(out.contains(
        r#"<dc:title xmlns:dc="http://purl.org/dc/elements/1.1/">Piranesi: A Novel</dc:title>"#
    ));
    assert!(out.contains(r#"<opf:meta name="calibre:series""#));
    assert!(!out.contains(">Old<"));
}

#[test]
fn a_dc_prefix_that_is_not_in_scope_in_metadata_gets_the_declaration_on_each_element() {
    const DECLARED: &str = r#"xmlns:dc="http://purl.org/dc/elements/1.1/""#;
    let new_title = |package: &str, metadata: &str, children: &str| {
        let opf = format!(
            r#"<package version="3.0"{package}><metadata{metadata}>{children}</metadata></package>"#
        );
        let out = set_package_details(&opf, &details()).unwrap();
        let start = out.find("<dc:title").unwrap();
        out[start..].split_inclusive('>').next().unwrap().to_owned()
    };
    let bound = format!(" {DECLARED}");
    let other = r#" xmlns:dc="http://purl.org/dc/terms/""#;
    let on_each = format!(
        r#"<dc:identifier id="uid" {DECLARED}>urn:uuid:1</dc:identifier><dc:title {DECLARED}>Old</dc:title>"#
    );
    let in_a_comment = format!("<!-- {DECLARED} -->");
    let declared = format!("<dc:title {DECLARED}>");
    assert_eq!(new_title("", "", &on_each), declared);
    assert_eq!(new_title("", "", &in_a_comment), declared);
    assert_eq!(new_title(&bound, other, ""), declared);
    assert_eq!(new_title(other, &bound, ""), "<dc:title>");
    assert_eq!(new_title(&bound, "", ""), "<dc:title>");
}

#[test]
fn many_replaced_elements_after_a_long_blank_text_take_linear_time() {
    for removed in ["<title/>", "<title/> "] {
        ryn_test_rules::cpu::assert_linear(
            "set_package_details",
            40,
            |count| {
                let kept = format!("<metadata>x{}", " ".repeat(20 * count));
                let removed = removed.repeat(count);
                let opf = format!(r#"<package version="3.0">{kept}{removed}</metadata></package>"#);
                (kept, opf)
            },
            |(kept, opf)| {
                let out = set_package_details(&opf, &details()).unwrap();
                assert!(out.contains(&kept), "{removed:?}");
                assert!(!out.contains("<title/>"), "{removed:?}");
            },
        );
    }
}

#[test]
fn a_package_without_metadata_stays() {
    assert_eq!(
        set_package_details(
            r#"<package version="2.0"><manifest/></package>"#,
            &details()
        ),
        None
    );
    assert_eq!(
        set_package_details(
            r#"<package version="2.0"><metadata/></package>"#,
            &details()
        ),
        None
    );
}

#[test]
fn a_whole_number_of_a_series_has_no_fraction() {
    assert_eq!(series_number_text(2.0), "2");
    assert_eq!(series_number_text(2.5), "2.5");
    assert_eq!(series_number_text(0.0), "0");
}

fn write_epub(opf: &str) -> (tempfile::TempDir, std::path::PathBuf) {
    use std::io::Write;
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("book.epub");
    let mut zip = zip::ZipWriter::new(std::fs::File::create(&path).unwrap());
    let options = zip::write::SimpleFileOptions::default();
    zip.start_file("META-INF/container.xml", options).unwrap();
    zip.write_all(
        br#"<container><rootfiles><rootfile full-path="package.opf" media-type="application/oebps-package+xml"/></rootfiles></container>"#,
    )
    .unwrap();
    zip.start_file("package.opf", options).unwrap();
    zip.write_all(opf.as_bytes()).unwrap();
    zip.finish().unwrap();
    (dir, path)
}
