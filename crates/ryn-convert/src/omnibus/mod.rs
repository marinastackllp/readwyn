mod merge;
mod overlay;
mod refs;
mod rendition;
mod source;
mod split;

pub use merge::{MergeBook, MergeOptions, merge};
pub use split::{Outline, OutlineEntry, SplitOptions, SplitPart, outline, split};

#[derive(Debug, Clone, Default, PartialEq)]
pub struct NewBook {
    pub title: String,
    pub authors: Vec<String>,
    pub series: Option<(String, f64)>,
    /// The caller makes a new one for each book, for example `urn:uuid:...`.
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
