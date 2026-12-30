use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case", tag = "code")]
pub enum ConversionFailure {
    FileDoesNotRead,
    ConverterFailed,
    Damaged,
    Drm,
    Unsupported,
    #[serde(other)]
    Other,
}

impl ConversionFailure {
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

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case", tag = "code")]
pub enum ConversionNote {
    Kf8PartLeftOut,
    DocumentTooLarge {
        document: String,
    },
    DocumentTooComplex {
        document: String,
    },
    BookTooComplex {
        document: String,
    },
    DocumentLeftOut {
        document: String,
    },
    /// The pages count from 1.
    LinksLeftOut {
        page: u32,
    },
    ImageLeftOut {
        page: u32,
    },
    ImageMaskLeftOut {
        page: u32,
    },
    ImagesOverLimit {
        count: u32,
    },
    #[serde(other)]
    Other,
}

impl ConversionNote {
    pub fn document_mut(&mut self) -> Option<&mut String> {
        match self {
            ConversionNote::DocumentTooLarge { document }
            | ConversionNote::DocumentTooComplex { document }
            | ConversionNote::BookTooComplex { document }
            | ConversionNote::DocumentLeftOut { document } => Some(document),
            ConversionNote::Kf8PartLeftOut
            | ConversionNote::LinksLeftOut { .. }
            | ConversionNote::ImageLeftOut { .. }
            | ConversionNote::ImageMaskLeftOut { .. }
            | ConversionNote::ImagesOverLimit { .. }
            | ConversionNote::Other => None,
        }
    }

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
            ConversionNote::DocumentLeftOut { document } => ryn_text::text!(
                "conversion-note-document-left-out",
                document = document.as_str()
            ),
            ConversionNote::LinksLeftOut { page } => {
                ryn_text::text!("conversion-note-links-left-out", page = *page)
            }
            ConversionNote::ImageLeftOut { page } => {
                ryn_text::text!("conversion-note-image-left-out", page = *page)
            }
            ConversionNote::ImageMaskLeftOut { page } => {
                ryn_text::text!("conversion-note-image-mask-left-out", page = *page)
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
