//! The books of a split hold no script and no remote resource (`docs/security.md`, "Files
//! that the app writes from a book").

use ryn_fixtures::books::{BookSpec, epub};

use super::*;

fn new_book(title: &str) -> NewBook {
    NewBook {
        title: title.into(),
        authors: vec!["An Author".into()],
        series: None,
        uid: format!("urn:uuid:{title}"),
    }
}

#[test]
fn the_books_of_a_split_hold_no_script_and_no_remote_resource() {
    let mut spec = BookSpec::new("Hostile", "An Author");
    spec.markup = true;
    spec.chapters = vec![
        vec!["First part.".to_owned()],
        vec!["<span onclick=\"alert(1)\">Second part.</span>".to_owned()],
    ];
    spec.toc = vec![(0, "One".into()), (1, "Two".into())];
    spec.blocks = vec![(
        1,
        1,
        "<script>alert('ZOO-RAN')</script><form action=\"https://zoo.invalid/post\"><p>Form text.</p></form><p><img src=\"https://zoo.invalid/a.png\" alt=\"\"/></p>"
            .to_owned(),
    )];
    let options = SplitOptions {
        parts: vec![
            SplitPart {
                entry: 0,
                book: new_book("One"),
            },
            SplitPart {
                entry: 1,
                book: new_book("Two"),
            },
        ],
    };
    let books = split(&epub(&spec), &options).unwrap();
    assert_eq!(books.len(), 2);
    let mut zip = zip::ZipArchive::new(std::io::Cursor::new(books[1].clone())).unwrap();
    let mut chapter = String::new();
    std::io::Read::read_to_string(
        &mut zip.by_name("OEBPS/text/chapter2.xhtml").unwrap(),
        &mut chapter,
    )
    .unwrap();
    assert!(chapter.contains("Second part.") && chapter.contains("Form text."));
    for gone in ["<script", "ZOO-RAN", "onclick", "<form", "zoo.invalid"] {
        assert!(!chapter.contains(gone), "{gone} in {chapter}");
    }
    let mut opf = String::new();
    std::io::Read::read_to_string(&mut zip.by_name("OEBPS/content.opf").unwrap(), &mut opf)
        .unwrap();
    assert!(!opf.contains("scripted"), "{opf}");
}
