use super::*;

#[cfg(not(target_os = "macos"))]
fn reference(shape: ReviewShape, spoilers: bool) -> std::path::PathBuf {
    let shape = match shape {
        ReviewShape::Portrait => "portrait",
        ReviewShape::Wide => "wide",
    };
    let name = if spoilers {
        format!("review_card_{shape}_spoilers.png")
    } else {
        format!("review_card_{shape}.png")
    };
    std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("src/book")
        .join(name)
}

const REVIEW: &str = "Eliot writes about ordinary people as if their lives were the most \
    important thing in the world, and by the end you believe her. Dorothea and Lydgate make \
    the same mistake from opposite sides. The chapter in Rome is the best thing I have read \
    this year.";

fn gray(l: f32) -> Hsla {
    Hsla {
        h: 0.,
        s: 0.,
        l,
        a: 1.,
    }
}

pub(in crate::book) fn card(review: &str, spoilers: bool) -> ReviewCard {
    let accent = Hsla {
        h: 0.63,
        s: 1.,
        l: 0.59,
        a: 1.,
    };
    ReviewCard {
        text: ReviewCardText {
            kicker: "Review".into(),
            title: "Middlemarch".into(),
            author: Some("George Eliot".into()),
            rating: Some(14),
            review: review.into(),
            finished: Some("Finished 30 May 2026".into()),
            spoilers,
        },
        cover: ImageCover {
            picture: None,
            title: "Middlemarch".into(),
        },
        colors: CardColors {
            panel: gray(1.),
            ink: gray(0.05),
            ink_2: gray(0.4),
            line: gray(0.91),
            accent,
            accent_ink: Hsla { l: 0.5, ..accent },
            on_accent: gray(1.),
            star: Hsla {
                h: 0.1,
                s: 1.,
                l: 0.38,
                a: 1.,
            },
            star_empty: gray(0.85),
            cover_blank: gray(0.93),
            warn: Hsla {
                h: 0.11,
                s: 1.,
                l: 0.27,
                a: 1.,
            },
        },
        ui_face: "Geist".into(),
        title_face: crate::theme::HEADLINE_FACE.into(),
        book_face: crate::theme::BOOK_FACE.into(),
    }
}

fn wrap(text: &str, size: f32, width: f32, max_lines: usize) -> Vec<String> {
    crate::fit::fit_lines(text, width, max_lines, &mut |line| {
        line.chars().count() as f32 * size / 2.
    })
}

const KIND: ReviewType = ReviewType {
    max: 20.,
    min: 15.,
    leading: 1.5,
};

#[test]
fn a_short_review_shows_larger() {
    let fit = fit_review("Slow, then wonderful.", 300., 200., KIND, &mut wrap);
    assert_eq!(fit.size, 25.);
    assert_eq!(fit.line_height, 38.);
    assert_eq!(fit.lines, vec!["Slow, then wonderful."]);
}

#[test]
fn a_review_takes_the_largest_size_that_fits() {
    let text = "aaaa bbbb cccc dddd eeee ffff gggg hhhh iiii jjjj kkkk llll";
    let fit = fit_review(text, 300., 100., KIND, &mut wrap);
    assert_eq!(fit.size, 20.);
    assert_eq!(fit.lines.len(), 2);
    let fit = fit_review(text, 300., 50., KIND, &mut wrap);
    assert_eq!(fit.size, 16.5);
    assert_eq!(fit.lines.len(), 2);
}

#[test]
fn a_long_review_ends_with_an_ellipsis_at_the_smallest_size() {
    let text = "word ".repeat(200);
    let fit = fit_review(text.trim(), 300., 100., KIND, &mut wrap);
    assert_eq!(fit.size, 15.);
    assert_eq!(fit.line_height, 23.);
    assert_eq!(fit.lines.len(), 4, "100 / 23 = 4 lines");
    assert!(fit.lines[3].ends_with('…'), "{:?}", fit.lines);
}

#[test]
fn a_very_long_review_fits_without_a_measure_of_the_text_that_does_not_show() {
    let text = "word ".repeat(10_000);
    let mut measured = 0;
    let fit = fit_review(
        text.trim(),
        300.,
        100.,
        KIND,
        &mut |text, size, width, max| {
            crate::fit::fit_lines(text, width, max, &mut |line| {
                measured += line.len();
                line.chars().count() as f32 * size / 2.
            })
        },
    );
    assert_eq!((fit.size, fit.lines.len()), (15., 4));
    assert!(measured < 10 * text.len(), "{measured} bytes");
}

/// On the other systems, the reference images give the size and the corners.
#[cfg(target_os = "macos")]
#[test]
fn each_shape_paints_at_twice_its_size_with_round_corners() {
    crate::fonts::register_with_core_text();
    for (shape, (w, h)) in [
        (ReviewShape::Portrait, (840, 1280)),
        (ReviewShape::Wide, (1200, 630)),
    ] {
        let image = paint(&card(REVIEW, true), shape);
        assert_eq!((image.width(), image.height()), (w, h), "{shape:?}");
        assert_eq!(
            image.get_pixel(0, 0)[3],
            0,
            "{shape:?}: a transparent corner"
        );
        assert_eq!(
            image.get_pixel(w - 1, h - 1)[3],
            0,
            "{shape:?}: a transparent corner"
        );
        assert_eq!(
            image.get_pixel(w / 2, 2).0,
            [255, 255, 255, 255],
            "{shape:?}: the panel"
        );
    }
}

/// Not on macOS: the antialiasing of Core Graphics differs slightly from tiny-skia.
#[cfg(not(target_os = "macos"))]
fn matches_its_reference_image(shape: ReviewShape, spoilers: bool) {
    let image = paint(&card(REVIEW, spoilers), shape);
    let path = reference(shape, spoilers);
    if std::env::var_os("RYN_REVIEW_CARD_WRITE").is_some() {
        return image.save(&path).unwrap();
    }
    let expected = image::open(&path)
        .unwrap_or_else(|e| panic!("{}: {e}", path.display()))
        .to_rgba8();
    assert!(
        image == expected,
        "{shape:?} differs from {}; write it again with RYN_REVIEW_CARD_WRITE=1",
        path.display()
    );
}

#[cfg(not(target_os = "macos"))]
#[test]
fn the_portrait_png_matches_its_reference_image() {
    matches_its_reference_image(ReviewShape::Portrait, false);
}

#[cfg(not(target_os = "macos"))]
#[test]
fn the_portrait_png_with_spoilers_matches_its_reference_image() {
    matches_its_reference_image(ReviewShape::Portrait, true);
}

#[cfg(not(target_os = "macos"))]
#[test]
fn the_wide_png_matches_its_reference_image() {
    matches_its_reference_image(ReviewShape::Wide, false);
}

#[cfg(not(target_os = "macos"))]
#[test]
fn the_wide_png_with_spoilers_matches_its_reference_image() {
    matches_its_reference_image(ReviewShape::Wide, true);
}

#[test]
fn a_review_with_paragraphs_in_two_directions_paints() {
    #[cfg(target_os = "macos")]
    crate::fonts::register_with_core_text();
    let mut card = card("", false);
    let mut p = Painter::<Surface>::new(300., 40.);
    for separator in ['\u{2029}', '\u{85}', '\u{1c}', '\u{1d}', '\u{1e}'] {
        card.text.review = format!("\u{5e1}\u{5e4}\u{5e8}{separator}A great book");
        let fit = review_lines(&mut p, &card, 300., 40., KIND);
        let shown = fit.lines.concat();
        assert!(shown.contains("great book"), "{separator:?}: {fit:?}");
        draw_review(&mut p, &card, &fit, 0., 0.);
    }
}
