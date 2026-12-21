use super::*;
use crate::spine_layout::{SpineLayout, rand, spine_layout};
use crate::{Bands, Typeface};

fn fonts() -> FontSet {
    FontSet::new(&SpineFonts::from_dir(
        &std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../ryn-ui/assets/fonts"),
    ))
}

fn ink_box(img: &[u8], w: usize, h: usize) -> Option<(usize, usize, usize, usize)> {
    let (mut x0, mut y0, mut x1, mut y1) = (w, h, 0, 0);
    for y in 0..h {
        for x in 0..w {
            if img[y * w + x] > 128 {
                x0 = x0.min(x);
                x1 = x1.max(x);
                y0 = y0.min(y);
                y1 = y1.max(y);
            }
        }
    }
    (x1 >= x0).then_some((x0, y0, x1, y1))
}

#[test]
fn a_spine_title_runs_down_the_spine_between_the_bands() {
    let (w, h) = (128, 1024);
    let mut img = vec![0u8; w * h];
    let text = SpineText {
        title: "The Left Hand of Darkness".into(),
        surname: "Le Guin".into(),
        ..SpineText::default()
    };
    let style = SpineStyle {
        bands: Bands::HeadTail,
        ..SpineStyle::default()
    };
    draw_spine(
        &fonts(),
        &text,
        style,
        [0.028, 0.2, 0.13],
        &mut img,
        w,
        h,
        w,
    );
    let (x0, y0, x1, y1) = ink_box(&img, w, h).expect("ink");
    assert!(y1 - y0 > 6 * (x1 - x0), "{x0} {y0} {x1} {y1}");
    // Not on the bands: 22 + 4 mm of 200 mm at each end.
    let band = (26.0 / 200.0 * h as f64) as usize;
    assert!(
        y0 >= band - 2 && y1 <= h - band + 2,
        "{y0} {y1} band {band}"
    );
}

#[test]
fn the_spines_take_faces_of_the_mac_and_several_arrangements() {
    let fonts = fonts();
    for (kind, list) in fonts.system.iter().enumerate() {
        assert!(list.len() >= 3, "kind {kind}: {} faces", list.len());
    }
    let style = |seed: u8| SpineStyle {
        seed,
        ..SpineStyle::default()
    };
    let mut layouts = std::collections::HashSet::new();
    let mut faces = std::collections::HashSet::new();
    for seed in 0..=255u8 {
        layouts.insert(format!("{:?}", spine_layout(style(seed), 32.0)));
        assert_ne!(spine_layout(style(seed), 20.0), SpineLayout::Stacked);
        faces.insert(fonts.spine_title(Typeface::Serif, seed).postscript_name());
    }
    assert_eq!(layouts.len(), 5, "{layouts:?}");
    assert!(faces.len() >= 4, "{faces:?}");
}

#[test]
fn a_stacked_title_runs_across_the_spine_near_the_head() {
    let (w, h) = (128, 1024);
    let seed = (0..=255u8)
        .find(|&s| {
            spine_layout(
                SpineStyle {
                    seed: s,
                    ..SpineStyle::default()
                },
                36.0,
            ) == SpineLayout::Stacked
        })
        .unwrap();
    let mut img = vec![0u8; w * h];
    draw_spine(
        &fonts(),
        &SpineText {
            title: "The Name of the Rose".into(),
            surname: "Eco".into(),
            ..SpineText::default()
        },
        SpineStyle {
            seed,
            ..SpineStyle::default()
        },
        [0.036, 0.24, 0.16],
        &mut img,
        w,
        h,
        w,
    );
    let (x0, y0, x1, y1) = ink_box(&img, w, h).expect("ink");
    assert!(x1 - x0 > w / 2, "across: {x0} {x1}");
    assert!(y1 < h / 2 && y0 < h / 8, "near the head: {y0} {y1}");
}

/// The rows and the columns of a title page (RGBA, white paper) with ink, as a coverage
/// image: 255 where a pixel is dark.
fn page_ink(rgba: &[u8], w: usize, h: usize) -> Vec<u8> {
    (0..w * h)
        .map(|i| if rgba[i * 4] < 128 { 255 } else { 0 })
        .collect()
}

#[test]
fn a_title_page_shows_the_title_and_the_author_centred_with_wide_margins() {
    let fonts = fonts();
    let text = SpineText {
        title: "The Left Hand of Darkness".into(),
        surname: "Le Guin".into(),
        author: "Ursula K. Le Guin".into(),
        ..SpineText::default()
    };
    let (w, h) = (512usize, 770usize);
    let mut pages = 0;
    for seed in 0..40u8 {
        let style = SpineStyle {
            seed,
            ..SpineStyle::default()
        };
        let rgba = draw_title_page(&fonts, &text, style, w, h);
        assert_eq!(rgba.len(), w * h * 4);
        for (x, y) in [(2, 2), (w - 3, 2), (2, h - 3), (w - 3, h - 3)] {
            assert!(
                rgba[(y * w + x) * 4] > 250,
                "seed {seed}: no paper at {x} {y}"
            );
        }
        let ink = page_ink(&rgba, w, h);
        let (x0, y0, x1, y1) = ink_box(&ink, w, h).expect("ink");
        assert!(
            x0 > w * 12 / 100 && x1 < w * 88 / 100,
            "seed {seed}: {x0} {x1}"
        );
        assert!(y0 > h * 15 / 100, "seed {seed}: {y0}");
        assert!(y1 < h * 95 / 100);
        let mid = (x0 + x1) as f64 / 2.0;
        assert!(
            (mid - w as f64 / 2.0).abs() < w as f64 * 0.04,
            "seed {seed}: {mid}"
        );
        let rows: Vec<usize> = (0..h)
            .filter(|&y| (0..w).any(|x| ink[y * w + x] > 0))
            .collect();
        assert!(rows[0] < h / 2);
        let lower = rows
            .iter()
            .filter(|&&y| y > h * 45 / 100 && y < h * 80 / 100)
            .count();
        if lower > 0 {
            pages += 1;
        }
    }
    assert!((20..40).contains(&pages), "{pages} title pages of 40");
    let blank = draw_title_page(&fonts, &SpineText::default(), SpineStyle::default(), w, h);
    assert!(blank.chunks(4).all(|p| p[0] > 250));
}

#[test]
fn a_thin_spine_has_one_line_with_the_title_and_the_surname() {
    let (w, h) = (128, 1024);
    let fonts = fonts();
    let text = SpineText {
        title: "Dune".into(),
        surname: "Herbert".into(),
        ..SpineText::default()
    };
    let mut thin = vec![0u8; w * h];
    draw_spine(
        &fonts,
        &text,
        SpineStyle::default(),
        [0.011, 0.178, 0.108],
        &mut thin,
        w,
        h,
        w,
    );
    let (x0, _, x1, _) = ink_box(&thin, w, h).expect("ink");
    let mid = (x0 + x1) as f64 / 2.0;
    assert!(
        (mid - w as f64 / 2.0).abs() < w as f64 * 0.12,
        "centre {mid}"
    );
    let without_title = SpineText {
        surname: String::new(),
        ..text.clone()
    };
    let mut title_only = vec![0u8; w * h];
    draw_spine(
        &fonts,
        &without_title,
        SpineStyle::default(),
        [0.011, 0.178, 0.108],
        &mut title_only,
        w,
        h,
        w,
    );
    let rows = |img: &[u8]| {
        (0..h)
            .filter(|y| img[y * w..][..w].iter().any(|&v| v > 128))
            .count()
    };
    assert!(rows(&thin) > rows(&title_only) + 40);
}

fn spine(fonts: &FontSet, text: &SpineText, seed: u8, w_mm: f32) -> Vec<u8> {
    let (w, h) = (128, 1024);
    let mut img = vec![0u8; w * h];
    let style = SpineStyle {
        seed,
        ..SpineStyle::default()
    };
    draw_spine(
        fonts,
        text,
        style,
        [w_mm / 1000.0, 0.2, 0.13],
        &mut img,
        w,
        h,
        w,
    );
    img
}

#[test]
fn a_bottom_to_top_spine_is_the_half_turn_of_a_top_to_bottom_one() {
    let (w, h) = (128usize, 1024usize);
    let fonts = fonts();
    // A seed without the mark of the imprint, and no number in the series: the whole
    // spine turns.
    let seed = (0..=255u8).find(|&s| rand(s, 9) >= 0.35).unwrap();
    for w_mm in [10.0, 20.0] {
        let text = SpineText {
            title: "Der Zauberberg".into(),
            surname: "Mann".into(),
            ..SpineText::default()
        };
        let down = spine(&fonts, &text, seed, w_mm);
        let up = spine(
            &fonts,
            &SpineText {
                direction: crate::SpineDirection::BottomToTop,
                ..text
            },
            seed,
            w_mm,
        );
        let ink = down.iter().filter(|&&v| v > 128).count();
        assert!(ink > 500, "{w_mm} mm: {ink} pixels of ink");
        let differ = |a: &[u8], turn: bool| {
            (0..h * w)
                .filter(|&i| {
                    let j = if turn { h * w - 1 - i } else { i };
                    (a[i] as i32 - down[j] as i32).abs() > 96
                })
                .count()
        };
        assert!(
            differ(&up, true) * 50 < ink,
            "{w_mm} mm: {} differ",
            differ(&up, true)
        );
        assert!(differ(&up, false) > ink / 2, "{w_mm} mm: the same as down");
    }
}

#[test]
fn an_upright_spine_stacks_upright_letters_from_the_head() {
    let (w, h) = (128usize, 1024usize);
    let text = SpineText {
        title: "TTTT".into(),
        direction: crate::SpineDirection::Upright,
        ..SpineText::default()
    };
    let img = spine(&fonts(), &text, 0, 20.0);
    let (x0, y0, x1, y1) = ink_box(&img, w, h).expect("ink");
    assert!(y1 - y0 > 3 * (x1 - x0), "{x0} {y0} {x1} {y1}");
    // The first letter stands upright: its bar at the top is wider than its stem.
    let run = |y: usize| img[y * w..][..w].iter().filter(|&&v| v > 128).count();
    let end = (y0..h).find(|&y| run(y) == 0).unwrap();
    let bar = (y0..y0 + 3).map(run).max().unwrap();
    let stem = run((y0 + end) / 2 + 2);
    assert!(bar > 2 * stem && stem > 0, "bar {bar}, stem {stem}");
    assert!(end - y0 > 20, "one letter: {} rows", end - y0);
}

#[test]
fn a_blank_spine_draws_nothing() {
    let text = SpineText {
        title: "A Thin Book".into(),
        surname: "Author".into(),
        series_number: Some("2".into()),
        direction: crate::SpineDirection::Blank,
        ..SpineText::default()
    };
    for w_mm in [6.0, 20.0] {
        assert!(spine(&fonts(), &text, 3, w_mm).iter().all(|&v| v == 0));
    }
}
