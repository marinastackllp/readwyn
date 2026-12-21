//! The static faces of a script: the weights of the design (`design/quire/quire.css`) of
//! the UI face and of the serif face, each a static instance of the variable source at
//! the default width. GPUI cannot choose a weight of a variable font on every system.

use crate::Result;
use crate::sfnt::tag;
use crate::{instance, names};

/// The weights of the design: regular text, the medium labels, and the semibold heads.
pub const WEIGHTS: [u16; 3] = [400, 500, 600];

/// The weight that a script drops when its download is too large: text in 500 then draws
/// in the nearest weight that the font has.
pub const DROPPED_WEIGHT: u16 = 500;

/// The largest download of one script with every weight of [`WEIGHTS`], in bytes. Above it,
/// the script drops [`DROPPED_WEIGHT`].
pub const LARGEST: u64 = 45_000_000;

/// The weights that a script keeps, given the total of its faces in every weight.
pub fn kept_weights(total: u64) -> Vec<u16> {
    WEIGHTS
        .into_iter()
        .filter(|w| total <= LARGEST || *w != DROPPED_WEIGHT)
        .collect()
}

/// The name of the file of a face: "NotoSansJP-Medium.ttf".
pub fn file_name(family: &str, weight: u16) -> Result<String> {
    Ok(format!(
        "{}.ttf",
        names::postscript_name(family, weight, false)?
    ))
}

/// The static face of the variable font `source` at `weight`, named `family`. The other
/// axes (the width of Tamil) stay at their defaults.
pub fn face(source: &[u8], family: &str, weight: u16) -> Result<Vec<u8>> {
    let font = instance::instantiate(source, &[(tag(b"wght"), f32::from(weight))])?;
    names::rename(&font, family, weight, false)
}

#[cfg(test)]
#[path = "faces_tests.rs"]
mod tests;
