use super::*;

const W: u32 = 160;
const H: u32 = 480;
const WIDE: u32 = 200;

fn cover(w: u32, h: u32, f: impl Fn(u32, u32) -> [u8; 3]) -> Vec<u8> {
    let mut rgb = vec![0; (w * h * 3) as usize];
    for (y, row) in (0..h).zip(rgb.chunks_exact_mut((w * 3) as usize)) {
        for (x, pixel) in (0..w).zip(row.chunks_exact_mut(3)) {
            pixel.copy_from_slice(&f(x, y));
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

#[test]
fn an_empty_cover_has_no_ground() {
    assert_eq!(ground(0, 10, &[]), None);
    assert_eq!(ground(10, 10, &[0; 12]), None);
}

#[test]
fn the_ground_of_a_plain_strip_is_the_strip() {
    let navy = [24, 34, 82];
    let cream = [236, 228, 206];
    let rgb = cover(W, H, |x, y| {
        if x < 10 {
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
}

#[test]
fn a_large_plain_cover_is_plain_too() {
    let rgb = cover(100, 800, |x, y| {
        if x < 6 {
            [200 - (y / 10) as u8, 40, 40]
        } else {
            busy(x, y)
        }
    });
    let ground = ground(100, 800, &rgb).unwrap();
    assert!(
        ground.plain,
        "ink {:?}, panel {:?}",
        ground.ink, ground.panel
    );
}

#[test]
fn the_ground_of_a_busy_cover_is_a_calm_column() {
    let red = [190, 30, 40];
    let rgb = cover(W, H, |x, y| {
        if x < 15 {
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
        for x in (1..SPINE_IMAGE_WIDTH).step_by(3) {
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
    let rgb = cover(W, H, |x, y| {
        if x < W / 4 && !noise(x, y).is_multiple_of(4) {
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
    let mid = pixel(&g, 32, 256);
    assert!(!near(mid, [30, 60, 160], 20) && !near(mid, [200, 150, 50], 20));
}

/// The smallest contrast of small text in WCAG 2.
#[test]
fn the_ink_has_a_contrast_ratio_of_at_least_4_5() {
    const LEVELS: [u8; 9] = [0, 24, 64, 100, 119, 128, 170, 220, 255];
    let colours = LEVELS.iter().flat_map(|&r| {
        LEVELS
            .iter()
            .flat_map(move |&g| LEVELS.iter().map(move |&b| Rgb(r, g, b)))
    });
    for behind in colours {
        for title in [Rgb(240, 200, 40), Rgb(119, 119, 119), Rgb(24, 34, 82)] {
            let (ink, least) = ink(&[(behind, 0.9), (title, 0.1)], &[behind]);
            assert!(
                contrast(ink, behind) >= 4.5,
                "{ink:?} on {behind:?}, title {title:?}: {least}"
            );
        }
    }
}

#[test]
fn the_ink_is_a_colour_of_the_cover() {
    let rgb = cover(W, H, |x, y| {
        if (30..130).contains(&x) && (100..160).contains(&y) {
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
}

#[test]
fn a_cover_of_one_colour_gets_a_plain_ink_and_no_panel() {
    for (colour, ink) in [([24, 34, 82], OFF_WHITE), ([236, 228, 206], NEAR_BLACK)] {
        let g = ground(40, 60, &cover(40, 60, |_, _| colour)).unwrap();
        assert_eq!((g.ink, g.panel), (ink, None), "{colour:?}");
    }
}

#[test]
fn a_busy_ground_under_the_title_gives_a_panel() {
    let rgb = cover(W, H, |x, y| {
        if x < 10 {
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
}

#[test]
fn a_ground_where_no_ink_is_legible_gives_a_panel() {
    // The luminance varies by 0.35 only, but no ink has a contrast of 3 to both halves.
    let rgb = cover(W, H, |x, y| {
        if x < 10 {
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

fn fingerprint(width: u32, cover_of: impl Fn(u32, u32) -> [u8; 3]) -> Vec<u8> {
    let g = ground(width, H, &cover(width, H, cover_of)).expect("the ground of a cover");
    let mut out = vec![u8::from(g.plain), g.ink.0, g.ink.1, g.ink.2];
    let panel = g.panel.unwrap_or(Rgb(0, 0, 0));
    out.extend([u8::from(g.panel.is_some()), panel.0, panel.1, panel.2]);
    let rows = SPINE_IMAGE_HEIGHT / 16;
    for band in 0..16 {
        let mut counts = [[0u64; 256]; 3];
        for y in band * rows..(band + 1) * rows {
            for x in (0..SPINE_IMAGE_WIDTH).step_by(4) {
                let [r, g, b] = pixel(&g, x, y);
                counts[0][usize::from(r)] += 1;
                counts[1][usize::from(g)] += 1;
                counts[2][usize::from(b)] += 1;
            }
        }
        let n = u64::from(rows * SPINE_IMAGE_WIDTH / 4);
        let values = |c: usize| (0u64..).zip(counts[c]);
        let mean = [0, 1, 2].map(|c| values(c).map(|(v, count)| v * count).sum::<u64>() / n);
        out.extend(mean.map(|m| u8::try_from(m).unwrap_or(u8::MAX)));
        let spread: u64 = (0..3)
            .flat_map(|c| values(c).map(move |(v, count)| v.abs_diff(mean[c]) * count))
            .sum();
        out.push(u8::try_from(spread * 4 / (3 * n)).unwrap_or(u8::MAX));
    }
    out
}

/// The rules of version 2 gave the pinned values.
fn assert_pinned(width: u32, cover_of: impl Fn(u32, u32) -> [u8; 3], pinned: &[u8]) {
    let now = fingerprint(width, cover_of);
    let same =
        now.len() == pinned.len() && now.iter().zip(pinned).all(|(a, b)| a.abs_diff(*b) <= 2);
    assert!(
        RULES_VERSION == 2 && same,
        "the rules of the ground changed, or RULES_VERSION changed: raise RULES_VERSION if the \
         rules changed, and pin the version ({RULES_VERSION}) and each cover of these tests, here \
         {now:?}"
    );
}

#[test]
fn the_ground_of_a_plain_strip_changes_only_with_the_version_of_the_rules() {
    assert_pinned(
        WIDE,
        |x: u32, y: u32| {
            if x < WIDE / 10 {
                [120, 30, 40]
            } else {
                [(y % 256) as u8, 90, 200]
            }
        },
        &[
            1, 239, 234, 221, 0, 0, 0, 0, 120, 30, 40, 0, 120, 30, 40, 0, 120, 30, 40, 0, 120, 30,
            40, 0, 120, 30, 40, 0, 120, 30, 40, 0, 120, 30, 40, 0, 120, 30, 40, 0, 120, 30, 40, 0,
            120, 30, 40, 0, 120, 30, 40, 0, 120, 30, 40, 0, 120, 30, 40, 0, 120, 30, 40, 0, 120,
            30, 40, 0, 120, 30, 40, 0,
        ],
    );
}

#[test]
fn the_ground_of_a_busy_cover_changes_only_with_the_version_of_the_rules() {
    assert_pinned(
        320,
        busy,
        &[
            0, 239, 234, 221, 1, 26, 64, 30, 25, 63, 30, 10, 75, 99, 32, 53, 174, 170, 37, 53, 224,
            206, 39, 11, 229, 209, 39, 5, 229, 209, 40, 5, 224, 206, 39, 11, 174, 170, 37, 52, 75,
            99, 32, 53, 25, 63, 30, 11, 20, 60, 30, 4, 19, 59, 29, 5, 20, 60, 30, 5, 41, 75, 30,
            29, 125, 135, 35, 64, 208, 194, 38, 28,
        ],
    );
}

#[test]
fn the_ground_of_a_strip_of_bands_changes_only_with_the_version_of_the_rules() {
    assert_pinned(
        WIDE,
        |_: u32, y: u32| {
            [[200, 180, 60], [30, 40, 120], [240, 240, 235], [10, 10, 10]][(y * 4 / H) as usize]
        },
        &[
            1, 239, 234, 221, 1, 30, 40, 120, 200, 180, 60, 0, 200, 180, 60, 0, 200, 180, 60, 0,
            200, 180, 60, 0, 30, 40, 120, 0, 30, 40, 120, 0, 30, 40, 120, 0, 30, 40, 120, 0, 240,
            240, 235, 0, 240, 240, 235, 0, 240, 240, 235, 0, 240, 240, 235, 0, 10, 10, 10, 0, 10,
            10, 10, 0, 10, 10, 10, 0, 10, 10, 10, 0,
        ],
    );
}

#[test]
fn the_ground_of_a_narrow_strip_changes_only_with_the_version_of_the_rules() {
    assert_pinned(
        WIDE,
        |x: u32, y: u32| {
            if x * 100 < WIDE * 7 {
                [90, 140, 70]
            } else {
                [230, (y % 200) as u8, 20]
            }
        },
        &[
            1, 0, 0, 0, 0, 0, 0, 0, 90, 140, 70, 0, 90, 140, 70, 0, 90, 140, 70, 0, 90, 140, 70, 0,
            90, 140, 70, 0, 90, 140, 70, 0, 90, 140, 70, 0, 90, 140, 70, 0, 90, 140, 70, 0, 90,
            140, 70, 0, 90, 140, 70, 0, 90, 140, 70, 0, 90, 140, 70, 0, 90, 140, 70, 0, 90, 140,
            70, 0, 90, 140, 70, 0,
        ],
    );
}

#[test]
fn the_ground_of_a_strip_of_a_middle_grey_changes_only_with_the_version_of_the_rules() {
    assert_pinned(
        WIDE,
        |x: u32, _: u32| {
            if x < WIDE / 4 {
                [92, 90, 98]
            } else {
                [250, 140, 30]
            }
        },
        &[
            1, 239, 234, 221, 0, 0, 0, 0, 92, 90, 98, 0, 92, 90, 98, 0, 92, 90, 98, 0, 92, 90, 98,
            0, 92, 90, 98, 0, 92, 90, 98, 0, 92, 90, 98, 0, 92, 90, 98, 0, 92, 90, 98, 0, 92, 90,
            98, 0, 92, 90, 98, 0, 92, 90, 98, 0, 92, 90, 98, 0, 92, 90, 98, 0, 92, 90, 98, 0, 92,
            90, 98, 0,
        ],
    );
}

#[test]
fn the_ground_of_a_strip_with_a_plain_ink_of_white_changes_only_with_the_version_of_the_rules() {
    assert_pinned(
        WIDE,
        |x: u32, _: u32| {
            if x < WIDE / 4 {
                [118, 112, 128]
            } else {
                [250, 140, 30]
            }
        },
        &[
            1, 255, 255, 255, 0, 0, 0, 0, 118, 112, 128, 0, 118, 112, 128, 0, 118, 112, 128, 0,
            118, 112, 128, 0, 118, 112, 128, 0, 118, 112, 128, 0, 118, 112, 128, 0, 118, 112, 128,
            0, 118, 112, 128, 0, 118, 112, 128, 0, 118, 112, 128, 0, 118, 112, 128, 0, 118, 112,
            128, 0, 118, 112, 128, 0, 118, 112, 128, 0, 118, 112, 128, 0,
        ],
    );
}

#[test]
fn the_ground_of_a_speckled_strip_changes_only_with_the_version_of_the_rules() {
    assert_pinned(
        WIDE,
        |x: u32, y: u32| {
            let d = (noise(x, y) % 24) as u8;
            if x < WIDE / 4 {
                [100 + d, 60 + d, 50 + d]
            } else {
                [20, 20, 20]
            }
        },
        &[
            0, 239, 234, 221, 0, 0, 0, 0, 102, 62, 52, 5, 102, 62, 52, 5, 102, 62, 52, 5, 102, 62,
            52, 5, 102, 62, 52, 5, 103, 63, 53, 4, 103, 63, 53, 4, 103, 63, 53, 4, 103, 63, 53, 4,
            102, 62, 52, 5, 103, 63, 53, 4, 102, 62, 52, 5, 102, 62, 52, 5, 102, 62, 52, 5, 103,
            63, 53, 4, 102, 62, 52, 5,
        ],
    );
}

#[test]
fn the_ground_of_a_strip_with_a_few_marks_changes_only_with_the_version_of_the_rules() {
    assert_pinned(
        WIDE,
        |x: u32, y: u32| {
            if x < WIDE / 4 && noise(x, y) % 100 < 6 {
                [25, 30, 90]
            } else if x < WIDE / 4 {
                [235, 225, 200]
            } else {
                [60, 120, 160]
            }
        },
        &[
            0, 36, 34, 31, 0, 0, 0, 0, 234, 224, 199, 5, 234, 224, 199, 5, 234, 224, 199, 5, 234,
            224, 199, 5, 234, 224, 199, 5, 235, 225, 200, 4, 235, 225, 200, 4, 235, 225, 200, 4,
            235, 225, 200, 4, 234, 224, 199, 5, 235, 225, 200, 4, 234, 224, 199, 5, 234, 224, 199,
            5, 234, 224, 199, 5, 235, 225, 200, 4, 234, 224, 199, 5,
        ],
    );
}
