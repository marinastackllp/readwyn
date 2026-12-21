//! The layout tables written again after `crate::layout` patched them: write-fonts reads
//! them into owned tables and writes only what they reference, so the item variation
//! store, the VariationIndex tables, the feature variations, and the dropped axis values
//! of `STAT` go. The value records of `GPOS` lose the device fields that no record of
//! their subtable uses any more.

use write_fonts::from_obj::ToOwnedTable;
use write_fonts::read::tables::gpos::ValueFormat;
use write_fonts::read::{FontData, FontRead};
use write_fonts::tables::gpos::{
    ExtensionSubtable, PairPos, PositionLookup, SinglePos, ValueRecord,
};

use crate::sfnt::dump;
use crate::{Result, err};

/// The device bits of a value format.
const DEVICES: u16 = 0x00F0;

/// The device bits that some record of `records` still uses (a Device table of hinting).
fn used_devices<'a>(records: impl Iterator<Item = &'a ValueRecord>) -> u16 {
    let mut used = 0;
    for r in records {
        for (bit, device) in [
            (0x10, r.x_placement_device.is_some()),
            (0x20, r.y_placement_device.is_some()),
            (0x40, r.x_advance_device.is_some()),
            (0x80, r.y_advance_device.is_some()),
        ] {
            if device {
                used |= bit;
            }
        }
    }
    used
}

/// Sets the format of each record of a subtable: its values, and the devices that some
/// record of the subtable uses.
fn set_formats<'a>(records: impl Iterator<Item = &'a mut ValueRecord>, keep: u16) {
    for r in records {
        let format = (r.format().bits() & !DEVICES) | keep;
        r.set_explicit_value_format(ValueFormat::from_bits_truncate(format));
    }
}

fn single(table: &mut SinglePos) -> Result<()> {
    match table {
        SinglePos::Format1(t) => {
            let keep = used_devices(std::iter::once(&t.value_record));
            set_formats(std::iter::once(&mut t.value_record), keep);
        }
        SinglePos::Format2(t) => {
            let keep = used_devices(t.value_records.iter());
            set_formats(t.value_records.iter_mut(), keep);
        }
        _ => return Err(err("a SinglePos format of GPOS 2.0")),
    }
    Ok(())
}

fn pair(table: &mut PairPos) -> Result<()> {
    match table {
        PairPos::Format1(t) => {
            let records = || t.pair_sets.iter().flat_map(|s| s.pair_value_records.iter());
            let keep1 = used_devices(records().map(|r| &r.value_record1));
            let keep2 = used_devices(records().map(|r| &r.value_record2));
            let mut records: Vec<_> = t
                .pair_sets
                .iter_mut()
                .flat_map(|s| s.pair_value_records.iter_mut())
                .collect();
            set_formats(records.iter_mut().map(|r| &mut r.value_record1), keep1);
            set_formats(records.iter_mut().map(|r| &mut r.value_record2), keep2);
        }
        PairPos::Format2(t) => {
            let records = || {
                t.class1_records
                    .iter()
                    .flat_map(|c| c.class2_records.iter())
            };
            let keep1 = used_devices(records().map(|r| &r.value_record1));
            let keep2 = used_devices(records().map(|r| &r.value_record2));
            let mut records: Vec<_> = t
                .class1_records
                .iter_mut()
                .flat_map(|c| c.class2_records.iter_mut())
                .collect();
            set_formats(records.iter_mut().map(|r| &mut r.value_record1), keep1);
            set_formats(records.iter_mut().map(|r| &mut r.value_record2), keep2);
        }
        _ => return Err(err("a PairPos format of GPOS 2.0")),
    }
    Ok(())
}

/// `GPOS` written again, with the value records without their null device fields.
pub fn gpos(data: &[u8]) -> Result<Vec<u8>> {
    let read = write_fonts::read::tables::gpos::Gpos::read(FontData::new(data))
        .map_err(|e| err(format!("GPOS: {e}")))?;
    let mut gpos: write_fonts::tables::gpos::Gpos = read.to_owned_table();
    if let Some(list) = gpos.lookup_list.as_mut() {
        for lookup in list.lookups.iter_mut() {
            match &mut **lookup {
                PositionLookup::Single(l) => {
                    for s in l.subtables.iter_mut() {
                        single(s)?;
                    }
                }
                PositionLookup::Pair(l) => {
                    for s in l.subtables.iter_mut() {
                        pair(s)?;
                    }
                }
                PositionLookup::Extension(l) => {
                    for s in l.subtables.iter_mut() {
                        match &mut **s {
                            ExtensionSubtable::Single(e) => single(&mut e.extension)?,
                            ExtensionSubtable::Pair(e) => pair(&mut e.extension)?,
                            _ => {}
                        }
                    }
                }
                _ => {}
            }
        }
    }
    dump(&gpos, "GPOS")
}

pub fn gsub(data: &[u8]) -> Result<Vec<u8>> {
    let read = write_fonts::read::tables::gsub::Gsub::read(FontData::new(data))
        .map_err(|e| err(format!("GSUB: {e}")))?;
    let gsub: write_fonts::tables::gsub::Gsub = read.to_owned_table();
    dump(&gsub, "GSUB")
}

pub fn gdef(data: &[u8]) -> Result<Vec<u8>> {
    let read = write_fonts::read::tables::gdef::Gdef::read(FontData::new(data))
        .map_err(|e| err(format!("GDEF: {e}")))?;
    let gdef: write_fonts::tables::gdef::Gdef = read.to_owned_table();
    dump(&gdef, "GDEF")
}

pub fn stat(data: &[u8]) -> Result<Vec<u8>> {
    let read = write_fonts::read::tables::stat::Stat::read(FontData::new(data))
        .map_err(|e| err(format!("STAT: {e}")))?;
    let stat: write_fonts::tables::stat::Stat = read.to_owned_table();
    dump(&stat, "STAT")
}
