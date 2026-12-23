//! A merge writes no markup of a source book into an attribute, and the merged book
//! holds no script and no remote resource.

use ryn_fixtures::books::{BookSpec, cover_jpeg, epub};

use super::*;

#[test]
fn the_language_of_a_source_book_stays_inside_its_attribute() {
    let page = cover_page("T", "cover-1.jpg", Some("en\" onload=\"alert(1)"));
    assert!(
        page.contains(" xml:lang=\"en&quot; onload=&quot;alert(1)\""),
        "{page}"
    );
    assert!(!page.contains("\" onload=\""), "{page}");
}

#[test]
fn a_cover_page_holds_no_control_character() {
    let page = cover_page("T\u{1}", "cover-1.jpg", Some("en\0"));
    assert!(page.chars().all(escape::is_xml_char), "{page:?}");
    assert!(page.contains(" xml:lang=\"en\" lang=\"en\""), "{page}");
}

fn entries(bytes: &[u8]) -> Vec<(String, String)> {
    let mut zip = zip::ZipArchive::new(std::io::Cursor::new(bytes.to_vec())).unwrap();
    (0..zip.len())
        .map(|i| {
            let mut entry = zip.by_index(i).unwrap();
            let mut data = Vec::new();
            std::io::Read::read_to_end(&mut entry, &mut data).unwrap();
            (
                entry.name().to_owned(),
                String::from_utf8_lossy(&data).into_owned(),
            )
        })
        .collect()
}

#[test]
fn a_merged_book_holds_no_script_and_no_remote_resource() {
    let mut hostile = BookSpec::new("Hostile", "An Author");
    hostile.language = "en\" onload=\"alert(1)".to_owned();
    hostile.markup = true;
    hostile.chapters = vec![vec![
        "<span onclick=\"alert(1)\">Visible text.</span>".to_owned(),
    ]];
    hostile.blocks = vec![(
        0,
        1,
        "<script>alert('ZOO-RAN')</script><iframe src=\"https://zoo.invalid/f\"></iframe><p><a href=\"javascript:alert(1)\">link</a></p>"
            .to_owned(),
    )];
    hostile.css = Some("@import url(https://zoo.invalid/a.css);\np { color: red; }\n".to_owned());
    hostile.cover = Some(cover_jpeg([1, 2, 3], [4, 5, 6]));
    let other = BookSpec::new("Other", "Another Author");
    let books = [hostile, other].map(|spec| MergeBook {
        epub: epub(&spec),
        title: spec.title.clone(),
        cover: None,
    });
    let options = MergeOptions {
        book: NewBook {
            title: "Merged".into(),
            authors: vec!["An Author".into()],
            series: None,
            uid: "urn:uuid:merged".into(),
        },
        cover: None,
        cover_pages: true,
    };
    let merged = merge(&books, &options).unwrap();
    let all = entries(&merged);
    assert!(all.iter().any(|(_, text)| text.contains("Visible text.")));
    for (name, text) in &all {
        for gone in [
            "<script",
            "ZOO-RAN",
            "onclick",
            "<iframe",
            "zoo.invalid",
            "javascript:",
        ] {
            assert!(!text.contains(gone), "{gone} in {name}: {text}");
        }
        // The package document holds the language as the text of `dc:language`, where a
        // quote is only a character. Every attribute escapes it.
        if !name.ends_with(".opf") {
            assert!(!text.contains("onload=\""), "onload in {name}: {text}");
        }
    }
    let cover = &all
        .iter()
        .find(|(name, _)| name == "cover-1.xhtml")
        .expect("the cover page of the first book")
        .1;
    assert!(
        cover.contains("xml:lang=\"en&quot; onload=&quot;alert(1)\""),
        "{cover}"
    );
}
