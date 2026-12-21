use super::*;
use crate::spine as ct;
use crate::spine_layout::{SpineLayout, rand, spine_layout, to_srgb};
use crate::{Bands, Ink, Typeface};

fn font_dir() -> std::path::PathBuf {
    std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../ryn-ui/assets/fonts")
}

#[derive(Debug)]
struct Diff {
    /// The ink boxes (x0, y0, x1, y1) of Core Text and of this module.
    boxes: [Option<(usize, usize, usize, usize)>; 2],
    /// The largest difference of an edge of the ink boxes, in pixels.
    edge: usize,
    /// The total ink of this module over the total ink of Core Text, minus 1.
    ink: f64,
    /// The sum of the differences of the mean ink of blocks of 8 × 8 pixels, over the
    /// sum of the mean ink of Core Text: 0 for the same picture; a line in another
    /// place or of another size gives a large share.
    blocks: f64,
}

fn measure(a: &[u8], b: &[u8], w: usize, h: usize) -> Diff {
    let boxes = [
        super::tests::ink_box(a, w, h),
        super::tests::ink_box(b, w, h),
    ];
    let edge = match boxes {
        [Some(p), Some(q)] => [
            p.0.abs_diff(q.0),
            p.1.abs_diff(q.1),
            p.2.abs_diff(q.2),
            p.3.abs_diff(q.3),
        ]
        .into_iter()
        .max()
        .unwrap(),
        [None, None] => 0,
        _ => usize::MAX,
    };
    let sum = |img: &[u8]| img.iter().map(|&v| v as f64).sum::<f64>();
    let (sa, sb) = (sum(a), sum(b));
    let ink = if sa > 0.0 { sb / sa - 1.0 } else { sb };
    let block = |img: &[u8], bx: usize, by: usize| {
        let mut t = 0.0;
        for y in by * 8..((by + 1) * 8).min(h) {
            for x in bx * 8..((bx + 1) * 8).min(w) {
                t += img[y * w + x] as f64;
            }
        }
        t
    };
    let (mut d, mut t) = (0.0, 0.0);
    for by in 0..h.div_ceil(8) {
        for bx in 0..w.div_ceil(8) {
            let (pa, pb) = (block(a, bx, by), block(b, bx, by));
            d += (pa - pb).abs();
            t += pa;
        }
    }
    Diff {
        boxes,
        edge,
        ink,
        blocks: if t > 0.0 { d / t } else { d },
    }
}

fn out_dir() -> Option<std::path::PathBuf> {
    std::env::var_os("RYN_SPINE_COMPARE")?;
    let target = std::env::var_os("CARGO_TARGET_DIR")
        .map(std::path::PathBuf::from)
        .unwrap_or_else(|| std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../target"));
    let dir = target.join("spine-compare");
    std::fs::create_dir_all(&dir).ok()?;
    Some(dir)
}

fn save(path: &std::path::Path, data: &[u8], w: usize, h: usize, color: png::ColorType) {
    let file = std::io::BufWriter::new(std::fs::File::create(path).unwrap());
    let mut encoder = png::Encoder::new(file, w as u32, h as u32);
    encoder.set_color(color);
    encoder.set_depth(png::BitDepth::Eight);
    encoder
        .write_header()
        .unwrap()
        .write_image_data(data)
        .unwrap();
}

/// Writes the two images and, for a look, one image with Core Text at the left, this
/// module in the middle, and both over each other at the right (Core Text in red, this
/// module in green).
#[allow(clippy::too_many_arguments)]
fn write(
    name: &str,
    ct_img: &[u8],
    cos_img: &[u8],
    ct_ink: &[u8],
    cos_ink: &[u8],
    w: usize,
    h: usize,
    rgba: bool,
) {
    let Some(dir) = out_dir() else {
        return;
    };
    let color = if rgba {
        png::ColorType::Rgba
    } else {
        png::ColorType::Grayscale
    };
    save(
        &dir.join(format!("{name}-coretext.png")),
        ct_img,
        w,
        h,
        color,
    );
    save(
        &dir.join(format!("{name}-cosmic.png")),
        cos_img,
        w,
        h,
        color,
    );
    let gap = 6;
    let sw = 3 * w + 2 * gap;
    let mut side = vec![0u8; sw * h * 3];
    for y in 0..h {
        for x in 0..w {
            let (a, b) = (ct_ink[y * w + x], cos_ink[y * w + x]);
            for (panel, rgb) in [(0, [a, a, a]), (1, [b, b, b]), (2, [a, b, 0])] {
                let i = (y * sw + panel * (w + gap) + x) * 3;
                side[i..i + 3].copy_from_slice(&rgb);
            }
        }
        for panel in 0..2 {
            for x in 0..gap {
                let i = (y * sw + panel * (w + gap) + w + x) * 3;
                side[i..i + 3].copy_from_slice(&[60, 60, 200]);
            }
        }
    }
    save(
        &dir.join(format!("{name}-side.png")),
        &side,
        sw,
        h,
        png::ColorType::Rgb,
    );
}

/// A seed whose spine takes the faces of the app and that passes `test`.
fn seed(test: impl Fn(u8) -> bool) -> u8 {
    (0..=255u8)
        .find(|&s| rand(s, 21) < 0.45 && test(s))
        .expect("a seed")
}

fn layout_seed(layout: SpineLayout, w_mm: f64) -> u8 {
    seed(|s| {
        spine_layout(
            SpineStyle {
                seed: s,
                ..SpineStyle::default()
            },
            w_mm,
        ) == layout
    })
}

fn text(title: &str, surname: &str) -> SpineText {
    SpineText {
        direction: Default::default(),
        title: title.into(),
        surname: surname.into(),
        author: String::new(),
        series_number: None,
    }
}

/// The largest differences that the cases may have: the edges of the ink box in
/// pixels, the total ink, and the blocks (see [`Diff`]).
const MAX_EDGE: usize = 3;
const MAX_INK: f64 = 0.06;
const MAX_BLOCKS: f64 = 0.12;

fn check(name: &str, d: &Diff, failures: &mut Vec<String>) {
    println!(
        "{name:28} edge {:3} px  ink {:+6.2} %  blocks {:5.2} %  {:?}",
        d.edge,
        d.ink * 100.0,
        d.blocks * 100.0,
        d.boxes
    );
    if d.edge > MAX_EDGE || d.ink.abs() > MAX_INK || d.blocks > MAX_BLOCKS {
        failures.push(format!("{name}: {d:?}"));
    }
}

#[test]
fn the_drawing_matches_core_text() {
    let spine_fonts = SpineFonts::from_dir(&font_dir());
    let ct_fonts = ct::FontSet::new(&spine_fonts);
    let fonts = FontSet::new(&spine_fonts);
    let mut failures = Vec::new();

    let style = |seed: u8| SpineStyle {
        seed,
        ..SpineStyle::default()
    };
    let mut spines: Vec<(&str, SpineText, SpineStyle, [f32; 3])> = vec![
        (
            "thin",
            text("Dune", "Herbert"),
            style(seed(|_| true)),
            [0.011, 0.178, 0.108],
        ),
        (
            "thin-ellipsis",
            text(
                "The Hitchhiker's Guide to the Galaxy: The Complete Trilogy in Five Parts",
                "Adams",
            ),
            style(seed(|_| true)),
            [0.009, 0.178, 0.108],
        ),
        (
            "classic",
            text("The Left Hand of Darkness", "Le Guin"),
            SpineStyle {
                bands: Bands::HeadTail,
                ..style(layout_seed(SpineLayout::Classic, 28.0))
            },
            [0.028, 0.2, 0.13],
        ),
        (
            "classic-two-lines",
            text(
                "A Brief History of Seven Killings and Other Stories",
                "James",
            ),
            style(layout_seed(SpineLayout::Classic, 34.0)),
            [0.034, 0.234, 0.155],
        ),
        (
            "author-first",
            text("Middlemarch", "Eliot"),
            style(layout_seed(SpineLayout::AuthorFirst, 20.0)),
            [0.02, 0.2, 0.13],
        ),
        (
            "big-author",
            text("The Shining", "King"),
            SpineStyle {
                bands: Bands::Raised,
                caps: true,
                ..style(layout_seed(SpineLayout::BigAuthor, 24.0))
            },
            [0.024, 0.235, 0.155],
        ),
        (
            "literary",
            text("Austerlitz", "Sebald"),
            style(layout_seed(SpineLayout::Literary, 20.0)),
            [0.02, 0.2, 0.13],
        ),
        (
            "stacked",
            text("The Name of the Rose", "Eco"),
            style(layout_seed(SpineLayout::Stacked, 36.0)),
            [0.036, 0.24, 0.16],
        ),
    ];
    let numbered = seed(|s| {
        rand(s, 1) < 0.7
            && rand(s, 9) < 0.35
            && spine_layout(style(s), 18.0) == SpineLayout::Classic
    });
    spines.push((
        "caps-number-mark",
        SpineText {
            series_number: Some("3".into()),
            ..text("The Fellowship of the Ring", "Tolkien")
        },
        SpineStyle {
            caps: true,
            bands: Bands::Lines,
            ..style(numbered)
        },
        [0.018, 0.2, 0.13],
    ));
    for (name, face) in [
        ("sans", Typeface::Sans),
        ("serif-bold", Typeface::SerifBold),
        ("serif-light", Typeface::SerifLight),
    ] {
        spines.push((
            name,
            text("Pride and Prejudice", "Austen"),
            SpineStyle {
                typeface: face,
                bands: Bands::Head,
                ..style(layout_seed(SpineLayout::Classic, 22.0))
            },
            [0.022, 0.198, 0.13],
        ));
    }
    for kind in 0..4u32 {
        let s =
            seed(|s| rand(s, 9) < 0.35 && (rand(s, 3) * 4.0) as u32 == kind && rand(s, 1) >= 0.7);
        spines.push((
            [
                "mark-circle",
                "mark-diamond",
                "mark-square",
                "mark-triangle",
            ][kind as usize],
            text("Bleak House", "Dickens"),
            SpineStyle {
                bands: Bands::Tail,
                ..style(s)
            },
            [0.03, 0.21, 0.14],
        ));
    }
    let (w, h) = (128usize, 1024usize);
    for (name, text, style, size) in &spines {
        let mut a = vec![0u8; w * h];
        let mut b = vec![0u8; w * h];
        ct::draw_spine(&ct_fonts, text, *style, *size, &mut a, w, h, w);
        draw_spine(&fonts, text, *style, *size, &mut b, w, h, w);
        write(&format!("spine-{name}"), &a, &b, &a, &b, w, h, false);
        check(
            &format!("spine {name}"),
            &measure(&a, &b, w, h),
            &mut failures,
        );
    }

    let covers = [
        ("serif", Typeface::Serif, false, Ink::Light),
        ("serif-caps", Typeface::Serif, true, Ink::Gold),
        ("sans", Typeface::Sans, false, Ink::Light),
        ("serif-bold-caps", Typeface::SerifBold, true, Ink::Light),
    ];
    let (w, h) = (512usize, 768usize);
    let color = [0.03, 0.05, 0.12];
    let band = [0.6, 0.45, 0.2];
    for (name, face, caps, ink) in covers {
        let text = SpineText {
            author: "Ursula K. Le Guin".into(),
            ..text("The Left Hand of Darkness", "Le Guin")
        };
        let style = SpineStyle {
            typeface: face,
            caps,
            ink,
            ..SpineStyle::default()
        };
        let a = ct::draw_cover(&ct_fonts, &text, style, color, band, w, h);
        let b = draw_cover(&fonts, &text, style, color, band, w, h);
        assert_eq!(b.len(), w * h * 4);
        let bg = to_srgb(color).map(|v| (v * 255.0).round());
        let ink_of = |img: &[u8]| -> Vec<u8> {
            img.chunks(4)
                .map(|p| {
                    let d: f64 = (0..3).map(|c| (p[c] as f64 - bg[c]).abs()).sum();
                    d.min(255.0) as u8
                })
                .collect()
        };
        let (ia, ib) = (ink_of(&a), ink_of(&b));
        write(&format!("cover-{name}"), &a, &b, &ia, &ib, w, h, true);
        check(
            &format!("cover {name}"),
            &measure(&ia, &ib, w, h),
            &mut failures,
        );
    }

    let (w, h) = (512usize, 770usize);
    let pages = [
        ("title-page", seed(|s| rand(s, 41) >= 0.3), false),
        (
            "title-page-caps",
            seed(|s| rand(s, 41) >= 0.3 && (rand(s, 3) * 4.0) as u32 == 1),
            true,
        ),
        ("half-title", seed(|s| rand(s, 41) < 0.3), false),
    ];
    for (name, s, caps) in pages {
        let text = SpineText {
            author: "Ursula K. Le Guin".into(),
            ..text("The Left Hand of Darkness", "Le Guin")
        };
        let style = SpineStyle {
            seed: s,
            caps,
            ..SpineStyle::default()
        };
        let a = ct::draw_title_page(&ct_fonts, &text, style, w, h);
        let b = draw_title_page(&fonts, &text, style, w, h);
        let ink_of = |img: &[u8]| -> Vec<u8> { img.chunks(4).map(|p| 255 - p[0]).collect() };
        let (ia, ib) = (ink_of(&a), ink_of(&b));
        write(&format!("page-{name}"), &a, &b, &ia, &ib, w, h, true);
        check(
            &format!("page {name}"),
            &measure(&ia, &ib, w, h),
            &mut failures,
        );
    }

    let run =
        |text: &str, rect: [f32; 4], size: f32, align: f32, sans: bool, tracking: f32| TextRun {
            text: text.into(),
            rect,
            size,
            align,
            sans,
            tracking,
        };
    let runs = [
        run(
            "SCIENCE FICTION",
            [16.0, 8.0, 496.0, 56.0],
            26.0,
            0.5,
            false,
            0.12,
        ),
        run(
            "History of the Middle Ages",
            [16.0, 64.0, 496.0, 100.0],
            20.0,
            0.0,
            false,
            0.0,
        ),
        run(
            "ROOM 3 · GALLERY",
            [16.0, 104.0, 496.0, 140.0],
            18.0,
            1.0,
            true,
            0.08,
        ),
        run(
            "A very long line of text that has to shrink to fit its narrow box",
            [16.0, 150.0, 300.0, 190.0],
            22.0,
            0.5,
            false,
            0.0,
        ),
    ];
    let (w, h) = (512usize, 200usize);
    let a = ct::draw_text(&spine_fonts, &runs, w, h);
    let b = draw_text(&spine_fonts, &runs, w, h);
    write("text", &a, &b, &a, &b, w, h, false);
    check("text", &measure(&a, &b, w, h), &mut failures);

    assert!(failures.is_empty(), "{failures:#?}");
}
