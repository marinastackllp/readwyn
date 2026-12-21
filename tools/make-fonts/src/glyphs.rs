use write_fonts::from_obj::ToOwnedTable;
use write_fonts::read::types::GlyphId;
use write_fonts::read::{FontRef, TableProvider};
use write_fonts::tables::cmap::Cmap;
use write_fonts::tables::post::Post;

use crate::finish::metrics;
use crate::outline::{self, Shape};
use crate::sfnt::{dump, glyph_names, parse, rebuild, tag};
use crate::{Result, err};

pub const HAIR_SPACE: &str = "uni200A";

fn hmtx_bytes(metrics: &[(u16, i16)]) -> Result<Vec<u8>> {
    let table = write_fonts::tables::hmtx::Hmtx::new(
        metrics
            .iter()
            .map(|&(a, s)| write_fonts::tables::hmtx::LongMetric::new(a, s))
            .collect(),
        Vec::new(),
    );
    dump(&table, "hmtx")
}

/// The hhea of `font` for `count` long metrics (`crate::finish` compacts them).
fn hhea_bytes(font: &FontRef, count: usize) -> Result<Vec<u8>> {
    let mut hhea: write_fonts::tables::hhea::Hhea = font
        .hhea()
        .map_err(|e| err(format!("hhea: {e}")))?
        .to_owned_table();
    hhea.number_of_h_metrics = count as u16;
    dump(&hhea, "hhea")
}

fn mappings(font: &FontRef) -> Result<Vec<(char, GlyphId)>> {
    let cmap = font.cmap().map_err(|e| err(format!("cmap: {e}")))?;
    let mut out = Vec::new();
    for record in cmap.encoding_records() {
        let unicode = match record.platform_id() {
            write_fonts::read::tables::cmap::PlatformId::Unicode => true,
            write_fonts::read::tables::cmap::PlatformId::Windows => {
                matches!(record.encoding_id(), 1 | 10)
            }
            _ => false,
        };
        if !unicode {
            continue;
        }
        let subtable = record
            .subtable(cmap.offset_data())
            .map_err(|e| err(format!("cmap subtable: {e}")))?;
        for (codepoint, gid) in subtable.iter() {
            if let Some(c) = char::from_u32(codepoint) {
                out.push((c, gid));
            }
        }
    }
    out.sort();
    out.dedup();
    Ok(out)
}

/// `data` with an empty hair space (U+200A) `em` wide: the glyph `uni200A` if the font has
/// one (it keeps its outline, and gets the advance and a side bearing of 0), or a new
/// empty glyph at the end. Every Unicode subtable maps U+200A to it.
pub fn add_hair_space(data: &[u8], em: f64) -> Result<Vec<u8>> {
    let font = parse(data)?;
    let mut names = glyph_names(&font)?;
    let mut shapes = outline::load(&font)?;
    let mut h = metrics(&font, false)?.ok_or_else(|| err("no hmtx"))?;
    let mut v = metrics(&font, true)?;
    let upm = font
        .head()
        .map_err(|e| err(format!("head: {e}")))?
        .units_per_em();
    let width = crate::be::ot_round(em * f64::from(upm)) as u16;

    let mut replace = Vec::new();
    let gid = match names.iter().position(|n| n == HAIR_SPACE) {
        Some(gid) => gid,
        None => {
            names.push(HAIR_SPACE.to_owned());
            shapes.push(Shape::Empty);
            h.push((0, 0));
            if let Some(v) = v.as_mut() {
                let advance = v.last().map(|m| m.0).unwrap_or(0);
                v.push((advance, 0));
            }
            let (glyf, loca, format) = outline::build(&shapes)?;
            replace.push((tag(b"glyf"), glyf));
            replace.push((tag(b"loca"), loca));
            let mut head: write_fonts::tables::head::Head = font
                .head()
                .map_err(|e| err(format!("head: {e}")))?
                .to_owned_table();
            head.index_to_loc_format = match format {
                write_fonts::tables::loca::LocaFormat::Short => 0,
                write_fonts::tables::loca::LocaFormat::Long => 1,
            };
            replace.push((tag(b"head"), dump(&head, "head")?));
            replace.push((tag(b"post"), post_with_names(&font, &names)?));
            if let Some(v) = &v {
                let table = write_fonts::tables::vmtx::Vmtx::new(
                    v.iter()
                        .map(|&(a, s)| write_fonts::tables::vmtx::LongMetric::new(a, s))
                        .collect(),
                    Vec::new(),
                );
                replace.push((tag(b"vmtx"), dump(&table, "vmtx")?));
                let mut vhea: write_fonts::tables::vhea::Vhea = font
                    .vhea()
                    .map_err(|e| err(format!("vhea: {e}")))?
                    .to_owned_table();
                vhea.number_of_long_ver_metrics = v.len() as u16;
                replace.push((tag(b"vhea"), dump(&vhea, "vhea")?));
            }
            names.len() - 1
        }
    };
    h[gid] = (width, 0);
    replace.push((tag(b"hmtx"), hmtx_bytes(&h)?));
    replace.push((tag(b"hhea"), hhea_bytes(&font, h.len())?));

    let mut map: Vec<(char, GlyphId)> = mappings(&font)?
        .into_iter()
        .filter(|(c, _)| *c != '\u{200A}')
        .collect();
    map.push(('\u{200A}', GlyphId::new(gid as u32)));
    let cmap = Cmap::from_mappings(map).map_err(|e| err(format!("cmap: {e}")))?;
    replace.push((tag(b"cmap"), dump(&cmap, "cmap")?));

    let mut maxp: write_fonts::tables::maxp::Maxp = font
        .maxp()
        .map_err(|e| err(format!("maxp: {e}")))?
        .to_owned_table();
    maxp.num_glyphs = names.len() as u16;
    replace.push((tag(b"maxp"), dump(&maxp, "maxp")?));
    Ok(rebuild(&font, replace, &[]))
}

/// A version 2 `post` with the glyph names `names` and the header of the `post` of `font`.
fn post_with_names(font: &FontRef, names: &[String]) -> Result<Vec<u8>> {
    let old = font
        .table_data(tag(b"post"))
        .ok_or_else(|| err("no post table"))?;
    let mut post = dump(&Post::new_v2(names.iter().map(String::as_str)), "post")?;
    post[4..32].copy_from_slice(&old.as_bytes()[4..32]);
    Ok(post)
}

/// Adds `delta` to each advance of `advances` that is not 0, except the advance of the
/// glyph `skip`.
pub fn track_advances(advances: &mut [(u16, i16)], delta: i32, skip: Option<usize>) {
    for (gid, m) in advances.iter_mut().enumerate() {
        if m.0 > 0 && Some(gid) != skip {
            m.0 = (i32::from(m.0) + delta).max(0) as u16;
        }
    }
}

/// `data` with the letter spacing `em` in the advance of each glyph that has one, except
/// the hair space: as CSS letter-spacing adds it after each letter.
pub fn track(data: &[u8], em: f64) -> Result<Vec<u8>> {
    let font = parse(data)?;
    let upm = font
        .head()
        .map_err(|e| err(format!("head: {e}")))?
        .units_per_em();
    let delta = crate::be::ot_round(em * f64::from(upm));
    let names = glyph_names(&font)?;
    let mut h = metrics(&font, false)?.ok_or_else(|| err("no hmtx"))?;
    track_advances(&mut h, delta, names.iter().position(|n| n == HAIR_SPACE));
    let replace = vec![
        (tag(b"hmtx"), hmtx_bytes(&h)?),
        (tag(b"hhea"), hhea_bytes(&font, h.len())?),
    ];
    Ok(rebuild(&font, replace, &[]))
}

/// Slants `contours`: x moves by `skew` times y.
pub fn slant(contours: &[outline::Points], skew: f64) -> Vec<outline::Points> {
    contours
        .iter()
        .map(|c| c.iter().map(|&(x, y, on)| (x + skew * y, y, on)).collect())
        .collect()
}

/// The tables of TrueType hinting, which a slanted outline no longer fits.
const HINTING: [&[u8; 4]; 6] = [b"fpgm", b"prep", b"cvt ", b"hdmx", b"LTSH", b"VDMX"];

/// `data` slanted by `skew`, as a browser slants a face that has no italic: each glyph is
/// decomposed into outlines (so a component is slanted once) and loses its
/// instructions. The advances, and so the kerning, stay those of the upright face; the
/// side bearings follow the slanted outline.
pub fn oblique(data: &[u8], skew: f64) -> Result<Vec<u8>> {
    let font = parse(data)?;
    let shapes = outline::load(&font)?;
    let slanted: Vec<Shape> = (0..shapes.len())
        .map(|gid| outline::simple_from(&slant(&outline::decompose(&shapes, gid)?, skew)))
        .collect::<Result<_>>()?;
    let (glyf, loca, format) = outline::build(&slanted)?;
    let mut h = metrics(&font, false)?.ok_or_else(|| err("no hmtx"))?;
    for (m, shape) in h.iter_mut().zip(&slanted) {
        m.1 = outline::bbox(shape).map(|b| b.x_min).unwrap_or(0);
    }
    let mut head: write_fonts::tables::head::Head = font
        .head()
        .map_err(|e| err(format!("head: {e}")))?
        .to_owned_table();
    head.index_to_loc_format = match format {
        write_fonts::tables::loca::LocaFormat::Short => 0,
        write_fonts::tables::loca::LocaFormat::Long => 1,
    };
    let mut hhea: write_fonts::tables::hhea::Hhea = font
        .hhea()
        .map_err(|e| err(format!("hhea: {e}")))?
        .to_owned_table();
    hhea.number_of_h_metrics = h.len() as u16;
    let replace = vec![
        (tag(b"glyf"), glyf),
        (tag(b"loca"), loca),
        (tag(b"head"), dump(&head, "head")?),
        (tag(b"hmtx"), hmtx_bytes(&h)?),
        (tag(b"hhea"), dump(&hhea, "hhea")?),
    ];
    let drop: Vec<_> = HINTING.iter().map(|t| tag(t)).collect();
    Ok(rebuild(&font, replace, &drop))
}

/// `data` with the italic angle `angle` (degrees, negative to the right) in `post` and a
/// caret of the same slant (rise 4, run 1) in `hhea`.
pub fn oblique_angle(data: &[u8], angle: f64) -> Result<Vec<u8>> {
    let font = parse(data)?;
    let post = crate::sfnt::patch_post(&font, |_, p, t| Ok((angle, p, t)))?;
    let mut hhea: write_fonts::tables::hhea::Hhea = font
        .hhea()
        .map_err(|e| err(format!("hhea: {e}")))?
        .to_owned_table();
    hhea.caret_slope_rise = 4;
    hhea.caret_slope_run = 1;
    let replace = vec![(tag(b"post"), post), (tag(b"hhea"), dump(&hhea, "hhea")?)];
    Ok(rebuild(&font, replace, &[]))
}

#[cfg(test)]
#[path = "glyphs_tests.rs"]
mod tests;
