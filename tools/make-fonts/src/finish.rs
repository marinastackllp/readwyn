//! The values that follow from the glyphs, computed again before a font is written: the
//! box of `head`, the extents of `hhea`, the profile of `maxp`, the average advance of
//! `OS/2`, and the long metrics of `hmtx` and `vmtx`.

use write_fonts::from_obj::ToOwnedTable;
use write_fonts::read::types::GlyphId;
use write_fonts::read::{FontRef, TableProvider};
use write_fonts::tables::glyf::Bbox;
use write_fonts::types::UfWord;

use crate::outline::{self, Shape};
use crate::sfnt::{dump, parse, rebuild, tag};
use crate::{Result, err};

/// The advances and side bearings of `hmtx` (or `vmtx`) for every glyph.
pub fn metrics(font: &FontRef, vertical: bool) -> Result<Option<Vec<(u16, i16)>>> {
    let count = font
        .maxp()
        .map_err(|e| err(format!("maxp: {e}")))?
        .num_glyphs();
    let read = |gid: u16| -> Option<(u16, i16)> {
        let id = GlyphId::new(gid.into());
        if vertical {
            let v = font.vmtx().ok()?;
            Some((v.advance(id)?, v.side_bearing(id)?))
        } else {
            let h = font.hmtx().ok()?;
            Some((h.advance(id)?, h.side_bearing(id)?))
        }
    };
    if vertical && font.vmtx().is_err() {
        return Ok(None);
    }
    (0..count)
        .map(|gid| read(gid).ok_or_else(|| err(format!("no metrics for glyph {gid}"))))
        .collect::<Result<Vec<_>>>()
        .map(Some)
}

/// The number of long metrics that `advances` needs: the trailing glyphs that share the
/// advance of the last long metric need none.
pub fn long_count(advances: &[u16]) -> usize {
    let mut n = advances.len();
    while n > 1 && advances[n - 1] == advances[n - 2] {
        n -= 1;
    }
    n
}

fn metric_table(metrics: &[(u16, i16)]) -> (usize, Vec<(u16, i16)>, Vec<i16>) {
    let advances: Vec<u16> = metrics.iter().map(|m| m.0).collect();
    let n = long_count(&advances);
    (
        n,
        metrics[..n].to_vec(),
        metrics[n..].iter().map(|m| m.1).collect(),
    )
}

/// `data` with the values that follow from its glyphs and metrics.
pub fn finish(data: &[u8], average: bool) -> Result<Vec<u8>> {
    let font = parse(data)?;
    let shapes = outline::load(&font)?;
    let boxes: Vec<Option<Bbox>> = shapes.iter().map(outline::bbox).collect();
    let h = metrics(&font, false)?.ok_or_else(|| err("no hmtx"))?;
    let mut replace = Vec::new();

    let (n, long, short) = metric_table(&h);
    let hmtx = write_fonts::tables::hmtx::Hmtx::new(
        long.iter()
            .map(|&(a, s)| write_fonts::tables::hmtx::LongMetric::new(a, s))
            .collect(),
        short,
    );
    replace.push((tag(b"hmtx"), dump(&hmtx, "hmtx")?));

    let mut hhea: write_fonts::tables::hhea::Hhea = font
        .hhea()
        .map_err(|e| err(format!("hhea: {e}")))?
        .to_owned_table();
    hhea.number_of_h_metrics = n as u16;
    hhea.advance_width_max = UfWord::new(h.iter().map(|m| m.0).max().unwrap_or(0));
    let inked: Vec<(&(u16, i16), Bbox)> = h
        .iter()
        .zip(&boxes)
        .filter_map(|(m, b)| b.map(|b| (m, b)))
        .collect();
    if !inked.is_empty() {
        let lsb = inked.iter().map(|(m, _)| m.1).min().unwrap();
        let rsb = inked
            .iter()
            .map(|(m, b)| {
                i32::from(m.0) - (i32::from(m.1) + i32::from(b.x_max) - i32::from(b.x_min))
            })
            .min()
            .unwrap();
        let extent = inked
            .iter()
            .map(|(m, b)| i32::from(m.1) + i32::from(b.x_max) - i32::from(b.x_min))
            .max()
            .unwrap();
        hhea.min_left_side_bearing = lsb.into();
        hhea.min_right_side_bearing = (rsb as i16).into();
        hhea.x_max_extent = (extent as i16).into();
    }
    replace.push((tag(b"hhea"), dump(&hhea, "hhea")?));

    if let Some(v) = metrics(&font, true)? {
        let (n, long, short) = metric_table(&v);
        let vmtx = write_fonts::tables::vmtx::Vmtx::new(
            long.iter()
                .map(|&(a, s)| write_fonts::tables::vmtx::LongMetric::new(a, s))
                .collect(),
            short,
        );
        replace.push((tag(b"vmtx"), dump(&vmtx, "vmtx")?));
        if let Ok(vhea) = font.vhea() {
            let mut vhea: write_fonts::tables::vhea::Vhea = vhea.to_owned_table();
            vhea.number_of_long_ver_metrics = n as u16;
            vhea.advance_height_max = UfWord::new(v.iter().map(|m| m.0).max().unwrap_or(0));
            replace.push((tag(b"vhea"), dump(&vhea, "vhea")?));
        }
    }

    let mut head: write_fonts::tables::head::Head = font
        .head()
        .map_err(|e| err(format!("head: {e}")))?
        .to_owned_table();
    if let Some(all) = boxes.iter().flatten().copied().reduce(Bbox::union) {
        head.x_min = all.x_min;
        head.y_min = all.y_min;
        head.x_max = all.x_max;
        head.y_max = all.y_max;
    }
    replace.push((tag(b"head"), dump(&head, "head")?));

    replace.push((tag(b"maxp"), dump(&profile(&font, &shapes)?, "maxp")?));

    let mut os2: write_fonts::tables::os2::Os2 = font
        .os2()
        .map_err(|e| err(format!("OS/2: {e}")))?
        .to_owned_table();
    let widths: Vec<f64> = h
        .iter()
        .filter(|m| m.0 > 0)
        .map(|m| f64::from(m.0))
        .collect();
    if average && !widths.is_empty() {
        let average = widths.iter().sum::<f64>() / widths.len() as f64;
        os2.x_avg_char_width = crate::be::ot_round(average) as i16;
    }
    replace.push((tag(b"OS/2"), dump(&os2, "OS/2")?));

    Ok(rebuild(&font, replace, &[]))
}

fn profile(font: &FontRef, shapes: &[Shape]) -> Result<write_fonts::tables::maxp::Maxp> {
    let mut maxp: write_fonts::tables::maxp::Maxp = font
        .maxp()
        .map_err(|e| err(format!("maxp: {e}")))?
        .to_owned_table();
    maxp.num_glyphs = shapes.len() as u16;
    if maxp.max_points.is_none() {
        return Ok(maxp);
    }
    let (mut points, mut contours) = (0usize, 0usize);
    let (mut composite_points, mut composite_contours) = (0usize, 0usize);
    let (mut elements, mut depth) = (0usize, 0usize);
    for (gid, shape) in shapes.iter().enumerate() {
        match shape {
            Shape::Empty => {}
            Shape::Simple(simple) => {
                points = points.max(simple.contours.iter().map(|c| c.len()).sum());
                contours = contours.max(simple.contours.len());
            }
            Shape::Composite(composite) => {
                let resolved = outline::decompose(shapes, gid)?;
                composite_points = composite_points.max(resolved.iter().map(Vec::len).sum());
                composite_contours = composite_contours.max(resolved.len());
                elements = elements.max(composite.components().len());
                depth = depth.max(nesting(shapes, gid, 0));
            }
        }
    }
    maxp.max_points = Some(points as u16);
    maxp.max_contours = Some(contours as u16);
    maxp.max_composite_points = Some(composite_points as u16);
    maxp.max_composite_contours = Some(composite_contours as u16);
    maxp.max_component_elements = Some(elements as u16);
    maxp.max_component_depth = Some(depth as u16);
    Ok(maxp)
}

/// The levels of components below glyph `gid`: 1 for a composite of simple glyphs.
fn nesting(shapes: &[Shape], gid: usize, level: usize) -> usize {
    match shapes.get(gid) {
        Some(Shape::Composite(c)) if level < 16 => c
            .components()
            .iter()
            .map(|k| nesting(shapes, k.glyph.to_u32() as usize, level + 1))
            .max()
            .unwrap_or(level + 1),
        _ => level,
    }
}

#[cfg(test)]
#[path = "finish_tests.rs"]
mod tests;
