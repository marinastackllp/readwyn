//! A functional comparison of two sets of fonts: for each font of the first folder, the
//! font of the same file name in the second. It reports the largest differences of the
//! outlines and the metrics, and every difference of the glyph order, the names, cmap,
//! the layout features, the font-wide metrics, and the shaping of sample text.

use std::collections::BTreeSet;
use std::path::Path;

use write_fonts::read::types::Tag;
use write_fonts::read::{FontRef, TableProvider};

use crate::finish::metrics;
use crate::outline::{self, Points};
use crate::sfnt::{glyph_names, parse};
use crate::{Result, err};

/// A name record: platform, encoding, language, name ID, and the string.
type NameEntry = (u16, u16, u16, u16, String);

#[derive(Default, Debug)]
pub struct Report {
    pub problems: Vec<String>,
    pub max_point: f64,
    pub max_advance: i32,
    pub max_side_bearing: i32,
    pub max_shaping: i32,
    pub shaped: usize,
}

/// Compares every `.ttf` of `old` with the file of the same name in `new`, and prints a
/// report. Fails if a font differs in more than rounding.
pub fn compare_dirs(old: &Path, new: &Path) -> Result<()> {
    let mut files: Vec<_> = std::fs::read_dir(old)
        .map_err(|e| err(format!("cannot list {}: {e}", old.display())))?
        .filter_map(|e| e.ok())
        .map(|e| e.file_name().to_string_lossy().into_owned())
        .filter(|n| n.ends_with(".ttf"))
        .collect();
    files.sort();
    let mut failed = false;
    for file in files {
        let a = std::fs::read(old.join(&file))?;
        let b = std::fs::read(new.join(&file))
            .map_err(|e| err(format!("{file} is missing in {}: {e}", new.display())))?;
        let report = compare(&a, &b)?;
        println!(
            "{file}: outline points max {:.2} units, advances max {}, side bearings max {}, shaped {} runs with positions max {} units off, {} other differences",
            report.max_point,
            report.max_advance,
            report.max_side_bearing,
            report.shaped,
            report.max_shaping,
            report.problems.len()
        );
        for p in report.problems.iter().take(20) {
            println!("    {p}");
        }
        if report.problems.len() > 20 {
            println!("    … and {} more", report.problems.len() - 20);
        }
        failed |= !report.problems.is_empty()
            || report.max_point > 1.0
            || report.max_advance > 1
            || report.max_side_bearing > 1
            || report.max_shaping > 1;
    }
    if failed {
        Err(err("the fonts differ in more than rounding"))
    } else {
        Ok(())
    }
}

pub fn compare(a: &[u8], b: &[u8]) -> Result<Report> {
    let (fa, fb) = (parse(a)?, parse(b)?);
    let mut r = Report::default();

    let (na, nb) = (glyph_names(&fa)?, glyph_names(&fb)?);
    if na != nb {
        r.problems.push(format!(
            "glyph order differs ({} and {} glyphs)",
            na.len(),
            nb.len()
        ));
        return Ok(r);
    }

    outlines(&fa, &fb, &na, &mut r)?;
    for vertical in [false, true] {
        let (ma, mb) = (metrics(&fa, vertical)?, metrics(&fb, vertical)?);
        match (ma, mb) {
            (Some(ma), Some(mb)) => {
                for (gid, (x, y)) in ma.iter().zip(&mb).enumerate() {
                    let da = (i32::from(x.0) - i32::from(y.0)).abs();
                    let ds = (i32::from(x.1) - i32::from(y.1)).abs();
                    r.max_advance = r.max_advance.max(da);
                    r.max_side_bearing = r.max_side_bearing.max(ds);
                    if da > 1 || ds > 1 {
                        let which = if vertical { "vmtx" } else { "hmtx" };
                        r.problems
                            .push(format!("{which} of {}: {x:?} and {y:?}", na[gid]));
                    }
                }
            }
            (None, None) => {}
            _ => r
                .problems
                .push(format!("only one font has metrics (vertical: {vertical})")),
        }
    }

    let names = |f: &FontRef| -> Result<BTreeSet<NameEntry>> {
        let name = f.name().map_err(|e| err(format!("name: {e}")))?;
        Ok(name
            .name_record()
            .iter()
            .map(|rec| {
                let s = rec
                    .string(name.string_data())
                    .map(|s| s.chars().collect::<String>())
                    .unwrap_or_default();
                (
                    rec.platform_id(),
                    rec.encoding_id(),
                    rec.language_id(),
                    rec.name_id().to_u16(),
                    s,
                )
            })
            .collect())
    };
    let (sa, sb) = (names(&fa)?, names(&fb)?);
    for x in sa.symmetric_difference(&sb) {
        r.problems
            .push(format!("name record only in one font: {x:?}"));
    }

    let charmap = |f: &FontRef| -> BTreeSet<(u32, u32)> {
        use skrifa::MetadataProvider;
        let data = f.data().as_bytes();
        skrifa::FontRef::new(data)
            .map(|s| {
                s.charmap()
                    .mappings()
                    .map(|(c, g)| (c, g.to_u32()))
                    .collect()
            })
            .unwrap_or_default()
    };
    let (ca, cb) = (charmap(&fa), charmap(&fb));
    for x in ca.symmetric_difference(&cb).take(10) {
        r.problems.push(format!(
            "cmap mapping only in one font: U+{:04X} -> {}",
            x.0, x.1
        ));
    }

    for t in [b"GSUB", b"GPOS"] {
        let (fa_, fb_) = (features(&fa, Tag::new(t))?, features(&fb, Tag::new(t))?);
        if fa_ != fb_ {
            r.problems.push(format!(
                "{} features differ: {:?} and {:?}",
                Tag::new(t),
                fa_.symmetric_difference(&fb_).take(5).collect::<Vec<_>>(),
                fb_.len()
            ));
        }
    }
    if fa.table_data(Tag::new(b"GDEF")).is_some() != fb.table_data(Tag::new(b"GDEF")).is_some() {
        r.problems.push("only one font has GDEF".into());
    }

    font_metrics(&fa, &fb, &mut r)?;
    shaping(a, b, &ca, &mut r)?;
    Ok(r)
}

/// The decomposed contours of each glyph, compared point by point. A contour may start
/// at another point; implied on-curve points are made explicit if the counts differ.
fn outlines(fa: &FontRef, fb: &FontRef, names: &[String], r: &mut Report) -> Result<()> {
    let (sa, sb) = (outline::load(fa)?, outline::load(fb)?);
    let overlaps = |s: &outline::Shape| match s {
        outline::Shape::Empty => false,
        outline::Shape::Simple(g) => g.overlaps,
        outline::Shape::Composite(g) => g.components().iter().any(|c| c.flags.overlap_compound),
    };
    let flagged = sa
        .iter()
        .zip(&sb)
        .filter(|(x, y)| overlaps(x) != overlaps(y))
        .count();
    if flagged > 0 {
        r.problems
            .push(format!("{flagged} glyphs differ in the overlap flag"));
    }
    for (gid, name) in names.iter().enumerate().take(sa.len()) {
        let (ca, cb) = (outline::decompose(&sa, gid)?, outline::decompose(&sb, gid)?);
        let ca: Vec<&Points> = ca.iter().filter(|c| !c.is_empty()).collect();
        let cb: Vec<&Points> = cb.iter().filter(|c| !c.is_empty()).collect();
        if ca.len() != cb.len() {
            r.problems
                .push(format!("{}: {} and {} contours", name, ca.len(), cb.len()));
            continue;
        }
        for (x, y) in ca.iter().zip(&cb) {
            match contour_distance(x, y) {
                Some(d) => {
                    r.max_point = r.max_point.max(d);
                    if d > 1.0 {
                        r.problems
                            .push(format!("{}: points {d:.1} units apart", name));
                    }
                }
                None => r
                    .problems
                    .push(format!("{}: contours of other shapes", name)),
            }
        }
    }
    Ok(())
}

/// The contour with the implied on-curve point between two off-curve points made
/// explicit.
fn explicit(c: &Points) -> Points {
    let n = c.len();
    let mut out = Vec::with_capacity(2 * n);
    for i in 0..n {
        let (p, q) = (c[i], c[(i + 1) % n]);
        out.push(p);
        if !p.2 && !q.2 {
            out.push(((p.0 + q.0) / 2.0, (p.1 + q.1) / 2.0, true));
        }
    }
    out
}

/// The largest distance of matching points of two contours, over the best start point;
/// None if they have different structures.
pub fn contour_distance(a: &Points, b: &Points) -> Option<f64> {
    let (a, b) = if a.len() == b.len() {
        (a.clone(), b.clone())
    } else {
        (explicit(a), explicit(b))
    };
    if a.len() != b.len() {
        return None;
    }
    let n = a.len();
    (0..n)
        .filter_map(|shift| {
            let mut worst = 0.0f64;
            for i in 0..n {
                let (p, q) = (a[i], b[(i + shift) % n]);
                if p.2 != q.2 {
                    return None;
                }
                worst = worst.max((p.0 - q.0).abs()).max((p.1 - q.1).abs());
            }
            Some(worst)
        })
        .min_by(|x, y| x.total_cmp(y))
}

/// (script, language, feature) of every feature of the layout table `t`.
fn features(font: &FontRef, t: Tag) -> Result<BTreeSet<(Tag, Tag, Tag)>> {
    use write_fonts::read::tables::layout::{FeatureList, ScriptList};
    let lists: Option<(ScriptList, FeatureList)> = if t == Tag::new(b"GSUB") {
        font.gsub()
            .ok()
            .and_then(|g| Some((g.script_list().ok()?, g.feature_list().ok()?)))
    } else {
        font.gpos()
            .ok()
            .and_then(|g| Some((g.script_list().ok()?, g.feature_list().ok()?)))
    };
    let mut out = BTreeSet::new();
    let Some((scripts, features)) = lists else {
        return Ok(out);
    };
    let feature_records = features.feature_records();
    for s in scripts.script_records() {
        let script = s
            .script(scripts.offset_data())
            .map_err(|e| err(format!("{t}: {e}")))?;
        let mut systems = Vec::new();
        if let Some(Ok(d)) = script.default_lang_sys() {
            systems.push((Tag::new(b"dflt"), d));
        }
        for l in script.lang_sys_records() {
            if let Ok(sys) = l.lang_sys(script.offset_data()) {
                systems.push((l.lang_sys_tag(), sys));
            }
        }
        for (lang, sys) in systems {
            for i in sys.feature_indices() {
                if let Some(f) = feature_records.get(i.get() as usize) {
                    out.insert((s.script_tag(), lang, f.feature_tag()));
                }
            }
        }
    }
    Ok(out)
}

fn font_metrics(fa: &FontRef, fb: &FontRef, r: &mut Report) -> Result<()> {
    let e = |x: write_fonts::read::ReadError| err(x.to_string());
    let (oa, ob) = (fa.os2().map_err(e)?, fb.os2().map_err(e)?);
    let pairs: Vec<(&str, i64, i64)> = vec![
        (
            "OS/2 usWeightClass",
            oa.us_weight_class().into(),
            ob.us_weight_class().into(),
        ),
        (
            "OS/2 fsSelection",
            oa.fs_selection().bits().into(),
            ob.fs_selection().bits().into(),
        ),
        (
            "OS/2 xAvgCharWidth",
            oa.x_avg_char_width().into(),
            ob.x_avg_char_width().into(),
        ),
        (
            "OS/2 sTypoAscender",
            oa.s_typo_ascender().into(),
            ob.s_typo_ascender().into(),
        ),
        (
            "OS/2 sTypoDescender",
            oa.s_typo_descender().into(),
            ob.s_typo_descender().into(),
        ),
        (
            "OS/2 usWinAscent",
            oa.us_win_ascent().into(),
            ob.us_win_ascent().into(),
        ),
        (
            "OS/2 usWinDescent",
            oa.us_win_descent().into(),
            ob.us_win_descent().into(),
        ),
        (
            "OS/2 sxHeight",
            oa.sx_height().unwrap_or(0).into(),
            ob.sx_height().unwrap_or(0).into(),
        ),
        (
            "OS/2 sCapHeight",
            oa.s_cap_height().unwrap_or(0).into(),
            ob.s_cap_height().unwrap_or(0).into(),
        ),
        (
            "OS/2 yStrikeoutPosition",
            oa.y_strikeout_position().into(),
            ob.y_strikeout_position().into(),
        ),
        (
            "OS/2 yStrikeoutSize",
            oa.y_strikeout_size().into(),
            ob.y_strikeout_size().into(),
        ),
        (
            "OS/2 ySubscriptYOffset",
            oa.y_subscript_y_offset().into(),
            ob.y_subscript_y_offset().into(),
        ),
        (
            "OS/2 ySuperscriptYOffset",
            oa.y_superscript_y_offset().into(),
            ob.y_superscript_y_offset().into(),
        ),
    ];
    let (ha, hb) = (fa.hhea().map_err(e)?, fb.hhea().map_err(e)?);
    let (pa, pb) = (fa.post().map_err(e)?, fb.post().map_err(e)?);
    let (da, db) = (fa.head().map_err(e)?, fb.head().map_err(e)?);
    let more: Vec<(&str, i64, i64)> = vec![
        (
            "hhea ascender",
            ha.ascender().to_i16().into(),
            hb.ascender().to_i16().into(),
        ),
        (
            "hhea descender",
            ha.descender().to_i16().into(),
            hb.descender().to_i16().into(),
        ),
        (
            "hhea lineGap",
            ha.line_gap().to_i16().into(),
            hb.line_gap().to_i16().into(),
        ),
        (
            "hhea minLeftSideBearing",
            ha.min_left_side_bearing().to_i16().into(),
            hb.min_left_side_bearing().to_i16().into(),
        ),
        (
            "hhea minRightSideBearing",
            ha.min_right_side_bearing().to_i16().into(),
            hb.min_right_side_bearing().to_i16().into(),
        ),
        (
            "hhea xMaxExtent",
            ha.x_max_extent().to_i16().into(),
            hb.x_max_extent().to_i16().into(),
        ),
        (
            "hhea caretSlopeRise",
            ha.caret_slope_rise().into(),
            hb.caret_slope_rise().into(),
        ),
        (
            "hhea caretSlopeRun",
            ha.caret_slope_run().into(),
            hb.caret_slope_run().into(),
        ),
        (
            "post italicAngle",
            (pa.italic_angle().to_f64() * 100.0) as i64,
            (pb.italic_angle().to_f64() * 100.0) as i64,
        ),
        (
            "post underlinePosition",
            pa.underline_position().to_i16().into(),
            pb.underline_position().to_i16().into(),
        ),
        (
            "post underlineThickness",
            pa.underline_thickness().to_i16().into(),
            pb.underline_thickness().to_i16().into(),
        ),
        (
            "head unitsPerEm",
            da.units_per_em().into(),
            db.units_per_em().into(),
        ),
        (
            "head macStyle",
            da.mac_style().bits().into(),
            db.mac_style().bits().into(),
        ),
        ("head xMin", da.x_min().into(), db.x_min().into()),
        ("head yMin", da.y_min().into(), db.y_min().into()),
        ("head xMax", da.x_max().into(), db.x_max().into()),
        ("head yMax", da.y_max().into(), db.y_max().into()),
    ];
    for (what, x, y) in pairs.into_iter().chain(more) {
        let tolerance = if what.starts_with("head ") && what.len() <= 9
            || what.contains("Side")
            || what.contains("Extent")
            || what.contains("Avg")
        {
            1
        } else {
            0
        };
        if (x - y).abs() > tolerance {
            r.problems.push(format!("{what}: {x} and {y}"));
        }
    }
    // The widest advance: the font of the second folder must give its own (an older font
    // can keep the value of before its tracking).
    if let Some(h) = metrics(fb, false)? {
        let widest = h.iter().map(|m| m.0).max().unwrap_or(0);
        if hb.advance_width_max().to_u16() != widest {
            r.problems.push(format!(
                "hhea advanceWidthMax {} but the widest advance is {widest}",
                hb.advance_width_max().to_u16()
            ));
        }
    }
    let tables = |f: &FontRef| -> BTreeSet<Tag> {
        f.table_directory
            .table_records()
            .iter()
            .map(|t| t.tag())
            .collect()
    };
    let (ta, tb) = (tables(fa), tables(fb));
    if ta != tb {
        r.problems.push(format!(
            "tables differ: {:?}",
            ta.symmetric_difference(&tb).collect::<Vec<_>>()
        ));
    }
    Ok(())
}

/// Shapes sample text with both fonts and compares the glyphs and their positions: every
/// mapped character in runs of 40, each run with each feature of the fonts on, and every
/// pair of the letters, digits, and punctuation of Latin-1 (the kerning).
fn shaping(a: &[u8], b: &[u8], chars: &BTreeSet<(u32, u32)>, r: &mut Report) -> Result<()> {
    let fa =
        rustybuzz::Face::from_slice(a, 0).ok_or_else(|| err("rustybuzz cannot read the font"))?;
    let fb =
        rustybuzz::Face::from_slice(b, 0).ok_or_else(|| err("rustybuzz cannot read the font"))?;
    let all: Vec<char> = chars
        .iter()
        .filter_map(|(c, _)| char::from_u32(*c))
        .filter(|c| !c.is_control())
        .collect();
    let mut runs: Vec<(String, Vec<rustybuzz::Feature>)> = Vec::new();
    let mut tags: BTreeSet<Tag> = BTreeSet::new();
    for t in [b"GSUB", b"GPOS"] {
        tags.extend(features(&parse(a)?, Tag::new(t))?.into_iter().map(|x| x.2));
    }
    for chunk in all.chunks(40) {
        let text: String = chunk.iter().collect();
        runs.push((text.clone(), Vec::new()));
        for t in &tags {
            let feature = rustybuzz::Feature::new(
                rustybuzz::ttf_parser::Tag::from_bytes(&t.to_be_bytes()),
                1,
                ..,
            );
            runs.push((text.clone(), vec![feature]));
        }
    }
    let latin: Vec<char> = all
        .iter()
        .copied()
        .filter(|c| (*c as u32) < 0x180 && !c.is_whitespace())
        .collect();
    for x in &latin {
        let mut text = String::new();
        for y in &latin {
            text.push(*x);
            text.push(*y);
            text.push(' ');
        }
        runs.push((text, Vec::new()));
    }
    for (text, feats) in runs {
        let shape = |face: &rustybuzz::Face| {
            let mut buffer = rustybuzz::UnicodeBuffer::new();
            buffer.push_str(&text);
            buffer.guess_segment_properties();
            rustybuzz::shape(face, &feats, buffer)
        };
        let (ga, gb) = (shape(&fa), shape(&fb));
        r.shaped += 1;
        let ids_a: Vec<u32> = ga.glyph_infos().iter().map(|g| g.glyph_id).collect();
        let ids_b: Vec<u32> = gb.glyph_infos().iter().map(|g| g.glyph_id).collect();
        if ids_a != ids_b {
            let at = ids_a
                .iter()
                .zip(&ids_b)
                .position(|(x, y)| x != y)
                .unwrap_or(0);
            r.problems.push(format!(
                "shaping {:?} with {:?}: other glyphs at {at}",
                text.chars().take(12).collect::<String>(),
                feats.iter().map(|f| f.tag).collect::<Vec<_>>()
            ));
            continue;
        }
        let mut worst = 0;
        for (p, q) in ga.glyph_positions().iter().zip(gb.glyph_positions()) {
            worst = worst
                .max((p.x_advance - q.x_advance).abs())
                .max((p.y_advance - q.y_advance).abs())
                .max((p.x_offset - q.x_offset).abs())
                .max((p.y_offset - q.y_offset).abs());
        }
        r.max_shaping = r.max_shaping.max(worst);
    }
    Ok(())
}

#[cfg(test)]
#[path = "compare_tests.rs"]
mod tests;
