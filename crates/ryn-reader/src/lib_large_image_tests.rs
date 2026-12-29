use super::*;
use crate::test_book::{Book, png};

#[test]
fn an_image_that_takes_too_much_memory_when_it_decodes_does_not_show() {
    const RGBA_OF_16_BITS: [u8; 2] = [16, 6];
    let large = Book::of_picture("pic.png", &png((8000, 8000), RGBA_OF_16_BITS, &[]));
    assert_eq!(large.image("pic.png"), None, "512 MB of pixels");
    assert_eq!(large.image_files(), 0);
    let small = Book::of_picture("pic.png", &png((100, 100), RGBA_OF_16_BITS, &[]));
    assert!(small.image("pic.png").is_some(), "80 KB of pixels");
}

#[test]
fn a_tall_image_shows_within_the_largest_side_of_the_window() {
    let strip = ::image::GrayImage::from_fn(10, 20_000, |_, y| {
        ::image::Luma([if y < 10_000 { 40 } else { 200 }])
    });
    let mut png = std::io::Cursor::new(Vec::new());
    strip.write_to(&mut png, ::image::ImageFormat::Png).unwrap();
    let book = Book::of_picture("pic.png", &png.into_inner());
    let budget = Cell::new(MAX_CHAPTER_IMAGE_BYTES);
    let info = book.doc.image("c0.xhtml", "pic.png", &budget).unwrap();
    let cost = MAX_CHAPTER_IMAGE_BYTES - budget.get();
    assert!(
        cost >= 10 * 20_000,
        "to scale a picture costs its pixels: {cost}"
    );
    assert_eq!((info.width, info.height), (Some(10), Some(20_000)));
    let shown = ::image::open(&info.path).unwrap().into_luma8();
    assert_eq!(shown.dimensions(), (8, 16_384));
    assert_eq!(shown.get_pixel(4, 8_000).0, [40]);
    assert_eq!(shown.get_pixel(4, 8_400).0, [200]);
}
