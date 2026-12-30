use super::*;
use crate::spine_layout::{SpineLayout, rand, spine_layout};
use crate::{Bands, Typeface};

fn app_fonts() -> std::path::PathBuf {
    std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../ryn-ui/assets/fonts")
}

fn fonts() -> FontSet {
    FontSet::new(&SpineFonts::from_dir(&app_fonts()))
}

pub(super) fn ink_box(img: &[u8], w: usize, h: usize) -> Option<(usize, usize, usize, usize)> {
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
fn the_faces_of_the_app_are_found_by_their_family() {
    let fonts = fonts();
    assert_eq!(fonts.serif.name, "Literata-SemiBold");
    assert_eq!(fonts.serif_bold.name, "Literata-Bold");
    assert_eq!(fonts.serif_regular.name, "Literata-Regular");
    assert_eq!(fonts.sans.name, "Geist-SemiBold");
    let mut cx = fonts.context();
    let widths: Vec<f64> = [
        &fonts.serif,
        &fonts.serif_bold,
        &fonts.serif_regular,
        &fonts.sans,
    ]
    .iter()
    .map(|f| Line::new(&mut cx, f, 10.0, "Darkness", 0.0).width)
    .collect();
    for i in 0..4 {
        for j in i + 1..4 {
            assert!((widths[i] - widths[j]).abs() > 0.05, "{widths:?}");
        }
    }
    assert!((0.6..0.8).contains(&fonts.serif.cap), "{}", fonts.serif.cap);
}

#[test]
fn a_face_that_the_system_does_not_have_is_left_out() {
    let mut db = fontdb::Database::new();
    for file in ["Literata-Regular.ttf", "Literata-Italic.ttf"] {
        db.load_font_file(app_fonts().join(file)).unwrap();
    }
    let found = |spec| Face::find(&db, &spec).map(|(_, face)| face.name);
    assert_eq!(
        found(face("Literata", 400)).as_deref(),
        Some("Literata-Regular")
    );
    assert_eq!(
        found(italic("Literata", 400)).as_deref(),
        Some("Literata-Italic")
    );
    assert_eq!(found(face("Literata", 700)), None, "no bold weight");
    assert_eq!(found(condensed("Literata", 400)), None, "no narrow face");
    assert_eq!(found(face("No Such Family", 400)), None);

    let mut upright = fontdb::Database::new();
    upright
        .load_font_file(app_fonts().join("Literata-Regular.ttf"))
        .unwrap();
    assert!(Face::find(&upright, &italic("Literata", 400)).is_none());
}

#[test]
fn the_spines_take_faces_of_the_system_and_several_arrangements() {
    let mut fonts = fonts();
    let stand_ins = vec![
        fonts.serif_bold.clone(),
        fonts.serif_regular.clone(),
        fonts.sans.clone(),
    ];
    fonts.system = std::array::from_fn(|_| stand_ins.clone());
    let style = |seed: u8| SpineStyle {
        seed,
        ..SpineStyle::default()
    };
    let mut layouts = std::collections::HashSet::new();
    let mut faces = std::collections::HashSet::new();
    let mut app = 0;
    for seed in 0..=255u8 {
        layouts.insert(format!("{:?}", spine_layout(style(seed), 32.0)));
        assert_ne!(spine_layout(style(seed), 20.0), SpineLayout::Stacked);
        let face = fonts.spine_title(Typeface::Serif, seed);
        faces.insert(face.name.clone());
        if std::ptr::eq(face, &fonts.serif) {
            app += 1;
        }
    }
    assert_eq!(layouts.len(), 5, "{layouts:?}");
    assert_eq!(faces.len(), 4, "{faces:?}");
    assert!((90..150).contains(&app), "{app}");
    fonts.system = Default::default();
    assert!((0..=255u8).all(|s| std::ptr::eq(fonts.spine_title(Typeface::Serif, s), &fonts.serif)));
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
    let band = (26.0 / 200.0 * h as f64) as usize;
    assert!(
        y0 >= band - 2 && y1 <= h - band + 2,
        "{y0} {y1} band {band}"
    );
}

#[test]
fn the_tops_of_the_letters_point_to_the_front_cover() {
    let (w, h) = (128, 1024);
    let mut img = vec![0u8; w * h];
    let seed = (0..=255u8)
        .find(|&s| {
            spine_layout(
                SpineStyle {
                    seed: s,
                    ..SpineStyle::default()
                },
                20.0,
            ) == SpineLayout::Literary
        })
        .unwrap();
    let text = SpineText {
        title: "T".into(),
        ..SpineText::default()
    };
    let style = SpineStyle {
        seed,
        typeface: Typeface::Sans,
        ..SpineStyle::default()
    };
    draw_spine(&fonts(), &text, style, [0.02, 0.2, 0.13], &mut img, w, h, w);
    let (x0, y0, x1, y1) = ink_box(&img, w, h).expect("ink");
    let rows_in = |x: usize| (y0..=y1).filter(|&y| img[y * w + x] > 128).count();
    let right = rows_in(x1 - 1);
    let left = rows_in(x0 + 1);
    assert!(right > 2 * left, "bar {right} stem {left}");
}

#[test]
fn a_spine_with_a_big_author_shows_its_title_beside_a_long_surname() {
    let (w, h) = (128, 1024);
    let fonts = fonts();
    let text = SpineText {
        title: "Reproducibility and Replicability in Science".into(),
        surname: "National Academies of Sciences".into(),
        ..SpineText::default()
    };
    let spines = (0..=255u8).map(|seed| SpineStyle {
        seed,
        caps: true,
        ..SpineStyle::default()
    });
    let without_mark = |style: &SpineStyle| rand(style.seed, 9) >= 0.35;
    for style in spines
        .filter(|&style| spine_layout(style, 18.0) == SpineLayout::BigAuthor)
        .filter(without_mark)
        .take(2)
    {
        let mut img = vec![0u8; w * h];
        draw_spine(
            &fonts,
            &text,
            style,
            [0.018, 0.208, 0.137],
            &mut img,
            w,
            h,
            w,
        );
        let (_, _, _, y1) = ink_box(&img, w, h).expect("ink");
        assert!(y1 > h * 6 / 10, "seed {}: no title, {y1}", style.seed);
    }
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
    let (w, h) = (192usize, 289usize);
    for (seed, shows_author) in [(0, true), (5, true), (2, false)] {
        let style = SpineStyle {
            seed,
            ..SpineStyle::default()
        };
        let rgba = draw_title_page(&fonts, &text, style, w, h);
        assert_eq!(rgba.len(), w * h * 4);
        let paper = |x: usize, y: usize| rgba[(y * w + x) * 4] > 250;
        let margins = (0..h).all(|y| (0..w / 10).all(|x| paper(x, y) && paper(w - 1 - x, y)));
        assert!(margins, "seed {seed}: ink in a margin");
        let ink = page_ink(&rgba, w, h);
        let (x0, y0, x1, y1) = ink_box(&ink, w, h).expect("ink");
        assert!(
            y0 > h * 15 / 100 && y0 < h / 2 && y1 < h * 95 / 100,
            "seed {seed}: {y0} {y1}"
        );
        let mid = (x0 + x1) as f64 / 2.0;
        assert!(
            (mid - w as f64 / 2.0).abs() < w as f64 * 0.04,
            "seed {seed}: {mid}"
        );
        let author = (h * 45 / 100..h * 80 / 100).any(|y| ink[y * w..][..w].contains(&255));
        assert_eq!(
            author, shows_author,
            "seed {seed}: the author under the title"
        );
    }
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

#[test]
fn a_spine_fills_only_its_width_of_a_wider_stride() {
    let (w, h, stride) = (64, 512, 80);
    let mut img = vec![7u8; stride * h + 5];
    draw_spine(
        &fonts(),
        &SpineText {
            title: "Middlemarch".into(),
            surname: "Eliot".into(),
            ..SpineText::default()
        },
        SpineStyle::default(),
        [0.03, 0.2, 0.13],
        &mut img,
        w,
        h,
        stride,
    );
    assert!((0..h).all(|y| {
        img[y * stride + w..(y + 1) * stride]
            .iter()
            .all(|&v| v == 0)
    }));
    assert!(img[..stride * h].iter().any(|&v| v > 128));
    assert_eq!(&img[stride * h..], &[7; 5]);
}

#[test]
fn text_covers_its_rectangle_and_nothing_else() {
    let runs = [TextRun {
        text: "Science fiction".into(),
        rect: [10.0, 10.0, 190.0, 50.0],
        size: 20.0,
        align: 0.5,
        sans: false,
        tracking: 0.0,
    }];
    let img = draw_text(&SpineFonts::from_dir(&app_fonts()), &runs, 200, 100);
    let shown = |x: usize, y: usize| img[y * 200 + x] as u32;
    let inside: u32 = (10..50)
        .flat_map(|y| (10..190).map(move |x| (x, y)))
        .map(|(x, y)| shown(x, y))
        .sum();
    assert!(inside > 50_000, "{inside}");
    let outside: Vec<_> = (0..100)
        .flat_map(|y| (0..200).map(move |x| (x, y)))
        .filter(|&(x, y)| !((9..191).contains(&x) && (9..51).contains(&y)))
        .filter(|&(x, y)| shown(x, y) > 0)
        .collect();
    assert!(outside.is_empty(), "ink at {:?}", &outside[..1]);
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

#[test]
fn tracking_moves_the_letters_of_a_line_apart_in_both_directions() {
    let fonts = fonts();
    let mut cx = fonts.context();
    for text in ["שלום עולם", "Dune 2", "שלום Dune"] {
        let mut xs = |tracking: f64| {
            let line = Line::new(&mut cx, &fonts.serif, 10.0, text, tracking);
            let mut xs: Vec<f64> = line.glyphs.iter().map(|g| g.x as f64).collect();
            xs.sort_by(f64::total_cmp);
            xs
        };
        let (plain, tracked) = (xs(0.0), xs(0.14));
        assert_eq!(plain.len(), text.chars().count(), "{text}");
        for (i, (a, b)) in plain.iter().zip(&tracked).enumerate() {
            let moved = b - a;
            assert!(
                (moved - 1.4 * i as f64).abs() < 0.01,
                "{text}: letter {i} from the left moved by {moved}"
            );
        }
    }
}

#[test]
fn an_italic_or_narrow_face_takes_a_missing_letter_from_an_upright_font() {
    let fonts = fonts();
    let mut cx = fonts.context();
    for (style, stretch) in [
        (Style::Italic, Stretch::Normal),
        (Style::Normal, Stretch::SemiCondensed),
    ] {
        let mut db = fontdb::Database::new();
        db.load_font_file(app_fonts().join("Literata-Italic.ttf"))
            .unwrap();
        let mut info = db.faces().next().unwrap().clone();
        db.remove_face(info.id);
        (info.style, info.stretch) = (style, stretch);
        db.push_face_info(info);
        let own = db.faces().next().unwrap().id;
        db.load_font_file(app_fonts().join("Literata-Regular.ttf"))
            .unwrap();
        db.load_font_file(app_fonts().join("script-names/japanese.ttf"))
            .unwrap();
        let japanese = db
            .faces()
            .find(|f| f.families[0].0 == "Readwyn Names Japanese")
            .unwrap()
            .id;
        let face = Face::of(&db, own).unwrap();
        cx.system = FontSystem::new_with_locale_and_db("en-US".into(), db);

        let line = Line::new(&mut cx, &face, 10.0, "Dune 日本語", 0.0);
        let used: Vec<fontdb::ID> = line.glyphs.iter().map(|g| g.font).collect();
        let expected = [[own; 5].as_slice(), &[japanese; 3]].concat();
        assert_eq!(used, expected, "{style:?} {stretch:?}");
        assert!(
            line.glyphs.iter().all(|g| g.id != 0),
            "{style:?} {stretch:?}"
        );

        // No font of this test has the letters, so only the full stop has a glyph.
        let mut line = Line::new(&mut cx, &face, 10.0, "א.בג", 0.0);
        line.glyphs.sort_by(|a, b| a.x.total_cmp(&b.x));
        let has_glyph: Vec<bool> = line.glyphs.iter().map(|g| g.id != 0).collect();
        assert_eq!(
            has_glyph,
            [false, false, true, false],
            "{style:?} {stretch:?}"
        );
    }
}

#[test]
fn a_book_shows_a_title_in_a_script_whose_font_the_reader_downloaded() {
    let japanese = std::fs::read(app_fonts().join("script-names/japanese.ttf")).unwrap();
    let fonts = SpineFonts {
        scripts: vec![Arc::new(japanese)],
        ..SpineFonts::from_dir(&app_fonts())
    };
    let fonts = FontSet::with_system(fontdb::Database::new(), &fonts);
    let mut cx = fonts.context();
    for face in [&fonts.serif, &fonts.serif_bold, &fonts.sans] {
        let line = Line::new(&mut cx, face, 10.0, "日本語", 0.0);
        let ids: Vec<u16> = line.glyphs.iter().map(|g| g.id).collect();
        assert!(ids.len() == 3 && !ids.contains(&0), "{face:?}: {ids:?}");
    }
}

#[test]
fn a_title_with_paragraphs_in_two_directions_is_one_line() {
    let fonts = fonts();
    let mut cx = fonts.context();
    for separator in [
        '\u{2029}', '\u{85}', '\u{1c}', '\u{1d}', '\u{1e}', '\n', '\r',
    ] {
        let title = format!("\u{5e1}\u{5e4}\u{5e8}{separator}Darkness");
        let shaped = shape_line(&mut cx.system, &fonts.serif.attrs(), &title);
        let ends: Vec<usize> = shaped
            .spans
            .iter()
            .flat_map(|span| &span.words)
            .flat_map(|word| &word.glyphs)
            .map(|glyph| glyph.end)
            .collect();
        assert_eq!(ends.into_iter().max(), Some(title.len()), "{separator:?}");
    }
}
