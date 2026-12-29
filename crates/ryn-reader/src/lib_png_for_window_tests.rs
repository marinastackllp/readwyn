use super::*;
use crate::test_book::{Book, EMPTY_ZLIB, png};

const GREY_OF_8_BITS: [u8; 2] = [8, 0];

#[test]
fn a_png_with_a_colour_profile_goes_to_the_image_folder_without_it() {
    let profile = [b"zoo profile\0\0", EMPTY_ZLIB.as_slice()].concat();
    let picture = png((10, 10), GREY_OF_8_BITS, &[(b"iCCP", &profile)]);
    let book = Book::of_picture("pic.png", &picture);
    let shown = book.image("pic.png").unwrap();
    assert_eq!((shown.width, shown.height), (Some(10), Some(10)));
    assert_eq!(
        fs::read(&shown.path).unwrap(),
        png((10, 10), GREY_OF_8_BITS, &[])
    );
}

#[test]
fn a_png_without_a_colour_profile_keeps_its_bytes() {
    let picture = png((10, 10), GREY_OF_8_BITS, &[]);
    let book = Book::of_picture("pic.png", &picture);
    let shown = book.image("pic.png").unwrap();
    assert_eq!(fs::read(&shown.path).unwrap(), picture);
}
