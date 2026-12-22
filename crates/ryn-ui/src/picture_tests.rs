use super::*;

/// A picture of `width` by `height` pixels, in the byte order of GPUI: `of` gives the grey
/// level of each pixel.
fn grey(width: u32, height: u32, of: impl Fn(u32, u32) -> u8) -> Arc<RenderImage> {
    let picture = image::RgbaImage::from_fn(width, height, |x, y| {
        let level = of(x, y);
        image::Rgba([level, level, level, 255])
    });
    Arc::new(RenderImage::new(smallvec::smallvec![image::Frame::new(
        picture
    )]))
}

fn size(picture: &RenderImage) -> (i32, i32) {
    let size = picture.size(0);
    (size.width.0, size.height.0)
}

/// The grey level of the pixel at `x`, `y`.
fn level(picture: &RenderImage, x: usize, y: usize) -> u8 {
    let width = picture.size(0).width.0 as usize;
    picture.as_bytes(0).unwrap()[(y * width + x) * 4]
}

#[test]
fn a_cover_is_cropped_at_its_centre() {
    // Too tall: a cover of 290 by 475 shows its 435 rows in the middle.
    assert_eq!(centre_part(290, 475, (2, 3)), (0, 20, 290, 435));
    // Too wide: a cover of 400 by 300 shows its 200 columns in the middle.
    assert_eq!(centre_part(400, 300, (2, 3)), (100, 0, 200, 300));
    assert_eq!(centre_part(320, 480, (2, 3)), (0, 0, 320, 480));
    // A picture of one line keeps one pixel.
    assert_eq!(centre_part(1, 900, (2, 3)), (0, 449, 1, 2));
}

/// GPUI rounds the corners of the whole picture. So the picture of a cover has the shape of
/// its box: the corners of a picture that the box clips stay square.
#[test]
fn the_picture_of_a_cover_has_the_shape_of_its_box() {
    let wide = grey(
        400,
        300,
        |x, _| if (100..300).contains(&x) { 200 } else { 0 },
    );
    let cover = fitted(wide, Fit::COVER);
    assert_eq!(size(&cover), (200, 300));
    assert_eq!((level(&cover, 0, 0), level(&cover, 199, 299)), (200, 200));
}

#[test]
fn a_cover_of_the_right_shape_and_size_is_not_copied() {
    let picture = grey(320, 480, |_, _| 9);
    assert!(Arc::ptr_eq(&fitted(picture.clone(), Fit::COVER), &picture));
}

/// Lines of one pixel on a grid thumbnail become an even grey on a small cover. GPUI takes
/// single pixels of a picture without mipmaps: black and white dots.
#[test]
fn a_small_cover_takes_each_pixel_of_its_file() {
    let lines = grey(320, 480, |_, y| if y % 2 == 0 { 0 } else { 255 });
    let small = fitted(
        lines,
        Fit::Fill {
            width: 28,
            height: 42,
        },
    );
    assert_eq!(size(&small), (28, 42));
    for y in 0..42 {
        let level = level(&small, 14, y);
        assert!(
            (112..=143).contains(&level),
            "row {y} has the level {level}"
        );
    }
}

#[test]
fn a_contained_picture_keeps_its_shape_and_never_grows() {
    let fit = Fit::Contain {
        width: 100,
        height: 100,
    };
    assert_eq!(size(&fitted(grey(400, 200, |_, _| 0), fit)), (100, 50));
    assert_eq!(size(&fitted(grey(40, 20, |_, _| 0), fit)), (40, 20));
}

#[test]
fn a_length_takes_whole_pixels_of_the_window() {
    assert_eq!(pixels(28., 1.), 28);
    assert_eq!(pixels(28., 1.25), 35);
    assert_eq!(pixels(33., 1.25), 42);
    assert_eq!(pixels(0., 2.), 1);
}
