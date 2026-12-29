use super::*;
use std::path::{Path, PathBuf};

#[cfg(not(target_os = "macos"))]
const REFERENCE: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/src/stats/review_image_reference.png"
);

fn gray(l: f32) -> Hsla {
    Hsla {
        h: 0.,
        s: 0.,
        l,
        a: 1.,
    }
}

fn cover(dir: &Path) -> PathBuf {
    let path = dir.join("cover.png");
    let cover = image::RgbaImage::from_fn(64, 96, |_, y| {
        if y < 48 {
            image::Rgba([200, 40, 40, 255])
        } else {
            image::Rgba([40, 40, 200, 255])
        }
    });
    cover.save(&path).unwrap();
    path
}

fn summary(cover: Option<PathBuf>) -> Summary {
    Summary {
        kicker: "2026 in books".into(),
        headline: "Your year, in one card".into(),
        figures: vec![
            ("214 h".into(), "for an average reader".into()),
            ("38".into(), "books finished".into()),
            ("12,904".into(), "pages".into()),
            ("23 days".into(), "longest streak".into()),
            ("Kazuo Ishiguro".into(), "top author".into()),
            ("Historical fiction".into(), "top genre".into()),
        ],
        covers: vec![
            ImageCover {
                picture: cover,
                title: "Piranesi".into(),
            },
            ImageCover {
                picture: None,
                title: "Middlemarch".into(),
            },
        ],
        panel: gray(1.),
        ink: gray(0.05),
        ink_2: gray(0.4),
        accent: Hsla {
            h: 0.6,
            s: 0.7,
            l: 0.45,
            a: 1.,
        },
        accent_ink: gray(0.2),
        on_accent: gray(1.),
        cover_blank: gray(0.9),
        ui_face: "Geist".into(),
        headline_face: crate::theme::HEADLINE_FACE.into(),
        figure_face: crate::theme::TITLE_FACE.into(),
    }
}

const COVER_TOP: f32 = 386.5;

fn temp_dir(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("ryn-review-{name}-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

#[cfg(target_os = "macos")]
#[test]
fn the_headline_face_of_the_png_is_the_bundled_display_face() {
    crate::fonts::register_with_core_text();
    let headline = core_text::font::new_from_name(crate::theme::HEADLINE_FACE, 34.).unwrap();
    assert_eq!(headline.family_name(), crate::theme::HEADLINE_FACE);
}

#[test]
fn the_card_paints_at_twice_its_size_with_round_corners() {
    #[cfg(target_os = "macos")]
    crate::fonts::register_with_core_text();
    let image = paint(&summary(None));
    assert_eq!((image.width(), image.height()), (840, 1280));
    assert_eq!(image.get_pixel(0, 0)[3], 0, "the corner is transparent");
    assert_eq!(
        image.get_pixel(839, 1279)[3],
        0,
        "the corner is transparent"
    );
    assert_eq!(image.get_pixel(420, 2).0, [255, 255, 255, 255], "the panel");
    let blank = image.get_pixel(284 + 20, ((COVER_TOP + 48.) * SCALE) as u32);
    assert_eq!(blank.0[3], 255);
    assert!(blank.0[0] < 240 && blank.0[0] > 220, "{:?}", blank);
}

#[test]
fn a_cover_fills_its_place() {
    #[cfg(target_os = "macos")]
    crate::fonts::register_with_core_text();
    let dir = temp_dir("cover");
    let image = paint(&summary(Some(cover(&dir))));
    let top = (COVER_TOP * SCALE) as u32;
    let red = image.get_pixel(284 + 64, top + 40).0;
    let blue = image.get_pixel(284 + 64, top + 150).0;
    assert!(red[0] > 180 && red[2] < 60, "{red:?}");
    assert!(blue[2] > 180 && blue[0] < 60, "{blue:?}");
    let corner = image.get_pixel(284, top).0;
    assert_eq!(corner, [255, 255, 255, 255], "{corner:?}");
    std::fs::remove_dir_all(&dir).unwrap();
}

#[cfg(not(target_os = "macos"))]
#[test]
fn the_png_matches_its_reference_image() {
    let dir = temp_dir("reference");
    let picture = cover(&dir);
    let mut card = summary(None);
    let titles = [
        "Piranesi",
        "Middlemarch",
        "Walden",
        "Jane Eyre",
        "Persuasion",
    ];
    card.covers = (0..25)
        .map(|i| ImageCover {
            picture: (i % 3 == 0).then(|| picture.clone()),
            title: titles[i % titles.len()].into(),
        })
        .collect();
    let image = paint(&card);
    std::fs::remove_dir_all(&dir).unwrap();
    assert_eq!((image.width(), image.height()), (840, 1280));
    if std::env::var_os("RYN_REVIEW_IMAGE_WRITE").is_some() {
        image.save(REFERENCE).unwrap();
    }
    let reference = image::open(REFERENCE)
        .expect("the reference image: write it with RYN_REVIEW_IMAGE_WRITE=1")
        .to_rgba8();
    assert_eq!(reference.dimensions(), image.dimensions());
    let mut total = 0u64;
    let mut far = 0u32;
    let row = 4 * image.width() as usize;
    let rows = image.chunks(row).zip(reference.chunks(row));
    let pixels = |row: &[u8]| row.as_chunks::<4>().0.to_vec();
    let differ = rows.filter(|(a, b)| a != b);
    for (a, b) in differ.flat_map(|(a, b)| pixels(a).into_iter().zip(pixels(b))) {
        let most = (0..4).map(|c| a[c].abs_diff(b[c])).max().unwrap_or(0);
        total += u64::from(most);
        if most > 48 {
            far += 1;
        }
    }
    let pixels = image.width() * image.height();
    let mean = total as f64 / f64::from(pixels);
    assert!(mean < 0.5, "a mean difference of {mean}");
    assert!(far < pixels / 1000, "{far} pixels differ by more than 48");
}

const LAST_ROW: f32 = 34. + 17. + 14. + 40. + 14. + 2. * (28. + 16. + 14.);

#[test]
fn a_long_top_genre_wraps_to_a_second_line_in_the_image() {
    #[cfg(target_os = "macos")]
    crate::fonts::register_with_core_text();
    let mut card = summary(None);
    card.figures[5].0 = "Science fiction and fantasy".into();
    let image = paint(&card);
    let px = |v: f32| (v * SCALE) as u32;
    let right = WIDTH - LEFT;
    for y in px(LAST_ROW)..px(LAST_ROW + 28.) {
        for x in px(right)..px(WIDTH - 8.) {
            let pixel = image.get_pixel(x, y).0;
            assert_eq!(pixel, [255, 255, 255, 255], "ink at ({x}, {y})");
        }
    }
    let column = LEFT + (WIDTH - 2. * LEFT - 18.) / 2. + 18.;
    let second_line = |from: f32, to: f32| {
        (px(LAST_ROW + 30.)..px(LAST_ROW + 54.))
            .any(|y| (px(from)..px(to)).any(|x| image.get_pixel(x, y).0[0] < 80))
    };
    assert!(second_line(column, right), "\"fantasy\" on the second line");
    assert!(!second_line(LEFT, column), "\"Kazuo Ishiguro\" on one line");
}

#[test]
fn a_long_headline_and_a_long_label_wrap_in_the_image() {
    #[cfg(target_os = "macos")]
    crate::fonts::register_with_core_text();
    let px = |v: f32| (v * SCALE) as u32;
    let ink = |image: &image::RgbaImage, x: (f32, f32), y: (f32, f32)| {
        (px(y.0)..px(y.1)).any(|py| (px(x.0)..px(x.1)).any(|px| image.get_pixel(px, py).0[0] < 160))
    };
    let (top, right) = (34. + 17. + 14., WIDTH - LEFT);
    let mut card = summary(None);
    card.figures[0].1 = "für einen durchschnittlichen Leser".into();
    let mut p = Painter::<Surface>::new(1., 1.);
    let font = p.font(&card.headline_face, 34., false);
    for headline in [
        "Votre année, en une carte",
        "Il tuo anno in una scheda",
        "Twój rok na jednej karcie",
        "Dein Jahr auf einer Karte",
    ] {
        let room = WIDTH - 2. * LEFT;
        let lines = text_lines(headline, room, &mut |text| p.width(text, font.as_ref()));
        assert_eq!(lines.len(), 2, "{lines:?}");
        let fits = lines
            .iter()
            .all(|line| p.width(line, font.as_ref()) <= room);
        assert!(fits, "{lines:?}");
        card.headline = headline.into();
    }
    let image = paint(&card);
    assert!(
        !ink(&image, (right, WIDTH), (top, top + 80.)),
        "ink right of the text"
    );
    assert!(
        ink(&image, (LEFT, right), (top + 48., top + 72.)),
        "a second line"
    );
    let label = top + 80. + 14. + 28.;
    let column = (WIDTH - 2. * LEFT - 18.) / 2.;
    assert!(
        !ink(
            &image,
            (LEFT + column, LEFT + column + 18.),
            (label, label + 32.)
        ),
        "ink between the columns"
    );
    assert!(
        ink(&image, (LEFT, LEFT + column), (label + 18., label + 30.)),
        "a second line of the label"
    );
    assert!(
        !ink(&image, (LEFT, LEFT + column), (label + 33., label + 46.)),
        "the next row is under the label"
    );
}

#[test]
fn the_lines_of_a_figure_wrap_at_its_words() {
    let mut measure = |s: &str| s.chars().count() as f32 * 10.;
    assert_eq!(
        text_lines("Historical fiction", 169., &mut measure),
        ["Historical", "fiction"]
    );
    assert_eq!(text_lines("38", 169., &mut measure), ["38"]);
    assert_eq!(
        text_lines("An Author with a Very Long Name", 169., &mut measure),
        ["An Author with a", "Very Long Name"]
    );
    assert_eq!(
        text_lines("Supercalifragilistic", 100., &mut measure),
        ["Supercalif", "ragilistic"]
    );
}

#[test]
fn a_wrapped_figure_moves_its_label_and_the_next_row_down() {
    let figures = vec![
        ("38".to_owned(), "books finished".to_owned()),
        ("Historical fiction".to_owned(), "top genre".to_owned()),
        ("12,904".to_owned(), "pages".to_owned()),
    ];
    let mut measure = |s: &str| s.chars().count() as f32 * 10.;
    let places = figure_places(&figures, 100., &mut measure, &mut |_| 0.);
    let tops: Vec<(f32, f32, f32)> = places.iter().map(|f| (f.x, f.y, f.label_y)).collect();
    let column = (WIDTH - 2. * LEFT - 18.) / 2.;
    assert_eq!(
        tops,
        [
            (LEFT, 100., 128.),
            (LEFT + column + 18., 100., 156.),
            (LEFT, 100. + 56. + 16. + 14., 100. + 56. + 16. + 14. + 28.),
        ]
    );
    assert_eq!(places[1].lines, ["Historical", "fiction"]);
}

fn small_picture() -> image::RgbaImage {
    image::RgbaImage::from_fn(3, 2, |x, y| {
        image::Rgba([x as u8 * 80, y as u8 * 90, 7, 255])
    })
}

#[test]
fn the_card_saves_as_a_png() {
    let dir = temp_dir("save");
    let path = dir.join("Readwyn 2026 in books.png");
    crate::card_image::save(&small_picture(), &path).unwrap();
    let bytes = std::fs::read(&path).unwrap();
    assert_eq!(&bytes[1..4], b"PNG");
    let saved = image::load_from_memory(&bytes).unwrap().to_rgba8();
    assert_eq!(saved, small_picture());
    std::fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn the_png_for_the_clipboard_is_the_card() {
    let bytes = crate::card_image::png(&small_picture()).unwrap();
    let decoded = image::load_from_memory(&bytes).unwrap().to_rgba8();
    assert_eq!(decoded, small_picture());
}

#[test]
fn the_covers_of_the_image_make_the_grid_of_the_card() {
    let top = 300.;
    let (label, mark) = (top - 2. * 14., HEIGHT - BRAND_BOTTOM - BRAND);
    let centred = |places: &[Place]| {
        let first = places[0];
        let last = places[places.len() - 1];
        let (over, under) = (first.y - label, mark - (last.y + last.h));
        assert!((over - under).abs() < 0.01, "{over} over, {under} under");
    };

    let five = cover_places(5, top);
    assert_eq!(five.len(), 5);
    assert_eq!((five[0].w, five[0].h), (64., 96.));
    assert_eq!(five[0].x, LEFT + 2., "the row of 352 is centred in 356");
    assert_eq!(five[4].x, LEFT + 2. + 4. * 72.);
    assert_eq!(five[4].y, five[0].y, "one row");
    centred(&five);

    let nine = cover_places(9, top);
    assert_eq!((nine[0].w, nine[0].h), (64., 96.));
    assert_eq!(nine[4].y, nine[0].y, "covers 0 to 4 make the first row");
    assert_eq!(
        nine[5].y,
        nine[0].y + 96. + 8.,
        "cover 5 starts the second row"
    );
    assert_eq!(nine[8].y, nine[5].y);
    let right = WIDTH - (nine[4].x + nine[4].w);
    assert_eq!(nine[0].x, right, "the grid is centred on the card");
    assert_eq!(nine[5].x, nine[0].x + 36., "the row of 4 is centred");
    centred(&nine);

    assert_eq!(cover_places(30, top).len(), 27);
    let many = cover_places(25, top);
    assert_eq!(many.len(), 25);
    assert_eq!((many[0].w, many[0].h), (35., 52.5));
    assert!(many[0].y >= top - 14., "{:?} under {top}", many[0]);
    let right = WIDTH - (many[8].x + many[8].w);
    assert_eq!(many[0].x, right, "the grid is centred on the card");
    assert_eq!(
        many[9].x, many[0].x,
        "the tenth cover starts the second row"
    );
    assert!(many[9].y > many[0].y + many[0].h);
    assert_eq!(
        many[18].x, many[1].x,
        "the row of 7 is centred under the rows of 9"
    );
    assert_eq!(many[24].x, many[7].x);
    centred(&many);
}

#[test]
fn the_room_of_the_covers_starts_under_the_figures() {
    let mut figures = summary(None).figures;
    figures.truncate(4);
    let mut measure = |s: &str| s.chars().count() as f32 * 10.;
    let top = 119.;
    let two_rows = figure_places(&figures, top, &mut measure, &mut |_| 0.);
    assert_eq!(covers_top(&two_rows, top), top + 58. + 44. + 28.);
    figures.push(("Historical fiction".into(), "top genre".into()));
    let wrapped = figure_places(&figures, top, &mut measure, &mut |_| 0.);
    assert_eq!(covers_top(&wrapped, top), top + 2. * 58. + 28. + 44. + 28.);
    assert_eq!(covers_top(&[], top), top + 14.);
}

#[test]
fn a_blank_cover_of_the_image_shows_its_title() {
    #[cfg(target_os = "macos")]
    crate::fonts::register_with_core_text();
    let image = paint(&summary(None));
    let ink = |x0: f32, y0: f32, x1: f32, y1: f32| {
        let mut n = 0;
        for y in (y0 * SCALE) as u32..(y1 * SCALE) as u32 {
            for x in (x0 * SCALE) as u32..(x1 * SCALE) as u32 {
                if image.get_pixel(x, y).0[0] < 120 {
                    n += 1;
                }
            }
        }
        n
    };
    assert!(
        ink(150., COVER_TOP + 8., 198., COVER_TOP + 22.) > 20,
        "the title on its first line"
    );
    assert_eq!(
        ink(142., COVER_TOP + 60., 206., COVER_TOP + 96.),
        0,
        "nothing under the title"
    );
}
