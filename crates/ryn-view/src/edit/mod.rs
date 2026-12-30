pub mod actions;
mod authors;
mod fields;
pub mod watched;
pub mod writes;

pub use authors::{AuthorField, AuthorPicked};
pub use fields::{EditTarget, VoiceChoice, VoiceMenu, language_choices};

use std::path::PathBuf;

use ryn_api::details::{description_text, pubdate_text, series_index_text};
use ryn_api::{
    ApiError, BookDetail, BookEdit, BookId, BookVoice, CoverImage, CoverSource, DeviceKind,
    EditReport, ErrorKind, Family, FetchQuery, Genre, LibraryId, MetadataLookup, SpeakLanguage,
    SpineInfo, SpineOrigin, SpinePreview, SpineSource, VoiceOption, VoiceSource,
};

use crate::asks::Asks;
use crate::state::{ViewState, language_name};
use ryn_text::text;

pub use ryn_api::edit_form::{
    AuthorChoice, EditField as Field, EditValues as Values, Fetched, IDENTIFIERS, add_name,
    author_matches, identifier_label,
};

pub const AUTHOR_CHOICES: usize = 6;

/// Characters of the private use area: no message and no name of a list has them.
const NAME_START: char = '\u{E000}';
const NAME_END: char = '\u{E001}';

pub const LANGUAGES: [&str; 23] = [
    "eng", "ara", "ben", "zho", "nld", "fra", "deu", "ell", "grc", "hin", "ita", "jpn", "kan",
    "kor", "lat", "mal", "pol", "por", "rus", "spa", "swe", "tam", "tel",
];

#[derive(Debug, Clone, PartialEq)]
pub struct EditForm {
    /// Save goes to this library, also if the window shows another one.
    pub library: LibraryId,
    pub book: BookId,
    pub heading: String,
    pub stored: Values,
    pub values: Values,
    pub cover_path: Option<PathBuf>,
    /// `Some(None)` removes the cover. `None` keeps the stored cover.
    pub cover: Option<Option<CoverImage>>,
    pub pages_estimated: bool,
    pub device: Option<String>,
    pub device_kind: DeviceKind,
    pub voice_auto: Option<String>,
    pub voice_source: Option<VoiceSource>,
    pub listen: Option<SpeakLanguage>,
    pub audiobook_voice: Option<String>,
    pub section_auto: Genre,
    pub fetched: Option<Fetched>,
    pub last_fetch: Option<LastFetch>,
    pub cover_from: Option<String>,
    pub cover_with_metadata: bool,
    pub spine_stored: Option<SpineInfo>,
    /// `Some(None)` removes the spine. `None` keeps the stored spine.
    pub spine: Option<Option<NewSpine>>,
    pub file_spine: bool,
    covers_asked: Asks,
    spines_asked: Asks,
    pub author_choice: usize,
    pub more_open: bool,
}

#[derive(Debug, Clone, PartialEq)]
pub struct LastFetch {
    pub before: Values,
    pub after: Values,
    pub cover_before: Option<Option<CoverImage>>,
    pub cover_from_before: Option<String>,
    pub cover_with_metadata_before: bool,
    pub cover_after: Option<Option<CoverImage>>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct NewSpine {
    pub source: SpineSource,
    pub preview: SpinePreview,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EditBook {
    pub library: LibraryId,
    pub book: BookId,
    pub cover_seq: u64,
    pub spine_seq: u64,
}

#[derive(Debug, Clone)]
pub struct VoiceRequest {
    pub library: LibraryId,
    pub book: BookId,
    pub language: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LanguageRequest {
    pub book: BookId,
    pub language: String,
}

#[derive(Debug, Clone)]
pub struct VoiceReply {
    pub voice: BookVoice,
    pub listen: Option<SpeakLanguage>,
    pub audiobook: Option<String>,
}

#[derive(Debug, Clone)]
pub struct CoverRequest {
    pub library: LibraryId,
    pub book: BookId,
    pub source: CoverSource,
    pub from: Option<String>,
}

#[derive(Debug, Clone)]
pub struct MetadataRequest {
    pub asked: EditBook,
    pub query: FetchQuery,
}

#[derive(Debug, Clone)]
pub struct SpineRequest {
    pub library: LibraryId,
    pub book: BookId,
    pub source: SpineSource,
}

#[derive(Debug, Clone)]
pub struct SaveRequest {
    pub library: LibraryId,
    pub book: BookId,
    pub changes: BookEdit,
    pub fields: Vec<Field>,
    pub default_number: Option<String>,
}

pub fn in_more(field: &Field) -> bool {
    matches!(
        field,
        Field::Publisher
            | Field::Published
            | Field::Language
            | Field::Pages
            | Field::Voice
            | Field::Section
            | Field::Spine
            | Field::Identifier(_)
    )
}

fn report_key(field: &Field) -> String {
    // Not UI text: the keys of `EditReport::changed_fields`. A series and its number have one key.
    let key = match field {
        Field::Title => "title",
        Field::Authors => "authors",
        Field::Series | Field::Number => "series",
        Field::Publisher => "publisher",
        Field::Published => "published",
        Field::Language => "language",
        Field::Pages => "pages",
        Field::Voice => "voice",
        Field::Genres => "genres",
        Field::Tags => "tags",
        Field::Section => "section",
        Field::Description => "description",
        Field::Cover => "cover",
        Field::Spine => "spine",
        Field::Identifier(scheme) => return format!("{} identifier", scheme.trim()),
    };
    key.to_owned()
}

fn field_name(field: &Field) -> (String, bool) {
    let name = |text: &str| (text.to_owned(), false);
    match field {
        Field::Title => name(text!("edit-field-title")),
        Field::Authors => (text!("edit-field-authors").to_owned(), true),
        Field::Series => name(text!("edit-field-series")),
        Field::Number => name(text!("edit-field-number")),
        Field::Publisher => name(text!("edit-field-publisher")),
        Field::Published => name(text!("edit-field-published")),
        Field::Language => name(text!("edit-field-language")),
        Field::Pages => name(text!("edit-field-pages")),
        Field::Voice => name(text!("edit-field-voice")),
        Field::Genres => (text!("edit-field-genres").to_owned(), true),
        Field::Tags => (text!("edit-field-tags").to_owned(), true),
        Field::Section => name(text!("edit-field-section")),
        Field::Description => name(text!("edit-field-description")),
        Field::Cover => name(text!("edit-field-cover")),
        Field::Spine => name(text!("edit-field-spine")),
        Field::Identifier(scheme) if scheme == "isbn" => name(text!("edit-field-isbn")),
        Field::Identifier(scheme) => (
            text!("edit-field-identifier", scheme = identifier_label(scheme)),
            false,
        ),
    }
}

pub fn identifier_spoken(scheme: &str) -> String {
    text!("edit-identifier-spoken", scheme = identifier_label(scheme))
}

pub fn name_added_spoken(field: &Field, name: &str) -> String {
    text!(
        "edit-name-added-spoken",
        name = name,
        field = field_name(field).0
    )
}

pub fn name_removed_spoken(field: &Field, name: &str) -> String {
    text!(
        "edit-name-removed-spoken",
        name = name,
        field = field_name(field).0
    )
}

/// `index` counts from 1.
pub fn name_place_spoken(field: &Field, index: usize, count: usize) -> String {
    let kind = match field {
        Field::Authors => "authors",
        Field::Genres => "genres",
        _ => "tags",
    };
    text!(
        "edit-name-place-spoken",
        kind = kind,
        index = index,
        count = count
    )
}

fn capitalized(text: &str) -> String {
    let mut chars = text.chars();
    match chars.next() {
        Some(first) => first.to_uppercase().chain(chars).collect(),
        None => String::new(),
    }
}

fn region_name(code: &str) -> Option<&'static str> {
    Some(match code {
        "AU" => text!("edit-region-au"),
        "GB" => text!("edit-region-gb"),
        "US" => text!("edit-region-us"),
        "CA" => text!("edit-region-ca"),
        "IN" => text!("edit-region-in"),
        "IE" => text!("edit-region-ie"),
        "NZ" => text!("edit-region-nz"),
        "ZA" => text!("edit-region-za"),
        "FR" => text!("edit-region-fr"),
        "BE" => text!("edit-region-be"),
        "CH" => text!("edit-region-ch"),
        "ES" => text!("edit-region-es"),
        "MX" => text!("edit-region-mx"),
        "BR" => text!("edit-region-br"),
        _ => return None,
    })
}

pub fn voice_name(tag: &str) -> String {
    let mut parts = tag.split(['-', '_']);
    let language = language_name(parts.next().unwrap_or_default()).to_owned();
    match parts.next().filter(|r| !r.is_empty()) {
        Some(region) => {
            let region = region.to_ascii_uppercase();
            let name = region_name(&region).map_or(region.clone(), str::to_owned);
            text!("edit-voice-name", language = language, region = name)
        }
        None => language,
    }
}

pub fn source_text(source: VoiceSource) -> &'static str {
    match source {
        VoiceSource::Setting => text!("edit-voice-from-setting"),
        VoiceSource::Spelling => text!("edit-voice-from-spelling"),
        VoiceSource::Isbn => text!("edit-voice-from-isbn"),
        VoiceSource::Publisher => text!("edit-voice-from-publisher"),
        VoiceSource::LanguageTag => text!("edit-voice-from-language-tag"),
    }
}

fn section_name(chosen: Option<Genre>, automatic: Genre) -> String {
    match chosen {
        Some(genre) => genre.label().to_owned(),
        None => text!("edit-section-automatic", section = automatic.label()),
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SectionItem {
    Automatic { label: String, chosen: bool },
    Rule,
    Family(&'static str),
    Genre { genre: Genre, chosen: bool },
}

impl EditForm {
    pub fn new(
        library: LibraryId,
        detail: &BookDetail,
        description: &str,
        device: Option<String>,
    ) -> EditForm {
        let row = &detail.row;
        let identifiers = ryn_api::edit_form::shown_identifiers(&detail.identifiers);
        let pages = match detail.page_count {
            Some(p) if detail.page_count_estimated => {
                crate::format::page_count_estimated(&p.to_string())
            }
            Some(p) => p.to_string(),
            None => String::new(),
        };
        let stored = Values {
            title: row.title.clone(),
            authors: ryn_api::details::named_authors(&row.authors).to_vec(),
            series: row
                .series
                .as_ref()
                .map(|s| s.name.clone())
                .unwrap_or_default(),
            number: row
                .series
                .as_ref()
                .map(|s| series_index_text(s.index))
                .unwrap_or_default(),
            publisher: detail.publisher.clone().unwrap_or_default(),
            published: detail
                .pubdate
                .as_deref()
                .map(pubdate_text)
                .unwrap_or_default(),
            language: row.languages.first().cloned(),
            pages,
            voice: detail.voice.chosen.clone(),
            genres: detail.genres.clone(),
            tags: detail.tags.clone(),
            section: detail.section.chosen,
            description: description.to_owned(),
            identifiers,
        };
        let mut heading = row.title.clone();
        if !stored.authors.is_empty() {
            heading.push_str(" · ");
            heading.push_str(&ryn_text::join_list(&stored.authors));
        }
        EditForm {
            library,
            book: row.id,
            heading,
            values: stored.clone(),
            stored,
            cover_path: crate::covers::picture(row).cloned(),
            cover: None,
            pages_estimated: detail.page_count_estimated,
            device,
            device_kind: DeviceKind::default(),
            voice_auto: detail.voice.automatic.clone(),
            voice_source: detail.voice.source,
            listen: None,
            audiobook_voice: None,
            section_auto: detail.section.automatic,
            fetched: None,
            last_fetch: None,
            cover_from: None,
            cover_with_metadata: false,
            spine_stored: detail.spine.clone(),
            spine: None,
            file_spine: detail.file_spine,
            covers_asked: Asks::default(),
            spines_asked: Asks::default(),
            author_choice: 0,
            more_open: false,
        }
    }

    pub fn toggle_more(&mut self) {
        self.more_open = !self.more_open;
    }

    pub fn show_more(&mut self) {
        self.more_open = true;
    }

    pub fn more_changes(&self) -> usize {
        self.fields()
            .iter()
            .filter(|f| in_more(f) && self.changed(f))
            .count()
    }

    pub fn more_label(&self) -> String {
        match self.hidden_changes() {
            0 => text!("edit-more-details").to_owned(),
            count => text!("edit-more-details-changes", count = count),
        }
    }

    pub fn more_spoken(&self) -> String {
        match self.hidden_changes() {
            0 => text!("edit-more-details").to_owned(),
            count => text!("edit-more-details-changes-spoken", count = count),
        }
    }

    fn hidden_changes(&self) -> usize {
        if self.more_open {
            0
        } else {
            self.more_changes()
        }
    }

    pub fn set_section(&mut self, genre: Option<Genre>) {
        self.values.section = genre;
    }

    pub fn automatic_section(&self) -> String {
        section_name(None, self.draft_section_auto())
    }

    pub fn section_text(&self) -> String {
        section_name(self.values.section, self.draft_section_auto())
    }

    fn draft_section_auto(&self) -> Genre {
        let (v, s) = (&self.values, &self.stored);
        if v.genres == s.genres && v.tags == s.tags {
            self.section_auto
        } else {
            ryn_library3d::automatic_genre(&v.genres, &v.tags)
        }
    }

    pub fn section_menu(&self) -> Vec<SectionItem> {
        let current = self.values.section;
        let mut items = vec![
            SectionItem::Automatic {
                label: self.automatic_section(),
                chosen: current.is_none(),
            },
            SectionItem::Rule,
        ];
        for family in Family::ALL {
            if family == Family::Other {
                items.push(SectionItem::Rule);
            } else {
                items.push(SectionItem::Family(family.label()));
            }
            items.extend(family.genres().map(|genre| SectionItem::Genre {
                genre,
                chosen: current == Some(genre),
            }));
        }
        items
    }

    pub fn set_voice_info(&mut self, voice: &BookVoice) {
        self.voice_auto = voice.automatic.clone();
        self.voice_source = voice.source;
    }

    pub fn set_listening(&mut self, listen: Option<SpeakLanguage>) {
        self.listen = listen;
    }

    pub fn set_voice(&mut self, voice: Option<String>) {
        self.values.voice = voice;
    }

    pub fn set_language(&mut self, language: Option<String>) -> LanguageRequest {
        let before = self.voice_language();
        self.values.set_language(language);
        self.language_voices_request(&before)
    }

    fn language_voices_request(&mut self, before: &str) -> LanguageRequest {
        if self.voice_language() != before {
            self.listen = None;
        }
        LanguageRequest {
            book: self.book,
            language: self.voice_language(),
        }
    }

    fn voice_language(&self) -> String {
        self.values
            .language
            .clone()
            .unwrap_or_else(|| ryn_api::voice::DEFAULT_LANGUAGE.to_owned())
    }

    pub fn apply_language_voices(
        &mut self,
        asked: &LanguageRequest,
        listen: Option<SpeakLanguage>,
    ) {
        if self.book == asked.book && self.voice_language() == asked.language {
            self.set_listening(listen);
        }
    }

    pub fn language_text(&self) -> (String, bool) {
        match &self.values.language {
            Some(code) => (language_name(code).to_owned(), true),
            None => (text!("edit-not-set").to_owned(), false),
        }
    }

    fn language_changed(&self) -> bool {
        self.values.language != self.stored.language
    }

    fn language_label(&self) -> String {
        self.values
            .language
            .as_deref()
            .map_or(language_name("en").to_owned(), |l| {
                language_name(l).to_owned()
            })
    }

    fn ready_voices(&self) -> Vec<VoiceOption> {
        self.listen
            .as_ref()
            .map(SpeakLanguage::ready_voices)
            .unwrap_or_default()
    }

    pub fn automatic_voice(&self) -> Option<VoiceOption> {
        let variety = if self.language_changed() {
            None
        } else {
            self.voice_auto.as_deref()
        };
        self.listen.as_ref()?.automatic_voice(variety)
    }

    fn chosen_name(&self, tag: &str) -> String {
        if !ryn_api::listen::is_voice_id(tag) {
            return text!("edit-system-voice").to_owned();
        }
        self.listen
            .iter()
            .flat_map(|l| &l.voices)
            .find(|v| v.id == tag)
            .map_or_else(|| tag.to_owned(), |v| v.name.clone())
    }

    pub fn voice_text(&self) -> String {
        match &self.values.voice {
            Some(tag) => self.chosen_name(tag),
            None => self
                .automatic_voice()
                .map_or_else(|| self.language_label(), |v| v.name),
        }
    }

    pub fn voice_field_note(&self) -> String {
        match &self.audiobook_voice {
            Some(voice) => crate::listen::model::audiobook_voice_note(voice),
            None => text!("edit-voice-note").to_owned(),
        }
    }

    pub fn voice_note(&self) -> Option<String> {
        if let Some(tag) = &self.values.voice {
            if self.changed(&Field::Voice) {
                return None;
            }
            if ryn_api::listen::is_voice_id(tag) {
                return Some(text!("edit-voice-chosen").to_owned());
            }
            return Some(text!("edit-voice-chosen-lookup").to_owned());
        }
        let source = || match (self.voice_source, self.language_changed()) {
            (Some(source), false) => {
                text!("edit-voice-automatic-from", source = source_text(source))
            }
            _ => text!("edit-automatic").to_owned(),
        };
        let Some(listen) = &self.listen else {
            return Some(source());
        };
        if listen.chosen && listen.voice.is_some() {
            return Some(text!("edit-voice-from-settings").to_owned());
        }
        if self.automatic_voice().is_none() {
            return Some(text!(
                "edit-voice-automatic-none",
                language = self.language_label()
            ));
        }
        Some(source())
    }

    pub fn fields(&self) -> Vec<Field> {
        let mut fields = vec![
            Field::Title,
            Field::Authors,
            Field::Series,
            Field::Number,
            Field::Publisher,
            Field::Published,
            Field::Language,
            Field::Pages,
            Field::Voice,
            Field::Genres,
            Field::Tags,
            Field::Section,
            Field::Description,
            Field::Cover,
            Field::Spine,
        ];
        for (scheme, _) in self
            .stored
            .identifiers
            .iter()
            .chain(&self.values.identifiers)
        {
            let field = Field::Identifier(scheme.clone());
            if !fields.contains(&field) {
                fields.push(field);
            }
        }
        fields
    }

    pub fn changed(&self, field: &Field) -> bool {
        match field {
            Field::Cover => self.cover.is_some(),
            Field::Spine => self.spine.is_some(),
            field => self.values.differs(&self.stored, field),
        }
    }

    pub fn changes(&self) -> usize {
        self.fields().iter().filter(|f| self.changed(f)).count()
    }

    /// A number without a series is a change of the sheet, and the library does not take it.
    fn saved_fields(&self) -> Vec<Field> {
        let mut fields = self.fields();
        let stays_out = self.values.series.trim().is_empty();
        fields.retain(|field| self.changed(field) && !(stays_out && *field == Field::Number));
        fields
    }

    pub fn was(&self, field: &Field) -> Option<String> {
        if !self.changed(field) {
            return None;
        }
        let s = &self.stored;
        let text = match field {
            Field::Title => s.title.clone(),
            Field::Authors => ryn_text::join_list(&s.authors),
            Field::Series => s.series.clone(),
            Field::Number => s.number.clone(),
            Field::Publisher => s.publisher.clone(),
            Field::Published => s.published.clone(),
            Field::Language => s
                .language
                .as_deref()
                .map(|l| language_name(l).to_owned())
                .unwrap_or_default(),
            Field::Pages if self.pages_estimated && !s.pages.is_empty() => {
                text!("edit-pages-from-word-count", pages = s.pages.as_str())
            }
            Field::Pages => s.pages.clone(),
            Field::Voice => s
                .voice
                .as_deref()
                .map_or(text!("edit-automatic").to_owned(), |tag| {
                    self.chosen_name(tag)
                }),
            Field::Genres => ryn_text::join_list(&s.genres),
            Field::Tags => ryn_text::join_list(&s.tags),
            Field::Section => section_name(s.section, self.section_auto),
            Field::Description => s
                .description
                .split(['\n', '\r'])
                .map(str::trim)
                .filter(|line| !line.is_empty())
                .collect::<Vec<_>>()
                .join(" "),
            Field::Cover | Field::Spine => String::new(),
            Field::Identifier(scheme) => s.identifier(scheme).to_owned(),
        };
        Some(if text.trim().is_empty() {
            text!("edit-not-set").to_owned()
        } else {
            text
        })
    }

    pub fn note(&self, field: &Field) -> Option<&'static str> {
        (*field == Field::Pages && self.pages_estimated && !self.changed(field))
            .then_some(text!("edit-note-word-count"))
    }

    /// The number has its note also while it is filled: a screen reader says a name again if it
    /// changes as the reader types.
    pub fn spoken_note(&self, field: &Field) -> Option<&'static str> {
        if *field == Field::Number {
            return Some(text!("edit-note-number-default"));
        }
        self.note(field)
    }

    pub fn undo(&mut self, field: &Field) -> Option<LanguageRequest> {
        match field {
            Field::Cover => {
                self.covers_asked.end_all();
                self.cover = None;
                self.cover_from = None;
                self.cover_with_metadata = false;
            }
            Field::Spine => {
                self.spines_asked.end_all();
                self.spine = None;
            }
            Field::Language => {
                let before = self.voice_language();
                self.values.take_field(&self.stored, &Field::Language);
                self.values.take_field(&self.stored, &Field::Voice);
                return Some(self.language_voices_request(&before));
            }
            field => self.values.take_field(&self.stored, field),
        }
        None
    }

    fn outdated_device(&self) -> Option<&str> {
        self.device.as_deref().filter(|_| {
            self.fields()
                .iter()
                .any(|f| f.goes_to(self.device_kind) && self.changed(f))
        })
    }

    pub fn summary(&self) -> String {
        let changes = self.changes();
        match self.outdated_device() {
            Some(kind) => text!("edit-summary-device", count = changes, kind = kind),
            None => text!("edit-summary", count = changes),
        }
    }

    pub fn save_label(&self) -> String {
        text!("edit-save", count = self.changes())
    }

    pub fn summary_parts(&self) -> (String, Option<String>) {
        let count = text!("edit-changes", count = self.changes());
        let note = self
            .outdated_device()
            .map(|kind| text!("edit-device-keeps", kind = kind));
        (count, note)
    }

    pub fn discard_title(&self) -> String {
        text!("edit-discard-title", count = self.changes())
    }

    pub fn discard_text(&self) -> String {
        let changed: Vec<(String, bool)> = self
            .fields()
            .iter()
            .filter(|f| self.changed(f))
            .map(field_name)
            .collect();
        let names: Vec<String> = changed.iter().map(|(n, _)| n.clone()).collect();
        let subject = match names.len() {
            0 => return String::new(),
            1..=3 => crate::book::join_and(&names),
            n => text!(
                "edit-fields-others",
                first = names[0].as_str(),
                second = names[1].as_str(),
                others = n - 2
            ),
        };
        let number = if changed.len() == 1 && !changed[0].1 {
            "one"
        } else {
            "other"
        };
        capitalized(&text!(
            "edit-discard-text",
            fields = subject,
            number = number
        ))
    }

    /// A line breaks only between two words. A name stays whole, and the word after it stays with
    /// it, so "and" never starts a line.
    /// The flag of a run is true for a name.
    pub fn added_words(&self, field: &Field) -> Option<Vec<Vec<(String, bool)>>> {
        let marked: Vec<String> = self
            .added(field)?
            .iter()
            .map(|name| format!("{NAME_START}{name}{NAME_END}"))
            .collect();
        let line = text!("edit-added", names = crate::book::join_and(&marked));
        let mut words: Vec<Vec<(String, bool)>> = Vec::new();
        let mut word: Vec<(String, bool)> = Vec::new();
        let mut in_name = false;
        for ch in line.chars() {
            match ch {
                NAME_START => in_name = true,
                NAME_END => in_name = false,
                ' ' if !in_name => {
                    if !word.is_empty() {
                        words.push(std::mem::take(&mut word));
                    }
                }
                ch if word.is_empty()
                    && !in_name
                    && words.last().and_then(|w| w.last()).is_some_and(|run| run.1) =>
                {
                    word = words.pop().unwrap_or_default();
                    word.push((format!(" {ch}"), false));
                }
                ch => match word.last_mut() {
                    Some((run, bold)) if *bold == in_name => run.push(ch),
                    _ => word.push((ch.to_string(), in_name)),
                },
            }
        }
        if !word.is_empty() {
            words.push(word);
        }
        Some(words)
    }

    pub fn added(&self, field: &Field) -> Option<Vec<String>> {
        let (stored, values) = match field {
            Field::Authors => (&self.stored.authors, &self.values.authors),
            Field::Genres => (&self.stored.genres, &self.values.genres),
            Field::Tags => (&self.stored.tags, &self.values.tags),
            _ => return None,
        };
        let kept = stored.iter().all(|name| values.contains(name));
        (self.changed(field) && kept && values.len() > stored.len()).then(|| {
            values
                .iter()
                .filter(|name| !stored.contains(name))
                .cloned()
                .collect()
        })
    }

    pub fn set_cover(&mut self, cover: Option<CoverImage>, from: Option<String>) {
        self.covers_asked.end_all();
        self.cover_from = cover.as_ref().and(from);
        self.cover = Some(cover);
    }

    pub fn cover_line(&self) -> Option<String> {
        match &self.cover {
            None => None,
            Some(None) => Some(text!("edit-no-cover").to_owned()),
            Some(Some(_)) => {
                let from = self
                    .cover_from
                    .as_deref()
                    .or_else(|| self.source(&Field::Cover));
                Some(match from {
                    Some(name) => {
                        text!("edit-new-cover-from", source = name.replace(' ', "\u{a0}"))
                    }
                    None => text!("edit-new-cover").to_owned(),
                })
            }
        }
    }

    pub fn cover_sizes(&self) -> Option<(String, String, Option<&'static str>)> {
        self.cover_from.as_ref()?;
        if self.cover_with_metadata {
            return None;
        }
        let Some(Some(image)) = &self.cover else {
            return None;
        };
        if !matches!(image.origin, ryn_api::CoverOrigin::Fetched(_)) {
            return None;
        }
        let found = ryn_api::CoverSize {
            width: image.width,
            height: image.height,
        };
        let (size, now) = crate::covers::sizes(found, image.replaces);
        Some((
            size,
            now,
            crate::covers::smaller_warning(found, image.replaces),
        ))
    }

    pub fn set_spine(&mut self, spine: Option<NewSpine>) {
        self.spines_asked.end_all();
        self.spine = match (spine, &self.spine_stored) {
            (None, None) => None,
            (spine, _) => Some(spine),
        };
    }

    pub fn has_spine(&self) -> bool {
        match &self.spine {
            Some(spine) => spine.is_some(),
            None => self.spine_stored.is_some(),
        }
    }

    pub fn spine_origin(&self) -> &'static str {
        let origin = match &self.spine {
            Some(spine) => spine.as_ref().map(|s| s.preview.origin),
            None => self.spine_stored.as_ref().map(|s| s.origin),
        };
        match origin {
            Some(SpineOrigin::Chosen) => text!("edit-spine-chosen"),
            Some(SpineOrigin::BookFile) => text!("edit-spine-book-file"),
            None if self.has_cover() => text!("edit-spine-from-cover"),
            None => text!("edit-no-spine"),
        }
    }

    fn has_cover(&self) -> bool {
        match &self.cover {
            Some(cover) => cover.is_some(),
            None => self.cover_path.is_some(),
        }
    }

    pub fn spine_size(&self) -> Option<(u32, u32)> {
        match &self.spine {
            Some(spine) => spine.as_ref().map(|s| (s.preview.width, s.preview.height)),
            None => self.spine_stored.as_ref().map(|s| (s.width, s.height)),
        }
    }

    pub fn spine_line(&self) -> Option<String> {
        match &self.spine {
            None => None,
            Some(None) => Some(text!("edit-no-spine").to_owned()),
            Some(Some(_)) => Some(text!("edit-new-spine").to_owned()),
        }
    }

    pub fn source(&self, field: &Field) -> Option<&str> {
        let fetched = self.fetched.as_ref()?;
        fetched
            .fields
            .iter()
            .find(|(f, _)| f == field)
            .filter(|_| self.keeps_fetched(field))
            .map(|(_, name)| name.as_str())
    }

    fn keeps_fetched(&self, field: &Field) -> bool {
        let Some(last) = &self.last_fetch else {
            return false;
        };
        self.changed(field)
            && match field {
                Field::Cover => self.cover == last.cover_after,
                Field::Genres => self.values.genres.iter().any(|genre| {
                    last.after.genres.contains(genre) && !last.before.genres.contains(genre)
                }),
                field => !self.values.differs(&last.after, field),
            }
    }

    pub fn fetch_notice(&self) -> Option<(String, String)> {
        let fetched = self.fetched.as_ref()?;
        let names = crate::book::join_and(&fetched.names());
        Some(match fetched.fields.len() {
            0 => (
                text!("edit-fetch-nothing-new", sources = names),
                text!("edit-fetch-nothing-new-line").to_owned(),
            ),
            n => (
                text!("edit-fetched", sources = names, count = n),
                text!("edit-fetched-line").to_owned(),
            ),
        })
    }

    pub fn fetch_spoken(&self) -> Option<String> {
        let (title, line) = self.fetch_notice()?;
        Some(text!("edit-fetched-spoken", title = title, line = line))
    }

    /// Orca always speaks the name of a dialog, but its description only while the dialog holds no
    /// loose text.
    pub fn dialog_spoken(&self) -> String {
        let title = self.stored.title.as_str();
        if self.stored.authors.is_empty() {
            return text!("edit-dialog-spoken-no-author", title = title);
        }
        text!(
            "edit-dialog-spoken",
            title = title,
            authors = ryn_text::join_list(&self.stored.authors)
        )
    }

    pub fn undo_spoken(&self, field: &Field) -> String {
        text!("edit-undo-spoken", field = field_name(field).0)
    }

    pub fn undo_description(&self, field: &Field) -> Option<String> {
        match field {
            Field::Cover => self.cover_line(),
            Field::Spine => self.spine_line(),
            field => match self.added(field) {
                Some(names) => Some(text!(
                    "edit-added-spoken",
                    names = crate::book::join_and(&names)
                )),
                None => self
                    .was(field)
                    .map(|old| text!("edit-was-spoken", old = old)),
            },
        }
    }

    pub fn edit(&self) -> Result<BookEdit, String> {
        let mut edit = self.values.edit_over(&self.stored)?;
        edit.cover = self.cover.clone();
        edit.spine = self
            .spine
            .as_ref()
            .map(|spine| spine.as_ref().map(|s| s.source.clone()));
        if !edit.is_empty() {
            edit.fetched_from = self.fetched.as_ref().map_or_else(Vec::new, |fetched| {
                fetched.kept_sources(|field| self.keeps_fetched(field))
            });
        }
        Ok(edit)
    }

    /// A typed description stays: Undo gives the stored one, so the typed text would be lost.
    pub fn apply_lookup(&mut self, lookup: &MetadataLookup, description: Option<String>) -> usize {
        self.put_back_last_fetch();
        let before = self.values.clone();
        let cover_before = self.cover.clone();
        let cover_from_before = self.cover_from.clone();
        let cover_with_metadata_before = self.cover_with_metadata;
        let estimate = self.pages_estimated && self.values.pages == self.stored.pages;
        let description = description.filter(|_| !self.has_typed_description());
        let mut fetched = self.values.fill_from(lookup, description, estimate);
        if self.has_chosen_cover() {
            fetched.fields.retain(|(field, _)| *field != Field::Cover);
        } else if let Some(cover) = &lookup.cover {
            self.cover = Some(Some(cover.clone()));
            self.cover_with_metadata = true;
            self.cover_from = fetched
                .fields
                .iter()
                .find(|(field, _)| *field == Field::Cover)
                .map(|(_, name)| name.clone());
        }
        let filled = fetched.fields.len();
        if fetched
            .fields
            .iter()
            .any(|(field, _)| in_more(field) && self.values.differs(&self.stored, field))
        {
            self.more_open = true;
        }
        self.fetched = Some(fetched);
        self.last_fetch = Some(LastFetch {
            before,
            after: self.values.clone(),
            cover_before,
            cover_from_before,
            cover_with_metadata_before,
            cover_after: self.cover.clone(),
        });
        filled
    }

    fn put_back_last_fetch(&mut self) {
        let Some(last) = self.last_fetch.take() else {
            return;
        };
        let filled: Vec<Field> = self
            .fetched
            .as_ref()
            .map(|f| f.fields.iter().map(|(field, _)| field.clone()).collect())
            .unwrap_or_default();
        for field in &filled {
            match field {
                Field::Cover => {
                    if self.cover == last.cover_after {
                        self.cover = last.cover_before.clone();
                        self.cover_from = last.cover_from_before.clone();
                        self.cover_with_metadata = last.cover_with_metadata_before;
                    }
                }
                Field::Spine => {}
                field => {
                    if !self.values.differs(&last.after, field) {
                        self.values.take_field(&last.before, field);
                    }
                }
            }
        }
    }

    /// Call it after [`EditForm::put_back_last_fetch`]: the text then comes from the user, not from
    /// a fetch.
    fn has_typed_description(&self) -> bool {
        !self.values.description.trim().is_empty()
            && self.values.differs(&self.stored, &Field::Description)
    }

    fn has_chosen_cover(&self) -> bool {
        matches!(&self.cover, Some(Some(cover)) if cover.origin.is_chosen())
    }

    pub fn add_identifier(&mut self, scheme: &str) {
        if !self.values.identifiers.iter().any(|(s, _)| s == scheme) {
            self.values
                .identifiers
                .push((scheme.to_owned(), String::new()));
        }
    }

    pub fn missing_identifiers(&self) -> Vec<&'static str> {
        IDENTIFIERS
            .iter()
            .map(|(s, _)| *s)
            .filter(|s| !self.values.identifiers.iter().any(|(k, _)| k == s))
            .collect()
    }

    pub fn voice_request(&self, library: LibraryId) -> VoiceRequest {
        VoiceRequest {
            library,
            book: self.book,
            language: self.voice_language(),
        }
    }

    pub fn apply_voice(&mut self, reply: VoiceReply, asked: &VoiceRequest) {
        if !self.edits(&asked.library, asked.book) {
            return;
        }
        self.set_voice_info(&reply.voice);
        self.audiobook_voice = reply.audiobook;
        let language = LanguageRequest {
            book: asked.book,
            language: asked.language.clone(),
        };
        self.apply_language_voices(&language, reply.listen);
    }

    pub fn cover_request(&mut self, library: LibraryId, source: CoverSource) -> CoverRequest {
        self.covers_asked.ask();
        let (source, from) = match source {
            CoverSource::FetchFrom { source, .. } => {
                let from = Some(identifier_label(&source));
                let query = Some(self.fetch_query());
                (CoverSource::FetchFrom { source, query }, from)
            }
            CoverSource::Fetch { .. } => {
                let query = Some(self.fetch_query());
                (CoverSource::Fetch { query }, None)
            }
            other => (other, None),
        };
        CoverRequest {
            library,
            book: self.book,
            source,
            from,
        }
    }

    pub fn fetch_query(&self) -> FetchQuery {
        FetchQuery {
            title: self.values.title.trim().to_owned(),
            authors: self.values.authors.clone(),
        }
    }

    pub fn metadata_request(&self, library: LibraryId) -> MetadataRequest {
        MetadataRequest {
            asked: EditBook {
                library,
                ..self.edit_book()
            },
            query: self.fetch_query(),
        }
    }

    /// For a new cover or a new spine, call it after [`EditForm::cover_request`] or
    /// [`EditForm::spine_request`].
    pub fn edit_book(&self) -> EditBook {
        EditBook {
            library: self.library.clone(),
            book: self.book,
            cover_seq: self.covers_asked.last(),
            spine_seq: self.spines_asked.last(),
        }
    }

    fn edits(&self, library: &LibraryId, book: BookId) -> bool {
        self.book == book && self.library == *library
    }

    pub fn apply_cover(
        &mut self,
        image: CoverImage,
        from: Option<String>,
        asked: &EditBook,
    ) -> bool {
        if !self.edits(&asked.library, asked.book) || !self.covers_asked.is_latest(asked.cover_seq)
        {
            return false;
        }
        self.cover_with_metadata = false;
        self.set_cover(Some(image), from);
        true
    }

    pub fn spine_request(&mut self, library: LibraryId, source: SpineSource) -> SpineRequest {
        self.spines_asked.ask();
        SpineRequest {
            library,
            book: self.book,
            source,
        }
    }

    pub fn apply_spine(
        &mut self,
        source: SpineSource,
        preview: SpinePreview,
        asked: &EditBook,
    ) -> bool {
        if !self.edits(&asked.library, asked.book) || !self.spines_asked.is_latest(asked.spine_seq)
        {
            return false;
        }
        self.set_spine(Some(NewSpine { source, preview }));
        true
    }

    pub fn apply_metadata(&mut self, lookup: &MetadataLookup, asked: &EditBook) -> bool {
        if !self.edits(&asked.library, asked.book) {
            return false;
        }
        let description = lookup.description.as_deref().map(description_text);
        if !self.covers_asked.is_latest(asked.cover_seq) {
            let lookup = MetadataLookup {
                cover: None,
                ..lookup.clone()
            };
            self.apply_lookup(&lookup, description);
            return true;
        }
        // The sequence of the covers stays: a cover that the user asked for before this reply still
        // replaces this one.
        self.apply_lookup(lookup, description);
        true
    }

    pub fn apply_metadata_error(&mut self, error: &ApiError, asked: &EditBook) -> bool {
        if error.kind != ErrorKind::NotFound || !self.edits(&asked.library, asked.book) {
            return false;
        }
        self.put_back_last_fetch();
        self.fetched = None;
        true
    }

    pub fn save_request(&self) -> Result<SaveRequest, String> {
        let changes = self.edit()?;
        let default_number = changes
            .series
            .as_ref()
            .and_then(Option::as_ref)
            .filter(|_| self.values.number.trim().is_empty())
            .map(|series| series_index_text(series.index));
        Ok(SaveRequest {
            library: self.library.clone(),
            book: self.book,
            changes,
            fields: self.saved_fields(),
            default_number,
        })
    }

    pub fn save(&self) -> Result<EditSave, String> {
        let request = self.save_request()?;
        Ok(if self.changes() == 0 {
            EditSave::Close
        } else {
            EditSave::Save(Box::new(request))
        })
    }
}

#[derive(Debug, Clone)]
pub enum EditSave {
    Close,
    Save(Box<SaveRequest>),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct EditSaved {
    pub refresh: bool,
    pub load_health: bool,
}

impl ViewState {
    pub fn apply_saved_edit(
        &mut self,
        report: &EditReport,
        fields: &[Field],
        default_number: Option<&str>,
    ) -> EditSaved {
        let is_saved = |field: &&Field| {
            let key = report_key(field);
            let mut changed = report.changed_fields.iter();
            changed.any(|changed| changed.eq_ignore_ascii_case(&key))
        };
        let count = fields.iter().filter(is_saved).count();
        let saved = text!("edit-saved", count = count);
        let message = match default_number.filter(|_| count > 0) {
            Some(number) => text!(
                "edit-saved-with-number",
                saved = saved.as_str(),
                number = number
            ),
            None => saved,
        };
        self.notices.info(message);
        EditSaved {
            refresh: true,
            load_health: self.edit_closed_reloads_health(),
        }
    }

    pub fn edit_form(&self, detail: &BookDetail) -> Option<EditForm> {
        if !self.is_admin() {
            return None;
        }
        let library = self.library.current.clone()?;
        let device = (self.sync.on_device(detail.row.id) && detail.comic_file().is_none())
            .then(|| crate::state::device_label(self.sync.device()));
        let description = detail
            .description
            .as_deref()
            .map(description_text)
            .unwrap_or_default();
        let mut form = EditForm::new(library, detail, &description, device);
        form.device_kind = self.sync.device().map(|d| d.kind).unwrap_or_default();
        Some(form)
    }
}

#[cfg(test)]
#[path = "mod_chosen_cover_tests.rs"]
mod chosen_cover_tests;
#[cfg(test)]
#[path = "mod_device_note_tests.rs"]
mod device_note_tests;
#[cfg(test)]
#[path = "mod_empty_title_tests.rs"]
mod empty_title_tests;
#[cfg(test)]
#[path = "mod_more_tests.rs"]
mod more_tests;
#[cfg(test)]
#[path = "mod_tests.rs"]
mod tests;
#[cfg(test)]
#[path = "mod_typed_description_tests.rs"]
mod typed_description_tests;
