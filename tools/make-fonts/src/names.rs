//! The names and the style bits of a face, so that the app selects it by family name,
//! weight, and style.

use write_fonts::from_obj::ToOwnedTable;
use write_fonts::read::TableProvider;
use write_fonts::tables::name::{Name, NameRecord};
use write_fonts::types::NameId;

use crate::sfnt::{dump, parse, rebuild, tag};
use crate::{Result, err};

pub fn weight_name(weight: u16) -> Result<&'static str> {
    Ok(match weight {
        400 => "Regular",
        500 => "Medium",
        600 => "SemiBold",
        700 => "Bold",
        800 => "ExtraBold",
        900 => "Black",
        _ => return Err(err(format!("no style name for weight {weight}"))),
    })
}

/// The style name of a face: "Bold", "Italic", "SemiBold Italic".
pub fn style_name(weight: u16, italic: bool) -> Result<String> {
    let name = weight_name(weight)?;
    Ok(match (italic, weight) {
        (true, 400) => "Italic".to_owned(),
        (true, _) => format!("{name} Italic"),
        (false, _) => name.to_owned(),
    })
}

/// The PostScript name and the file name (without `.ttf`) of a face:
/// "LiterataDisplay-Medium".
pub fn postscript_name(family: &str, weight: u16, italic: bool) -> Result<String> {
    Ok(format!(
        "{}-{}",
        family.replace(' ', ""),
        style_name(weight, italic)?.replace(' ', "")
    ))
}

/// The names of a face, by name ID. The legacy family (ID 1) holds the four styles
/// Regular, Italic, Bold, and Bold Italic; another weight is a legacy family of its own
/// ("Geist Medium", style "Regular" or "Italic"). The typographic family (ID 16) is the
/// family for every weight.
pub fn names(family: &str, weight: u16, italic: bool) -> Result<Vec<(u16, String)>> {
    let style = style_name(weight, italic)?;
    let ribbi = weight == 400 || weight == 700;
    let legacy_family = if ribbi {
        family.to_owned()
    } else {
        format!("{family} {}", weight_name(weight)?)
    };
    let legacy_style = match (ribbi, weight, italic) {
        (true, 400, false) => "Regular",
        (true, 400, true) => "Italic",
        (true, _, false) => "Bold",
        (true, _, true) => "Bold Italic",
        (false, _, true) => "Italic",
        (false, _, false) => "Regular",
    };
    let postscript = postscript_name(family, weight, italic)?;
    Ok(vec![
        (1, legacy_family),
        (2, legacy_style.to_owned()),
        (3, format!("Readwyn;{postscript}")),
        (4, format!("{family} {style}")),
        (6, postscript),
        (16, family.to_owned()),
        (17, style),
    ])
}

/// The name IDs that a renamed face drops: its own names, the WWS names, the variations
/// prefix, and every name of the font's own range (256 and up), which only the
/// variation tables name.
fn dropped(id: u16) -> bool {
    matches!(id, 1 | 2 | 3 | 4 | 6 | 16 | 17 | 21 | 22 | 25) || id >= 256
}

/// `data` renamed to the face `family` at `weight` and `italic`: the names, the weight
/// class and the style bits of `OS/2`, the style of `head`, and (upright) an italic angle
/// of 0.
pub fn rename(data: &[u8], family: &str, weight: u16, italic: bool) -> Result<Vec<u8>> {
    let font = parse(data)?;
    let name = font.name().map_err(|e| err(format!("name: {e}")))?;
    let mut records: Vec<NameRecord> = name
        .name_record()
        .iter()
        .filter(|r| !dropped(r.name_id().to_u16()))
        .map(|r| {
            let value = r
                .string(name.string_data())
                .map(|s| s.chars().collect::<String>())
                .map_err(|e| err(format!("name {}: {e}", r.name_id())))?;
            Ok(NameRecord::new(
                r.platform_id(),
                r.encoding_id(),
                r.language_id(),
                r.name_id(),
                value.into(),
            ))
        })
        .collect::<Result<_>>()?;
    for (id, value) in names(family, weight, italic)? {
        records.push(NameRecord::new(
            3,
            1,
            0x409,
            NameId::new(id),
            value.clone().into(),
        ));
        records.push(NameRecord::new(1, 0, 0, NameId::new(id), value.into()));
    }
    records.sort_by_key(|r| (r.platform_id, r.encoding_id, r.language_id, r.name_id));
    let mut table: Name = name.to_owned_table();
    table.name_record = records;

    let mut os2: write_fonts::tables::os2::Os2 = font
        .os2()
        .map_err(|e| err(format!("OS/2: {e}")))?
        .to_owned_table();
    os2.us_weight_class = weight;
    let mut selection = os2.fs_selection.bits() & !0b110_0001;
    if italic {
        selection |= 0b1;
    }
    if weight == 700 {
        selection |= 0b10_0000;
    }
    if !italic && weight != 700 {
        selection |= 0b100_0000;
    }
    os2.fs_selection = write_fonts::tables::os2::SelectionFlags::from_bits_truncate(selection);

    let mut head: write_fonts::tables::head::Head = font
        .head()
        .map_err(|e| err(format!("head: {e}")))?
        .to_owned_table();
    let mut style = 0u16;
    if weight == 700 {
        style |= 0b1;
    }
    if italic {
        style |= 0b10;
    }
    head.mac_style = write_fonts::tables::head::MacStyle::from_bits_truncate(style);

    let mut replace = vec![
        (tag(b"name"), dump(&table, "name")?),
        (tag(b"OS/2"), dump(&os2, "OS/2")?),
        (tag(b"head"), dump(&head, "head")?),
    ];
    if !italic && font.post().is_ok() {
        let post = crate::sfnt::patch_post(&font, |_, p, t| Ok((0.0, p, t)))?;
        replace.push((tag(b"post"), post));
    }
    Ok(rebuild(&font, replace, &[]))
}

#[cfg(test)]
#[path = "names_tests.rs"]
mod tests;
