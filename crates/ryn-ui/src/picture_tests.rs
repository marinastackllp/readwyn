use super::*;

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

fn level(picture: &RenderImage, x: usize, y: usize) -> u8 {
    let width = picture.size(0).width.0 as usize;
    picture.as_bytes(0).unwrap()[(y * width + x) * 4]
}

#[test]
fn a_painted_picture_keeps_its_colours_on_the_screen() {
    let painted = image::RgbaImage::from_raw(2, 1, vec![1, 2, 3, 4, 5, 6, 7, 8]).unwrap();
    let picture = shown(painted);
    assert_eq!(size(&picture), (2, 1));
    assert_eq!(picture.as_bytes(0).unwrap(), [3, 2, 1, 4, 7, 6, 5, 8]);
}

#[test]
fn a_cover_is_cropped_at_its_centre() {
    assert_eq!(centre_part(290, 475, (2, 3)), (0, 20, 290, 435));
    assert_eq!(centre_part(400, 300, (2, 3)), (100, 0, 200, 300));
    assert_eq!(centre_part(320, 480, (2, 3)), (0, 0, 320, 480));
    assert_eq!(centre_part(1, 900, (2, 3)), (0, 449, 1, 2));
}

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
