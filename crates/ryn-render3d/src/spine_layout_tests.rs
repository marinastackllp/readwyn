use super::*;

#[test]
fn the_mark_of_a_seed_stays_the_same_at_each_size() {
    let a = MarkShape::of(7, 10.0, 20.0);
    let b = MarkShape::of(7, 4.0, 4.0);
    assert_eq!(a.kind, b.kind);
}

#[test]
fn the_seeds_give_every_mark() {
    let kinds: Vec<MarkKind> = (0..=255u8)
        .map(|s| MarkShape::of(s, 1.0, 1.0).kind)
        .collect();
    for kind in [
        MarkKind::Circle,
        MarkKind::Diamond,
        MarkKind::Square,
        MarkKind::Triangle,
    ] {
        assert!(kinds.contains(&kind), "{kind:?}");
    }
}

#[test]
fn the_apex_of_a_triangle_points_to_the_head_in_both_directions_of_y() {
    let mark = MarkShape {
        kind: MarkKind::Triangle,
        w: 10.0,
        h: 10.0,
    };
    assert_eq!(mark.corners(0.0, 0.0, 1.0)[1], (0.0, 4.0));
    assert_eq!(mark.corners(0.0, 0.0, -1.0)[1], (0.0, -4.0));
}

#[test]
fn a_square_mark_is_a_little_smaller_than_the_box_of_a_circle() {
    let of = |kind| {
        MarkShape {
            kind,
            w: 10.0,
            h: 20.0,
        }
        .rect(100.0, 200.0)
    };
    assert_eq!(of(MarkKind::Circle), (95.0, 190.0, 10.0, 20.0));
    assert_eq!(of(MarkKind::Square), (96.0, 192.0, 8.0, 16.0));
}

struct Chars;

struct CharsLine(f64);

impl TextLine for CharsLine {
    fn width(&self) -> f64 {
        self.0
    }
}

impl TextEngine for Chars {
    type Face = ();
    type Line = CharsLine;

    fn line(&mut self, _: &(), size: f64, text: &str, _: f64) -> CharsLine {
        CharsLine(text.chars().count() as f64 * size)
    }

    fn cap_ratio(&self, _: &()) -> f64 {
        0.7
    }
}

impl SpineSurface for Chars {
    fn vertical(&mut self, _: &CharsLine, _: f64, _: f64) {}

    fn horizontal(&mut self, _: &CharsLine, _: f64) {}

    fn mark(&mut self, _: MarkShape, _: f64, _: f64) {}
}

#[test]
fn a_surname_of_each_length_has_a_layout_on_each_spine() {
    let faces = FaceTable {
        serif: (),
        serif_bold: (),
        serif_regular: (),
        sans: (),
        system: Default::default(),
    };
    for bands in [Bands::None, Bands::HeadTail, Bands::Raised] {
        for seed in 0..=255u8 {
            let style = SpineStyle {
                bands,
                seed,
                ..SpineStyle::default()
            };
            for w_mm in [5.0, 13.0, 18.0, 28.0, 40.0] {
                for chars in (0..=60).step_by(4) {
                    let text = SpineText {
                        title: "The Left Hand of Darkness".into(),
                        surname: "x".repeat(chars),
                        ..SpineText::default()
                    };
                    spine_text(&mut Chars, &faces, &text, style, (w_mm, 178.0), (1.0, 1.0));
                }
            }
        }
    }
}

#[test]
fn a_title_wraps_at_its_spaces() {
    let lines = wrap(&mut Chars, &(), 1.0, "The Moon and Sixpence", 0.0, 10.0);
    assert_eq!(lines, ["The Moon", "and", "Sixpence"]);
}

#[test]
fn a_japanese_title_wraps_between_its_characters() {
    let lines = wrap(&mut Chars, &(), 1.0, "吾輩は猫である", 0.0, 4.0);
    assert_eq!(lines, ["吾輩は猫", "である"]);
    let lines = wrap(&mut Chars, &(), 1.0, "あいう「猫」", 0.0, 4.0);
    assert_eq!(lines, ["あいう", "「猫」"]);
    let lines = wrap(&mut Chars, &(), 1.0, "채식주의자 한강", 0.0, 6.0);
    assert_eq!(lines, ["채식주의자", "한강"]);
}

#[test]
fn a_japanese_title_splits_into_two_lines_between_its_characters() {
    assert_eq!(
        two_lines("吾輩は猫である"),
        Some(("吾輩は".to_owned(), "猫である".to_owned()))
    );
    assert_eq!(
        two_lines("The Moon and Sixpence"),
        Some(("The Moon".to_owned(), "and Sixpence".to_owned()))
    );
    assert_eq!(two_lines("Middlemarch"), None);
}
