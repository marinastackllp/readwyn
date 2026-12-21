//! The layout tables of a static instance, patched in their bytes: every value of `GPOS`
//! and every caret value of `GDEF` that a VariationIndex table varies gets the delta of
//! the item variation store at the location, and the offset to the VariationIndex table
//! becomes null. The feature variations of `GSUB` and `GPOS` apply the first condition
//! set that matches. `crate::compact` then writes each table again without what it no
//! longer references.

use std::collections::HashSet;

use write_fonts::read::tables::variations::DeltaSetIndex;
use write_fonts::read::tables::variations::ItemVariationStore;
use write_fonts::read::types::{F2Dot14, Tag};
use write_fonts::read::{FontRef, TableProvider};

use crate::be::{i16_at, ot_round, set_i16, set_u16, set_u32, to_i16, u16_at, u32_at};
use crate::sfnt::tag;
use crate::{Result, err};

/// The delta format of a VariationIndex table (in the place of a Device table).
const VARIATION_INDEX: u16 = 0x8000;

struct Deltas<'a> {
    store: Option<ItemVariationStore<'a>>,
    coords: &'a [F2Dot14],
}

impl Deltas<'_> {
    /// The delta of the VariationIndex table at `offset` of `data`, or None if the table
    /// there is a Device table.
    fn at(&self, data: &[u8], offset: usize) -> Result<Option<f64>> {
        if u16_at(data, offset + 4)? != VARIATION_INDEX {
            return Ok(None);
        }
        let index = DeltaSetIndex {
            outer: u16_at(data, offset)?,
            inner: u16_at(data, offset + 2)?,
        };
        let store = self
            .store
            .as_ref()
            .ok_or_else(|| err("a VariationIndex table without an item variation store"))?;
        Ok(Some(
            store
                .compute_delta(index, self.coords)
                .map(|d| d.to_f64())
                .unwrap_or(0.0),
        ))
    }
}

pub fn instantiate(font: &FontRef, coords: &[F2Dot14]) -> Result<Vec<(Tag, Vec<u8>)>> {
    let gdef = font.gdef().ok();
    let store = gdef
        .as_ref()
        .and_then(|g| g.item_var_store())
        .transpose()
        .map_err(|e| err(format!("GDEF item variation store: {e}")))?;
    let deltas = Deltas { store, coords };
    let mut out = Vec::new();
    if let Some(data) = font.table_data(tag(b"GPOS")) {
        let mut gpos = data.as_bytes().to_vec();
        patch_gpos(&mut gpos, &deltas)?;
        apply_feature_variations(&mut gpos, coords)?;
        out.push((tag(b"GPOS"), crate::compact::gpos(&gpos)?));
    }
    if let Some(data) = font.table_data(tag(b"GSUB")) {
        let mut gsub = data.as_bytes().to_vec();
        apply_feature_variations(&mut gsub, coords)?;
        out.push((tag(b"GSUB"), crate::compact::gsub(&gsub)?));
    }
    if let Some(data) = font.table_data(tag(b"GDEF")) {
        let mut gdef = data.as_bytes().to_vec();
        patch_gdef(&mut gdef, &deltas)?;
        out.push((tag(b"GDEF"), crate::compact::gdef(&gdef)?));
    }
    Ok(out)
}

/// Whether `GDEF` holds nothing but an item variation store, so that the instance has no
/// use for it.
pub fn gdef_is_empty_after_instancing(font: &FontRef) -> Result<bool> {
    let Some(data) = font.table_data(tag(b"GDEF")) else {
        return Ok(false);
    };
    let data = data.as_bytes();
    let minor = u16_at(data, 2)?;
    let mut offsets = vec![
        u16_at(data, 4)?,
        u16_at(data, 6)?,
        u16_at(data, 8)?,
        u16_at(data, 10)?,
    ];
    if minor >= 2 {
        offsets.push(u16_at(data, 12)?);
    }
    Ok(offsets.iter().all(|&o| o == 0))
}

fn patch_gdef(data: &mut [u8], deltas: &Deltas) -> Result<()> {
    let minor = u16_at(data, 2)?;
    // The ligature caret list: format 3 caret values have a device offset.
    let lig_caret_list = u16_at(data, 8)? as usize;
    if lig_caret_list != 0 {
        let count = u16_at(data, lig_caret_list + 2)? as usize;
        let mut done = HashSet::new();
        for i in 0..count {
            let lig_glyph = lig_caret_list + u16_at(data, lig_caret_list + 4 + 2 * i)? as usize;
            let carets = u16_at(data, lig_glyph)? as usize;
            for k in 0..carets {
                let caret = lig_glyph + u16_at(data, lig_glyph + 2 + 2 * k)? as usize;
                if !done.insert(caret) || u16_at(data, caret)? != 3 {
                    continue;
                }
                let device = u16_at(data, caret + 4)? as usize;
                if device == 0 {
                    continue;
                }
                if let Some(d) = deltas.at(data, caret + device)? {
                    let v = i16_at(data, caret + 2)?;
                    set_i16(
                        data,
                        caret + 2,
                        to_i16(ot_round(f64::from(v) + d), "caret")?,
                    )?;
                    set_u16(data, caret + 4, 0)?;
                }
            }
        }
    }
    if minor >= 3 {
        set_u32(data, 14, 0)?;
    }
    Ok(())
}

struct Gpos<'d> {
    deltas: &'d Deltas<'d>,
    subtables: HashSet<usize>,
    anchors: HashSet<usize>,
}

fn patch_gpos(data: &mut [u8], deltas: &Deltas) -> Result<()> {
    let lookup_list = u16_at(data, 8)? as usize;
    if lookup_list == 0 {
        return Ok(());
    }
    let mut walk = Gpos {
        deltas,
        subtables: HashSet::new(),
        anchors: HashSet::new(),
    };
    let count = u16_at(data, lookup_list)? as usize;
    for i in 0..count {
        let lookup = lookup_list + u16_at(data, lookup_list + 2 + 2 * i)? as usize;
        let kind = u16_at(data, lookup)?;
        let subtables = u16_at(data, lookup + 4)? as usize;
        for k in 0..subtables {
            let subtable = lookup + u16_at(data, lookup + 6 + 2 * k)? as usize;
            if kind == 9 {
                let kind = u16_at(data, subtable + 2)?;
                let target = subtable + u32_at(data, subtable + 4)? as usize;
                walk.subtable(data, kind, target)?;
            } else {
                walk.subtable(data, kind, subtable)?;
            }
        }
    }
    Ok(())
}

fn value_size(format: u16) -> usize {
    2 * (format & 0xFF).count_ones() as usize
}

impl Gpos<'_> {
    fn subtable(&mut self, data: &mut [u8], kind: u16, at: usize) -> Result<()> {
        if !self.subtables.insert(at) {
            return Ok(());
        }
        let format = u16_at(data, at)?;
        match (kind, format) {
            (1, 1) => {
                let vf = u16_at(data, at + 4)?;
                self.value(data, vf, at + 6, at)?;
            }
            (1, 2) => {
                let vf = u16_at(data, at + 4)?;
                let count = u16_at(data, at + 6)? as usize;
                for i in 0..count {
                    self.value(data, vf, at + 8 + i * value_size(vf), at)?;
                }
            }
            (2, 1) => {
                let (vf1, vf2) = (u16_at(data, at + 4)?, u16_at(data, at + 6)?);
                let sets = u16_at(data, at + 8)? as usize;
                let record = 2 + value_size(vf1) + value_size(vf2);
                for i in 0..sets {
                    let set = at + u16_at(data, at + 10 + 2 * i)? as usize;
                    let count = u16_at(data, set)? as usize;
                    for k in 0..count {
                        let r = set + 2 + k * record;
                        self.value(data, vf1, r + 2, set)?;
                        self.value(data, vf2, r + 2 + value_size(vf1), set)?;
                    }
                }
            }
            (2, 2) => {
                let (vf1, vf2) = (u16_at(data, at + 4)?, u16_at(data, at + 6)?);
                let class1 = u16_at(data, at + 12)? as usize;
                let class2 = u16_at(data, at + 14)? as usize;
                let record = value_size(vf1) + value_size(vf2);
                for i in 0..class1 * class2 {
                    let r = at + 16 + i * record;
                    self.value(data, vf1, r, at)?;
                    self.value(data, vf2, r + value_size(vf1), at)?;
                }
            }
            (3, 1) => {
                let count = u16_at(data, at + 4)? as usize;
                for i in 0..2 * count {
                    self.anchor_offset(data, at, at + 6 + 2 * i)?;
                }
            }
            (4..=6, 1) => {
                let classes = u16_at(data, at + 6)? as usize;
                let marks = at + u16_at(data, at + 8)? as usize;
                let count = u16_at(data, marks)? as usize;
                for i in 0..count {
                    self.anchor_offset(data, marks, marks + 2 + 4 * i + 2)?;
                }
                let second = at + u16_at(data, at + 10)? as usize;
                let count = u16_at(data, second)? as usize;
                if kind == 5 {
                    for i in 0..count {
                        let attach = second + u16_at(data, second + 2 + 2 * i)? as usize;
                        let components = u16_at(data, attach)? as usize;
                        for k in 0..components * classes {
                            self.anchor_offset(data, attach, attach + 2 + 2 * k)?;
                        }
                    }
                } else {
                    for k in 0..count * classes {
                        self.anchor_offset(data, second, second + 2 + 2 * k)?;
                    }
                }
            }
            (7 | 8, _) => {}
            _ => {
                return Err(err(format!(
                    "GPOS lookup type {kind} format {format} is not supported"
                )));
            }
        }
        Ok(())
    }

    /// Patches the value record of `format` at `at`, whose device offsets count from
    /// `base`.
    fn value(&mut self, data: &mut [u8], format: u16, at: usize, base: usize) -> Result<()> {
        // The fields in their order: x placement, y placement, x advance, y advance, then
        // the four device offsets of the same quantities.
        let mut position = [None; 8];
        let mut p = at;
        for (bit, slot) in position.iter_mut().enumerate() {
            if format & (1 << bit) != 0 {
                *slot = Some(p);
                p += 2;
            }
        }
        for field in 0..4 {
            let Some(device_at) = position[field + 4] else {
                continue;
            };
            let device = u16_at(data, device_at)? as usize;
            if device == 0 {
                continue;
            }
            let Some(delta) = self.deltas.at(data, base + device)? else {
                continue;
            };
            let value_at = position[field]
                .ok_or_else(|| err("a GPOS value record varies a value that it does not have"))?;
            let v = i16_at(data, value_at)?;
            set_i16(
                data,
                value_at,
                to_i16(ot_round(f64::from(v) + delta), "GPOS value")?,
            )?;
            set_u16(data, device_at, 0)?;
        }
        Ok(())
    }

    /// Patches the anchor table that the offset at `offset_at` (counted from `base`)
    /// points to, if any.
    fn anchor_offset(&mut self, data: &mut [u8], base: usize, offset_at: usize) -> Result<()> {
        let offset = u16_at(data, offset_at)? as usize;
        if offset == 0 {
            return Ok(());
        }
        let anchor = base + offset;
        if !self.anchors.insert(anchor) || u16_at(data, anchor)? != 3 {
            return Ok(());
        }
        for (value_at, device_at) in [(anchor + 2, anchor + 6), (anchor + 4, anchor + 8)] {
            let device = u16_at(data, device_at)? as usize;
            if device == 0 {
                continue;
            }
            if let Some(delta) = self.deltas.at(data, anchor + device)? {
                let v = i16_at(data, value_at)?;
                set_i16(
                    data,
                    value_at,
                    to_i16(ot_round(f64::from(v) + delta), "anchor")?,
                )?;
                set_u16(data, device_at, 0)?;
            }
        }
        Ok(())
    }
}

/// Applies the first feature variation record of `GSUB` or `GPOS` (`data`) whose
/// condition set matches `coords`: each feature record that it substitutes points to the
/// alternate feature table. Then the offset to the feature variations becomes null.
pub fn apply_feature_variations(data: &mut [u8], coords: &[F2Dot14]) -> Result<()> {
    if u16_at(data, 2)? < 1 {
        return Ok(());
    }
    let variations = u32_at(data, 10)? as usize;
    if variations == 0 {
        return Ok(());
    }
    let feature_list = u16_at(data, 6)? as usize;
    let count = u32_at(data, variations + 4)? as usize;
    for i in 0..count {
        let record = variations + 8 + 8 * i;
        let conditions = variations + u32_at(data, record)? as usize;
        let substitution = variations + u32_at(data, record + 4)? as usize;
        if !condition_set_matches(data, conditions, coords)? {
            continue;
        }
        let substitutions = u16_at(data, substitution + 4)? as usize;
        for k in 0..substitutions {
            let s = substitution + 6 + 6 * k;
            let feature = u16_at(data, s)? as usize;
            let alternate = substitution + u32_at(data, s + 2)? as usize;
            let relative = alternate
                .checked_sub(feature_list)
                .and_then(|r| u16::try_from(r).ok())
                .ok_or_else(|| {
                    err("an alternate feature table out of the reach of the feature list")
                })?;
            set_u16(data, feature_list + 2 + 6 * feature + 4, relative)?;
        }
        break;
    }
    set_u32(data, 10, 0)?;
    drop_empty_features(data)
}

/// Takes the features without lookups (a feature that only feature variations filled,
/// at a location where none applies) out of every language system of `data`.
fn drop_empty_features(data: &mut [u8]) -> Result<()> {
    let scripts = u16_at(data, 4)? as usize;
    let features = u16_at(data, 6)? as usize;
    if scripts == 0 || features == 0 {
        return Ok(());
    }
    let count = u16_at(data, features)? as usize;
    let empty: Vec<bool> = (0..count)
        .map(|i| {
            let feature = features + u16_at(data, features + 2 + 6 * i + 4)? as usize;
            Ok(u16_at(data, feature)? == 0 && u16_at(data, feature + 2)? == 0)
        })
        .collect::<Result<_>>()?;
    let mut systems = HashSet::new();
    for i in 0..u16_at(data, scripts)? as usize {
        let script = scripts + u16_at(data, scripts + 2 + 6 * i + 4)? as usize;
        let default = u16_at(data, script)? as usize;
        if default != 0 {
            systems.insert(script + default);
        }
        for k in 0..u16_at(data, script + 2)? as usize {
            systems.insert(script + u16_at(data, script + 4 + 6 * k + 4)? as usize);
        }
    }
    for system in systems {
        let required = u16_at(data, system + 2)?;
        if required != 0xFFFF && empty.get(required as usize).copied().unwrap_or(false) {
            set_u16(data, system + 2, 0xFFFF)?;
        }
        let n = u16_at(data, system + 4)? as usize;
        let kept: Vec<u16> = (0..n)
            .map(|k| u16_at(data, system + 6 + 2 * k))
            .collect::<Result<Vec<_>>>()?
            .into_iter()
            .filter(|&f| !empty.get(f as usize).copied().unwrap_or(false))
            .collect();
        for (k, f) in kept.iter().enumerate() {
            set_u16(data, system + 6 + 2 * k, *f)?;
        }
        set_u16(data, system + 4, kept.len() as u16)?;
    }
    Ok(())
}

fn condition_set_matches(data: &[u8], set: usize, coords: &[F2Dot14]) -> Result<bool> {
    let count = u16_at(data, set)? as usize;
    for i in 0..count {
        let condition = set + u32_at(data, set + 2 + 4 * i)? as usize;
        let format = u16_at(data, condition)?;
        if format != 1 {
            return Err(err(format!("condition format {format} is not supported")));
        }
        let axis = u16_at(data, condition + 2)? as usize;
        let min = F2Dot14::from_bits(i16_at(data, condition + 4)?);
        let max = F2Dot14::from_bits(i16_at(data, condition + 6)?);
        let value = coords.get(axis).copied().unwrap_or_default();
        if value < min || value > max {
            return Ok(false);
        }
    }
    Ok(true)
}

/// `STAT` with its design axes and only the axis values of the location `user`: a value
/// of an axis of the location stays if it names the value (or a range that holds it); a
/// value of an axis that the location does not have (such as `ital`) stays.
pub fn reduce_stat(font: &FontRef, user: &[(Tag, f32)]) -> Result<Option<Vec<u8>>> {
    let Some(data) = font.table_data(tag(b"STAT")) else {
        return Ok(None);
    };
    let mut data = data.as_bytes().to_vec();
    let axis_size = u16_at(&data, 4)? as usize;
    let axis_count = u16_at(&data, 6)? as usize;
    let axes = u32_at(&data, 8)? as usize;
    let tags: Vec<Tag> = (0..axis_count)
        .map(|i| {
            let at = axes + i * axis_size;
            Ok(Tag::new(&u32_at(&data, at)?.to_be_bytes()))
        })
        .collect::<Result<_>>()?;
    let pinned = |axis: usize| -> Option<f32> {
        let t = tags.get(axis)?;
        user.iter().find(|(u, _)| u == t).map(|(_, v)| *v)
    };
    let fixed = |at: usize| -> Result<f32> { Ok(u32_at(&data, at)? as i32 as f32 / 65536.0) };

    let value_count = u16_at(&data, 12)? as usize;
    let values = u32_at(&data, 14)? as usize;
    let mut kept = Vec::new();
    for i in 0..value_count {
        let offset = u16_at(&data, values + 2 * i)?;
        let at = values + offset as usize;
        let same = |v: f32, at: usize| -> Result<bool> { Ok((v - fixed(at)?).abs() < 0.001) };
        let keep = match u16_at(&data, at)? {
            1 | 3 => match pinned(u16_at(&data, at + 2)? as usize) {
                None => true,
                Some(v) => same(v, at + 8)?,
            },
            2 => match pinned(u16_at(&data, at + 2)? as usize) {
                None => true,
                Some(v) => fixed(at + 12)? <= v && v <= fixed(at + 16)?,
            },
            4 => {
                let count = u16_at(&data, at + 2)? as usize;
                let mut all = true;
                for k in 0..count {
                    let r = at + 8 + 6 * k;
                    if let Some(v) = pinned(u16_at(&data, r)? as usize) {
                        all &= same(v, r + 2)?;
                    }
                }
                all
            }
            other => return Err(err(format!("STAT axis value format {other}"))),
        };
        if keep {
            kept.push(offset);
        }
    }
    // The kept tables stay where they are; the offsets array gets shorter.
    for (i, offset) in kept.iter().enumerate() {
        set_u16(&mut data, values + 2 * i, *offset)?;
    }
    for i in kept.len()..value_count {
        set_u16(&mut data, values + 2 * i, 0)?;
    }
    set_u16(&mut data, 12, kept.len() as u16)?;
    crate::compact::stat(&data).map(Some)
}
