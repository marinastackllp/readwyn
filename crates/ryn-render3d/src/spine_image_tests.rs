use super::*;
use crate::ColorSpace;

fn texture(w: u32, h: u32, pixel: impl Fn(u32, u32) -> [u8; 4]) -> Texture {
    let mut rgba = Vec::new();
    for y in 0..h {
        for x in 0..w {
            rgba.extend_from_slice(&pixel(x, y));
        }
    }
    Texture::rgba(w, h, rgba, ColorSpace::Srgb)
}

fn image(kind: SpineImageKind, t: Texture, panel: Option<[f32; 3]>) -> SpineImage {
    SpineImage {
        kind,
        image: t,
        ink: [0.9, 0.9, 0.9],
        panel,
    }
}

fn level0(out: &[u8], levels: &[(u64, u32, u32)], x: usize, y: usize) -> [u8; 4] {
    let w = levels[0].1 as usize;
    let i = (y * w + x) * 4;
    [out[i], out[i + 1], out[i + 2], out[i + 3]]
}

#[test]
fn the_mip_levels_of_a_slot_halve_down_to_four_pixels() {
    let levels = mip_layout(64, 512, 4);
    assert_eq!(
        levels.iter().map(|l| (l.1, l.2)).collect::<Vec<_>>(),
        vec![(64, 512), (32, 256), (16, 128), (8, 64), (4, 32)]
    );
    for l in &levels {
        assert_eq!(l.0 % ALIGN, 0);
    }
    assert_eq!(levels[1].0, 64 * 512 * 4);
}

#[test]
fn a_spine_image_is_scaled_to_its_slot_in_linear_light() {
    // 95 × 480, the size of the scanned spine of Tom Sawyer in corpus/: the head half
    // red, the tail half blue.
    let t = texture(95, 480, |_, y| {
        if y < 240 {
            [200, 20, 20, 255]
        } else {
            [20, 20, 200, 255]
        }
    });
    let levels = mip_layout(64, 512, 4);
    let mut out = vec![0u8; layout_size(&levels, 4) as usize];
    let done = write_slot_image(
        &image(SpineImageKind::Printed, t, None),
        None,
        200.0,
        &levels,
        &mut out,
    )
    .unwrap();
    assert_eq!(level0(&out, &levels, 40, 100), [200, 20, 20, 255]);
    assert_eq!(level0(&out, &levels, 40, 400), [20, 20, 200, 255]);
    let red = (srgb_decode(200.0 / 255.0) + srgb_decode(20.0 / 255.0)) / 2.0;
    assert!((done.mean[0] - red).abs() < 0.01, "{:?}", done.mean);
    let o = levels.last().unwrap().0 as usize;
    let top = &out[o..][..4];
    assert!((top[0] as i32 - 200).abs() <= 2, "{top:?}");

    // Black and white columns average to the grey of half the light, not to 128.
    let stripes = texture(128, 1024, |x, _| {
        if x % 2 == 0 {
            [0, 0, 0, 255]
        } else {
            [255, 255, 255, 255]
        }
    });
    let printed = image(SpineImageKind::Printed, stripes, None);
    write_slot_image(&printed, None, 200.0, &levels, &mut out).unwrap();
    let mid = level0(&out, &levels, 20, 300)[0];
    assert!((186..=189).contains(&mid), "the stripes: {mid}");
}

#[test]
fn a_ground_with_a_panel_paints_the_panel_behind_the_title_only() {
    let t = texture(32, 256, |_, y| {
        if (y / 4) % 2 == 0 {
            [10, 10, 10, 255]
        } else {
            [240, 240, 240, 255]
        }
    });
    // A title slot of 128 × 1024 with ink in rows 400 to 599: 40 % to 58.5 % of the
    // spine of 200 mm; the panel adds 3 mm at each end.
    let (cw, ch) = (128usize, 1024usize);
    let mut cov = vec![0u8; cw * ch];
    for y in 400..600 {
        for x in 50..70 {
            cov[y * cw + x] = 255;
        }
    }
    let levels = mip_layout(64, 512, 4);
    let mut out = vec![0u8; layout_size(&levels, 4) as usize];
    let panel = [0.5, 0.05, 0.05];
    write_slot_image(
        &image(SpineImageKind::Ground, t.clone(), Some(panel)),
        Some((&cov, cw, ch)),
        200.0,
        &levels,
        &mut out,
    )
    .unwrap();
    let red = [188, 63, 63, 255];
    // Rows 200 to 299 hold the ink; 3 mm are 7.7 rows of 512.
    for y in [193, 200, 250, 299, 306] {
        assert_eq!(level0(&out, &levels, 0, y), red, "row {y}");
        assert_eq!(level0(&out, &levels, 63, y), red, "row {y}");
    }
    for y in [100, 180, 320, 450] {
        assert_ne!(level0(&out, &levels, 30, y), red, "row {y}");
    }
    let mut two = cov.clone();
    for y in 900..950 {
        two[y * cw + 60] = 255;
    }
    let ground = image(SpineImageKind::Ground, t.clone(), Some(panel));
    write_slot_image(&ground, Some((&two, cw, ch)), 200.0, &levels, &mut out).unwrap();
    for y in [250, 460] {
        assert_eq!(level0(&out, &levels, 30, y), red, "row {y}");
    }
    for y in [320, 400, 500] {
        assert_ne!(level0(&out, &levels, 30, y), red, "row {y}");
    }
    for (kind, p) in [
        (SpineImageKind::Ground, None),
        (SpineImageKind::Printed, Some(panel)),
    ] {
        write_slot_image(
            &image(kind, t.clone(), p),
            Some((&cov, cw, ch)),
            200.0,
            &levels,
            &mut out,
        )
        .unwrap();
        assert_ne!(level0(&out, &levels, 30, 250), red);
    }
}

#[test]
fn an_image_without_pixels_gives_none() {
    let levels = mip_layout(64, 512, 4);
    let mut out = vec![0u8; layout_size(&levels, 4) as usize];
    let bad = Texture::rgba(10, 10, vec![0; 12], ColorSpace::Srgb);
    assert!(
        write_slot_image(
            &image(SpineImageKind::Ground, bad, None),
            None,
            200.0,
            &levels,
            &mut out
        )
        .is_none()
    );
}

#[test]
fn a_cover_is_cropped_at_its_centre_to_the_board() {
    // 400 × 200 with a red, a green, and a blue part; a board of 150 × 200 mm.
    let wide = texture(400, 200, |x, _| match x {
        0..100 => [255, 0, 0, 255],
        100..300 => [0, 255, 0, 255],
        _ => [0, 0, 255, 255],
    });
    let c = crop_to_aspect(wide, 0.75);
    assert_eq!((c.width, c.height), (150, 200));
    assert!(c.rgba.chunks_exact(4).all(|p| p == [0, 255, 0, 255]));
    let tall = texture(100, 400, |_, y| {
        if (100..300).contains(&y) {
            [0, 255, 0, 255]
        } else {
            [255, 0, 0, 255]
        }
    });
    let c = crop_to_aspect(tall, 0.75);
    assert_eq!((c.width, c.height), (100, 133));
    assert!(c.rgba.chunks_exact(4).all(|p| p == [0, 255, 0, 255]));
    let exact = texture(150, 200, |_, _| [1, 2, 3, 255]);
    assert_eq!(crop_to_aspect(exact.clone(), 0.75), exact);
}
