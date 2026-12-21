use write_fonts::FontBuilder;
use write_fonts::FontWrite;
use write_fonts::read::{FontRef, TableProvider, types::Tag};
use write_fonts::validate::Validate;

use crate::{Result, err};

pub fn dump<T: FontWrite + Validate>(table: &T, tag: &str) -> Result<Vec<u8>> {
    write_fonts::dump_table(table).map_err(|e| err(format!("cannot write {tag}: {e}")))
}

/// The font `font` with the tables of `replace` instead of its own (or added), and without
/// the tables of `drop`.
pub fn rebuild(font: &FontRef, replace: Vec<(Tag, Vec<u8>)>, drop: &[Tag]) -> Vec<u8> {
    let mut builder = FontBuilder::new();
    for (tag, data) in replace {
        if drop.contains(&tag) {
            continue;
        }
        builder.add_raw(tag, data);
    }
    for record in font.table_directory.table_records() {
        let tag = record.tag();
        if drop.contains(&tag) || builder.contains(tag) {
            continue;
        }
        if let Some(data) = font.table_data(tag) {
            builder.add_raw(tag, data.as_bytes().to_vec());
        }
    }
    builder.build()
}

pub fn parse(data: &[u8]) -> Result<FontRef<'_>> {
    FontRef::new(data).map_err(|e| err(format!("not a font: {e}")))
}

/// The glyph names of the post table, in glyph order. A glyph without a name gets
/// `glyphNNNNN`.
pub fn glyph_names(font: &FontRef) -> Result<Vec<String>> {
    let count = font
        .maxp()
        .map_err(|e| err(format!("maxp: {e}")))?
        .num_glyphs();
    let post = font.post().ok();
    Ok((0..count)
        .map(|gid| {
            post.as_ref()
                .and_then(|p| p.glyph_name(write_fonts::read::types::GlyphId16::new(gid)))
                .map(str::to_owned)
                .unwrap_or_else(|| format!("glyph{gid:05}"))
        })
        .collect())
}

pub const fn tag(bytes: &[u8; 4]) -> Tag {
    Tag::new(bytes)
}

/// The `post` table of `font` with the italic angle (degrees), the underline position,
/// and the underline thickness that `change` gives from the current ones. The glyph
/// names stay as they are.
pub fn patch_post(
    font: &FontRef,
    change: impl FnOnce(f64, i16, i16) -> Result<(f64, i16, i16)>,
) -> Result<Vec<u8>> {
    use crate::be::{i16_at, set_i16, set_u32, u32_at};
    let mut data = font
        .table_data(tag(b"post"))
        .ok_or_else(|| err("no post table"))?
        .as_bytes()
        .to_vec();
    let angle = f64::from(u32_at(&data, 4)? as i32) / 65536.0;
    let (angle, position, thickness) = change(angle, i16_at(&data, 8)?, i16_at(&data, 10)?)?;
    set_u32(&mut data, 4, (angle * 65536.0).round() as i32 as u32)?;
    set_i16(&mut data, 8, position)?;
    set_i16(&mut data, 10, thickness)?;
    Ok(data)
}
