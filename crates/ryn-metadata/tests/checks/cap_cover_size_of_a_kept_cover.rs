use ryn_metadata::{Cover, cap_cover};

fn png(width: u32, height: u32) -> Vec<u8> {
    let image = image::RgbImage::from_pixel(width, height, image::Rgb([30, 90, 160]));
    let mut encoded = std::io::Cursor::new(Vec::new());
    image
        .write_to(&mut encoded, image::ImageFormat::Png)
        .unwrap();
    encoded.into_inner()
}

#[test]
fn mut_a_kept_cover_gets_the_size_of_its_image() {
    let bytes = png(30, 40);
    let capped = cap_cover(Cover {
        bytes: bytes.clone(),
        extension: "png".into(),
        width: 7,
        height: 9,
    })
    .expect("a small PNG is a cover");

    assert_eq!(capped.bytes, bytes, "the cover keeps its bytes");
    assert_eq!(capped.extension, "png");
    assert_eq!(capped.width, 30, "the width of the image");
    assert_eq!(capped.height, 40, "the height of the image");
}
