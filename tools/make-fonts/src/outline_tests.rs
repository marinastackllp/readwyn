use super::*;
use write_fonts::tables::glyf::{Component, ComponentFlags, Transform};

fn square(x0: i16, y0: i16, size: i16) -> Shape {
    let contour = Contour::from(vec![
        CurvePoint::on_curve(x0, y0),
        CurvePoint::on_curve(x0, y0 + size),
        CurvePoint::on_curve(x0 + size, y0 + size),
        CurvePoint::on_curve(x0 + size, y0),
    ]);
    let mut simple = SimpleGlyph {
        contours: vec![contour],
        ..Default::default()
    };
    simple.recompute_bounding_box();
    Shape::Simple(simple)
}

#[test]
fn a_composite_resolves_into_moved_contours_and_takes_their_box() {
    let component = Component::new(
        GlyphId::new(0),
        Anchor::Offset { x: 100, y: -20 },
        Transform::default(),
        ComponentFlags::default(),
    );
    let composite = CompositeGlyph::new(component, Bbox::default());
    let mut shapes = vec![square(10, 0, 50), Shape::Composite(composite)];
    let contours = decompose(&shapes, 1).unwrap();
    assert_eq!(contours[0][0], (110.0, -20.0, true));
    recompute_bounds(&mut shapes).unwrap();
    let bbox = bbox(&shapes[1]).unwrap();
    assert_eq!(
        (bbox.x_min, bbox.y_min, bbox.x_max, bbox.y_max),
        (110, -20, 160, 30)
    );
}
