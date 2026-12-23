use ryn_api::{BookDetail, VoiceQuality};

use super::{EditForm, Field, LANGUAGES, voice_name};
use crate::state::{Screen, ViewState, language_name};

#[derive(Debug, Clone, PartialEq)]
pub enum EditTarget {
    Many,
    One(Box<BookDetail>),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VoiceChoice {
    pub id: String,
    pub name: String,
    pub accent: String,
    pub chosen: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VoiceGroup {
    pub title: &'static str,
    pub voices: Vec<VoiceChoice>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VoiceMenu {
    pub automatic: String,
    pub automatic_line: String,
    pub automatic_chosen: bool,
    pub groups: Vec<VoiceGroup>,
    pub system: String,
    pub system_line: String,
    pub system_chosen: bool,
}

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

    pub fn set_text(&mut self, field: &Field, value: String) -> bool {
        match self.text_mut(field) {
            Some(text) => {
                *text = value;
                true
            }
            None => false,
        }
    }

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

    /// `None` where the placeholder stands for "no value": Orca reads a placeholder as the text of
    /// the field ("Series entry None.").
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

    pub fn needs_discard_confirm(&self) -> bool {
        self.changes() > 0
    }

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

    pub fn edit_closed_reloads_health(&self) -> bool {
        self.screen == Screen::Health
    }
}
