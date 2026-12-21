// A cover over the cap is stored as a JPEG, and a transparent part becomes white: each
// colour channel `c` with the alpha `a` becomes `(c * a + 255 * (255 - a)) / 255`. For a
// grey of 200 at the alpha 64 that is 50 + 191 = 241. The surviving mutants give:
//
// - `/` with `*` (the division by 255): 191 (the result taken modulo 256).
// - `*` with `+` in `c * a`: 192.
// - `-` with `+` in `255 - a`: 369, stored as 113.
//
// A pixel that is fully opaque or fully transparent, or a channel of 0 or 255, gives the
// same value under the first mutant, so the test needs a part alpha and a mid grey.

use ryn_metadata::{Cover, MAX_COVER_SIDE, cap_cover};

fn png_rgba(width: u32, height: u32, rgba: [u8; 4]) -> Vec<u8> {
    let image = image::RgbaImage::from_pixel(width, height, image::Rgba(rgba));
    let mut encoded = std::io::Cursor::new(Vec::new());
    image
        .write_to(&mut encoded, image::ImageFormat::Png)
        .unwrap();
    encoded.into_inner()
}

/// A part-transparent grey cover over the cap becomes the grey on white, at the size of
/// the cap. The JPEG and the Lanczos filter move a flat colour by a few levels only; the
/// mutants move it by 49 levels or more.
#[test]
fn mut_a_part_transparent_cover_over_the_cap_is_backed_with_white() {
    let capped = cap_cover(Cover {
        bytes: png_rgba(1300, 26, [200, 200, 200, 64]),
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
        for channel in pixel {
            assert!(
                channel.abs_diff(241) <= 8,
                "the grey 200 at the alpha 64 on white is 241, not {channel} (pixel {x},{y}: {pixel:?})"
            );
        }
    }
}
