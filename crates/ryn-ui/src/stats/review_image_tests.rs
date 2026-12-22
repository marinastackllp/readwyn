use super::*;
use std::path::{Path, PathBuf};

/// The reference image of [`summary`] on Linux and Windows. Write it again with
/// `RYN_REVIEW_IMAGE_WRITE=1` after a change of the card, and read the PNG before the
/// commit.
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

/// A cover of 64 × 96 pixels: red above, blue below.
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

/// The card in the bundled faces of the app, so it paints the same on every machine.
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

/// The top of the row of 2 covers of [`summary`]: centred between the last label of the
/// figures (279 points) and the mark (590 points), (279 + 590 - 96) / 2.
const COVER_TOP: f32 = 386.5;

fn temp_dir(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("ryn-review-{name}-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

/// The faces of the card are the bundled faces of the app, so the PNG does not fall back
/// to another face.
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
    // The 2 covers make a row of 136 points, centred: the first starts at 142 points.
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
    // The cover has the round corners of the board (`.cover`, radius 4): the panel shows
    // in the corner.
    let corner = image.get_pixel(284, top).0;
    assert_eq!(corner, [255, 255, 255, 255], "{corner:?}");
    std::fs::remove_dir_all(&dir).unwrap();
}

/// Linux and Windows paint with the same canvas and the bundled faces, so the card
/// matches one reference image on both, within the rounding of the rasterizer.
#[cfg(not(target_os = "macos"))]
#[test]
fn the_png_matches_its_reference_image() {
    let dir = temp_dir("reference");
    // The card of the board with 25 covers: a picture on every third cover, and too small
    // for the titles of the others.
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
    for (a, b) in image.pixels().zip(reference.pixels()) {
        let most = (0..4).map(|c| a.0[c].abs_diff(b.0[c])).max().unwrap_or(0);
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

/// The top of the last row of figures: the headline, the first two rows of 28 + 16 + 14.
const LAST_ROW: f32 = 34. + 17. + 14. + 40. + 14. + 2. * (28. + 16. + 14.);

/// A figure that does not fit its column wraps at a word to the next line, as the card
/// on the screen does: "Science fiction and fantasy" in the right column does not run past
/// the right edge of the words, and "fantasy" shows on a second line. "Historical fiction"
/// stays on one line (`YearReviewSummary.dc.html`).
#[test]
fn a_long_top_genre_wraps_to_a_second_line_in_the_image() {
    #[cfg(target_os = "macos")]
    crate::fonts::register_with_core_text();
    let mut card = summary(None);
    let short = paint(&card);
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
    // The second line is in the ink of the figure (gray 0.2), darker than a label.
    let second_line = |image: &image::RgbaImage| {
        (px(LAST_ROW + 30.)..px(LAST_ROW + 54.))
            .any(|y| (px(column)..px(right)).any(|x| image.get_pixel(x, y).0[0] < 80))
    };
    assert!(second_line(&image), "\"fantasy\" on the second line");
    assert!(!second_line(&short), "\"Historical fiction\" on one line");
}

/// A figure wraps at the spaces of its value; a value that fits stays on one line, and a
/// word wider than the column breaks inside, so nothing runs past the column.
#[test]
fn the_lines_of_a_figure_wrap_at_its_words() {
    let mut measure = |s: &str| s.chars().count() as f32 * 10.;
    assert_eq!(
        figure_lines("Historical fiction", 169., &mut measure),
        ["Historical", "fiction"]
    );
    assert_eq!(figure_lines("38", 169., &mut measure), ["38"]);
    assert_eq!(
        figure_lines("An Author with a Very Long Name", 169., &mut measure),
        ["An Author with a", "Very Long Name"]
    );
    assert_eq!(
        figure_lines("Supercalifragilistic", 100., &mut measure),
        ["Supercalif", "ragilistic"]
    );
}

/// A row of figures is as high as its highest figure: the labels of a row stay on one
/// line, and the next row starts under the label of the wrapped figure.
#[test]
fn a_wrapped_figure_moves_its_label_and_the_next_row_down() {
    let figures = vec![
        ("38".to_owned(), "books finished".to_owned()),
        ("Historical fiction".to_owned(), "top genre".to_owned()),
        ("12,904".to_owned(), "pages".to_owned()),
    ];
    let mut measure = |s: &str| s.chars().count() as f32 * 10.;
    let places = figure_places(&figures, 100., &mut measure);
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

#[test]
fn the_card_saves_as_a_png() {
    #[cfg(target_os = "macos")]
    crate::fonts::register_with_core_text();
    let dir = temp_dir("save");
    let path = dir.join("Readwyn 2026 in books.png");
    crate::card_image::save(&paint(&summary(None)), &path).unwrap();
    let bytes = std::fs::read(&path).unwrap();
    assert_eq!(&bytes[1..4], b"PNG");
    std::fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn the_png_for_the_clipboard_is_the_card() {
    #[cfg(target_os = "macos")]
    crate::fonts::register_with_core_text();
    let bytes = crate::card_image::png(&paint(&summary(None))).unwrap();
    let decoded = image::load_from_memory(&bytes).unwrap();
    assert_eq!((decoded.width(), decoded.height()), (840, 1280));
}

/// The image draws the grid of the card (`ryn_view::stats::summary_grid`): the shape with
/// the largest covers, the latest book first, the short row last and centred, and the grid
/// centred on the card and between the last label of the figures and the mark.
#[test]
fn the_covers_of_the_image_make_the_grid_of_the_card() {
    let top = 300.;
    // The last label of the figures ends 28 points over the room, and the mark starts 14
    // points under it.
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

    // 9 covers make a row of 5 and a centred row of 4 under it.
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

/// The room of the covers starts 28 points under the last label of the figures, also
/// under a figure that wraps.
#[test]
fn the_room_of_the_covers_starts_under_the_figures() {
    let mut figures = summary(None).figures;
    figures.truncate(4);
    let mut measure = |s: &str| s.chars().count() as f32 * 10.;
    let top = 119.;
    let two_rows = figure_places(&figures, top, &mut measure);
    assert_eq!(covers_top(&two_rows, top), top + 58. + 44. + 28.);
    figures.push(("Historical fiction".into(), "top genre".into()));
    let wrapped = figure_places(&figures, top, &mut measure);
    assert_eq!(covers_top(&wrapped, top), top + 2. * 58. + 28. + 44. + 28.);
    assert_eq!(covers_top(&[], top), top + 14.);
}

/// A cover without a picture shows its title in the ink of the card, at the top of the
/// cover, as the card on the screen does (`.cover.blank.mini`).
#[test]
fn a_blank_cover_of_the_image_shows_its_title() {
    #[cfg(target_os = "macos")]
    crate::fonts::register_with_core_text();
    let image = paint(&summary(None));
    // The first cover: 64 × 96 from (142, COVER_TOP), in the centred row of 2, its title 8
    // points from its edges.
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
