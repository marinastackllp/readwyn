use super::*;

fn rect(x: u16, y: u16, width: u16, height: u16) -> Rect {
    Rect {
        x,
        y,
        width,
        height,
    }
}

#[test]
fn the_format_of_the_client_round_trips_through_its_bytes() {
    let bytes = PixelFormat::BGRX.to_bytes();
    assert_eq!(
        bytes,
        [32, 24, 0, 1, 0, 255, 0, 255, 0, 255, 16, 8, 0, 0, 0, 0]
    );
    assert_eq!(PixelFormat::from_bytes(&bytes), PixelFormat::BGRX);
}

#[test]
fn a_pixel_of_another_format_scales_each_colour_to_8_bits() {
    // RGB 565, big endian: red 0b11111, green 0b100000, blue 0.
    let format = PixelFormat {
        bits_per_pixel: 16,
        depth: 16,
        big_endian: true,
        true_colour: true,
        red_max: 31,
        green_max: 63,
        blue_max: 31,
        red_shift: 11,
        green_shift: 5,
        blue_shift: 0,
    };
    let value: u16 = (31 << 11) | (32 << 5);
    assert_eq!(format.rgb(&value.to_be_bytes()), [255, 130, 0]);
    let little = PixelFormat {
        big_endian: false,
        ..format
    };
    assert_eq!(little.rgb(&value.to_le_bytes()), [255, 130, 0]);
}

#[test]
fn a_raw_rectangle_writes_its_pixels_into_the_screen() {
    let mut fb = Framebuffer::new(4, 3);
    // Two pixels: red and blue, as blue, green, red, unused.
    fb.put_raw(
        rect(1, 2, 2, 1),
        PixelFormat::BGRX,
        &[0, 0, 255, 0, 255, 0, 0, 0],
    );
    let image = fb.image();
    assert_eq!(image.get_pixel(1, 2).0, [255, 0, 0]);
    assert_eq!(image.get_pixel(2, 2).0, [0, 0, 255]);
    assert_eq!(image.get_pixel(0, 2).0, [0, 0, 0]);
    assert_eq!(image.get_pixel(1, 1).0, [0, 0, 0]);
}

#[test]
fn copy_rect_copies_an_overlapping_area_intact() {
    let mut fb = Framebuffer::new(3, 3);
    let mut data = Vec::new();
    for v in 0..9u8 {
        data.extend_from_slice(&[v, v, v, 0]);
    }
    fb.put_raw(rect(0, 0, 3, 3), PixelFormat::BGRX, &data);
    // Down by one row: rows 0 and 1 go to rows 1 and 2.
    fb.copy_rect(rect(0, 1, 3, 2), 0, 0);
    let image = fb.image();
    let column: Vec<u8> = (0..3).map(|y| image.get_pixel(0, y).0[0]).collect();
    assert_eq!(column, [0, 0, 3]);
    fb.copy_rect(rect(0, 0, 3, 2), 0, 1);
    let image = fb.image();
    let column: Vec<u8> = (0..3).map(|y| image.get_pixel(0, y).0[0]).collect();
    assert_eq!(column, [0, 3, 3]);
}

#[test]
fn a_resize_gives_a_black_screen_of_the_new_size() {
    let mut fb = Framebuffer::new(2, 2);
    fb.put_raw(rect(0, 0, 1, 1), PixelFormat::BGRX, &[9, 9, 9, 0]);
    fb.resize(5, 4);
    assert_eq!((fb.width(), fb.height()), (5, 4));
    assert!(fb.image().pixels().all(|p| p.0 == [0, 0, 0]));
    assert!(fb.contains(rect(0, 0, 5, 4)));
    assert!(!fb.contains(rect(1, 0, 5, 4)));
}

/// A crop that is black but for the mouse pointer shows no window: a GNOME session showed
/// 37 such crops in a row on 2026-12-02.
#[test]
fn a_crop_that_is_black_but_for_the_pointer_shows_no_window() {
    let mut crop = image::RgbImage::new(400, 200);
    for y in 40..60 {
        for x in 90..102 {
            crop.put_pixel(x, y, image::Rgb([255, 255, 255]));
        }
    }
    assert!(shows_no_window(&crop));
    // The black of that session was (0, 0, 1).
    let near = image::RgbImage::from_pixel(400, 200, image::Rgb([0, 0, 1]));
    assert!(shows_no_window(&near));
    // The darkest window of the app (the Dark theme) is not pure black.
    let dark = image::RgbImage::from_pixel(200, 100, image::Rgb([28, 27, 31]));
    assert!(!shows_no_window(&dark));
    // A black picture inside a window still leaves the window around it.
    let mut window = dark.clone();
    for y in 10..90 {
        for x in 10..190 {
            window.put_pixel(x, y, image::Rgb([0, 0, 0]));
        }
    }
    assert!(!shows_no_window(&window));
}

#[test]
fn a_screen_is_black_until_one_pixel_has_a_colour() {
    let mut fb = Framebuffer::new(3, 2);
    assert!(fb.is_black());
    fb.put_raw(rect(2, 1, 1, 1), PixelFormat::BGRX, &[0, 1, 0, 0]);
    assert!(!fb.is_black());
}

#[test]
fn the_png_holds_the_pixels_of_the_screen() {
    let mut fb = Framebuffer::new(3, 2);
    fb.put_raw(rect(2, 1, 1, 1), PixelFormat::BGRX, &[30, 20, 10, 0]);
    let dir = std::env::temp_dir().join(format!("ryn-vnc-png-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("shot.png");
    fb.save_png(&path).unwrap();
    let read = image::open(&path).unwrap().to_rgb8();
    assert_eq!(read.dimensions(), (3, 2));
    assert_eq!(read.get_pixel(2, 1).0, [10, 20, 30]);
    assert_eq!(read.get_pixel(0, 0).0, [0, 0, 0]);
}
