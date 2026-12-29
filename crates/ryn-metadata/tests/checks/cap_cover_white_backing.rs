use ryn_metadata::{Cover, MAX_COVER_SIDE, cap_cover};

fn png_rgba(width: u32, height: u32, rgba: [u8; 4]) -> Vec<u8> {
    let image = image::RgbaImage::from_pixel(width, height, image::Rgba(rgba));
    let mut encoded = std::io::Cursor::new(Vec::new());
    image
        .write_to(&mut encoded, image::ImageFormat::Png)
        .unwrap();
    encoded.into_inner()
}

#[test]
fn mut_a_transparent_cover_over_the_cap_is_backed_with_white() {
    for (rgba, on_white) in [([200, 200, 200, 64], 241), ([30, 90, 160, 0], 255)] {
        let capped = cap_cover(Cover {
            bytes: png_rgba(1300, 26, rgba),
            extension: "png".into(),
            width: 1300,
            height: 26,
        })
        .expect("a PNG over the cap is a cover");

        assert_eq!(capped.extension, "jpg", "a cover over the cap is a JPEG");
        assert_eq!(capped.width, MAX_COVER_SIDE, "the long side is the cap");
        assert_eq!(capped.height, 24, "26 * 1200 / 1300");

        let decoded = image::load_from_memory(&capped.bytes)
            .expect("the capped cover decodes")
            .into_rgb8();
        assert_eq!(decoded.dimensions(), (1200, 24));
        for (x, y) in [(600, 12), (10, 3), (1190, 20)] {
            let pixel = decoded.get_pixel(x, y).0;
            assert!(
                pixel.iter().all(|channel| channel.abs_diff(on_white) <= 8),
                "{rgba:?} on white is {on_white}, not {pixel:?} at {x},{y}"
            );
        }
    }
}
