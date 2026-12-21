//! A static instance of a variable TrueType font at one location of its axes, by the
//! rules of the OpenType specification: `fvar` and `avar` normalize the location; `gvar`
//! moves the points (with the inferred deltas of the points that a tuple does not list);
//! `HVAR`, `VVAR`, and the phantom points give the metrics; `MVAR` the font-wide metrics;
//! the item variation store of `GDEF` the values of `GPOS` and the caret values of `GDEF`;
//! and the condition sets of the `GSUB` FeatureVariations the feature tables. `STAT`
//! keeps its axes and the axis values of the location. The variation tables go.

use write_fonts::from_obj::ToOwnedTable;
use write_fonts::read::tables::glyf::Anchor;
use write_fonts::read::types::{F2Dot14, GlyphId, Tag};
use write_fonts::read::{FontRef, TableProvider};
use write_fonts::tables::hmtx::Hmtx;
use write_fonts::tables::vmtx::Vmtx;
use write_fonts::types::FWord;

use crate::be::{ot_round, to_i16};
use crate::outline::{self, Shape};
use crate::sfnt::{dump, rebuild, tag};
use crate::{Result, err, layout};

const VARIATION_TABLES: [Tag; 8] = [
    tag(b"fvar"),
    tag(b"gvar"),
    tag(b"avar"),
    tag(b"HVAR"),
    tag(b"VVAR"),
    tag(b"MVAR"),
    tag(b"cvar"),
    tag(b"STAT"),
];

/// The user value of each axis of `font` at `location`: the value that `location` gives
/// (clamped to the range of the axis), or the default of the axis.
pub fn user_location(font: &FontRef, location: &[(Tag, f32)]) -> Result<Vec<(Tag, f32)>> {
    let fvar = font
        .fvar()
        .map_err(|e| err(format!("not a variable font: {e}")))?;
    let axes = fvar.axes().map_err(|e| err(format!("fvar: {e}")))?;
    for (t, _) in location {
        if !axes.iter().any(|a| a.axis_tag() == *t) {
            return Err(err(format!("the font has no axis {t}")));
        }
    }
    Ok(axes
        .iter()
        .map(|a| {
            let (min, def, max) = (
                a.min_value().to_f32(),
                a.default_value().to_f32(),
                a.max_value().to_f32(),
            );
            let value = location
                .iter()
                .find(|(t, _)| *t == a.axis_tag())
                .map(|(_, v)| v.clamp(min, max))
                .unwrap_or(def);
            (a.axis_tag(), value)
        })
        .collect())
}

/// The normalized coordinates of `user` (one value for each axis, in the order of
/// `fvar`), with the mapping of `avar`.
pub fn normalize(data: &[u8], user: &[(Tag, f32)]) -> Result<Vec<F2Dot14>> {
    use skrifa::MetadataProvider;
    let font = skrifa::FontRef::new(data).map_err(|e| err(format!("not a font: {e}")))?;
    let location = font.axes().location(user.iter().copied());
    Ok(location.coords().to_vec())
}

/// Fills the deltas of the points of one contour that a tuple does not list: the
/// "inferred deltas for un-referenced point numbers" of the `gvar` specification. Each
/// coordinate of an unlisted point takes its delta from the nearest listed point before
/// it and after it: interpolated if it lies between them, the delta of the nearer one if
/// it lies outside. A contour without listed points gets no deltas.
pub fn infer_deltas(original: &[(f64, f64)], deltas: &mut [Option<(f64, f64)>]) {
    let n = original.len();
    let listed: Vec<usize> = (0..n).filter(|&i| deltas[i].is_some()).collect();
    if listed.is_empty() || listed.len() == n {
        return;
    }
    if listed.len() == 1 {
        let only = deltas[listed[0]];
        for d in deltas.iter_mut() {
            *d = only;
        }
        return;
    }
    let known: Vec<Option<(f64, f64)>> = deltas.to_vec();
    for i in 0..n {
        if known[i].is_some() {
            continue;
        }
        let prev = (1..n)
            .map(|k| (i + n - k) % n)
            .find(|&j| known[j].is_some());
        let next = (1..n).map(|k| (i + k) % n).find(|&j| known[j].is_some());
        let (Some(p), Some(q)) = (prev, next) else {
            continue;
        };
        let (dp, dq) = (known[p].unwrap(), known[q].unwrap());
        let x = infer_one(original[i].0, original[p].0, original[q].0, dp.0, dq.0);
        let y = infer_one(original[i].1, original[p].1, original[q].1, dp.1, dq.1);
        deltas[i] = Some((x, y));
    }
}

fn infer_one(target: f64, a: f64, b: f64, da: f64, db: f64) -> f64 {
    if a == b {
        return if da == db { da } else { 0.0 };
    }
    let (lo, hi, dlo, dhi) = if a < b {
        (a, b, da, db)
    } else {
        (b, a, db, da)
    };
    if target <= lo {
        dlo
    } else if target >= hi {
        dhi
    } else {
        dlo + (target - lo) * (dhi - dlo) / (hi - lo)
    }
}

struct Metrics {
    advance: u16,
    lsb: i16,
    advance_v: u16,
    tsb: i16,
}

/// The static instance of the variable font `data` at `location` (user values; an axis
/// that `location` does not name stays at its default).
pub fn instantiate(data: &[u8], location: &[(Tag, f32)]) -> Result<Vec<u8>> {
    let font = crate::sfnt::parse(data)?;
    let user = user_location(&font, location)?;
    let coords = normalize(data, &user)?;

    let mut shapes = outline::load(&font)?;
    let metrics = vary_glyphs(&font, &coords, &mut shapes)?;
    let (glyf, loca, loca_format) = outline::build(&shapes)?;

    let mut replace = vec![(tag(b"glyf"), glyf), (tag(b"loca"), loca)];

    let mut head: write_fonts::tables::head::Head = font
        .head()
        .map_err(|e| err(format!("head: {e}")))?
        .to_owned_table();
    head.index_to_loc_format = match loca_format {
        write_fonts::tables::loca::LocaFormat::Short => 0,
        write_fonts::tables::loca::LocaFormat::Long => 1,
    };
    replace.push((tag(b"head"), dump(&head, "head")?));

    let hmtx = Hmtx::new(
        metrics
            .iter()
            .map(|m| write_fonts::tables::hmtx::LongMetric::new(m.advance, m.lsb))
            .collect(),
        Vec::new(),
    );
    replace.push((tag(b"hmtx"), dump(&hmtx, "hmtx")?));
    if font.vmtx().is_ok() {
        let vmtx = Vmtx::new(
            metrics
                .iter()
                .map(|m| write_fonts::tables::vmtx::LongMetric::new(m.advance_v, m.tsb))
                .collect(),
            Vec::new(),
        );
        replace.push((tag(b"vmtx"), dump(&vmtx, "vmtx")?));
    }

    let weight = user
        .iter()
        .find(|(t, _)| *t == tag(b"wght"))
        .map(|(_, w)| w.round() as u16);
    replace.extend(vary_metrics(&font, &coords, weight, shapes.len() as u16)?);
    replace.extend(layout::instantiate(&font, &coords)?);
    let mut drop = VARIATION_TABLES.to_vec();
    if let Some(stat) = layout::reduce_stat(&font, &user)? {
        replace.push((tag(b"STAT"), stat));
        drop.retain(|t| *t != tag(b"STAT"));
    }
    if layout::gdef_is_empty_after_instancing(&font)? {
        drop.push(tag(b"GDEF"));
    }

    let out = rebuild(&font, replace, &drop);
    crate::finish::finish(&out, true)
}

fn vary_glyphs(font: &FontRef, coords: &[F2Dot14], shapes: &mut [Shape]) -> Result<Vec<Metrics>> {
    let gvar = font.gvar().ok();
    let hmtx = font.hmtx().map_err(|e| err(format!("hmtx: {e}")))?;
    let vmtx = font.vmtx().ok();
    let mut metrics = Vec::with_capacity(shapes.len());
    let mut phantoms = Vec::with_capacity(shapes.len());

    for (gid, shape) in shapes.iter_mut().enumerate() {
        let id = GlyphId::new(gid as u32);
        let advance = f64::from(hmtx.advance(id).unwrap_or(0));
        let lsb = f64::from(hmtx.side_bearing(id).unwrap_or(0));
        let advance_v = vmtx
            .as_ref()
            .and_then(|v| v.advance(id))
            .map(f64::from)
            .unwrap_or(0.0);
        let tsb = vmtx
            .as_ref()
            .and_then(|v| v.side_bearing(id))
            .map(f64::from)
            .unwrap_or(0.0);
        let bbox = outline::bbox(shape).unwrap_or_default();
        let (x_min, y_max) = (f64::from(bbox.x_min), f64::from(bbox.y_max));
        // The four phantom points: the origin, the advance, the top, and the bottom.
        let mut phantom = [
            (x_min - lsb, 0.0),
            (x_min - lsb + advance, 0.0),
            (0.0, y_max + tsb),
            (0.0, y_max + tsb - advance_v),
        ];

        let (points, contour_ends): (Vec<(f64, f64)>, Vec<usize>) = match shape {
            Shape::Empty => (Vec::new(), Vec::new()),
            Shape::Simple(simple) => {
                let mut ends = Vec::new();
                let mut points = Vec::new();
                for c in &simple.contours {
                    points.extend(c.iter().map(|p| (f64::from(p.x), f64::from(p.y))));
                    ends.push(points.len());
                }
                (points, ends)
            }
            Shape::Composite(composite) => (
                composite
                    .components()
                    .iter()
                    .map(|c| match c.anchor {
                        Anchor::Offset { x, y } => (f64::from(x), f64::from(y)),
                        Anchor::Point { .. } => (0.0, 0.0),
                    })
                    .collect(),
                Vec::new(),
            ),
        };
        let n = points.len();
        let mut total = vec![(0.0f64, 0.0f64); n + 4];

        if let Some(data) = gvar
            .as_ref()
            .map(|g| g.glyph_variation_data(id))
            .transpose()
            .map_err(|e| err(format!("gvar of glyph {gid}: {e}")))?
            .flatten()
        {
            for (tuple, scalar) in data.active_tuples_at(coords) {
                let scalar = scalar.to_f64();
                let mut deltas: Vec<Option<(f64, f64)>> = vec![None; n + 4];
                for d in tuple.deltas() {
                    if let Some(slot) = deltas.get_mut(d.position as usize) {
                        *slot = Some((f64::from(d.x_delta), f64::from(d.y_delta)));
                    }
                }
                if matches!(shape, Shape::Simple(_)) {
                    let mut start = 0;
                    for &end in &contour_ends {
                        infer_deltas(&points[start..end], &mut deltas[start..end]);
                        start = end;
                    }
                }
                for (t, d) in total.iter_mut().zip(&deltas) {
                    if let Some((dx, dy)) = d {
                        t.0 += scalar * dx;
                        t.1 += scalar * dy;
                    }
                }
            }
        }

        match shape {
            Shape::Empty => {}
            Shape::Simple(simple) => {
                let mut k = 0;
                for contour in simple.contours.iter_mut() {
                    let moved: Vec<write_fonts::read::tables::glyf::CurvePoint> = contour
                        .iter()
                        .map(|p| {
                            let (dx, dy) = total[k];
                            k += 1;
                            Ok(write_fonts::read::tables::glyf::CurvePoint::new(
                                to_i16(ot_round(f64::from(p.x) + dx), "x")?,
                                to_i16(ot_round(f64::from(p.y) + dy), "y")?,
                                p.on_curve,
                            ))
                        })
                        .collect::<Result<_>>()?;
                    *contour = moved.into();
                }
                // The contours of a static instance can overlap, as those of the variable
                // font: the flag tells the rasterizer of macOS so.
                simple.overlaps = true;
            }
            Shape::Composite(composite) => {
                if let Some(first) = composite.components_mut().first_mut() {
                    first.flags.overlap_compound = true;
                }
                for (k, c) in composite.components_mut().iter_mut().enumerate() {
                    if let Anchor::Offset { x, y } = c.anchor {
                        c.anchor = Anchor::Offset {
                            x: to_i16(ot_round(f64::from(x) + total[k].0), "x")?,
                            y: to_i16(ot_round(f64::from(y) + total[k].1), "y")?,
                        };
                    }
                }
            }
        }
        for (p, d) in phantom.iter_mut().zip(&total[n..]) {
            p.0 += d.0;
            p.1 += d.1;
        }
        phantoms.push(phantom);

        // The advances come from the phantom points of gvar, not from HVAR and VVAR: so
        // the faces keep the advances of the earlier build with fontTools. The two disagree for a few composite glyphs of Literata (ldot,
        // tcaron, uni1EF5), whose phantom points do not vary.
        let new_advance = ot_round(phantom[1].0) - ot_round(phantom[0].0);
        let new_advance_v = ot_round(phantom[2].1) - ot_round(phantom[3].1);
        metrics.push(Metrics {
            advance: new_advance.max(0) as u16,
            lsb: 0,
            advance_v: new_advance_v.max(0) as u16,
            tsb: 0,
        });
    }

    outline::recompute_bounds(shapes)?;
    for ((m, shape), phantom) in metrics.iter_mut().zip(shapes.iter()).zip(&phantoms) {
        let bbox = outline::bbox(shape).unwrap_or_default();
        let origin = ot_round(phantom[0].0);
        let top = ot_round(phantom[2].1);
        if outline::bbox(shape).is_some() {
            m.lsb = to_i16(i32::from(bbox.x_min) - origin, "lsb")?;
            m.tsb = to_i16(top - i32::from(bbox.y_max), "tsb")?;
        } else {
            m.lsb = 0;
            m.tsb = to_i16(top, "tsb")?;
        }
    }
    Ok(metrics)
}

/// The tables whose font-wide metrics `MVAR` varies, at `coords`.
fn vary_metrics(
    font: &FontRef,
    coords: &[F2Dot14],
    weight: Option<u16>,
    glyphs: u16,
) -> Result<Vec<(Tag, Vec<u8>)>> {
    let mvar = font.mvar().ok();
    let delta = |t: &[u8; 4]| -> f64 {
        let Some(mvar) = &mvar else { return 0.0 };
        mvar.metric_delta(Tag::new(t), coords)
            .map(|d| d.to_f64())
            .unwrap_or(0.0)
    };
    let add = |v: i16, t: &[u8; 4]| -> Result<i16> {
        to_i16(ot_round(f64::from(v) + delta(t)), "metric")
    };
    let add_u =
        |v: u16, t: &[u8; 4]| -> u16 { ot_round(f64::from(v) + delta(t)).clamp(0, 0xFFFF) as u16 };

    let mut out = Vec::new();
    let mut os2: write_fonts::tables::os2::Os2 = font
        .os2()
        .map_err(|e| err(format!("OS/2: {e}")))?
        .to_owned_table();
    if let Some(weight) = weight {
        os2.us_weight_class = weight;
    }
    os2.s_typo_ascender = add(os2.s_typo_ascender, b"hasc")?;
    os2.s_typo_descender = add(os2.s_typo_descender, b"hdsc")?;
    os2.s_typo_line_gap = add(os2.s_typo_line_gap, b"hlgp")?;
    os2.us_win_ascent = add_u(os2.us_win_ascent, b"hcla");
    os2.us_win_descent = add_u(os2.us_win_descent, b"hcld");
    os2.y_subscript_x_size = add(os2.y_subscript_x_size, b"sbxs")?;
    os2.y_subscript_y_size = add(os2.y_subscript_y_size, b"sbys")?;
    os2.y_subscript_x_offset = add(os2.y_subscript_x_offset, b"sbxo")?;
    os2.y_subscript_y_offset = add(os2.y_subscript_y_offset, b"sbyo")?;
    os2.y_superscript_x_size = add(os2.y_superscript_x_size, b"spxs")?;
    os2.y_superscript_y_size = add(os2.y_superscript_y_size, b"spys")?;
    os2.y_superscript_x_offset = add(os2.y_superscript_x_offset, b"spxo")?;
    os2.y_superscript_y_offset = add(os2.y_superscript_y_offset, b"spyo")?;
    os2.y_strikeout_size = add(os2.y_strikeout_size, b"strs")?;
    os2.y_strikeout_position = add(os2.y_strikeout_position, b"stro")?;
    if let Some(x) = os2.sx_height {
        os2.sx_height = Some(add(x, b"xhgt")?);
    }
    if let Some(c) = os2.s_cap_height {
        os2.s_cap_height = Some(add(c, b"cpht")?);
    }
    out.push((tag(b"OS/2"), dump(&os2, "OS/2")?));

    let mut hhea: write_fonts::tables::hhea::Hhea = font
        .hhea()
        .map_err(|e| err(format!("hhea: {e}")))?
        .to_owned_table();
    hhea.caret_slope_rise = add(hhea.caret_slope_rise, b"hcrs")?;
    hhea.caret_slope_run = add(hhea.caret_slope_run, b"hcrn")?;
    hhea.caret_offset = add(hhea.caret_offset, b"hcof")?;
    hhea.number_of_h_metrics = glyphs;
    out.push((tag(b"hhea"), dump(&hhea, "hhea")?));

    if let Ok(vhea) = font.vhea() {
        let mut vhea: write_fonts::tables::vhea::Vhea = vhea.to_owned_table();
        vhea.ascender = FWord::new(add(vhea.ascender.to_i16(), b"vasc")?);
        vhea.descender = FWord::new(add(vhea.descender.to_i16(), b"vdsc")?);
        vhea.line_gap = FWord::new(add(vhea.line_gap.to_i16(), b"vlgp")?);
        vhea.caret_slope_rise = add(vhea.caret_slope_rise, b"vcrs")?;
        vhea.caret_slope_run = add(vhea.caret_slope_run, b"vcrn")?;
        vhea.caret_offset = add(vhea.caret_offset, b"vcof")?;
        vhea.number_of_long_ver_metrics = glyphs;
        out.push((tag(b"vhea"), dump(&vhea, "vhea")?));
    }

    let post = crate::sfnt::patch_post(font, |angle, position, thickness| {
        Ok((angle, add(position, b"undo")?, add(thickness, b"unds")?))
    })?;
    out.push((tag(b"post"), post));

    if let Ok(gasp) = font.gasp() {
        let mut gasp: write_fonts::tables::gasp::Gasp = gasp.to_owned_table();
        for (i, range) in gasp.gasp_ranges.iter_mut().enumerate().take(10) {
            let t = [b'g', b's', b'p', b'0' + i as u8];
            range.range_max_ppem = add_u(range.range_max_ppem, &t);
        }
        out.push((tag(b"gasp"), dump(&gasp, "gasp")?));
    }
    Ok(out)
}

#[cfg(test)]
#[path = "instance_tests.rs"]
mod tests;
