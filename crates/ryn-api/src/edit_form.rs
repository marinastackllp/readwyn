use std::collections::BTreeMap;

use ryn_parse::clean::clean_value;
use serde::{Deserialize, Serialize};

use crate::details::{
    parse_estimate, parse_page_count, parse_pubdate, parse_series_index, stored_description,
};
use crate::{BookEdit, DeviceKind, FacetValue, Genre, MetadataLookup, SeriesRef};

// Not UI text: the labels are names of services and of the ISBN, which a translation keeps.
pub const IDENTIFIERS: [(&str, &str); 5] = [
    ("isbn", "ISBN"),
    ("goodreads", "Goodreads"),      // Not UI text: a name of a service.
    ("google", "Google Books"),      // Not UI text: a name of a service.
    ("openlibrary", "Open Library"), // Not UI text: a name of a service.
    ("amazon", "Amazon"),            // Not UI text: a name of a service.
];

const OPEN_LIBRARY_WORK: &str = "openlibrary_work";

const WEB_ADDRESS: &str = "uri";

const HIDDEN_IDENTIFIERS: [&str; 1] = ["uuid"];

pub fn identifier_label(scheme: &str) -> String {
    if scheme == OPEN_LIBRARY_WORK {
        return ryn_text::text!("edit-form-open-library-work").to_owned();
    }
    if scheme == WEB_ADDRESS {
        return ryn_text::text!("edit-form-web-address").to_owned();
    }
    IDENTIFIERS
        .iter()
        .find(|(s, _)| *s == scheme)
        .map(|(_, label)| (*label).to_owned())
        .unwrap_or_else(|| scheme.to_owned())
}

pub fn identifier_shows(scheme: &str) -> bool {
    !HIDDEN_IDENTIFIERS.contains(&scheme)
}

pub fn shown_identifiers(identifiers: &BTreeMap<String, String>) -> Vec<(String, String)> {
    let mut shown: Vec<(String, String)> = identifiers
        .iter()
        .filter(|(scheme, _)| identifier_shows(scheme))
        .map(|(s, v)| (s.clone(), v.clone()))
        .collect();
    let rank = |scheme: &str| {
        IDENTIFIERS
            .iter()
            .position(|(s, _)| *s == scheme)
            .unwrap_or(IDENTIFIERS.len())
    };
    shown.sort_by(|a, b| rank(&a.0).cmp(&rank(&b.0)).then(a.0.cmp(&b.0)));
    shown
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum EditField {
    Title,
    Authors,
    Series,
    Number,
    Publisher,
    Published,
    Language,
    Pages,
    Voice,
    Genres,
    Tags,
    Section,
    Description,
    Cover,
    Spine,
    Identifier(String),
}

impl EditField {
    /// `ryn-device-sync` writes these fields: `package_details` for a Kobo and a Tolino, `mobi_of`
    /// for a Kindle.
    pub fn goes_to(&self, kind: DeviceKind) -> bool {
        match self {
            EditField::Title | EditField::Authors | EditField::Language => true,
            EditField::Series
            | EditField::Number
            | EditField::Publisher
            | EditField::Description => match kind {
                DeviceKind::Kobo | DeviceKind::AndroidTolino => true,
                DeviceKind::Kindle => false,
            },
            EditField::Published
            | EditField::Pages
            | EditField::Voice
            | EditField::Genres
            | EditField::Tags
            | EditField::Section
            | EditField::Cover
            | EditField::Spine
            | EditField::Identifier(_) => false,
        }
    }
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct EditValues {
    pub title: String,
    pub authors: Vec<String>,
    pub series: String,
    pub number: String,
    pub publisher: String,
    pub published: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub language: Option<String>,
    pub pages: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub voice: Option<String>,
    pub genres: Vec<String>,
    pub tags: Vec<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub section: Option<Genre>,
    pub description: String,
    pub identifiers: Vec<(String, String)>,
}

impl EditValues {
    pub fn identifier(&self, scheme: &str) -> &str {
        self.identifiers
            .iter()
            .find(|(s, _)| s == scheme)
            .map_or("", |(_, v)| v.trim())
    }

    pub fn differs(&self, stored: &EditValues, field: &EditField) -> bool {
        let (s, v) = (stored, self);
        let differs = |a: &str, b: &str| a.trim() != b.trim();
        match field {
            EditField::Title => differs(&s.title, &v.title),
            EditField::Authors => s.authors != v.authors,
            EditField::Series => differs(&s.series, &v.series),
            EditField::Number => differs(&s.number, &v.number),
            EditField::Publisher => differs(&s.publisher, &v.publisher),
            EditField::Published => differs(&s.published, &v.published),
            EditField::Language => s.language != v.language,
            EditField::Pages => {
                let estimate = parse_estimate(&v.pages);
                differs(&s.pages, &v.pages)
                    && (estimate.is_none() || estimate != parse_estimate(&s.pages))
            }
            EditField::Voice => s.voice != v.voice,
            EditField::Genres => s.genres != v.genres,
            EditField::Tags => s.tags != v.tags,
            EditField::Section => s.section != v.section,
            EditField::Description => differs(&s.description, &v.description),
            EditField::Cover | EditField::Spine => false,
            EditField::Identifier(scheme) => s.identifier(scheme) != v.identifier(scheme),
        }
    }

    pub fn take_field(&mut self, from: &EditValues, field: &EditField) {
        let (s, v) = (from, self);
        match field {
            EditField::Title => v.title = s.title.clone(),
            EditField::Authors => v.authors = s.authors.clone(),
            EditField::Series => v.series = s.series.clone(),
            EditField::Number => v.number = s.number.clone(),
            EditField::Publisher => v.publisher = s.publisher.clone(),
            EditField::Published => v.published = s.published.clone(),
            EditField::Language => v.language = s.language.clone(),
            EditField::Pages => v.pages = s.pages.clone(),
            EditField::Voice => v.voice = s.voice.clone(),
            EditField::Genres => v.genres = s.genres.clone(),
            EditField::Tags => v.tags = s.tags.clone(),
            EditField::Section => v.section = s.section,
            EditField::Description => v.description = s.description.clone(),
            EditField::Cover | EditField::Spine => {}
            EditField::Identifier(scheme) => {
                match s.identifiers.iter().find(|(k, _)| k == scheme) {
                    Some((_, value)) => match v.identifiers.iter_mut().find(|(k, _)| k == scheme) {
                        Some(entry) => entry.1 = value.clone(),
                        None => v.identifiers.push((scheme.clone(), value.clone())),
                    },
                    None => v.identifiers.retain(|(k, _)| k != scheme),
                }
            }
        }
    }

    pub fn set_language(&mut self, language: Option<String>) {
        if language != self.language {
            self.voice = None;
        }
        self.language = language;
    }

    pub fn edit_over(&self, stored: &EditValues) -> Result<BookEdit, String> {
        let v = self;
        let changed = |field: EditField| self.differs(stored, &field);
        let text = |value: &str| {
            let value = value.trim();
            (!value.is_empty()).then(|| value.to_owned())
        };
        let mut edit = BookEdit::default();
        if changed(EditField::Title) {
            let title = text(&v.title).ok_or(ryn_text::text!("core-book-needs-title"))?;
            edit.title = Some(title);
        }
        if changed(EditField::Authors) {
            edit.authors = Some(v.authors.clone());
            edit.seen.authors = Some(stored.authors.clone());
        }
        if changed(EditField::Series) || changed(EditField::Number) {
            let series = |of: &EditValues| -> Result<Option<SeriesRef>, String> {
                let index = parse_series_index(&of.number)?.unwrap_or(1.0);
                Ok(clean_value(&of.series).map(|name| SeriesRef { name, index }))
            };
            let wanted = series(v)?;
            // A number without a name is no series, and it removes none: another computer can have
            // added one.
            if wanted.is_some() || clean_value(&stored.series).is_some() {
                edit.series = Some(wanted);
                edit.seen.series = series(stored).ok().flatten();
            }
        }
        if changed(EditField::Publisher) {
            edit.publisher = Some(text(&v.publisher));
        }
        if changed(EditField::Published) {
            edit.pubdate = Some(parse_pubdate(&v.published)?);
        }
        if changed(EditField::Language) {
            edit.language = Some(v.language.clone());
        }
        if changed(EditField::Pages) {
            edit.page_count = Some(parse_page_count(&v.pages)?);
        }
        if changed(EditField::Voice) {
            edit.voice = Some(v.voice.clone());
        }
        if changed(EditField::Genres) {
            edit.genres = Some(v.genres.clone());
            edit.seen.genres = Some(stored.genres.clone());
        }
        if changed(EditField::Tags) {
            edit.tags = Some(v.tags.clone());
            edit.seen.tags = Some(stored.tags.clone());
        }
        if changed(EditField::Section) {
            edit.section = Some(v.section);
        }
        if changed(EditField::Description) {
            edit.description = Some(text(&v.description).as_deref().map(stored_description));
        }
        for (scheme, _) in stored.identifiers.iter().chain(&v.identifiers) {
            if changed(EditField::Identifier(scheme.clone())) {
                edit.identifiers
                    .insert(scheme.clone(), text(v.identifier(scheme)));
            }
        }
        Ok(edit)
    }

    pub fn fill_from(
        &mut self,
        lookup: &MetadataLookup,
        description: Option<String>,
        estimate: bool,
    ) -> Fetched {
        let sources: Vec<(String, String)> = lookup
            .sources_used
            .iter()
            .map(|id| (id.clone(), identifier_label(id)))
            .collect();
        let fallback = sources
            .first()
            .map(|(_, name)| name.clone())
            .unwrap_or_default();
        let source = |key: &str| {
            lookup
                .field_sources
                .get(key)
                .cloned()
                .unwrap_or_else(|| fallback.clone())
        };
        let mut fields: Vec<(EditField, String)> = Vec::new();
        let v = self;
        if let Some(description) = description.filter(|d| d.trim() != v.description.trim()) {
            v.description = description;
            fields.push((EditField::Description, source("description")));
        }
        let mut genre_added = false;
        for genre in &lookup.genres {
            if !v.genres.iter().any(|g| g.eq_ignore_ascii_case(genre)) {
                v.genres.push(genre.clone());
                genre_added = true;
            }
        }
        if genre_added {
            fields.push((EditField::Genres, source("genres")));
        }
        if let Some(pages) = lookup.page_count
            && (v.pages.trim().is_empty() || estimate)
            && v.pages != pages.to_string()
        {
            v.pages = pages.to_string();
            fields.push((EditField::Pages, source("pages")));
        }
        for (scheme, value) in &lookup.identifiers {
            if !identifier_shows(scheme) || !v.identifier(scheme).is_empty() {
                continue;
            }
            match v.identifiers.iter_mut().find(|(s, _)| s == scheme) {
                Some(entry) => entry.1 = value.clone(),
                None => v.identifiers.push((scheme.clone(), value.clone())),
            }
            fields.push((
                EditField::Identifier(scheme.clone()),
                // Not UI text: the key of a field in `field_sources`.
                source(&format!("{scheme} identifier")),
            ));
        }
        if lookup.cover.is_some() {
            fields.push((EditField::Cover, source("cover")));
        }
        Fetched { sources, fields }
    }
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct Fetched {
    pub sources: Vec<(String, String)>,
    pub fields: Vec<(EditField, String)>,
}

impl Fetched {
    pub fn names(&self) -> Vec<String> {
        let mut names: Vec<String> = Vec::new();
        for (_, name) in &self.fields {
            if !names.contains(name) {
                names.push(name.clone());
            }
        }
        if names.is_empty() {
            names = self.sources.iter().map(|(_, name)| name.clone()).collect();
        }
        names
    }

    pub fn kept_sources(&self, keeps: impl Fn(&EditField) -> bool) -> Vec<String> {
        let kept: Vec<&str> = self
            .fields
            .iter()
            .filter(|(field, _)| keeps(field))
            .map(|(_, name)| name.as_str())
            .collect();
        if kept.is_empty() {
            return Vec::new();
        }
        let ids: Vec<String> = self
            .sources
            .iter()
            .filter(|(_, name)| kept.contains(&name.as_str()))
            .map(|(id, _)| id.clone())
            .collect();
        if ids.is_empty() {
            self.sources.iter().map(|(id, _)| id.clone()).collect()
        } else {
            ids
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AuthorChoice {
    Library { name: String, books: u32 },
    New(String),
}

impl AuthorChoice {
    pub fn name(&self) -> &str {
        match self {
            AuthorChoice::Library { name, .. } | AuthorChoice::New(name) => name,
        }
    }

    pub fn label(&self) -> String {
        match self {
            AuthorChoice::Library { name, .. } => name.clone(),
            AuthorChoice::New(name) => {
                ryn_text::text!("edit-form-new-author", name = name.as_str())
            }
        }
    }

    pub fn second_line(&self) -> Option<String> {
        match self {
            AuthorChoice::Library { books, .. } => {
                Some(ryn_text::text!("edit-form-author-books", books = *books))
            }
            AuthorChoice::New(_) => None,
        }
    }
}

pub fn author_matches(name: &str, typed: &str) -> bool {
    let words = |text: &str| -> Vec<String> {
        text.split(|c: char| c.is_whitespace() || c == ',' || c == '.')
            .filter(|w| !w.is_empty())
            .map(str::to_lowercase)
            .collect()
    };
    let typed = words(typed);
    let name = words(name);
    !typed.is_empty() && typed.iter().all(|t| name.iter().any(|n| n.starts_with(t)))
}

pub fn author_choices(
    library: &[FacetValue],
    chosen: &[String],
    typed: &str,
    limit: usize,
) -> Vec<AuthorChoice> {
    let typed = typed.trim();
    if typed.is_empty() {
        return Vec::new();
    }
    let mut matches: Vec<&FacetValue> = library
        .iter()
        .filter(|a| !chosen.contains(&a.value) && author_matches(&a.value, typed))
        .collect();
    let same = |name: &str| name.to_lowercase() == typed.to_lowercase();
    matches.sort_by(|a, b| {
        same(&b.value)
            .cmp(&same(&a.value))
            .then_with(|| b.count.cmp(&a.count))
            .then_with(|| a.value.cmp(&b.value))
    });
    let known = library.iter().any(|a| same(&a.value)) || chosen.iter().any(|a| same(a));
    let mut choices: Vec<AuthorChoice> = matches
        .into_iter()
        .take(limit)
        .map(|a| AuthorChoice::Library {
            name: a.value.clone(),
            books: a.count,
        })
        .collect();
    if !known {
        choices.push(AuthorChoice::New(typed.to_owned()));
    }
    choices
}

pub fn add_name(list: &mut Vec<String>, name: &str) -> bool {
    let name = name.trim();
    if name.is_empty() || list.iter().any(|n| n == name) {
        return false;
    }
    list.push(name.to_owned());
    true
}

#[cfg(test)]
#[path = "edit_form_tests.rs"]
mod tests;

#[cfg(test)]
#[path = "edit_form_description_characters_tests.rs"]
mod description_characters_tests;
