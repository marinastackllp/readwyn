use std::collections::BTreeSet;

use fontcull_klippa::{DEFAULT_LAYOUT_FEATURES, Plan, SubsetFlags, subset_font};
use fontcull_write_fonts::read::FontRef;
use fontcull_write_fonts::read::collections::IntSet;
use fontcull_write_fonts::types::{NameId, Tag};
use ryn_text::Script;

use crate::{Result, err, names};

/// The subsetter does not cut `vmtx`: it would keep the metrics of every glyph of the face, about
/// 100 KB for a CJK face. The names draw in horizontal lines only.
const DROPPED: [&[u8; 4]; 15] = [
    b"DSIG", b"BASE", b"JSTF", b"MATH", b"LTSH", b"PCLT", b"kern", b"morx", b"mort", b"kerx",
    b"VDMX", b"hdmx", b"vmtx", b"vhea", b"VORG",
];

/// The copyright (0), the names of the face (1 to 6), and the licence (13, 14).
const NAME_IDS: [u16; 9] = [0, 1, 2, 3, 4, 5, 6, 13, 14];

pub fn make(regular: &[u8], script: Script, chars: &BTreeSet<char>) -> Result<Vec<u8>> {
    if chars.is_empty() {
        return Err(err(format!("no characters for {script:?}")));
    }
    let font = FontRef::new(regular).map_err(|e| err(format!("not a font: {e}")))?;
    let mut unicodes = IntSet::empty();
    for c in chars {
        unicodes.insert(u32::from(*c));
    }
    let mut drop_tables = IntSet::empty();
    for t in DROPPED {
        drop_tables.insert(Tag::new(t));
    }
    let mut features = IntSet::empty();
    for t in DEFAULT_LAYOUT_FEATURES {
        features.insert(*t);
    }
    let mut name_ids = IntSet::empty();
    for id in NAME_IDS {
        name_ids.insert(NameId::new(id));
    }
    let mut name_languages = IntSet::empty();
    name_languages.insert(0x409);
    let plan = Plan::new(
        &IntSet::empty(),
        &unicodes,
        &font,
        SubsetFlags::SUBSET_FLAGS_NO_HINTING,
        &drop_tables,
        &IntSet::all(),
        &features,
        &name_ids,
        &name_languages,
    );
    let subset =
        subset_font(&font, &plan).map_err(|e| err(format!("subset of {script:?}: {e}")))?;
    names::rename(&subset, script.names_family(), 400, false)
}

pub fn file_name(script: Script) -> String {
    format!("{}.ttf", script.id())
}
