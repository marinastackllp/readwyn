//! Static faces, because GPUI cannot choose a weight of a variable font on every system.

use crate::Result;
use crate::sfnt::tag;
use crate::{instance, names};

pub const WEIGHTS: [u16; 3] = [400, 500, 600];

pub const DROPPED_WEIGHT: u16 = 500;

pub const LARGEST: u64 = 45_000_000;

pub fn kept_weights(total: u64) -> Vec<u16> {
    WEIGHTS
        .into_iter()
        .filter(|w| total <= LARGEST || *w != DROPPED_WEIGHT)
        .collect()
}

pub fn file_name(family: &str, weight: u16) -> Result<String> {
    Ok(format!(
        "{}.ttf",
        names::postscript_name(family, weight, false)?
    ))
}

pub fn face(source: &[u8], family: &str, weight: u16) -> Result<Vec<u8>> {
    let font = instance::instantiate(source, &[(tag(b"wght"), f32::from(weight))])?;
    names::rename(&font, family, weight, false)
}

#[cfg(test)]
#[path = "faces_tests.rs"]
mod tests;
