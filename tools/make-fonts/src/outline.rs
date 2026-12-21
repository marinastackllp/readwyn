//! The glyphs of a TrueType font as owned shapes: read from `glyf`, decomposed into
//! contours, and written back into `glyf` and `loca`.

use write_fonts::from_obj::ToOwnedTable;
use write_fonts::read::tables::glyf::CurvePoint;
use write_fonts::read::tables::glyf::{Anchor, Glyph as ReadGlyph};
use write_fonts::read::types::GlyphId;
use write_fonts::read::{FontRef, TableProvider};
use write_fonts::tables::glyf::{
    Bbox, CompositeGlyph, Contour, GlyfLocaBuilder, Glyph, SimpleGlyph,
};
use write_fonts::tables::loca::LocaFormat;

use crate::{Result, err};

#[derive(Clone, Debug)]
pub enum Shape {
    Empty,
    Simple(SimpleGlyph),
    Composite(CompositeGlyph),
}

/// A decomposed contour: (x, y, on curve) for each point.
pub type Points = Vec<(f64, f64, bool)>;

pub fn load(font: &FontRef) -> Result<Vec<Shape>> {
    let glyf = font.glyf().map_err(|e| err(format!("glyf: {e}")))?;
    let loca = font.loca(None).map_err(|e| err(format!("loca: {e}")))?;
    let count = font
        .maxp()
        .map_err(|e| err(format!("maxp: {e}")))?
        .num_glyphs();
    (0..count)
        .map(|gid| {
            let glyph = loca
                .get_glyf(GlyphId::new(gid.into()), &glyf)
                .map_err(|e| err(format!("glyph {gid}: {e}")))?;
            Ok(match glyph {
                None => Shape::Empty,
                Some(ReadGlyph::Simple(simple)) => Shape::Simple(simple.to_owned_table()),
                Some(ReadGlyph::Composite(composite)) => {
                    Shape::Composite(composite.to_owned_table())
                }
            })
        })
        .collect()
}

/// The contours of glyph `gid` with every component resolved into outlines, as the
/// rasterizer draws them.
pub fn decompose(shapes: &[Shape], gid: usize) -> Result<Vec<Points>> {
    decompose_at(shapes, gid, 0)
}

fn decompose_at(shapes: &[Shape], gid: usize, depth: usize) -> Result<Vec<Points>> {
    if depth > 16 {
        return Err(err(format!("glyph {gid}: components nest too deep")));
    }
    let shape = shapes
        .get(gid)
        .ok_or_else(|| err(format!("component glyph {gid} does not exist")))?;
    Ok(match shape {
        Shape::Empty => Vec::new(),
        Shape::Simple(simple) => simple
            .contours
            .iter()
            .map(|c| {
                c.iter()
                    .map(|p| (f64::from(p.x), f64::from(p.y), p.on_curve))
                    .collect()
            })
            .collect(),
        Shape::Composite(composite) => {
            let mut contours: Vec<Points> = Vec::new();
            for component in composite.components() {
                let child = decompose_at(shapes, component.glyph.to_u32() as usize, depth + 1)?;
                let t = component.transform;
                let (xx, yx, xy, yy) = (
                    t.xx.to_f32() as f64,
                    t.yx.to_f32() as f64,
                    t.xy.to_f32() as f64,
                    t.yy.to_f32() as f64,
                );
                let transformed: Vec<Points> = child
                    .iter()
                    .map(|c| {
                        c.iter()
                            .map(|&(x, y, on)| (xx * x + xy * y, yx * x + yy * y, on))
                            .collect()
                    })
                    .collect();
                let (dx, dy) = match component.anchor {
                    Anchor::Offset { x, y } => (f64::from(x), f64::from(y)),
                    Anchor::Point { base, component } => {
                        let parent = contours.iter().flatten().nth(base as usize);
                        let own = transformed.iter().flatten().nth(component as usize);
                        match (parent, own) {
                            (Some(p), Some(c)) => (p.0 - c.0, p.1 - c.1),
                            _ => return Err(err(format!("glyph {gid}: bad anchor points"))),
                        }
                    }
                };
                contours.extend(transformed.into_iter().map(|c| {
                    c.into_iter()
                        .map(|(x, y, on)| (x + dx, y + dy, on))
                        .collect()
                }));
            }
            contours
        }
    })
}

/// The bounding box of the points of `contours` (the control box, as `glyf` stores it).
pub fn bounds(contours: &[Points]) -> Option<Bbox> {
    let mut points = contours.iter().flatten();
    let first = points.next()?;
    let (mut x0, mut y0, mut x1, mut y1) = (first.0, first.1, first.0, first.1);
    for &(x, y, _) in points {
        x0 = x0.min(x);
        y0 = y0.min(y);
        x1 = x1.max(x);
        y1 = y1.max(y);
    }
    Some(Bbox {
        x_min: x0.floor() as i16,
        y_min: y0.floor() as i16,
        x_max: x1.ceil() as i16,
        y_max: y1.ceil() as i16,
    })
}

/// Sets the bounding box of each glyph from its points; a composite gets the box of its
/// resolved outline.
pub fn recompute_bounds(shapes: &mut [Shape]) -> Result<()> {
    for gid in 0..shapes.len() {
        let bbox = match &shapes[gid] {
            Shape::Empty => continue,
            _ => bounds(&decompose(shapes, gid)?).unwrap_or_default(),
        };
        match &mut shapes[gid] {
            Shape::Simple(simple) => simple.bbox = bbox,
            Shape::Composite(composite) => composite.bbox = bbox,
            Shape::Empty => {}
        }
    }
    Ok(())
}

pub fn bbox(shape: &Shape) -> Option<Bbox> {
    match shape {
        Shape::Empty => None,
        Shape::Simple(simple) if simple.contours.iter().all(|c| c.is_empty()) => None,
        Shape::Simple(simple) => Some(simple.bbox),
        Shape::Composite(composite) => Some(composite.bbox),
    }
}

/// A simple glyph of the decomposed `contours`, rounded to whole units, without
/// instructions.
pub fn simple_from(contours: &[Points]) -> Result<Shape> {
    if contours.iter().all(|c| c.is_empty()) {
        return Ok(Shape::Empty);
    }
    let contours: Vec<Contour> = contours
        .iter()
        .filter(|c| !c.is_empty())
        .map(|c| {
            let points: Result<Vec<CurvePoint>> = c
                .iter()
                .map(|&(x, y, on)| {
                    Ok(CurvePoint::new(
                        crate::be::to_i16(crate::be::ot_round(x), "x")?,
                        crate::be::to_i16(crate::be::ot_round(y), "y")?,
                        on,
                    ))
                })
                .collect();
            points.map(Contour::from)
        })
        .collect::<Result<_>>()?;
    let mut simple = SimpleGlyph {
        contours,
        ..Default::default()
    };
    simple.recompute_bounding_box();
    Ok(Shape::Simple(simple))
}

pub fn build(shapes: &[Shape]) -> Result<(Vec<u8>, Vec<u8>, LocaFormat)> {
    let mut builder = GlyfLocaBuilder::new();
    for (gid, shape) in shapes.iter().enumerate() {
        let glyph = match shape {
            Shape::Empty => Glyph::Empty,
            Shape::Simple(simple) => Glyph::Simple(simple.clone()),
            Shape::Composite(composite) => Glyph::Composite(composite.clone()),
        };
        builder
            .add_glyph(&glyph)
            .map_err(|e| err(format!("glyph {gid}: {e}")))?;
    }
    let (glyf, loca, format) = builder.build();
    Ok((
        crate::sfnt::dump(&glyf, "glyf")?,
        crate::sfnt::dump(&loca, "loca")?,
        format,
    ))
}

#[cfg(test)]
#[path = "outline_tests.rs"]
mod tests;
