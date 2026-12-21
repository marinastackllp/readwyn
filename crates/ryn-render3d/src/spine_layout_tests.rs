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

/// Every character is one unit wide at size 1.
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

#[test]
fn a_title_wraps_at_its_spaces() {
    let lines = wrap(&mut Chars, &(), 1.0, "The Moon and Sixpence", 0.0, 10.0);
    assert_eq!(lines, ["The Moon", "and", "Sixpence"]);
}

/// A Japanese or Chinese title wraps between its characters, by the rule of
/// `ryn_text::line_break`: "。" never starts a line, and "「" never ends one.
#[test]
fn a_japanese_title_wraps_between_its_characters() {
    let lines = wrap(&mut Chars, &(), 1.0, "吾輩は猫である", 0.0, 4.0);
    assert_eq!(lines, ["吾輩は猫", "である"]);
    let lines = wrap(&mut Chars, &(), 1.0, "あいう「猫」", 0.0, 4.0);
    assert_eq!(lines, ["あいう", "「猫」"]);
    // Korean wraps at its spaces.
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
