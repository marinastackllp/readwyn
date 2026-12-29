use super::*;
use gpui::accesskit::Rect;

pub fn in_language(code: &str) {
    ryn_text::set_language(ryn_text::Decision {
        language: code.to_owned(),
        wanted: code.to_owned(),
    });
    assert_eq!(ryn_text::language(), code, "the language of this process");
}

/// The font of the tests draws each character 0.6 em wide.
pub fn width_of(text: &str, size: f32) -> f32 {
    text.chars().count() as f32 * 0.6 * size
}

pub fn rect(bounds: Bounds<Pixels>) -> Rect {
    Rect::new(
        f64::from(f(bounds.left())),
        f64::from(f(bounds.top())),
        f64::from(f(bounds.right())),
        f64::from(f(bounds.bottom())),
    )
}

pub fn rect_inside(part: Rect, whole: Rect) -> bool {
    part.x0 >= whole.x0 - 0.5
        && part.x1 <= whole.x1 + 0.5
        && part.y0 >= whole.y0 - 0.5
        && part.y1 <= whole.y1 + 0.5
}

pub fn is_inside(part: Bounds<Pixels>, whole: Bounds<Pixels>) -> bool {
    rect_inside(rect(part), rect(whole))
}
