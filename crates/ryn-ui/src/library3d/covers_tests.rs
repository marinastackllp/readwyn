use super::*;
use std::sync::Mutex;

fn png(width: u32, height: u32, rgba: [u8; 4]) -> Vec<u8> {
    let image = image::RgbaImage::from_pixel(width, height, image::Rgba(rgba));
    let mut bytes = std::io::Cursor::new(Vec::new());
    image.write_to(&mut bytes, image::ImageFormat::Png).unwrap();
    bytes.into_inner()
}

#[test]
fn a_cover_decodes_into_rgba8_rows_from_the_top() {
    let mut image = image::RgbaImage::from_pixel(2, 3, image::Rgba([0, 0, 0, 255]));
    image.put_pixel(0, 0, image::Rgba([255, 10, 20, 255]));
    let mut png_bytes = std::io::Cursor::new(Vec::new());
    image
        .write_to(&mut png_bytes, image::ImageFormat::Png)
        .unwrap();
    let texture = decode(png_bytes.get_ref()).unwrap();
    assert_eq!((texture.width, texture.height), (2, 3));
    assert_eq!(texture.color_space, ColorSpace::Srgb);
    assert_eq!(texture.rgba.len(), 2 * 3 * 4);
    assert_eq!(&texture.rgba[..4], &[255, 10, 20, 255]);
    assert!(decode(&[1, 2, 3]).is_none());
}

#[test]
fn the_source_asks_the_backend_in_batches_of_32_by_book_id() {
    let asked = Arc::new(Mutex::new(Vec::new()));
    let seen = asked.clone();
    let books: Vec<BookId> = (0..70).map(|i| BookId(1000 + i)).collect();
    let spines = Spines::with_fetch(books, move |ids| {
        seen.lock().unwrap().push(ids.to_vec());
        Ok(vec![None; ids.len()])
    });
    let indices: Vec<u32> = (0..70).rev().collect();
    let images = spines.images(&indices);
    assert_eq!(images.len(), 70);
    let asked = asked.lock().unwrap();
    assert_eq!(asked.iter().map(Vec::len).collect::<Vec<_>>(), [32, 32, 6]);
    assert_eq!(asked[0][0], BookId(1069));
    assert_eq!(asked[2][5], BookId(1000));
}

#[test]
fn the_source_maps_the_kinds_the_colours_and_the_order() {
    let ground = Library3dSpine {
        kind: SpineKind::Ground,
        ink: Some(Rgb(255, 255, 255)),
        panel: Some(Rgb(0, 0, 0)),
        image: png(64, 512, [40, 60, 90, 255]),
    };
    let printed = Library3dSpine {
        kind: SpineKind::Printed,
        ink: None,
        panel: None,
        image: png(64, 512, [200, 180, 120, 255]),
    };
    let broken = Library3dSpine {
        image: vec![1, 2, 3],
        ..printed.clone()
    };
    let books = vec![BookId(7), BookId(8), BookId(9), BookId(10)];
    let answer = [Some(ground), None, Some(printed), Some(broken)];
    let spines = Spines::with_fetch(books, move |ids| {
        assert_eq!(ids, [BookId(10), BookId(7), BookId(8), BookId(9)]);
        Ok(vec![
            answer[3].clone(),
            answer[0].clone(),
            answer[1].clone(),
            answer[2].clone(),
        ])
    });
    let images = spines.images(&[3, 0, 99, 1, 2]);
    assert_eq!(images.len(), 5);
    assert!(images[0].is_none());
    let ground = images[1].as_ref().unwrap();
    assert_eq!(ground.kind, SpineImageKind::Ground);
    assert_eq!(ground.ink, [1.0, 1.0, 1.0]);
    assert_eq!(ground.panel, Some([0.0, 0.0, 0.0]));
    assert_eq!((ground.image.width, ground.image.height), (64, 512));
    assert_eq!(ground.image.color_space, ColorSpace::Srgb);
    assert_eq!(&ground.image.rgba[..4], &[40, 60, 90, 255]);
    assert!(images[2].is_none());
    assert!(images[3].is_none());
    let printed = images[4].as_ref().unwrap();
    assert_eq!(printed.kind, SpineImageKind::Printed);
    assert_eq!(printed.panel, None);
    // The ink and the panel are linear: sRGB 128 is about 0.216.
    assert!((linear(Rgb(128, 128, 128))[0] - 0.2158).abs() < 0.001);
}

#[test]
fn an_error_of_the_backend_gives_no_images() {
    let spines = Spines::with_fetch(vec![BookId(1), BookId(2)], |_| {
        Err(ryn_api::ApiError::other("offline"))
    });
    assert_eq!(spines.images(&[0, 1]), vec![None, None]);
}
