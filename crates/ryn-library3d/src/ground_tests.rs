use super::*;

const W: u32 = 320;
const H: u32 = 480;

fn cover(w: u32, h: u32, f: impl Fn(u32, u32) -> [u8; 3]) -> Vec<u8> {
    let mut rgb = Vec::with_capacity((w * h * 3) as usize);
    for y in 0..h {
        for x in 0..w {
            rgb.extend_from_slice(&f(x, y));
        }
    }
    rgb
}

fn noise(x: u32, y: u32) -> u32 {
    let mut h = x.wrapping_mul(0x9e37_79b1) ^ y.wrapping_mul(0x85eb_ca77);
    h ^= h >> 15;
    h = h.wrapping_mul(0x2c1b_3c6d);
    h ^ (h >> 13)
}

fn busy(x: u32, y: u32) -> [u8; 3] {
    if noise(x, y).is_multiple_of(2) {
        [230, 210, 40]
    } else {
        [20, 60, 30]
    }
}

fn pixel(g: &Ground, x: u32, y: u32) -> [u8; 3] {
    let i = ((y * SPINE_IMAGE_WIDTH + x) * 4) as usize;
    [g.rgba[i], g.rgba[i + 1], g.rgba[i + 2]]
}

fn near(a: [u8; 3], b: [u8; 3], tolerance: u8) -> bool {
    (0..3).all(|c| a[c].abs_diff(b[c]) <= tolerance)
}

fn under_the_title(g: &Ground) -> Vec<Rgb> {
    let (top, bottom) = title_rows();
    let mut cells = Vec::new();
    for y0 in (top..bottom).step_by(8) {
        for x0 in (0..SPINE_IMAGE_WIDTH).step_by(8) {
            let mut sum = [0u32; 3];
            let mut n = 0;
            for y in y0..(y0 + 8).min(bottom) {
                for x in x0..x0 + 8 {
                    let p = pixel(g, x, y);
                    for c in 0..3 {
                        sum[c] += u32::from(p[c]);
                    }
                    n += 1;
                }
            }
            cells.push(Rgb(
                (sum[0] / n) as u8,
                (sum[1] / n) as u8,
                (sum[2] / n) as u8,
            ));
        }
    }
    cells
}

#[test]
fn an_empty_cover_has_no_ground() {
    assert_eq!(ground(0, 10, &[]), None);
    assert_eq!(ground(10, 10, &[0; 12]), None);
}

#[test]
fn the_ground_of_a_plain_strip_is_the_strip() {
    // A cream strip with a navy band at the head, and a busy picture beside it.
    let navy = [24, 34, 82];
    let cream = [236, 228, 206];
    let rgb = cover(W, H, |x, y| {
        if x < 19 {
            if y < 60 { navy } else { cream }
        } else {
            busy(x, y)
        }
    });
    let g = ground(W, H, &rgb).unwrap();
    assert!(g.plain);
    assert_eq!(
        g.rgba.len(),
        (SPINE_IMAGE_WIDTH * SPINE_IMAGE_HEIGHT * 4) as usize
    );
    // The band ends at 60 / 480 = 12.5 % of the height: row 64 of 512.
    for x in [0, 31, 63] {
        for y in [0, 30, 60] {
            assert!(
                near(pixel(&g, x, y), navy, 1),
                "{x} {y} {:?}",
                pixel(&g, x, y)
            );
        }
        for y in [68, 200, 511] {
            assert!(
                near(pixel(&g, x, y), cream, 1),
                "{x} {y} {:?}",
                pixel(&g, x, y)
            );
        }
    }
    assert!(g.rgba.chunks_exact(4).all(|p| p[3] == 255));
    assert_eq!(ground(W, H, &rgb), Some(g));
}

#[test]
fn a_large_plain_cover_is_plain_too() {
    // The size of an average cover of the owner's library.
    let rgb = cover(705, 1073, |x, y| {
        if x < 42 {
            [200 - (y / 10) as u8, 40, 40]
        } else {
            busy(x, y)
        }
    });
    assert!(ground(705, 1073, &rgb).unwrap().plain);
}

#[test]
fn the_ground_of_a_busy_cover_is_a_calm_column() {
    // A red cover with dark speckles and a busy picture at its left edge.
    let red = [190, 30, 40];
    let rgb = cover(W, H, |x, y| {
        if x < 30 {
            busy(x, y)
        } else if noise(x, y).is_multiple_of(5) {
            [10, 10, 10]
        } else {
            red
        }
    });
    let g = ground(W, H, &rgb).unwrap();
    assert!(!g.plain);
    for y in 0..SPINE_IMAGE_HEIGHT {
        let first = pixel(&g, 0, y);
        for x in 1..SPINE_IMAGE_WIDTH {
            assert!(near(pixel(&g, x, y), first, 6), "{x} {y}");
        }
        let mid = pixel(&g, 32, y);
        assert!(near(mid, red, 12), "{y} {mid:?}");
        if y > 0 {
            assert!(near(pixel(&g, 32, y - 1), mid, 8), "{y}");
        }
    }
}

#[test]
fn the_column_follows_the_colours_from_the_head_to_the_tail() {
    // A busy cover: blue in the upper half of the left quarter, ochre in the lower.
    let rgb = cover(W, H, |x, y| {
        if x < 80 && !noise(x, y).is_multiple_of(4) {
            if y < 240 {
                [30, 60, 160]
            } else {
                [200, 150, 50]
            }
        } else {
            busy(x, y)
        }
    });
    let g = ground(W, H, &rgb).unwrap();
    assert!(!g.plain);
    assert!(near(pixel(&g, 32, 40), [30, 60, 160], 8));
    assert!(near(pixel(&g, 32, 470), [200, 150, 50], 8));
    // The change is smooth: over more than 40 rows.
    let mid = pixel(&g, 32, 256);
    assert!(!near(mid, [30, 60, 160], 20) && !near(mid, [200, 150, 50], 20));
}

#[test]
fn the_ink_has_a_contrast_ratio_of_at_least_4_5() {
    let colours: [[u8; 3]; 8] = [
        [0, 0, 0],
        [255, 255, 255],
        [119, 119, 119],
        [128, 120, 110],
        [24, 34, 82],
        [190, 30, 40],
        [100, 160, 90],
        [236, 228, 206],
    ];
    for main in colours {
        for title in colours {
            // A plain cover of `main` with a title block of `title` (8 % of the
            // pixels).
            let rgb = cover(W, H, |x, y| {
                if (60..260).contains(&x) && (100..160).contains(&y) {
                    title
                } else {
                    main
                }
            });
            let g = ground(W, H, &rgb).unwrap();
            let behind = match g.panel {
                Some(panel) => vec![panel],
                None => under_the_title(&g),
            };
            for c in behind {
                assert!(
                    contrast(g.ink, c) >= 4.5,
                    "{main:?} {title:?}: {:?} on {c:?}: {}",
                    g.ink,
                    contrast(g.ink, c)
                );
            }
        }
    }
}

#[test]
fn the_ink_is_a_colour_of_the_cover() {
    // A navy cover with a yellow title.
    let rgb = cover(W, H, |x, y| {
        if (60..260).contains(&x) && (100..160).contains(&y) {
            [240, 200, 40]
        } else {
            [24, 34, 82]
        }
    });
    let g = ground(W, H, &rgb).unwrap();
    assert!(g.plain);
    assert_eq!(g.panel, None);
    assert!(
        near([g.ink.0, g.ink.1, g.ink.2], [240, 200, 40], 2),
        "{:?}",
        g.ink
    );
    // Without a colour of the size of a title, the ink is off-white or near black.
    let rgb = cover(W, H, |_, _| [24, 34, 82]);
    assert_eq!(ground(W, H, &rgb).unwrap().ink, OFF_WHITE);
    let rgb = cover(W, H, |_, _| [236, 228, 206]);
    assert_eq!(ground(W, H, &rgb).unwrap().ink, NEAR_BLACK);
}

#[test]
fn a_busy_ground_under_the_title_gives_a_panel() {
    // A plain strip of black and white bands across it, 64 rows each.
    let rgb = cover(W, H, |x, y| {
        if x < 19 {
            if (y / 64) % 2 == 0 {
                [10, 10, 10]
            } else {
                [245, 245, 245]
            }
        } else {
            [120, 30, 30]
        }
    });
    let g = ground(W, H, &rgb).unwrap();
    assert!(g.plain);
    let panel = g.panel.expect("a panel");
    assert!(
        panel == Rgb(10, 10, 10) || panel == Rgb(245, 245, 245),
        "{panel:?}"
    );
    assert!(contrast(g.ink, panel) >= 4.5);
    let rgb = cover(W, H, |_, _| [120, 30, 30]);
    assert_eq!(ground(W, H, &rgb).unwrap().panel, None);
}

#[test]
fn a_ground_where_no_ink_is_legible_gives_a_panel() {
    // A dark grey head and a light grey tail: the luminance varies by 0.35 only, but
    // no ink has a contrast of 3 to both halves.
    let rgb = cover(W, H, |x, y| {
        if x < 19 {
            if y < 240 {
                [63, 63, 63]
            } else {
                [170, 170, 170]
            }
        } else {
            [120, 30, 30]
        }
    });
    let g = ground(W, H, &rgb).unwrap();
    assert!(g.plain);
    let panel = g.panel.expect("a panel");
    assert!(contrast(g.ink, panel) >= 4.5, "{:?} on {panel:?}", g.ink);
}

#[test]
fn the_contrast_ratio_follows_wcag() {
    assert!((contrast(Rgb(0, 0, 0), Rgb(255, 255, 255)) - 21.0).abs() < 0.01);
    assert_eq!(contrast(Rgb(9, 9, 9), Rgb(9, 9, 9)), 1.0);
    assert!((contrast(Rgb(119, 119, 119), Rgb(255, 255, 255)) - 4.48).abs() < 0.01);
}

/// What the rules make of eight sample covers: for each, whether the ground is plain, the
/// ink, the panel, and the mean colour and the spread of 16 bands of rows from the head to
/// the tail.
fn fingerprint() -> Vec<u8> {
    let plain = |x: u32, y: u32| {
        if x < W / 10 {
            [120, 30, 40]
        } else {
            [(y % 256) as u8, 90, 200]
        }
    };
    let bands = |_: u32, y: u32| {
        [[200, 180, 60], [30, 40, 120], [240, 240, 235], [10, 10, 10]][(y * 4 / H) as usize]
    };
    // A strip of 7 % of the width, between the strip of the rules and a wider one.
    let narrow = |x: u32, y: u32| {
        if x * 100 < W * 7 {
            [90, 140, 70]
        } else {
            [230, (y % 200) as u8, 20]
        }
    };
    // Two mid-tone strips: the ink of the most contrast is legible but not by much, or
    // hardly legible.
    let mid = |x: u32, _: u32| {
        if x < W / 4 {
            [92, 90, 98]
        } else {
            [250, 140, 30]
        }
    };
    let grey = |x: u32, _: u32| {
        if x < W / 4 {
            [118, 112, 128]
        } else {
            [250, 140, 30]
        }
    };
    // A speckled strip: a small step between neighbours, neither plain nor busy.
    let speckled = |x: u32, y: u32| {
        let d = (noise(x, y) % 24) as u8;
        if x < W / 4 {
            [100 + d, 60 + d, 50 + d]
        } else {
            [20, 20, 20]
        }
    };
    // A dark title-like mark on a small share of a pale quarter.
    let marked = |x: u32, y: u32| {
        if x < W / 4 && noise(x, y) % 100 < 6 {
            [25, 30, 90]
        } else if x < W / 4 {
            [235, 225, 200]
        } else {
            [60, 120, 160]
        }
    };
    let mut out = Vec::new();
    let covers: [&dyn Fn(u32, u32) -> [u8; 3]; 8] = [
        &plain, &busy, &bands, &narrow, &mid, &grey, &speckled, &marked,
    ];
    for f in covers {
        let Some(g) = ground(W, H, &cover(W, H, f)) else {
            out.push(0);
            continue;
        };
        out.push(u8::from(g.plain));
        out.extend([g.ink.0, g.ink.1, g.ink.2]);
        let panel = g.panel.unwrap_or(Rgb(0, 0, 0));
        out.extend([u8::from(g.panel.is_some()), panel.0, panel.1, panel.2]);
        let rows = SPINE_IMAGE_HEIGHT / 16;
        for band in 0..16 {
            let mut sum = [0u64; 3];
            for y in band * rows..(band + 1) * rows {
                for x in 0..SPINE_IMAGE_WIDTH {
                    let p = pixel(&g, x, y);
                    for c in 0..3 {
                        sum[c] += u64::from(p[c]);
                    }
                }
            }
            let n = u64::from(rows * SPINE_IMAGE_WIDTH);
            let mean = sum.map(|s| s / n);
            out.extend(mean.map(|m| u8::try_from(m).unwrap_or(u8::MAX)));
            // The spread of the band: the grain and the detail of the ground.
            let mut spread = 0u64;
            for y in band * rows..(band + 1) * rows {
                for x in 0..SPINE_IMAGE_WIDTH {
                    let p = pixel(&g, x, y);
                    spread += (0..3)
                        .map(|c| u64::from(p[c]).abs_diff(mean[c]))
                        .sum::<u64>();
                }
            }
            out.push(u8::try_from(spread * 4 / (3 * n)).unwrap_or(u8::MAX));
        }
    }
    out
}

/// The fingerprint of the rules at their version. A change of the rules changes the grounds
/// that the cache of the spine images keeps: raise [`RULES_VERSION`], so that the cache makes
/// every ground again, and then write the new fingerprint here with the new version.
const PINNED: (u32, &[u8]) = (
    2,
    &[
        1, 239, 234, 221, 0, 0, 0, 0, 120, 30, 40, 0, 120, 30, 40, 0, 120, 30, 40, 0, 120, 30, 40,
        0, 120, 30, 40, 0, 120, 30, 40, 0, 120, 30, 40, 0, 120, 30, 40, 0, 120, 30, 40, 0, 120, 30,
        40, 0, 120, 30, 40, 0, 120, 30, 40, 0, 120, 30, 40, 0, 120, 30, 40, 0, 120, 30, 40, 0, 120,
        30, 40, 0, 0, 239, 234, 221, 1, 26, 64, 30, 25, 63, 30, 10, 75, 99, 32, 53, 174, 170, 37,
        53, 224, 206, 39, 11, 229, 209, 39, 5, 229, 209, 40, 5, 224, 206, 39, 11, 174, 170, 37, 52,
        75, 99, 32, 53, 25, 63, 30, 11, 20, 60, 30, 4, 19, 59, 29, 5, 20, 60, 30, 5, 41, 75, 30,
        29, 125, 135, 35, 64, 208, 194, 38, 28, 1, 239, 234, 221, 1, 30, 40, 120, 200, 180, 60, 0,
        200, 180, 60, 0, 200, 180, 60, 0, 200, 180, 60, 0, 30, 40, 120, 0, 30, 40, 120, 0, 30, 40,
        120, 0, 30, 40, 120, 0, 240, 240, 235, 0, 240, 240, 235, 0, 240, 240, 235, 0, 240, 240,
        235, 0, 10, 10, 10, 0, 10, 10, 10, 0, 10, 10, 10, 0, 10, 10, 10, 0, 1, 0, 0, 0, 0, 0, 0, 0,
        90, 140, 70, 0, 90, 140, 70, 0, 90, 140, 70, 0, 90, 140, 70, 0, 90, 140, 70, 0, 90, 140,
        70, 0, 90, 140, 70, 0, 90, 140, 70, 0, 90, 140, 70, 0, 90, 140, 70, 0, 90, 140, 70, 0, 90,
        140, 70, 0, 90, 140, 70, 0, 90, 140, 70, 0, 90, 140, 70, 0, 90, 140, 70, 0, 1, 239, 234,
        221, 0, 0, 0, 0, 92, 90, 98, 0, 92, 90, 98, 0, 92, 90, 98, 0, 92, 90, 98, 0, 92, 90, 98, 0,
        92, 90, 98, 0, 92, 90, 98, 0, 92, 90, 98, 0, 92, 90, 98, 0, 92, 90, 98, 0, 92, 90, 98, 0,
        92, 90, 98, 0, 92, 90, 98, 0, 92, 90, 98, 0, 92, 90, 98, 0, 92, 90, 98, 0, 1, 255, 255,
        255, 0, 0, 0, 0, 118, 112, 128, 0, 118, 112, 128, 0, 118, 112, 128, 0, 118, 112, 128, 0,
        118, 112, 128, 0, 118, 112, 128, 0, 118, 112, 128, 0, 118, 112, 128, 0, 118, 112, 128, 0,
        118, 112, 128, 0, 118, 112, 128, 0, 118, 112, 128, 0, 118, 112, 128, 0, 118, 112, 128, 0,
        118, 112, 128, 0, 118, 112, 128, 0, 0, 239, 234, 221, 0, 0, 0, 0, 102, 62, 52, 5, 102, 62,
        52, 5, 102, 62, 52, 5, 102, 62, 52, 5, 102, 62, 52, 5, 103, 63, 53, 4, 103, 63, 53, 4, 103,
        63, 53, 4, 103, 63, 53, 4, 102, 62, 52, 5, 103, 63, 53, 4, 102, 62, 52, 5, 102, 62, 52, 5,
        102, 62, 52, 5, 103, 63, 53, 4, 102, 62, 52, 5, 0, 36, 34, 31, 0, 0, 0, 0, 234, 224, 199,
        5, 234, 224, 199, 5, 234, 224, 199, 5, 234, 224, 199, 5, 234, 224, 199, 5, 235, 225, 200,
        4, 235, 225, 200, 4, 235, 225, 200, 4, 235, 225, 200, 4, 234, 224, 199, 5, 235, 225, 200,
        4, 234, 224, 199, 5, 234, 224, 199, 5, 234, 224, 199, 5, 235, 225, 200, 4, 234, 224, 199,
        5,
    ],
);

#[test]
fn a_change_of_the_rules_raises_their_version() {
    let now = fingerprint();
    let (version, pinned) = PINNED;
    let same =
        now.len() == pinned.len() && now.iter().zip(pinned).all(|(a, b)| a.abs_diff(*b) <= 2);
    assert!(
        version == RULES_VERSION && same,
        "the rules of the ground changed, or RULES_VERSION changed: raise RULES_VERSION if \
         the rules changed, and pin ({RULES_VERSION}, {now:?})"
    );
}
