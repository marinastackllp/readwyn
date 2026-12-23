use std::io::Write;

use super::*;

/// An EPUB with the files `files` (path below `OPS/`, content) and a package document
/// whose manifest and spine are `manifest` and `spine`.
fn epub(files: &[(&str, &str)], manifest: &str, spine: &str) -> Vec<u8> {
    let mut zip = zip::ZipWriter::new(std::io::Cursor::new(Vec::new()));
    let stored =
        zip::write::SimpleFileOptions::default().compression_method(zip::CompressionMethod::Stored);
    zip.start_file("mimetype", stored).unwrap();
    zip.write_all(b"application/epub+zip").unwrap();
    zip.start_file("META-INF/container.xml", stored).unwrap();
    zip.write_all(
        br#"<?xml version="1.0"?><container version="1.0" xmlns="urn:oasis:names:tc:opendocument:xmlns:container"><rootfiles><rootfile full-path="OPS/package.opf" media-type="application/oebps-package+xml"/></rootfiles></container>"#,
    )
    .unwrap();
    for (path, content) in files {
        zip.start_file(format!("OPS/{path}"), stored).unwrap();
        zip.write_all(content.as_bytes()).unwrap();
    }
    zip.start_file("OPS/package.opf", stored).unwrap();
    write!(
        zip,
        r#"<?xml version="1.0" encoding="utf-8"?><package xmlns="http://www.idpf.org/2007/opf" version="3.0" unique-identifier="id"><metadata xmlns:dc="http://purl.org/dc/elements/1.1/"><dc:identifier id="id">x</dc:identifier><dc:title>T</dc:title><dc:language>en</dc:language></metadata><manifest>{manifest}</manifest><spine>{spine}</spine></package>"#
    )
    .unwrap();
    zip.finish().unwrap().into_inner()
}

fn xhtml(head: &str, body: &str) -> String {
    format!(
        r#"<?xml version="1.0" encoding="utf-8"?><html xmlns="http://www.w3.org/1999/xhtml"><head><title>t</title>{head}</head><body>{body}</body></html>"#
    )
}

fn link(href: &str) -> String {
    format!(r#"<link rel="stylesheet" href="{href}"/>"#)
}

/// The text of one document `text.xhtml` with the style sheets `sheets`.
fn written(sheets: &[(&str, &str)], head: &str, body: &str) -> (String, usize) {
    let document = xhtml(head, body);
    let mut files: Vec<(&str, &str)> = sheets.to_vec();
    files.push(("text.xhtml", document.as_str()));
    // The writer reads only the files of the manifest, so each sheet is an item.
    let mut manifest =
        String::from(r#"<item id="t" href="text.xhtml" media-type="application/xhtml+xml"/>"#);
    for (index, (path, _)) in sheets.iter().enumerate() {
        manifest.push_str(&format!(
            r#"<item id="s{index}" href="{path}" media-type="text/css"/>"#
        ));
    }
    let epub = epub(&files, &manifest, r#"<itemref idref="t"/>"#);
    let package = Package::read(&epub).unwrap();
    let mut writer = Writer::new(&package);
    writer.write_text().unwrap();
    (writer.out, writer.style_rules)
}

#[test]
fn an_alternate_sheet_does_not_apply() {
    let sheets = [
        ("day.css", "p { text-align: center }"),
        ("night.css", "p { text-align: right }"),
    ];
    let head = format!(
        "{}<link rel=\"alternate stylesheet\" href=\"night.css\"/>",
        link("day.css")
    );
    let (one, _) = written(&sheets, &link("day.css"), "<p>x</p>");
    let (both, _) = written(&sheets, &head, "<p>x</p>");
    assert_eq!(both, one);
}

#[test]
fn a_sheet_linked_again_keeps_the_cascade() {
    let sheets = [
        ("a.css", "p{font-weight:bold}"),
        ("b.css", "p{font-weight:normal}"),
    ];
    // a, b, a: the last link of a comes after b, so the text is bold.
    let head = format!("{}{}{}", link("a.css"), link("b.css"), link("a.css"));
    let (out, rules) = written(&sheets, &head, "<p>x</p>");
    assert!(out.contains("<p><b>x</b></p>"), "{out}");
    assert_eq!(rules, 2, "each sheet counts once");
    // a, b: b comes last, so the text is not bold.
    let head = format!("{}{}", link("a.css"), link("b.css"));
    let (out, _) = written(&sheets, &head, "<p>x</p>");
    assert!(out.contains("<p>x</p>"), "{out}");
}

#[test]
fn a_style_element_between_two_links_keeps_its_place() {
    let sheets = [("a.css", "p{font-style:italic}")];
    // a, style, a: the last a comes after the style element.
    let head = format!(
        "{}<style>p{{font-style:normal}}</style>{}",
        link("a.css"),
        link("a.css")
    );
    let (out, _) = written(&sheets, &head, "<p>x</p>");
    assert!(out.contains("<p><i>x</i></p>"), "{out}");
    // a, style: the style element comes last.
    let head = format!("{}<style>p{{font-style:normal}}</style>", link("a.css"));
    let (out, _) = written(&sheets, &head, "<p>x</p>");
    assert!(out.contains("<p>x</p>"), "{out}");
}

#[test]
fn a_more_specific_selector_wins_over_a_later_rule() {
    let sheets = [(
        "a.css",
        ".x{font-weight:bold} p{font-weight:normal} p.y{text-decoration:underline} .y{text-decoration:none}",
    )];
    let (out, _) = written(&sheets, &link("a.css"), r#"<p class="x y x">x</p><p>z</p>"#);
    assert!(out.contains("<p><b><u>x</u></b></p>"), "{out}");
    assert!(out.contains("<p>z</p>"), "{out}");
}

#[test]
fn case_variants_of_a_sheet_count_once() {
    let sheets = [("s.css", ".c1{font-weight:bold} .c2{font-style:italic}")];
    let head = format!(
        "{}{}{}{}",
        link("s.css"),
        link("S.css"),
        link("s.CSS"),
        link("S.CSS")
    );
    let (out, rules) = written(&sheets, &head, r#"<p class="c1">x</p>"#);
    assert!(out.contains("<p><b>x</b></p>"), "{out}");
    assert_eq!(rules, 2, "one sheet, however its links write its path");
}

/// An EPUB with the style sheets `sheets` and one spine document `d<i>.xhtml` for each
/// `head` of `heads`, each with the body `<p>x</p>`.
fn book(sheets: &[(&str, &str)], heads: &[String]) -> Vec<u8> {
    let documents: Vec<String> = heads.iter().map(|head| xhtml(head, "<p>x</p>")).collect();
    let names: Vec<String> = (0..heads.len()).map(|i| format!("d{i}.xhtml")).collect();
    let mut files: Vec<(&str, &str)> = sheets.to_vec();
    for (name, document) in names.iter().zip(&documents) {
        files.push((name.as_str(), document.as_str()));
    }
    let mut manifest: String = (0..heads.len())
        .map(|i| {
            format!(r#"<item id="d{i}" href="d{i}.xhtml" media-type="application/xhtml+xml"/>"#)
        })
        .collect();
    // The writer reads only the files of the manifest, so each sheet is an item.
    for (index, (path, _)) in sheets.iter().enumerate() {
        manifest.push_str(&format!(
            r#"<item id="s{index}" href="{path}" media-type="text/css"/>"#
        ));
    }
    let spine: String = (0..heads.len())
        .map(|i| format!(r#"<itemref idref="d{i}"/>"#))
        .collect();
    epub(&files, &manifest, &spine)
}

fn style_rules(epub: &[u8]) -> Result<usize, ConvertError> {
    let package = Package::read(epub).unwrap();
    let mut writer = Writer::new(&package);
    writer.write_text()?;
    Ok(writer.style_rules)
}

/// A rule block with `count` selectors `a`: one rule for each selector.
fn selectors(count: usize) -> String {
    let mut css = "a,".repeat(count);
    css.pop();
    css.push_str("{font-weight:bold}");
    css
}

#[test]
fn documents_with_the_same_sheets_count_their_rules_once() {
    // One sheet of 1,001 rules, linked by MAX_STYLE_RULES / 1,000 documents: counted once
    // for each document, the rules would pass the limit.
    let mut css = String::new();
    for i in 0..1_001 {
        css.push_str(&format!(".c{i}{{font-weight:bold}}"));
    }
    let heads = vec![link("s.css"); MAX_STYLE_RULES / 1_000];
    let epub = book(&[("s.css", css.as_str())], &heads);
    assert_eq!(style_rules(&epub).unwrap(), 1_001);
    assert!(epub_bytes_to_mobi6(&epub, &MobiMeta::default()).is_ok());
}

#[test]
fn documents_with_the_same_style_element_count_its_rules_once() {
    let head = "<style>p{font-weight:bold} .c{font-style:italic}</style>".to_owned();
    let epub = book(&[], &vec![head; 3]);
    assert_eq!(style_rules(&epub).unwrap(), 2);
}

#[test]
fn each_distinct_list_of_sources_counts() {
    let s = selectors(MAX_STYLE_RULES / 2);
    let t = "p{font-style:italic}";
    let sheets = [("s.css", s.as_str()), ("t.css", t)];
    // s alone, then s with t: two lists of about half the limit each, and one more rule.
    let heads = vec![link("s.css"), format!("{}{}", link("s.css"), link("t.css"))];
    assert!(matches!(
        style_rules(&book(&sheets, &heads)),
        Err(ConvertError::Unsupported(_))
    ));
    // Both documents link s alone: one list.
    let heads = vec![link("s.css"), link("s.css")];
    assert_eq!(
        style_rules(&book(&sheets, &heads)).unwrap(),
        MAX_STYLE_RULES / 2
    );
}

#[test]
fn too_many_style_rules_in_one_sheet_refuse_the_book() {
    let css = selectors(MAX_STYLE_RULES + 1);
    let epub = book(&[("s.css", css.as_str())], &[link("s.css")]);
    assert!(matches!(
        epub_bytes_to_mobi6(&epub, &MobiMeta::default()),
        Err(ConvertError::Unsupported(_))
    ));
}

#[test]
fn too_many_style_rules_in_one_style_element_refuse_the_book() {
    let head = format!("<style>{}</style>", selectors(MAX_STYLE_RULES + 1));
    let epub = book(&[], &[head]);
    assert!(matches!(
        epub_bytes_to_mobi6(&epub, &MobiMeta::default()),
        Err(ConvertError::Unsupported(_))
    ));
}

#[test]
fn reading_rules_stops_at_the_limit() {
    // One block with a long list of selectors stops at the limit, not after the whole
    // list exists in memory.
    let mut rules = Vec::new();
    assert!(matches!(
        parse_rules(&selectors(1_000), &mut rules, 10),
        Err(ConvertError::Unsupported(_))
    ));
    assert_eq!(rules.len(), 10);
    // Up to the limit, the rules read.
    let mut rules = Vec::new();
    parse_rules(&selectors(10), &mut rules, 10).unwrap();
    assert_eq!(rules.len(), 10);
}

#[test]
fn a_spine_lists_each_file_once() {
    let a = xhtml("", "<p>a</p>");
    let b = xhtml("", "<p>b</p>");
    // `A.xhtml` names the file `a.xhtml` in other case.
    let epub = epub(
        &[("a.xhtml", a.as_str()), ("b.xhtml", b.as_str())],
        r#"<item id="a" href="a.xhtml" media-type="application/xhtml+xml"/><item id="A" href="A.xhtml" media-type="application/xhtml+xml"/><item id="b" href="b.xhtml" media-type="application/xhtml+xml"/>"#,
        r#"<itemref idref="a"/><itemref idref="b"/><itemref idref="a"/><itemref idref="A"/>"#,
    );
    let output = epub_bytes_to_mobi6(&epub, &MobiMeta::default()).unwrap();
    let chapters: Vec<&str> = output.sections.iter().map(|s| s.chapter.as_str()).collect();
    assert_eq!(chapters, ["OPS/a.xhtml", "OPS/b.xhtml"]);
}

#[test]
fn a_link_to_a_spine_document_in_other_case_finds_it() {
    let a = xhtml("", r#"<p><a href="B.XHTML">to b</a></p>"#);
    let b = xhtml("", "<p>b</p>");
    let epub = epub(
        &[("a.xhtml", a.as_str()), ("b.xhtml", b.as_str())],
        r#"<item id="a" href="a.xhtml" media-type="application/xhtml+xml"/><item id="b" href="b.xhtml" media-type="application/xhtml+xml"/>"#,
        r#"<itemref idref="a"/><itemref idref="b"/>"#,
    );
    let package = Package::read(&epub).unwrap();
    assert_eq!(
        package.target("OPS/a.xhtml", "B.XHTML"),
        Some(Target::Document(1))
    );
}

#[test]
fn end_tags_of_elements_that_are_not_open_change_nothing() {
    let (out, _) = written(&[], "", "<p><i>a</q>b</i>c</em></p>");
    assert!(out.contains("<p><i>ab</i>c</p>"), "{out}");
}
