use crate::book::open;
use ryn_fixtures::plain_book::{epub, package};

/// `size` chapters, `size` spine items without a file, and the last chapter, which `size` links of
/// the first chapter and `size` entries of the contents name.
fn book(size: usize) -> Vec<u8> {
    let folder = "d".repeat(100);
    let present: Vec<String> = (0..size).map(|i| format!("{folder}/c{i}.xhtml")).collect();
    let missing: Vec<String> = (0..size).map(|i| format!("{folder}/m{i}.xhtml")).collect();
    let spine = || {
        let names = present.iter().chain(&missing).map(String::as_str);
        names.chain(["last.xhtml"])
    };
    let nav = format!(
        "<nav epub:type=\"toc\"><ol>{}</ol></nav>",
        "<li><a href=\"last.xhtml\">Last</a></li>".repeat(size)
    );
    let links = format!(
        "<p>{}</p>",
        "<a href=\"../last.xhtml\">last</a> ".repeat(size)
    );
    let mut files: Vec<(&str, String)> = present
        .iter()
        .map(|name| (name.as_str(), "<p>Text.</p>".to_owned()))
        .collect();
    files[0].1 = links;
    files.push(("last.xhtml", "<p>The last chapter.</p>".to_owned()));
    files.push(("nav.xhtml", nav));
    files.push(("c.opf", package(spine().chain(["nav.xhtml"]), spine())));
    epub(&files)
}

#[test]
fn sec_a_long_spine_of_missing_files_opens_in_bounded_time() {
    ryn_test_rules::cpu::assert_linear(
        "the open of a book with a long spine, of which half has no file",
        200,
        |size| (book(size), size),
        |(book, size)| {
            let (_dir, doc) = open(&book);
            let last = 2 * size;
            assert_eq!(doc.chapters().len(), last + 1);
            assert_eq!(doc.chapter_lengths().len(), last + 1);
            assert_eq!(doc.chapter_index("last.xhtml"), Some(last));
            assert_eq!(doc.chapter_index(&doc.chapters()[size]), None);
            assert_eq!(doc.toc().len(), size);
            assert!(doc.toc().iter().all(|entry| entry.chapter as usize == last));
            doc.chapter(0).unwrap();
        },
    );
}
