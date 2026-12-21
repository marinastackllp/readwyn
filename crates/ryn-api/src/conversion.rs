//! Why a file did not convert to EPUB 3, and what a conversion in part left out: codes with
//! their values, which the library log stores (`docs/storage.md`, "Log"). The UI translates
//! a code when it shows it ([`ConversionFailure::message`], [`ConversionNote::message`]). A
//! code of a newer version reads as `Other`, which shows a general message.

use serde::{Deserialize, Serialize};

/// Why the converter did not convert a file. The book keeps its original file only.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case", tag = "code")]
pub enum ConversionFailure {
    /// The stored file does not read as a file: a link, a pipe, or a device in its place.
    FileDoesNotRead,
    /// The converter stopped on the file.
    ConverterFailed,
    /// The file is damaged.
    Damaged,
    /// The file has DRM.
    Drm,
    /// The converter does not convert this kind of file.
    Unsupported,
    /// A code of a newer version.
    #[serde(other)]
    Other,
}

impl ConversionFailure {
    /// The text of the failure in the language of the app.
    pub fn message(self) -> String {
        match self {
            ConversionFailure::FileDoesNotRead => ryn_text::text!("conversion-file-does-not-read"),
            ConversionFailure::ConverterFailed => ryn_text::text!("conversion-converter-failed"),
            ConversionFailure::Damaged => ryn_text::text!("conversion-damaged"),
            ConversionFailure::Drm => ryn_text::text!("conversion-drm"),
            ConversionFailure::Unsupported => ryn_text::text!("conversion-unsupported"),
            ConversionFailure::Other => ryn_text::text!("conversion-other"),
        }
        .to_owned()
    }
}

/// What the converter left out of a file that it converted in part. Library health shows
/// the book as converted in part.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case", tag = "code")]
pub enum ConversionNote {
    /// The KF8 part of a combo file did not convert: the MOBI 6 part was used.
    Kf8PartLeftOut,
    /// A document of the book has more bytes than the limit: its text after the limit is
    /// left out.
    DocumentTooLarge { document: String },
    /// A document of the book has more nodes than the limit: its text after the limit is
    /// left out.
    DocumentTooComplex { document: String },
    /// The book has more nodes than the limit: the text of `document` after the limit is
    /// left out.
    BookTooComplex { document: String },
    /// Some links of a page of a PDF were left out. The pages count from 1.
    LinksLeftOut { page: u32 },
    /// An image of a page of a PDF did not convert.
    ImageLeftOut { page: u32 },
    /// `count` images of a PDF were over the limit of the conversion.
    ImagesOverLimit { count: u32 },
    /// A code of a newer version.
    #[serde(other)]
    Other,
}

impl ConversionNote {
    /// The text of the note in the language of the app.
    pub fn message(&self) -> String {
        match self {
            ConversionNote::Kf8PartLeftOut => {
                ryn_text::text!("conversion-note-kf8-part-left-out").to_owned()
            }
            ConversionNote::DocumentTooLarge { document } => ryn_text::text!(
                "conversion-note-document-too-large",
                document = document.as_str()
            ),
            ConversionNote::DocumentTooComplex { document } => ryn_text::text!(
                "conversion-note-document-too-complex",
                document = document.as_str()
            ),
            ConversionNote::BookTooComplex { document } => ryn_text::text!(
                "conversion-note-book-too-complex",
                document = document.as_str()
            ),
            ConversionNote::LinksLeftOut { page } => {
                ryn_text::text!("conversion-note-links-left-out", page = *page)
            }
            ConversionNote::ImageLeftOut { page } => {
                ryn_text::text!("conversion-note-image-left-out", page = *page)
            }
            ConversionNote::ImagesOverLimit { count } => {
                ryn_text::text!("conversion-note-images-over-limit", count = *count)
            }
            ConversionNote::Other => ryn_text::text!("conversion-note-other").to_owned(),
        }
    }
}

#[cfg(test)]
#[path = "conversion_tests.rs"]
mod tests;
