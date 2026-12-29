use super::*;

#[test]
fn resolves_hrefs() {
    assert_eq!(
        resolve_href("OEBPS/", "text/ch1.xhtml"),
        "OEBPS/text/ch1.xhtml"
    );
    assert_eq!(
        resolve_href("OEBPS/text/", "../img/a.jpg"),
        "OEBPS/img/a.jpg"
    );
    assert_eq!(resolve_href("", "./a%20b.xhtml#frag"), "a b.xhtml");
    assert_eq!(resolve_href("OPS/", "/root.xhtml"), "root.xhtml");
    assert_eq!(resolve_href("", "../../x"), "x");
    assert_eq!(resolve_href("", "%E0%AE%85.xhtml"), "அ.xhtml");
    assert_eq!(resolve_href("", "bad%zz%"), "bad%zz%");
}

#[test]
fn an_href_keeps_a_plus_and_each_broken_escape() {
    assert_eq!(resolve_href("", ""), "");
    assert_eq!(resolve_href("", "a+b.xhtml"), "a+b.xhtml");
    assert_eq!(resolve_href("", "a%+41.xhtml"), "a%+41.xhtml");
    assert_eq!(resolve_href("", "a%4"), "a%4");
    assert_eq!(resolve_href("", "a%é.xhtml"), "a%é.xhtml");
    assert_eq!(resolve_href("", "%ff.xhtml"), "\u{fffd}.xhtml");
}

fn write_epub(opf: &str, entries: &[(&str, &[u8])]) -> (tempfile::TempDir, std::path::PathBuf) {
    write_epub_at("OPS/package.opf", opf, entries)
}

fn write_epub_at(
    opf_path: &str,
    opf: &str,
    entries: &[(&str, &[u8])],
) -> (tempfile::TempDir, std::path::PathBuf) {
    use std::io::Write;
    let container = format!(
        r#"<container><rootfiles>
<rootfile full-path="{opf_path}" media-type="application/oebps-package+xml"/>
</rootfiles></container>"#
    );
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("book.epub");
    let mut zip = zip::ZipWriter::new(std::fs::File::create(&path).unwrap());
    let options = zip::write::SimpleFileOptions::default();
    zip.start_file("META-INF/container.xml", options).unwrap();
    zip.write_all(container.as_bytes()).unwrap();
    zip.start_file(opf_path, options).unwrap();
    zip.write_all(opf.as_bytes()).unwrap();
    for (name, bytes) in entries {
        zip.start_file(*name, options).unwrap();
        zip.write_all(bytes).unwrap();
    }
    zip.finish().unwrap();
    (dir, path)
}

#[test]
fn an_entry_name_matches_in_any_ascii_case() {
    let opf = r#"<package version="3.0"><manifest/><spine/></package>"#;
    let (_dir, path) = write_epub(
        opf,
        &[
            ("OPS/text/CH1.xhtml", b"<p>One</p>".as_slice()),
            ("OPS/TEXT/ch1.XHTML", b"<p>Two</p>".as_slice()),
        ],
    );
    let mut book = Book::open(&path).unwrap();
    assert_eq!(
        book.read_entry("OPS/TEXT/ch1.XHTML").unwrap().as_deref(),
        Some(&b"<p>Two</p>"[..])
    );
    assert_eq!(
        book.read_entry("OPS/Text/Ch1.xhtml").unwrap().as_deref(),
        Some(&b"<p>One</p>"[..])
    );
    assert_eq!(book.read_entry("OPS/none.xhtml").unwrap(), None);
}

#[test]
fn an_itemref_names_the_first_item_with_its_id() {
    let opf = r#"<package version="3.0"><manifest>
<item id="a" href="a.xhtml" media-type="application/xhtml+xml"/>
<item id="a" href="b.xhtml" media-type="application/xhtml+xml"/>
<item id="img" href="i.png" media-type="image/png"/>
<item id="img" href="c.xhtml" media-type="application/xhtml+xml"/>
<item id="d" href="d.htm"/>
</manifest><spine><itemref idref="a"/><itemref idref="img"/><itemref idref="missing"/>
<itemref idref="d"/><itemref idref="a"/></spine></package>"#;
    let (_dir, path) = write_epub(opf, &[]);
    let book = Book::open(&path).unwrap();
    assert_eq!(
        book.spine_documents(),
        ["OPS/a.xhtml", "OPS/d.htm", "OPS/a.xhtml"]
    );
}

#[test]
fn a_document_that_the_spine_repeats_gives_its_text_once_within_the_limit() {
    let opf = r#"<package version="3.0"><manifest>
<item id="a" href="a.xhtml" media-type="application/xhtml+xml"/>
<item id="b" href="b.xhtml" media-type="application/xhtml+xml"/>
</manifest><spine><itemref idref="a"/><itemref idref="b"/><itemref idref="a"/></spine></package>"#;
    let (_dir, path) = write_epub(
        opf,
        &[
            (
                "OPS/a.xhtml",
                b"<html><body><p>Alpha</p></body></html>".as_slice(),
            ),
            (
                "OPS/b.xhtml",
                b"<html><body><p>Beta</p></body></html>".as_slice(),
            ),
        ],
    );
    // The two documents have 75 bytes: a second read of the first one goes over 100.
    assert_eq!(extract_text_within(&path, 100).unwrap(), "Alpha\nBeta");

    let text = |limit: usize| text_of(Book::open(&path).unwrap(), 100, limit);
    assert_eq!(text(10).unwrap(), "Alpha\nBeta");
    assert!(matches!(text(9), Err(FormatError::Unsupported(_))));
}

#[test]
fn an_item_with_a_very_long_href_is_left_out() {
    let long = "x".repeat(MAX_HREF_SIZE + 1) + ".xhtml";
    let opf = format!(
        r#"<package version="3.0"><manifest>
<item id="long" href="{long}" media-type="application/xhtml+xml"/>
<item id="a" href="a.xhtml" media-type="application/xhtml+xml"/>
</manifest><spine><itemref idref="long"/><itemref idref="a"/></spine></package>"#
    );
    let (_dir, path) = write_epub(&opf, &[]);
    let book = Book::open(&path).unwrap();
    assert_eq!(book.spine_documents(), ["OPS/a.xhtml"]);
}

#[test]
fn an_item_in_a_very_long_folder_is_left_out() {
    let folder = "f".repeat(MAX_HREF_SIZE);
    let opf_path = format!("{folder}/package.opf");
    let opf = r#"<package version="3.0"><manifest>
<item id="a" href="a.xhtml" media-type="application/xhtml+xml"/>
<item id="up" href="../b.xhtml" media-type="application/xhtml+xml"/>
</manifest><spine><itemref idref="a"/><itemref idref="up"/><itemref idref="a"/></spine></package>"#;
    let (_dir, path) = write_epub_at(&opf_path, opf, &[]);
    let book = Book::open(&path).unwrap();
    assert_eq!(book.spine_documents(), ["b.xhtml"]);
    assert_eq!(book.html_documents(), ["b.xhtml"]);
}

#[test]
fn the_cover_reads_each_entry_once_and_only_an_image_in_full() {
    let name = "cover-image-file";
    let variants: Vec<String> = (0u32..300)
        .map(|mask| {
            let stem: String = name
                .chars()
                .enumerate()
                .map(|(i, c)| {
                    if mask & (1 << (i % 16)) != 0 {
                        c.to_ascii_uppercase()
                    } else {
                        c
                    }
                })
                .collect();
            format!("{stem}.bin")
        })
        .collect();
    let mut opf = String::from(r#"<package version="3.0"><metadata/><manifest>"#);
    for (i, href) in variants.iter().enumerate() {
        opf.push_str(&format!(
            r#"<item id="c{i}" href="{href}" media-type="image/png" properties="cover-image"/>"#
        ));
    }
    opf.push_str(
        r#"<item id="real" href="real.png" media-type="image/png" properties="cover-image"/>"#,
    );
    opf.push_str("</manifest><spine/></package>");
    let large = vec![b'x'; 2 * 1024 * 1024];
    let mut image = Vec::new();
    image::GrayImage::new(1, 1)
        .write_to(
            &mut std::io::Cursor::new(&mut image),
            image::ImageFormat::Png,
        )
        .unwrap();
    let (_dir, path) = write_epub(
        &opf,
        &[
            ("OPS/cover-image-file.bin", large.as_slice()),
            ("OPS/real.png", image.as_slice()),
        ],
    );
    let cover = ryn_test_rules::cpu::within(
        std::time::Duration::from_millis(500),
        "the cover of many candidates of one large entry",
        move || read_metadata(&path).unwrap().cover,
    )
    .expect("the image after the other candidates");
    assert_eq!(cover.bytes, image);
    assert_eq!(cover.extension, "png");
}

#[test]
fn the_spine_reads_each_entry_once_and_only_an_image_in_full() {
    let variants: Vec<String> = (0u32..300)
        .map(|mask| {
            let stem: String = "spine-file"
                .chars()
                .enumerate()
                .map(|(i, c)| {
                    if mask & (1 << (i % 11)) != 0 {
                        c.to_ascii_uppercase()
                    } else {
                        c
                    }
                })
                .collect();
            format!("{stem}.bin")
        })
        .collect();
    let mut opf = String::from(r#"<package version="3.0"><metadata/><manifest>"#);
    for (i, href) in variants.iter().enumerate() {
        opf.push_str(&format!(
            r#"<item id="s{i}" href="{href}" media-type="image/png"/>"#
        ));
    }
    opf.push_str(r#"<item id="real" href="real-spine.png" media-type="image/png"/>"#);
    opf.push_str("</manifest><spine/></package>");
    let large = vec![b'x'; 2 * 1024 * 1024];
    let mut png = std::io::Cursor::new(Vec::new());
    image::RgbImage::from_pixel(10, 40, image::Rgb([1, 2, 3]))
        .write_to(&mut png, image::ImageFormat::Png)
        .unwrap();
    let png = png.into_inner();
    let (_dir, path) = write_epub(
        &opf,
        &[
            ("OPS/spine-file.bin", large.as_slice()),
            ("OPS/real-spine.png", png.as_slice()),
        ],
    );
    let spine = ryn_test_rules::cpu::within(
        std::time::Duration::from_millis(500),
        "the spine of many candidates of one large entry",
        move || read_spine(&path).unwrap(),
    )
    .expect("the image after the others");
    assert_eq!(spine.bytes, png);
    assert_eq!((spine.width, spine.height), (10, 40));
}

#[test]
fn the_word_spine_stands_alone() {
    assert!(holds_word("spine", "spine"));
    assert!(holds_word("img_SPINE.jpg", "spine"));
    assert!(holds_word("spine2", "spine"));
    assert!(holds_word("spinespine-x spine", "spine"));
    assert!(!holds_word("spines", "spine"));
    assert!(!holds_word("inspine", "spine"));
    assert!(!holds_word("éspine", "spine"));
}

#[test]
fn the_metadata_lists_are_distinct_and_keep_at_most_the_limit() {
    let mut opf = String::from(
        r#"<package version="2.0"><metadata><dc:title>T</dc:title><dc:subject>s0</dc:subject>"#,
    );
    for i in 0..MAX_METADATA_LIST + 5 {
        opf.push_str(&format!(
            "<dc:subject>s{i}</dc:subject><dc:creator>c{i}</dc:creator>\
             <dc:contributor role=\"trl\">t{i}</dc:contributor>"
        ));
    }
    opf.push_str("</metadata><manifest/><spine/></package>");
    let (_dir, path) = write_epub(&opf, &[]);
    let meta = read_metadata(&path).unwrap();
    assert_eq!(meta.subjects.len(), MAX_METADATA_LIST);
    assert_eq!(meta.subjects[..3], ["s0", "s1", "s2"]);
    assert_eq!(meta.authors.len(), MAX_METADATA_LIST);
    assert_eq!(meta.authors[0], "c0");
    let translators = Book::open(&path).unwrap().work_details().translators;
    assert_eq!(translators.len(), MAX_METADATA_LIST);
}

#[test]
fn a_package_file_larger_than_the_limit_is_unsupported() {
    let opf = format!(
        "<package version=\"3.0\">{}</package>",
        " ".repeat(MAX_PACKAGE_SIZE as usize)
    );
    let (_dir, path) = write_epub(&opf, &[]);
    assert!(matches!(
        Book::open(&path),
        Err(FormatError::Unsupported(_))
    ));
}

#[test]
fn a_creator_with_several_roles_is_an_author_if_one_of_them_is_author() {
    let opf = r##"<package version="3.0"><metadata>
<dc:creator id="c1">Ann Artist</dc:creator>
<meta refines="#c1" property="role" scheme="marc:relators">ill</meta>
<meta refines="#c1" property="role" scheme="marc:relators">aut</meta>
<dc:creator id="c2">Bob Writer</dc:creator>
<meta refines="#c2" property="role" scheme="marc:relators">aut</meta>
<dc:creator id="c3">Cid Editor</dc:creator>
<meta refines="#c3" property="role" scheme="marc:relators">edt</meta>
<meta refines="#c3" property="role" scheme="marc:relators">trl</meta>
</metadata><manifest/><spine/></package>"##;
    let (_dir, path) = write_epub(opf, &[]);
    assert_eq!(
        read_metadata(&path).unwrap().authors,
        ["Ann Artist", "Bob Writer"]
    );
}

#[test]
fn a_date_of_modification_is_not_the_published_date() {
    let pubdate = |dates: &str| {
        let opf = format!(
            r#"<package version="2.0"><metadata>{dates}</metadata><manifest/><spine/></package>"#
        );
        let (_dir, path) = write_epub(&opf, &[]);
        read_metadata(&path).unwrap().pubdate
    };
    let modified = r#"<dc:date opf:event="modification">2021-07-04</dc:date>"#;
    let created = r#"<dc:date opf:event="creation">2019-02-03</dc:date>"#;
    let published = r#"<dc:date opf:event="original-publication">1935-01-01</dc:date>"#;
    assert_eq!(pubdate(modified), None);
    assert_eq!(
        pubdate(&format!("{modified}{created}")).as_deref(),
        Some("2019-02-03")
    );
    assert_eq!(
        pubdate(&format!("{modified}{created}{published}")).as_deref(),
        Some("1935-01-01")
    );
    assert_eq!(
        pubdate("<dc:date>1935</dc:date>").as_deref(),
        Some("1935-01-01")
    );
}

#[test]
fn a_cover_meta_with_a_file_name_does_not_name_a_file_whose_name_only_ends_with_it() {
    let png = |side: u32| {
        let mut bytes = std::io::Cursor::new(Vec::new());
        image::RgbImage::new(side, side)
            .write_to(&mut bytes, image::ImageFormat::Png)
            .unwrap();
        bytes.into_inner()
    };
    let (back, front) = (png(2), png(3));
    let cover = |content: &str| {
        let opf = format!(
            r#"<package version="2.0"><metadata><meta name="cover" content="{content}"/></metadata><manifest>
<item id="img1" href="Images/backcover.png" media-type="image/png"/>
<item id="img2" href="Images/cover.png" media-type="image/png"/></manifest><spine/></package>"#
        );
        let images = [
            ("OPS/Images/backcover.png", back.as_slice()),
            ("OPS/Images/cover.png", front.as_slice()),
        ];
        let (_dir, path) = write_epub(&opf, &images);
        read_metadata(&path).unwrap().cover.unwrap().bytes
    };
    for content in [
        "cover.png",
        "Images/cover.png",
        "./Images/cover.png",
        "OPS/Images/cover.png",
    ] {
        assert!(cover(content) == front, "{content}");
    }
    assert!(cover("Images/backcover.png") == back);
}
