use super::*;

fn word() -> Wordmark {
    let font = std::fs::read(crate::font_path()).unwrap();
    wordmark(&font).unwrap()
}

#[test]
fn the_word_sits_on_the_baseline_with_the_tails_of_y_below_it() {
    let w = word();
    // "r" starts at its side bearing; the ascender of "d" rises to the cap height of
    // Manrope (0.72 em); the tails of "y" drop below the baseline.
    assert!(w.bounds.0 > 0.0 && w.bounds.0 < 20.0, "{:?}", w.bounds);
    assert!((w.bounds.1 + 72.0).abs() < 4.0, "{:?}", w.bounds);
    assert!(w.bounds.3 > 15.0, "{:?}", w.bounds);
    assert!((w.cap - 0.72).abs() < 0.001);
    assert_eq!(w.path.matches('M').count(), w.path.matches('Z').count());
}

#[test]
fn the_tracking_narrows_the_word_by_its_share_of_each_advance() {
    let font = std::fs::read(crate::font_path()).unwrap();
    let w = wordmark(&font).unwrap();
    let face = rustybuzz::Face::from_slice(&font, 0).unwrap();
    let mut buffer = rustybuzz::UnicodeBuffer::new();
    buffer.push_str(WORD);
    let shaped = rustybuzz::shape(&face, &[], buffer);
    let s = EM / f64::from(face.units_per_em());
    let n = shaped.glyph_positions().len();
    let last = shaped.glyph_positions()[..n - 1]
        .iter()
        .map(|p| f64::from(p.x_advance) * s + TRACKING_EM * EM)
        .sum::<f64>();
    // The last glyph ("n") starts where the tracked advances end; its right edge is
    // less than one advance beyond.
    let n_advance = f64::from(shaped.glyph_positions()[n - 1].x_advance) * s;
    assert!(
        w.bounds.2 > last && w.bounds.2 < last + n_advance,
        "{:?} {last}",
        w.bounds
    );
}

#[test]
fn the_lockup_hangs_the_mark_from_the_cap_height() {
    let w = word();
    let svg = lockup_svg(&w, "#000", "#111");
    assert!(
        svg.contains("transform=\"translate(0 -72) scale(1.774) translate(-16 -4)\""),
        "{svg}"
    );
    assert!(svg.contains("viewBox=\"0 -72 "), "{svg}");
}

#[test]
fn a_curve_extremum_inside_the_curve_grows_the_box() {
    assert_eq!(quad_extremum(0.0, 10.0, 0.0), Some(0.5));
    assert_eq!(quad_extremum(0.0, 5.0, 10.0), None);
}
