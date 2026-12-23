//! The fields of the edit sheet of one book as a front end reads and writes them: the text
//! of a text field, the lists of names, the placeholders, the Language menu, and the Voice
//! menu. Also the choice between the edit of one book and the edit of many books.

use ryn_api::{BookDetail, VoiceQuality};

use super::{EditForm, Field, LANGUAGES, voice_name};
use crate::state::{Screen, ViewState, language_name};

/// What "Edit details…" (Cmd+E) opens.
#[derive(Debug, Clone, PartialEq)]
pub enum EditTarget {
    /// The sheet for the selected books of the library (`EditDetailsMany.dc.html`).
    Many,
    /// The sheet for the book of the book screen.
    One(Box<BookDetail>),
}

/// A voice of the Voice menu.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VoiceChoice {
    /// The identity of the voice: "natural-heart".
    pub id: String,
    pub name: String,
    /// "American".
    pub accent: String,
    pub chosen: bool,
}

/// The ready voices of one quality, under its title: "Natural", "Standard".
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VoiceGroup {
    pub title: &'static str,
    pub voices: Vec<VoiceChoice>,
}

/// The Voice menu (`EditDetailsVoice.dc.html`): "Automatic · Heart" with its second
/// line, the ready voices of the language by quality, and "System voice", which speaks
/// only looked-up words.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VoiceMenu {
    /// "Automatic · Heart".
    pub automatic: String,
    /// The second line of Automatic: "The English voice in Settings".
    pub automatic_line: String,
    pub automatic_chosen: bool,
    pub groups: Vec<VoiceGroup>,
    /// The tag that "System voice" chooses: the tag of the language of the book.
    pub system: String,
    /// "Only for looked-up words · English (UK)".
    pub system_line: String,
    pub system_chosen: bool,
}

/// The codes of the Language menu, by name: [`LANGUAGES`], and the current code first if
/// the list does not have it.
pub fn language_choices(current: Option<&str>) -> Vec<String> {
    let mut codes: Vec<&str> = LANGUAGES.to_vec();
    if let Some(code) = current
        && !codes.contains(&code)
    {
        codes.insert(0, code);
    }
    codes.sort_by_key(|code| language_name(code));
    codes.into_iter().map(str::to_owned).collect()
}

impl EditForm {
    fn text_mut(&mut self, field: &Field) -> Option<&mut String> {
        let values = &mut self.values;
        match field {
            Field::Title => Some(&mut values.title),
            Field::Series => Some(&mut values.series),
            Field::Number => Some(&mut values.number),
            Field::Publisher => Some(&mut values.publisher),
            Field::Published => Some(&mut values.published),
            Field::Pages => Some(&mut values.pages),
            Field::Description => Some(&mut values.description),
            Field::Identifier(scheme) => values
                .identifiers
                .iter_mut()
                .find(|(s, _)| s == scheme)
                .map(|(_, value)| value),
            _ => None,
        }
    }

    /// The text of a text field: the title, the series, the number, the publisher, the
    /// published date, the pages, the description, or an identifier on the form. `None`
    /// for another field.
    pub fn text(&self, field: &Field) -> Option<&str> {
        let values = &self.values;
        match field {
            Field::Title => Some(values.title.as_str()),
            Field::Series => Some(values.series.as_str()),
            Field::Number => Some(values.number.as_str()),
            Field::Publisher => Some(values.publisher.as_str()),
            Field::Published => Some(values.published.as_str()),
            Field::Pages => Some(values.pages.as_str()),
            Field::Description => Some(values.description.as_str()),
            Field::Identifier(scheme) => values
                .identifiers
                .iter()
                .find(|(s, _)| s == scheme)
                .map(|(_, value)| value.as_str()),
            _ => None,
        }
    }

    /// Takes the typed text of a text field. Returns false if the form has no such text
    /// field: it changes nothing.
    pub fn set_text(&mut self, field: &Field, value: String) -> bool {
        match self.text_mut(field) {
            Some(text) => {
                *text = value;
                true
            }
            None => false,
        }
    }

    /// The list of a field of names: the authors, the genres, or the tags.
    pub fn names(&self, field: &Field) -> Option<&[String]> {
        match field {
            Field::Authors => Some(self.values.authors.as_slice()),
            Field::Genres => Some(self.values.genres.as_slice()),
            Field::Tags => Some(self.values.tags.as_slice()),
            _ => None,
        }
    }

    pub fn names_mut(&mut self, field: &Field) -> Option<&mut Vec<String>> {
        match field {
            Field::Authors => Some(&mut self.values.authors),
            Field::Genres => Some(&mut self.values.genres),
            Field::Tags => Some(&mut self.values.tags),
            _ => None,
        }
    }

    /// Adds a typed name to the list of `field`, as [`super::add_name`] does. Returns true
    /// if the list got the name.
    pub fn add_name(&mut self, field: &Field, name: &str) -> bool {
        self.names_mut(field)
            .is_some_and(|list| super::add_name(list, name))
    }

    pub fn remove_name(&mut self, field: &Field, index: usize) {
        if let Some(list) = self.names_mut(field)
            && index < list.len()
        {
            list.remove(index);
        }
    }

    /// The placeholder of the field (`EditDetails.dc.html`). The page count asks for a
    /// word count while the book has no page count. A list of genres has no placeholder.
    pub fn placeholder(&self, field: &Field) -> &'static str {
        match field {
            Field::Title => ryn_text::text!("edit-placeholder-title"),
            Field::Series | Field::Publisher => ryn_text::text!("edit-placeholder-none"),
            Field::Number | Field::Published => "–",
            Field::Pages if self.stored.pages.is_empty() => {
                ryn_text::text!("edit-placeholder-count-words")
            }
            Field::Pages => "–",
            Field::Description => ryn_text::text!("edit-placeholder-description"),
            Field::Authors => ryn_text::text!("edit-placeholder-author"),
            Field::Genres if self.values.genres.is_empty() => {
                ryn_text::text!("edit-placeholder-genre")
            }
            Field::Genres => "",
            Field::Tags => ryn_text::text!("edit-placeholder-tag"),
            Field::Identifier(_) => "–",
            _ => "",
        }
    }

    /// The placeholder that a screen reader hears in the empty `field`: none where the
    /// placeholder stands for "no value" ("None", "–", "No description"). Orca reads such a
    /// placeholder as the text of the field ("Series entry None."), and the reader cannot
    /// tell an empty field from a field that holds the word. A placeholder
    /// that says what to type or to do ("Add author", "Count words first") stays.
    pub fn spoken_placeholder(&self, field: &Field) -> Option<&'static str> {
        match field {
            Field::Series
            | Field::Publisher
            | Field::Number
            | Field::Published
            | Field::Description
            | Field::Identifier(_) => None,
            Field::Pages if !self.stored.pages.is_empty() => None,
            _ => Some(self.placeholder(field)).filter(|placeholder| !placeholder.is_empty()),
        }
    }

    /// True if Cancel or Escape asks before the sheet closes: the form has changes.
    pub fn needs_discard_confirm(&self) -> bool {
        self.changes() > 0
    }

    /// The items of the Voice menu. The voices are in the order of their names.
    pub fn voice_menu(&self) -> VoiceMenu {
        let current = self.values.voice.as_deref();
        let system = self
            .values
            .language
            .as_deref()
            .map(ryn_api::voice::language_tag)
            .unwrap_or_else(|| ryn_api::voice::DEFAULT_LANGUAGE_TAG.to_owned());
        let accent = match (&self.voice_auto, self.language_changed()) {
            (Some(tag), false) => tag.clone(),
            _ => system.clone(),
        };
        let automatic = self.automatic_voice();
        let language = self.language_label();
        let automatic_line = match (&automatic, &self.listen) {
            (Some(_), Some(listen)) if listen.chosen => {
                ryn_text::text!("edit-voice-line-settings", language = language.as_str())
            }
            // Without an answer of the backend, nothing says that a voice is missing.
            (Some(_), _) | (None, None) => ryn_text::text!("edit-voice-line-accent").to_owned(),
            (None, Some(_)) => {
                ryn_text::text!("edit-voice-line-none", language = language.as_str())
            }
        };
        let ready = self.ready_voices();
        let groups = [VoiceQuality::Natural, VoiceQuality::Standard]
            .into_iter()
            .map(|quality| VoiceGroup {
                title: quality.label(),
                voices: ready
                    .iter()
                    .filter(|v| v.quality == quality)
                    .map(|v| VoiceChoice {
                        id: v.id.clone(),
                        name: v.name.clone(),
                        accent: v.accent.clone(),
                        chosen: current == Some(v.id.as_str()),
                    })
                    .collect(),
            })
            .filter(|g| !g.voices.is_empty())
            .collect();
        VoiceMenu {
            automatic: automatic.map_or_else(
                || ryn_text::text!("edit-automatic").to_owned(),
                |v| ryn_text::text!("edit-voice-automatic", voice = v.name.as_str()),
            ),
            automatic_line,
            automatic_chosen: current.is_none(),
            groups,
            system_chosen: current.is_some_and(|tag| !ryn_api::listen::is_voice_id(tag)),
            system,
            system_line: ryn_text::text!("edit-voice-system-line", accent = voice_name(&accent)),
        }
    }
}

impl ViewState {
    /// What Cmd+E edits. On the library with the selection bar, the selected books. Else
    /// an Admin edits the book of the book screen, or the book of the menu of a book in the
    /// library ([`ViewState::acts_on_book`]). `None`: no such book.
    pub fn edit_target(&self) -> Option<EditTarget> {
        if self.screen == Screen::Library && self.selected_books().len() >= 2 {
            return Some(EditTarget::Many);
        }
        if !self.is_admin() {
            return None;
        }
        let detail = self.book.detail.as_ref()?;
        if !self.acts_on_book() || Some(detail.row.id) != self.book.selected {
            return None;
        }
        Some(EditTarget::One(Box::new(detail.clone())))
    }

    /// True if the findings of Library health load again after the edit sheet closes: the
    /// sheet was over the panel, and a fixed book leaves the list.
    pub fn edit_closed_reloads_health(&self) -> bool {
        self.screen == Screen::Health
    }
}
