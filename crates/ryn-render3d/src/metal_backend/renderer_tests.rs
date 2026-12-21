use super::*;

#[test]
fn a_grey_image_is_kept_in_one_channel_and_a_colour_image_is_not() {
    let image = |rgba: Vec<u8>| crate::Texture {
        width: 2,
        height: 1,
        rgba,
        color_space: ColorSpace::Srgb,
        compressed: None,
    };
    assert!(is_grey(&image(vec![9, 9, 9, 255, 200, 200, 200, 255])));
    assert!(!is_grey(&image(vec![9, 9, 9, 255, 200, 201, 200, 255])));
    assert!(!is_grey(&image(vec![9, 9, 9, 255, 200, 200, 200, 128])));
}
