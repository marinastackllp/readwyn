pub mod actions;
mod authors;
mod fields;

pub use authors::AuthorPicked;
pub use fields::{EditTarget, VoiceChoice, VoiceMenu, language_choices};

use std::path::PathBuf;

use ryn_api::details::{description_text, pubdate_text, series_index_text};
use ryn_api::{
    BookDetail, BookEdit, BookId, BookVoice, CoverImage, CoverSource, DeviceKind, EditReport,
    Family, FetchQuery, Genre, LibraryId, MetadataLookup, SpeakLanguage, SpineInfo, SpineOrigin,
    SpinePreview, SpineSource, VoiceOption, VoiceSource,
};

use crate::asks::Asks;
use crate::state::{ViewState, language_name};
use ryn_text::text;

pub use ryn_api::edit_form::{
    AuthorChoice, EditField as Field, EditValues as Values, Fetched, IDENTIFIERS, add_name,
    author_matches, identifier_label,
};

pub const AUTHOR_CHOICES: usize = 6;

/// The marks of the start and the end of a name in the line of the added names
/// ([`EditForm::added_words`]): characters of the private use area, which no message and
/// no name of a list has.
const NAME_START: char = '\u{E000}';
const NAME_END: char = '\u{E001}';

/// The languages that the Language menu offers, as ISO 639-2 codes.
pub const LANGUAGES: [&str; 23] = [
    "eng", "ara", "ben", "zho", "nld", "fra", "deu", "ell", "grc", "hin", "ita", "jpn", "kan",
    "kor", "lat", "mal", "pol", "por", "rus", "spa", "swe", "tam", "tel",
];

#[derive(Debug, Clone, PartialEq)]
pub struct EditForm {
    /// The library of the book. Save goes there, also if the window shows another
    /// library: book IDs belong to one library.
    pub library: LibraryId,
    pub book: BookId,
    /// The book as it is stored: "Middlemarch (Penguin Classics) · George Eliot".
    pub heading: String,
    pub stored: Values,
    pub values: Values,
    pub cover_path: Option<PathBuf>,
    /// A new cover, or `Some(None)` to remove the cover. `None` keeps the stored cover.
    pub cover: Option<Option<CoverImage>>,
    pub pages_estimated: bool,
    /// The connected e-reader that holds the book, by its label. `None` also for a comic: a
    /// send gives an e-reader no details of it.
    pub device: Option<String>,
    pub device_kind: DeviceKind,
    pub voice_auto: Option<String>,
    pub voice_source: Option<VoiceSource>,
    /// The voices of the book's language that read books aloud, once the backend
    /// answered.
    pub listen: Option<SpeakLanguage>,
    /// The name of the voice of the audiobook of the book on this computer ("Heart"), once
    /// the backend answered: the line under the Voice field names it.
    pub audiobook_voice: Option<String>,
    pub section_auto: Genre,
    pub fetched: Option<Fetched>,
    /// The sheet around the last "Fetch details": a new fetch first puts back what it
    /// filled ([`EditForm::apply_lookup`]).
    pub last_fetch: Option<LastFetch>,
    pub cover_from: Option<String>,
    /// The new cover came with "Fetch details": the sheet shows no sizes under it
    /// (`EditDetailsFetched.dc.html`). Only "Fetch a cover" shows them.
    pub cover_with_metadata: bool,
    /// The stored spine image of the 3D library: a chosen spine, else the spine of the
    /// book file. `None`: the spine comes from the cover.
    pub spine_stored: Option<SpineInfo>,
    /// A new spine image, or `Some(None)` to remove the spine. `None` keeps the stored
    /// spine.
    pub spine: Option<Option<NewSpine>>,
    /// The book file has a spine image: "Change spine" offers "Use the spine in the book
    /// file".
    pub file_spine: bool,
    /// The choices of a cover in the sheet: a reply for an older one changes nothing.
    covers_asked: Asks,
    /// The choices of a spine in the sheet.
    spines_asked: Asks,
    /// The item of the author menu that Up and Down chose.
    pub author_choice: usize,
    /// The section "More details" is open: the sheet shows the fields of [`in_more`]. It is
    /// closed when the sheet opens (`EditDetails.dc.html`, `EditDetailsMore.dc.html`).
    pub more_open: bool,
}

/// The values and the cover of the sheet just before and just after the last "Fetch
/// details". A value that the user did not change since the fetch still equals its value
/// in `after`.
#[derive(Debug, Clone, PartialEq)]
pub struct LastFetch {
    pub before: Values,
    pub after: Values,
    pub cover_before: Option<Option<CoverImage>>,
    pub cover_with_metadata_before: bool,
    pub cover_after: Option<Option<CoverImage>>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct NewSpine {
    pub source: SpineSource,
    pub preview: SpinePreview,
}

/// The book that a request of the sheet asked for: its library and its ID. A reply for
/// another book, or for the book with the same ID in another library (book IDs belong to
/// one library), changes nothing. A new cover or a new spine that the user chose after the
/// request stays.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EditBook {
    pub library: LibraryId,
    pub book: BookId,
    pub cover_seq: u64,
    pub spine_seq: u64,
}

/// What [`actions::load_voice`] needs.
#[derive(Debug, Clone)]
pub struct VoiceRequest {
    pub library: LibraryId,
    pub book: BookId,
    pub language: String,
}

/// What [`actions::set_language`] needs: the voices of `language` for the sheet of `book`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LanguageRequest {
    pub book: BookId,
    /// The code of the language, or [`ryn_api::voice::DEFAULT_LANGUAGE`] for "Not set".
    pub language: String,
}

/// What [`actions::load_voice`] returns.
#[derive(Debug, Clone)]
pub struct VoiceReply {
    pub voice: BookVoice,
    /// The voices of the language that read books aloud. `None` if the backend has none
    /// (another Mac).
    pub listen: Option<SpeakLanguage>,
    /// The name of the voice of the audiobook of the book on this computer, if it has one.
    pub audiobook: Option<String>,
}

/// What [`actions::load_cover`] needs.
#[derive(Debug, Clone)]
pub struct CoverRequest {
    pub library: LibraryId,
    pub book: BookId,
    pub source: CoverSource,
    /// The name of the source of a fetched cover, for [`EditForm::apply_cover`].
    pub from: Option<String>,
}

/// What [`actions::lookup_metadata`] needs: "Fetch details" searches with the title and
/// the authors that the sheet shows.
#[derive(Debug, Clone)]
pub struct MetadataRequest {
    /// The book that the request asked for: its reply fills only the sheet of that book.
    pub asked: EditBook,
    pub query: FetchQuery,
}

/// What [`actions::load_spine`] needs.
#[derive(Debug, Clone)]
pub struct SpineRequest {
    pub library: LibraryId,
    pub book: BookId,
    pub source: SpineSource,
}

/// What [`actions::save_edit_now`] needs.
#[derive(Debug, Clone)]
pub struct SaveRequest {
    pub library: LibraryId,
    pub book: BookId,
    pub changes: BookEdit,
    /// The changes that the form counts ([`EditForm::changes`]): the message after the save
    /// says the count that "Save" said. The core counts some fields of the form as one (a
    /// series and its number).
    pub count: usize,
    /// The number in the series that the save gives a series whose number field is empty:
    /// "1". The message after the save says it ([`ViewState::apply_saved_edit`]): otherwise
    /// the save says only "Saved 1 change", and the reader learns the number only from the
    /// sheet the next time. `None` if the user typed the number or the save keeps the
    /// series.
    pub default_number: Option<String>,
}

/// True if the sheet shows `field` only in the section "More details": the publisher, the
/// date, the language, the pages, the voice, the section in the 3D library, the spine, and
/// the identifiers. The other fields always show (`EditDetails.dc.html`).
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

/// The name of the field of the identifier `scheme` for a screen reader: "Identifier,
/// ISBN", "Identifier, uri". A scheme that the app does not know is not named only by its
/// raw name ("uri entry"): the name says that the field holds an identifier.
pub fn identifier_spoken(scheme: &str) -> String {
    text!("edit-identifier-spoken", scheme = identifier_label(scheme))
}

/// What a screen reader hears when a name goes into the list of `field`: "Added Mira Sato
/// to the authors". The chip of the name shows without a word.
pub fn name_added_spoken(field: &Field, name: &str) -> String {
    text!(
        "edit-name-added-spoken",
        name = name,
        field = field_name(field).0
    )
}

/// What a screen reader hears when a name leaves the list of `field`: "Removed Unknown from
/// the authors".
pub fn name_removed_spoken(field: &Field, name: &str) -> String {
    text!(
        "edit-name-removed-spoken",
        name = name,
        field = field_name(field).0
    )
}

/// Where a name is in the list of `field`, for a screen reader, after the name of its
/// button: "Author 1 of 2". The button alone ("Remove Unknown") did not say which list it
/// is in or how many names the list holds. `index` counts from 1.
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

/// The name of a region of a voice: "Australia". `None` for a region without a name here:
/// the voice shows its code.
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
    Automatic {
        label: String,
        chosen: bool,
    },
    /// A hairline (`.msep`).
    Rule,
    /// The name of a family (`.mh`).
    Family(&'static str),
    Genre {
        genre: Genre,
        chosen: bool,
    },
}

impl EditForm {
    /// The form for `detail`, a book of `library`. `description` is the stored description
    /// as plain text.
    pub fn new(
        library: LibraryId,
        detail: &BookDetail,
        description: &str,
        device: Option<String>,
    ) -> EditForm {
        let row = &detail.row;
        let identifiers = ryn_api::edit_form::shown_identifiers(&detail.identifiers);
        let pages = match detail.page_count {
            // The form of the language ("約880"), which `parse_page_count` reads back.
            Some(p) if detail.page_count_estimated => {
                crate::format::page_count_estimated(&p.to_string())
            }
            Some(p) => p.to_string(),
            None => String::new(),
        };
        let stored = Values {
            title: row.title.clone(),
            // The stored "Unknown" alone is no author: a new name replaces it.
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

    /// Opens the section "More details", or closes it.
    pub fn toggle_more(&mut self) {
        self.more_open = !self.more_open;
    }

    /// Opens the section "More details": a way into one of its fields ("Change…" of the
    /// section in the Details tab) shows the field.
    pub fn show_more(&mut self) {
        self.more_open = true;
    }

    /// The number of the fields of "More details" with a change.
    pub fn more_changes(&self) -> usize {
        self.fields()
            .iter()
            .filter(|f| in_more(f) && self.changed(f))
            .count()
    }

    /// The label of the button of "More details": "More details", or while the section is
    /// closed and fields in it have a change, "More details · 2 changes".
    pub fn more_label(&self) -> String {
        match self.hidden_changes() {
            0 => text!("edit-more-details").to_owned(),
            count => text!("edit-more-details-changes", count = count),
        }
    }

    /// The name of the button of "More details" for a screen reader: "More details, 2
    /// changes". The button says whether it is open as its expanded state.
    pub fn more_spoken(&self) -> String {
        match self.hidden_changes() {
            0 => text!("edit-more-details").to_owned(),
            count => text!("edit-more-details-changes-spoken", count = count),
        }
    }

    /// The changes that the closed section hides; 0 while it is open.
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

    /// The automatic section of the genres and the tags in the form: the rule of the
    /// backend (`ryn_library3d::automatic_genre`) once they differ from the stored ones,
    /// else the section that the backend gave. Otherwise the choice keeps the section of
    /// the stored book after a new tag, and says the new section only after the save.
    fn draft_section_auto(&self) -> Genre {
        let (v, s) = (&self.values, &self.stored);
        if v.genres == s.genres && v.tags == s.tags {
            self.section_auto
        } else {
            ryn_library3d::automatic_genre(&v.genres, &v.tags)
        }
    }

    /// The items of the section menu (`EditDetailsSection.dc.html`): "Automatic", a
    /// rule, each family with its genres, a rule, and Other. The current choice has the
    /// check.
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

    /// Chooses a language. The voice goes back to automatic: it follows the language.
    /// Returns the request for the voices of the new language.
    pub fn set_language(&mut self, language: Option<String>) -> LanguageRequest {
        let before = self.voice_language();
        self.values.set_language(language);
        self.language_voices_request(&before)
    }

    /// The request for the voices of the language that the sheet shows now. `before` is the
    /// language that it showed: if it differs, its voices go at once, so that the Voice field
    /// never offers them for the new language.
    fn language_voices_request(&mut self, before: &str) -> LanguageRequest {
        if self.voice_language() != before {
            self.listen = None;
        }
        LanguageRequest {
            book: self.book,
            language: self.voice_language(),
        }
    }

    /// The language whose voices the Voice menu lists: the chosen language, or the
    /// default language.
    fn voice_language(&self) -> String {
        self.values
            .language
            .clone()
            .unwrap_or_else(|| ryn_api::voice::DEFAULT_LANGUAGE.to_owned())
    }

    /// Takes the reply of [`actions::set_language`]. The voices of another book, or of a
    /// language that the sheet no longer shows, change nothing: replies can come in
    /// another order than the choices.
    pub fn apply_language_voices(
        &mut self,
        asked: &LanguageRequest,
        listen: Option<SpeakLanguage>,
    ) {
        if self.book == asked.book && self.voice_language() == asked.language {
            self.set_listening(listen);
        }
    }

    /// The text of the language choice, and true if it names a language: the name of the
    /// language, or "Not set".
    pub fn language_text(&self) -> (String, bool) {
        match &self.values.language {
            Some(code) => (language_name(code).to_owned(), true),
            None => (text!("edit-not-set").to_owned(), false),
        }
    }

    /// True while the sheet shows another language than the stored one: the automatic
    /// voice of that language is known after Save.
    fn language_changed(&self) -> bool {
        self.values.language != self.stored.language
    }

    /// The name of the language of the sheet: "English".
    fn language_label(&self) -> String {
        self.values
            .language
            .as_deref()
            .map_or(language_name("en").to_owned(), |l| {
                language_name(l).to_owned()
            })
    }

    /// The voices of the language that are on this Mac.
    fn ready_voices(&self) -> Vec<VoiceOption> {
        self.listen
            .iter()
            .flat_map(|l| &l.voices)
            .filter(|v| v.ready)
            .cloned()
            .collect()
    }

    /// The voice that reads the book while the Voice field is Automatic: the voice of the
    /// language in Settings, else the voice of the nearest accent
    /// ([`ryn_api::listen::automatic_voice`]). `None` before the backend answered, or if
    /// no voice of the language is ready.
    pub fn automatic_voice(&self) -> Option<VoiceOption> {
        let listen = self.listen.as_ref()?;
        if listen.chosen {
            return listen.voice.clone();
        }
        let ready = self.ready_voices();
        let variety = if self.language_changed() {
            None
        } else {
            self.voice_auto.as_deref()
        };
        ryn_api::listen::automatic_voice(&ready, variety).cloned()
    }

    /// The name of a chosen voice: the name of a curated voice, or "System voice".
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

    /// The line under the Voice field while it is not changed: what the voice does, or
    /// while the book has an audiobook, that the reader plays it only in its voice.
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

    /// The "Was" line of a changed field: the stored value, or "Not set" if the field had
    /// no value. `None` if the field did not change.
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
            // The "Was" line is one line: the line breaks of a description are spaces.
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

    /// The note that a screen reader hears with the name of `field`: the note under the
    /// field ([`EditForm::note`]), or what an empty number in the series becomes. A save
    /// gives a series without a number the number 1, and nothing else says so. The number
    /// says its rule also while it holds a number: a name that changes as the reader types
    /// is said again after the first key.
    pub fn spoken_note(&self, field: &Field) -> Option<&'static str> {
        if *field == Field::Number {
            return Some(text!("edit-note-number-default"));
        }
        self.note(field)
    }

    /// Puts back the stored value of `field`. The language takes its voice with it: the
    /// choice of the other language cleared the stored voice, and a voice of that language
    /// cannot read the book. Returns the request for the voices of the language that the
    /// sheet shows again.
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

    /// The e-reader that keeps old details after the save until the book goes to it again.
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
        // The key of the verb in the message: one field with a name in the singular, or
        // more.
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

    /// The line of the names of [`EditForm::added`] (`edit-added`: "Added Victorian and
    /// Romance"), cut into its words. A line breaks only between two words: a name stays
    /// whole, and the punctuation after a name stays with it ("Victorian,"). A word without
    /// a name after a name stays with that name ("Victorian and"), so that "and" never
    /// starts a line. Each word is its runs: a text and true for a name, which the line
    /// draws in bold. The message places the names, so that a language can put its verb
    /// after them, and [`crate::book::join_and`] joins them with the "and" of the language.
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
                    // A word after a name joins the word of the name.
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

    /// The names that a changed list only gained: the genres that a fetch added.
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
                    // No-break spaces: the line wraps in the narrow cover column, but
                    // not inside the name ("Open Library").
                    Some(name) => {
                        text!("edit-new-cover-from", source = name.replace(' ', "\u{a0}"))
                    }
                    None => text!("edit-new-cover").to_owned(),
                })
            }
        }
    }

    /// The sizes under a cover that "Fetch a cover" fetched (`CoversFetch.dc.html`): the
    /// size of the fetched cover ("882 × 1,200"), the rest of the line (", now 320 × 500"),
    /// and a warning if the fetched cover is smaller than the stored one
    /// (`CoversFetchSmaller.dc.html`). `None` for another new cover.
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

    /// Takes a new spine image, or `None` to remove the spine. Without a stored spine,
    /// `None` only drops a new spine: the book keeps the spine made from its cover.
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
            None => text!("edit-spine-from-cover"),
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

    /// True if a save stores the value that the last "Fetch details" gave `field`. A list of
    /// genres keeps it while one fetched genre is left.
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

    /// What "Fetch metadata" found, as one text for a screen reader: the notice of the sheet
    /// and its line. `None` before a fetch.
    pub fn fetch_spoken(&self) -> Option<String> {
        let (title, line) = self.fetch_notice()?;
        Some(text!("edit-fetched-spoken", title = title, line = line))
    }

    /// The name of the sheet for a screen reader, with the book that it edits: "Edit
    /// details of Walden, by Thoreau, Henry David". Orca speaks the description of the
    /// dialog only while the dialog holds no loose text, and then a description says the
    /// author alone, without the title. Orca always speaks the name.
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

    /// The name of the Undo of `field` for a screen reader: "Undo the change of the title".
    /// "Undo" alone does not say its field.
    pub fn undo_spoken(&self, field: &Field) -> String {
        text!("edit-undo-spoken", field = field_name(field).0)
    }

    /// What the Undo of `field` takes back, for a screen reader: "Was Middlemarch", "Added
    /// Victorian and Romance", "New cover". `None` for a field without a change.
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

    /// Fills the fields from a metadata lookup: the description, the genres that the
    /// book lacks, a page count if the book has none or only the estimate from the word
    /// count, the identifiers it lacks, and the cover. It never adds tags. It records the
    /// source of each filled field. Returns the number of fields it filled. A cover that
    /// the user chose in the sheet (an image file or a pasted image) stays: the fetch does
    /// not fill the cover then. A description that the user typed in the sheet stays too:
    /// the "Undo" of the field gives the stored one, so the typed text would be lost.
    ///
    /// A second fetch replaces the first: it first puts back each field that the last
    /// fetch filled and that the user did not change since, then fills the fields. So the
    /// genres, the page count, the identifiers, and the cover of the first fetch do not
    /// stay. What the user typed stays.
    pub fn apply_lookup(&mut self, lookup: &MetadataLookup, description: Option<String>) -> usize {
        self.put_back_last_fetch();
        let before = self.values.clone();
        let cover_before = self.cover.clone();
        let cover_with_metadata_before = self.cover_with_metadata;
        let estimate = self.pages_estimated && self.values.pages == self.stored.pages;
        let description = description.filter(|_| !self.has_typed_description());
        let mut fetched = self.values.fill_from(lookup, description, estimate);
        if self.has_chosen_cover() {
            fetched.fields.retain(|(field, _)| *field != Field::Cover);
        } else if let Some(cover) = &lookup.cover {
            self.cover = Some(Some(cover.clone()));
            self.cover_with_metadata = true;
        }
        let filled = fetched.fields.len();
        // A fetch that changed a hidden field opens "More details": the user sees each
        // change before the save (`EditDetailsFetched.dc.html`).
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
            cover_with_metadata_before,
            cover_after: self.cover.clone(),
        });
        filled
    }

    /// Puts back each field that the last fetch filled and that the user did not change
    /// since: the value before that fetch.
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

    /// True if the form holds a description that is not the stored one. After
    /// [`EditForm::put_back_last_fetch`] the user typed it: no fetch gave it. An empty
    /// field holds no text of the user.
    fn has_typed_description(&self) -> bool {
        !self.values.description.trim().is_empty()
            && self.values.differs(&self.stored, &Field::Description)
    }

    /// True if the form holds a new cover that the user chose: an image file or a pasted
    /// image.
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

    /// Takes the reply of [`actions::load_voice`]. A reply for another book changes
    /// nothing. The voices apply only if the sheet still shows the asked language.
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

    /// The request for a new cover from `source`. A fetched cover names its source, and
    /// the fetch searches with the title and the authors that the sheet shows
    /// ([`EditForm::fetch_query`]).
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

    /// The title and the authors that the sheet shows, typed and not yet saved: "Fetch
    /// details" and "Fetch a cover" search with them.
    pub fn fetch_query(&self) -> FetchQuery {
        FetchQuery {
            title: self.values.title.trim().to_owned(),
            authors: self.values.authors.clone(),
        }
    }

    /// The request of "Fetch details" for the book of the sheet in `library`.
    pub fn metadata_request(&self, library: LibraryId) -> MetadataRequest {
        MetadataRequest {
            asked: EditBook {
                library,
                ..self.edit_book()
            },
            query: self.fetch_query(),
        }
    }

    /// The book of the sheet, for a request whose reply comes later. For a new cover or a
    /// new spine, call it after [`EditForm::cover_request`] or [`EditForm::spine_request`].
    pub fn edit_book(&self) -> EditBook {
        EditBook {
            library: self.library.clone(),
            book: self.book,
            cover_seq: self.covers_asked.last(),
            spine_seq: self.spines_asked.last(),
        }
    }

    /// True if the sheet edits `book` of `library`.
    fn edits(&self, library: &LibraryId, book: BookId) -> bool {
        self.book == book && self.library == *library
    }

    /// Takes the reply of [`actions::load_cover`] for `asked`. Returns false for a reply
    /// for another book ([`EditBook`]), or for a cover that is not the last choice of the
    /// user: it changes nothing.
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

    /// Takes the reply of [`actions::load_spine`] for `asked`. Returns false for a reply
    /// for another book ([`EditBook`]), or for a spine that is not the last choice of the
    /// user: it changes nothing.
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

    /// Takes the reply of [`actions::lookup_metadata`]: fills the fields, and names the
    /// source of the new cover. Returns false for a reply for another book ([`EditBook`]):
    /// it changes nothing. "Fetch details" takes seconds, so the sheet of the book with
    /// the same ID in another library can show when the reply comes.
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
        let chosen = self.has_chosen_cover();
        self.apply_lookup(lookup, description);
        // The sequence of the covers stays: a cover that the user asked for before this
        // reply still replaces the cover of the lookup.
        if !chosen && matches!(self.cover, Some(Some(_))) {
            self.cover_from = self.source(&Field::Cover).map(str::to_owned);
        }
        true
    }

    /// The request that saves the changed fields, or the help text of a field that does
    /// not parse.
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
            count: self.changes(),
            default_number,
        })
    }

    /// What "Save" does, or the help text of a field that does not parse.
    pub fn save(&self) -> Result<EditSave, String> {
        let request = self.save_request()?;
        Ok(if request.changes.is_empty() {
            EditSave::Close
        } else {
            EditSave::Save(Box::new(request))
        })
    }
}

/// What "Save" of the sheet does ([`EditForm::save`]). The sheet closes in both cases: after a
/// save, once the library has the changes.
#[derive(Debug, Clone)]
pub enum EditSave {
    /// No field changed: nothing is saved.
    Close,
    Save(Box<SaveRequest>),
}

/// What the front end does after [`ViewState::apply_saved_edit`], in the order of the
/// fields.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct EditSaved {
    pub refresh: bool,
    /// The sheet was over Library health: the findings load again.
    pub load_health: bool,
}

impl ViewState {
    /// Takes the reply of [`actions::save_edit_now`]: the toast of the save. `count` is the
    /// count of the request ([`SaveRequest::count`]): the toast says the count that "Save"
    /// said, unless the core changed nothing. `default_number` is the number that the save
    /// gave a series without a typed number ([`SaveRequest::default_number`]): the toast
    /// says it too.
    pub fn apply_saved_edit(
        &mut self,
        report: &EditReport,
        count: usize,
        default_number: Option<&str>,
    ) -> EditSaved {
        let count = if report.changed_fields.is_empty() {
            0
        } else {
            count
        };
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

    /// The form of the edit sheet for `detail`, a book of the current library. It is `None`
    /// below the Admin level and without a library. A book on the connected device names
    /// the device, except a comic ([`EditForm::device`]).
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
