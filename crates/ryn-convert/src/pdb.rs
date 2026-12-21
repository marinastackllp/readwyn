//! The Palm database of a book, in the words of a conversion: the reader itself is
//! `ryn_formats::palm`.

use ryn_formats::palm::PalmError;
pub use ryn_formats::palm::{BOUNDARY, Pdb};

use crate::ConvertError;

impl From<PalmError> for ConvertError {
    fn from(error: PalmError) -> ConvertError {
        match error {
            PalmError::ShortFile => {
                // Not UI text: a detail of the converter, for developers.
                ConvertError::corrupt("the file is shorter than a Palm database header")
            }
            // Not UI text: a detail of the converter, for developers.
            PalmError::NoRecords => ConvertError::corrupt("the Palm database has no records"),
            // Not UI text: a detail of the converter, for developers.
            PalmError::TruncatedList => ConvertError::corrupt("the record list is truncated"),
            PalmError::BadRecord(index) => ConvertError::corrupt(format!(
                // Not UI text: a detail of the converter, for developers.
                "record {index} is out of order or past the end of the file"
            )),
            PalmError::ShortRecord0 => {
                // Not UI text: a detail of the converter, for developers.
                ConvertError::corrupt("record 0 is shorter than a PalmDOC header")
            }
            // Not UI text: a detail of the converter, for developers.
            PalmError::TruncatedMobiHeader => ConvertError::corrupt("the MOBI header is truncated"),
        }
    }
}

#[cfg(test)]
#[path = "pdb_tests.rs"]
pub(crate) mod tests;
