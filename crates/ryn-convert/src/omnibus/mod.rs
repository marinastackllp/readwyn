//! EPUB merge and split.
//!
//! [`merge`] joins several EPUB books into one EPUB 3 book: each source book keeps its
//! files in its own folder, a font or an image with the same bytes is stored once, and
//! the table of contents has one entry for each source book with the table of that book
//! under it. [`split`] cuts one EPUB book into several EPUB 3 books at entries of its
//! table of contents. [`outline`] gives the entries that the split sheet shows.
//!
//! The content documents keep their bytes, except the start tags of links that must
//! point elsewhere. A split in the middle of a document repeats the open parent elements
//! of the cut element in the new document. The canonical text of each book does not
//! change.

mod merge;
mod overlay;
mod refs;
mod rendition;
mod source;
mod split;

pub use merge::{MergeBook, MergeOptions, merge};
pub use split::{Outline, OutlineEntry, SplitOptions, SplitPart, outline, split};

/// The metadata of a book that merge or split writes.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct NewBook {
    pub title: String,
    pub authors: Vec<String>,
    /// The series and the number in it.
    pub series: Option<(String, f64)>,
    /// The unique identifier of the package, for example `urn:uuid:...`. The caller
    /// makes a new one for each book.
    pub uid: String,
}

/// The metadata of a new book: the title, the authors (`dc:creator` with the role `aut`),
/// the languages of the source books, each once, the series (`belongs-to-collection`
/// with `collection-type` `series` and `group-position`), and the properties `rendition`.
fn metadata(
    book: &NewBook,
    languages: &[String],
    rendition: &[rendition::Rendition],
) -> crate::epub_out::Metadata {
    use crate::epub_out::{Dc, Metadata};
    let mut dc = vec![Dc::new("title", book.title.trim())];
    for author in book.authors.iter().filter(|a| !a.trim().is_empty()) {
        dc.push(Dc::new("creator", author.trim()).refine("role", "aut", Some("marc:relators")));
    }
    let mut seen = std::collections::HashSet::new();
    let languages: Vec<String> = languages
        .iter()
        .map(|l| l.trim().to_owned())
        .filter(|l| !l.is_empty() && seen.insert(l.to_ascii_lowercase()))
        .collect();
    for language in &languages {
        dc.push(Dc::new("language", language.clone()));
    }
    let mut properties = Vec::new();
    if let Some((name, index)) = &book.series
        && !name.trim().is_empty()
    {
        properties.push(
            Dc::new("belongs-to-collection", name.trim())
                .refine("collection-type", "series", None)
                .refine("group-position", &format_index(*index), None),
        );
    }
    properties.extend(rendition.iter().map(|(name, value)| Dc::new(name, *value)));
    Metadata {
        uid: book.uid.clone(),
        uid_scheme: None,
        dc,
        legacy: Vec::new(),
        properties,
        lang: languages.first().cloned(),
        direction: None,
    }
}

fn format_index(index: f64) -> String {
    // A whole number past the range of `i64` keeps its value: the cast would saturate.
    if index.fract() == 0.0 && index.abs() < 1e18 {
        format!("{}", index as i64)
    } else {
        format!("{index}")
    }
}

#[cfg(test)]
#[path = "mod_omnibus_series_index_of_any_size_tests.rs"]
mod omnibus_series_index_of_any_size_tests;

#[cfg(test)]
#[path = "mod_pages_of_the_reading_order_tests.rs"]
mod pages_of_the_reading_order_tests;
