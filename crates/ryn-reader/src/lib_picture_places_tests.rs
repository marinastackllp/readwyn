use ryn_api::RenderBlock;

use crate::test_book::Book;

const PLATE: &str = "<div><img src=\"plate.jpg\"/></div>";
const MISSING: &str = "<div><img src=\"none.jpg\"/></div>";

fn plates_and_end(body: &str) -> (Vec<u32>, u32) {
    let plate = ryn_fixtures::books::cover_jpeg([200, 30, 30], [30, 30, 200]);
    let files = [
        ("c0.xhtml", body.as_bytes()),
        ("plate.jpg", plate.as_slice()),
    ];
    let book = Book::open(&files);
    let chapter = book.doc.chapter(0).unwrap();
    let offsets = chapter.blocks.iter().filter_map(|block| match block {
        RenderBlock::Image(image) => Some(image.offset),
        _ => None,
    });
    (offsets.collect(), book.doc.chapter_lengths()[0])
}

#[test]
fn each_picture_after_the_last_text_has_its_own_place_before_the_end() {
    let three = PLATE.repeat(3);
    assert_eq!(plates_and_end(&three), (vec![0, 1, 2], 3));
    let after_text = format!("<p>Text</p>{three}");
    assert_eq!(plates_and_end(&after_text), (vec![5, 6, 7], 8));
}

#[test]
fn a_picture_before_a_text_keeps_the_place_of_that_text() {
    let body = format!("<p>Text</p>{PLATE}{PLATE}<p>More</p>");
    assert_eq!(plates_and_end(&body), (vec![5, 5], 9));
}

#[test]
fn a_picture_that_does_not_show_keeps_the_places_of_the_others() {
    let body = format!("{PLATE}{MISSING}{PLATE}");
    assert_eq!(plates_and_end(&body), (vec![0, 2], 3));
}

#[test]
fn a_chapter_without_text_and_pictures_has_an_end_after_its_start() {
    assert_eq!(plates_and_end("<p></p>"), (vec![], 1));
}
