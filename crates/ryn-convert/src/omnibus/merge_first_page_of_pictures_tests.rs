//! "Start each book with its cover" off drops only a page that holds one image and nothing
//! else. A first page of an art book, of a scanned book, or with a film stays, with its
//! images and its entry in the table of contents.

use std::collections::BTreeMap;

use ryn_fixtures::books::{BookSpec, cover_jpeg, epub};

use super::*;

const FIRST: &str = "book-1/OEBPS/text/chapter1.xhtml";

/// A book whose first page is `page` and has no text. It holds three images.
fn pictures(page: &str, later: bool) -> BookSpec {
    let mut spec = BookSpec::new("Plates", "An Author");
    spec.chapters = vec![Vec::new()];
    spec.toc = vec![(0, "The plates".into())];
    if later {
        spec.chapters.push(vec!["The words of the plates.".into()]);
        spec.toc.push((1, "The words".into()));
    }
    spec.blocks = vec![(0, 0, page.to_owned())];
    spec.images = (1u8..=3)
        .map(|n| (format!("p{n}.jpg"), cover_jpeg([n * 60, 0, 0], [0, n, 0])))
        .collect();
    spec
}

/// The text files of `first` merged with another book.
fn merged(first: BookSpec, cover_pages: bool) -> Result<BTreeMap<String, String>, ConvertError> {
    let books = [first, BookSpec::new("Other", "Another Author")].map(|spec| MergeBook {
        epub: epub(&spec),
        title: spec.title.clone(),
        cover: Some(cover_jpeg([9, 9, 9], [1, 1, 1])),
    });
    let options = MergeOptions {
        cover_pages,
        ..MergeOptions::default()
    };
    let bytes = merge(&books, &options)?;
    let mut zip = zip::ZipArchive::new(std::io::Cursor::new(bytes)).unwrap();
    Ok((0..zip.len())
        .map(|i| {
            let mut entry = zip.by_index(i).unwrap();
            let mut data = Vec::new();
            std::io::Read::read_to_end(&mut entry, &mut data).unwrap();
            (
                entry.name().to_owned(),
                String::from_utf8_lossy(&data).into_owned(),
            )
        })
        .collect())
}

const SCANS: &str = "<div><img src=\"../images/p1.jpg\" alt=\"\"/><img src=\"../images/p2.jpg\" alt=\"\"/><img src=\"../images/p3.jpg\" alt=\"\"/></div>";

#[test]
fn a_first_page_of_several_pictures_stays_in_a_merge_without_cover_pages() {
    let files = merged(pictures(SCANS, true), false).unwrap();
    let page = files.get(FIRST).expect("the page of the pictures");
    assert_eq!(page.matches("<img").count(), 3, "{page}");
    let opf = &files["content.opf"];
    assert!(opf.contains("<itemref idref=\"b1-c0\""), "{opf}");
    let nav = &files["nav.xhtml"];
    assert!(nav.contains(">The plates</a>"), "{nav}");
}

#[test]
fn a_book_that_is_one_page_of_several_pictures_merges_without_cover_pages() {
    let files = merged(pictures(SCANS, false), false).unwrap();
    assert!(files.contains_key(FIRST), "{:?}", files.keys());
}

#[test]
fn a_book_that_starts_with_several_pictures_gets_its_cover_page() {
    let files = merged(pictures(SCANS, true), true).unwrap();
    assert!(files.contains_key("cover-1.xhtml"), "{:?}", files.keys());
    assert!(files.contains_key(FIRST), "{:?}", files.keys());
}

#[test]
fn only_a_page_with_one_image_and_nothing_else_is_a_cover_page() {
    let image = "<img src=\"../images/p1.jpg\" alt=\"\"/>";
    let drawn = "<svg xmlns=\"http://www.w3.org/2000/svg\"><path d=\"M0 0L9 9\"/></svg>";
    let page =
        |body: &str| format!("<html><head><title>T</title></head><body>{body}</body></html>");
    let covers = [
        image.to_owned(),
        format!("<div><a href=\"../images/p1.jpg\">{image}</a></div>"),
        "<svg xmlns:xlink=\"http://www.w3.org/1999/xlink\"><image xlink:href=\"../images/p1.jpg\"/></svg>".to_owned(),
        "<svg:svg><svg:g><svg:image href=\"../images/p1.jpg\"/></svg:g></svg:svg>".to_owned(),
        "<object data=\"../images/p1.svg\"></object>".to_owned(),
        "<div style=\"background-image: url(../images/p1.jpg)\"></div>".to_owned(),
    ];
    for body in covers {
        assert!(is_cover_page(&page(&body), "OEBPS/text/c.xhtml"), "{body}");
    }
    let others = [
        SCANS.to_owned(),
        // The same picture two times, a picture of a type that has no known extension, and
        // a picture in the page itself.
        format!("{image}{image}"),
        format!("{image}<img src=\"../images/p2.avif\" alt=\"\"/>"),
        format!("{image}<img src=\"data:image/png;base64,AAAA\" alt=\"\"/>"),
        "<svg><image href=\"../images/p1.jpg\"/><image href=\"../images/p2.jpg\"/></svg>".to_owned(),
        format!("{image}{drawn}"),
        format!("{drawn}{image}"),
        "<div style=\"background-image: url(../images/p1.jpg)\"></div><div style=\"background-image: url(../images/p2.jpg)\"></div>".to_owned(),
        "<video src=\"../film.mp4\" poster=\"../images/p1.jpg\"></video>".to_owned(),
        format!("{image}<audio src=\"../song.mp3\"></audio>"),
        format!("{image}<p>Words</p>"),
        String::new(),
    ];
    for body in others {
        assert!(!is_cover_page(&page(&body), "OEBPS/text/c.xhtml"), "{body}");
    }
}
