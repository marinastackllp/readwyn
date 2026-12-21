use super::*;
use write_fonts::FontBuilder;
use write_fonts::read::types::NameId;
use write_fonts::tables::{
    cmap::Cmap,
    fvar::{AxisInstanceArrays, Fvar, VariationAxisRecord},
    glyf::{Contour, GlyfLocaBuilder, Glyph, SimpleGlyph},
    gvar::{GlyphDelta, GlyphDeltas, GlyphVariations, Gvar},
    head::Head,
    hhea::Hhea,
    hmtx::LongMetric,
    maxp::Maxp,
    os2::Os2,
    post::Post,
    variations::Tent,
};
use write_fonts::types::Fixed;

/// The 40 points of a square of 100 units, 10 units apart, counterclockwise from the
/// origin: point 10 is the top left corner, point 20 the top right, point 30 the
/// bottom right.
fn square_points() -> Vec<(i16, i16)> {
    let mut points: Vec<(i16, i16)> = (0..=10).map(|i| (0, 10 * i)).collect();
    points.extend((1..=10).map(|i| (10 * i, 100)));
    points.extend((1..=10).map(|i| (100, 100 - 10 * i)));
    points.extend((1..=9).map(|i| (100 - 10 * i, 0)));
    points
}

/// A variable font of one axis (wght 400 to 1000, default 400) and one glyph "A": the
/// square of `square_points`, 200 wide. At wght 1000, points 0 and 20 and the advance
/// move; the other points follow by inferred deltas.
fn variable_font() -> Vec<u8> {
    use write_fonts::read::tables::glyf::CurvePoint;
    let mut square = SimpleGlyph {
        contours: vec![Contour::from(
            square_points()
                .into_iter()
                .map(|(x, y)| CurvePoint::on_curve(x, y))
                .collect::<Vec<_>>(),
        )],
        ..Default::default()
    };
    square.recompute_bounding_box();
    let mut glyphs = GlyfLocaBuilder::new();
    glyphs.add_glyph(&Glyph::Empty).unwrap();
    glyphs.add_glyph(&Glyph::Simple(square)).unwrap();
    let (glyf, loca, format) = glyphs.build();
    let mut deltas: Vec<GlyphDelta> = (0..40)
        .map(|i| match i {
            0 => GlyphDelta::required(10, 0),
            20 => GlyphDelta::required(20, 50),
            // Values that only a dense packing would write: they make the sparse
            // packing (only points 0 and 20) the smaller one.
            _ => GlyphDelta::optional(i % 7 + 3, 9 - i % 5),
        })
        .collect();
    deltas.extend([
        GlyphDelta::required(0, 0),
        GlyphDelta::required(40, 0),
        GlyphDelta::required(0, 0),
        GlyphDelta::required(0, 0),
    ]);
    let gvar = Gvar::new(
        vec![
            GlyphVariations::new(GlyphId::new(0), vec![]),
            GlyphVariations::new(
                GlyphId::new(1),
                vec![GlyphDeltas::new(
                    vec![Tent::new(F2Dot14::ONE, None)],
                    deltas,
                )],
            ),
        ],
        1,
    )
    .unwrap();
    let fvar = Fvar::new(AxisInstanceArrays::new(
        vec![VariationAxisRecord::new(
            Tag::new(b"wght"),
            Fixed::from_f64(400.0),
            Fixed::from_f64(400.0),
            Fixed::from_f64(1000.0),
            0,
            NameId::new(256),
        )],
        vec![],
    ));
    let head = Head {
        units_per_em: 1000,
        index_to_loc_format: match format {
            write_fonts::tables::loca::LocaFormat::Short => 0,
            write_fonts::tables::loca::LocaFormat::Long => 1,
        },
        ..Default::default()
    };
    let maxp = Maxp {
        num_glyphs: 2,
        max_points: Some(40),
        max_contours: Some(1),
        max_composite_points: Some(0),
        max_composite_contours: Some(0),
        max_zones: Some(1),
        max_twilight_points: Some(0),
        max_storage: Some(0),
        max_function_defs: Some(0),
        max_instruction_defs: Some(0),
        max_stack_elements: Some(0),
        max_size_of_instructions: Some(0),
        max_component_elements: Some(0),
        max_component_depth: Some(0),
    };
    let hhea = Hhea {
        number_of_h_metrics: 2,
        ..Default::default()
    };
    let hmtx = Hmtx::new(vec![LongMetric::new(0, 0), LongMetric::new(200, 0)], vec![]);
    let mut builder = FontBuilder::new();
    builder
        .add_table(&head)
        .unwrap()
        .add_table(&maxp)
        .unwrap()
        .add_table(&hhea)
        .unwrap()
        .add_table(&hmtx)
        .unwrap()
        .add_table(&glyf)
        .unwrap()
        .add_table(&loca)
        .unwrap()
        .add_table(&Os2::default())
        .unwrap()
        .add_table(&Post::new_v2([".notdef", "A"]))
        .unwrap()
        .add_table(&Cmap::from_mappings([('A', GlyphId::new(1))]).unwrap())
        .unwrap()
        .add_table(&fvar)
        .unwrap()
        .add_table(&gvar)
        .unwrap();
    builder.build()
}

#[test]
fn an_instance_moves_the_points_and_the_advance_by_the_share_of_the_location() {
    let data = instantiate(&variable_font(), &[(Tag::new(b"wght"), 700.0)]).unwrap();
    let font = FontRef::new(&data).unwrap();
    assert!(font.fvar().is_err() && font.gvar().is_err());
    let shapes = outline::load(&font).unwrap();
    let Shape::Simple(square) = &shapes[1] else {
        panic!("not a simple glyph")
    };
    let points: Vec<(i16, i16)> = square.contours[0].iter().map(|p| (p.x, p.y)).collect();
    // wght 700 is halfway to the peak: half of each listed delta. The left edge takes
    // the x delta of point 0 (it lies on its side) and an interpolated y delta; the
    // top edge an interpolated x delta and the y delta of point 20; the right edge
    // the x delta of point 20.
    assert_eq!(points[0], (5, 0));
    assert_eq!(points[5], (5, 63));
    assert_eq!(points[10], (5, 125));
    assert_eq!(points[15], (58, 125));
    assert_eq!(points[20], (110, 125));
    assert_eq!(points[30], (110, 0));
    let hmtx = font.hmtx().unwrap();
    assert_eq!(hmtx.advance(GlyphId::new(1)), Some(220));
    assert_eq!(hmtx.side_bearing(GlyphId::new(1)), Some(5));
    assert_eq!(font.os2().unwrap().us_weight_class(), 700);
}

#[test]
fn an_unlisted_point_between_two_listed_points_interpolates() {
    let original = [(0.0, 0.0), (50.0, 100.0), (100.0, 0.0), (50.0, -10.0)];
    let mut deltas = [Some((10.0, 0.0)), None, Some((20.0, 0.0)), None];
    infer_deltas(&original, &mut deltas);
    // Point 1 lies halfway between points 0 and 2 in x; in y both have the same
    // coordinate and delta.
    assert_eq!(deltas[1], Some((15.0, 0.0)));
    // Point 3 lies between points 2 and 0 (the contour wraps).
    assert_eq!(deltas[3], Some((15.0, 0.0)));
}

#[test]
fn an_unlisted_point_outside_takes_the_delta_of_the_nearer_listed_point() {
    let original = [(0.0, 0.0), (10.0, 2.0), (200.0, 5.0)];
    let mut deltas = [Some((4.0, 1.0)), Some((8.0, 3.0)), None];
    infer_deltas(&original, &mut deltas);
    assert_eq!(deltas[2], Some((8.0, 3.0)));
}

#[test]
fn one_listed_point_moves_its_whole_contour() {
    let original = [(0.0, 0.0), (10.0, 0.0), (10.0, 10.0)];
    let mut deltas = [None, Some((3.0, -2.0)), None];
    infer_deltas(&original, &mut deltas);
    assert_eq!(deltas, [Some((3.0, -2.0)); 3]);
}

#[test]
fn equal_reference_coordinates_with_different_deltas_give_no_delta() {
    assert_eq!(infer_one(5.0, 10.0, 10.0, 1.0, 2.0), 0.0);
    assert_eq!(infer_one(5.0, 10.0, 10.0, 2.0, 2.0), 2.0);
}
