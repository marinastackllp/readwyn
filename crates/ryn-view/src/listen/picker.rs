//! The voice picker of a language: the sheet of "Change…" in Settings › Reading › Listen,
//! and of "Voices…" of the voice menu and of the offer in the reader
//! (`SettingsSpeakPicker.dc.html`, `ReaderVoicePicker.dc.html`). Its sample, its question
//! before a removal, and its downloads.

use ryn_api::{DictionaryState, SpeakLanguage, SpeakSettings};

use super::model::{self, PickerGroup};
use super::sample::VoiceSample;

/// The book of the reader under the picker ("Voices…" of the reader): the note says
/// whether the voice with the check reads it.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct PickerBook {
    pub title: String,
    /// The id of the voice of its own of the book ("natural-emma"): the voice chip or Edit
    /// details chose it, and the picker does not change it.
    pub own_voice: Option<String>,
}

/// The component of the voice picker.
#[derive(Debug, Clone, Default)]
pub struct VoicePicker {
    /// The BCP 47 primary tag of the language: "en".
    pub language: String,
    pub speak: SpeakSettings,
    /// The book of the reader, if the picker is over the reader. `None` in Settings.
    book: Option<PickerBook>,
    /// The voice whose sample plays.
    pub sample: VoiceSample,
    /// The download whose row asks "Remove 64 MB?".
    removing: Option<String>,
    /// The voice whose row holds the one tab stop of the voices, after an arrow key or a
    /// choice moved it there. `None`: the voice with the check ([`VoicePicker::stop`]).
    cursor: Option<String>,
}

impl VoicePicker {
    pub fn new(language: &str) -> VoicePicker {
        VoicePicker {
            language: language.to_owned(),
            ..VoicePicker::default()
        }
    }

    /// "English voices".
    pub fn title(&self) -> String {
        model::picker_title(&self.language)
    }

    /// The note under the title. Over the reader it names the open book: the voice with
    /// the check reads it too, or it has a ready voice of its own that the picker does not
    /// change (`docs/reading/listening.md`, section 5).
    pub fn note(&self) -> String {
        let Some(book) = &self.book else {
            return model::picker_note(&self.language);
        };
        let own = book.own_voice.as_deref().and_then(|id| {
            self.row()?
                .voices
                .iter()
                .find(|v| v.id == id && v.ready)
                .map(|v| v.name.as_str())
        });
        model::picker_book_note(&self.language, &book.title, own)
    }

    /// The picker is over the reader of `book`.
    pub fn set_book(&mut self, book: PickerBook) {
        self.book = Some(book);
    }

    /// The description of the picker for a screen reader: the voice of the language by its
    /// name and its accent, and the keys of the voices. The note of the screen names it
    /// "the voice with the check", a word of the eyes. Until the user chooses a voice of
    /// the language, Automatic gives a book the voice of the nearest accent of its spelling
    /// (`ryn_api::listen::automatic_voice`), not that voice: the description says so, so
    /// that a book in British spelling that another voice reads is no surprise.
    pub fn spoken_note(&self) -> String {
        let language = ryn_api::language_name(&self.language);
        let note = match self.row().and_then(|row| row.voice.as_ref()) {
            Some(voice) => ryn_text::text!(
                "listen-picker-note-spoken",
                language = language,
                voice = voice.name.as_str(),
                accent = voice.accent.as_str()
            ),
            None => ryn_text::text!("listen-picker-note-none-spoken", language = language),
        };
        let keys = ryn_text::text!("listen-picker-keys-spoken");
        if self.row().is_some_and(|row| !row.chosen) {
            ryn_text::join_sentences([
                note.as_str(),
                ryn_text::text!("listen-picker-automatic-spoken"),
                keys,
            ])
        } else {
            ryn_text::join_sentences([note.as_str(), keys])
        }
    }

    /// The voice whose row is the one tab stop of the voices: the voice that an arrow key
    /// or a choice moved to, else the voice with the check, else the first voice. Tab does
    /// not go through a radio button, a sample button, and a Download button for each
    /// voice: Down goes to the next voice.
    pub fn stop(&self, system: &str) -> Option<String> {
        let groups = self.groups(system);
        let rows: Vec<&model::PickerRow> = groups.iter().flat_map(|g| g.rows.iter()).collect();
        rows.iter()
            .find(|r| self.cursor.as_deref() == Some(r.voice.id.as_str()))
            .or_else(|| rows.iter().find(|r| r.checked))
            .or_else(|| rows.first())
            .map(|r| r.voice.id.clone())
    }

    /// An arrow key: the tab stop goes to the voice after (`step` 1) or before (-1), in
    /// both groups. It stays at the ends. True if it moved.
    pub fn step(&mut self, system: &str, step: isize) -> bool {
        let Some(now) = self.stop(system) else {
            return false;
        };
        let groups = self.groups(system);
        let ids: Vec<&str> = groups
            .iter()
            .flat_map(|g| g.rows.iter())
            .map(|r| r.voice.id.as_str())
            .collect();
        let Some(at) = ids.iter().position(|id| *id == now) else {
            return false;
        };
        let next = (at as isize + step).clamp(0, ids.len() as isize - 1) as usize;
        self.cursor = Some(ids[next].to_owned());
        next != at
    }

    /// A choice of `voice`: its row keeps the tab stop, and so the focus.
    pub fn point_at(&mut self, voice: &str) {
        self.cursor = Some(voice.to_owned());
    }

    /// The row of the language in Speak.
    pub fn row(&self) -> Option<&SpeakLanguage> {
        self.speak
            .languages
            .iter()
            .find(|l| l.language == self.language)
    }

    pub fn groups(&self, system: &str) -> Vec<PickerGroup> {
        self.row()
            .map(|row| model::picker_groups(row, &self.speak.packs, system))
            .unwrap_or_default()
    }

    pub fn apply_speak(&mut self, speak: SpeakSettings) {
        self.speak = speak;
        let ready = |pack: &str| {
            self.speak
                .packs
                .iter()
                .any(|p| p.id == pack && p.state == DictionaryState::Ready)
        };
        if self.removing.as_deref().is_some_and(|pack| !ready(pack)) {
            self.removing = None;
        }
    }

    /// True if a voice of the language is ready: the reader can listen.
    pub fn has_ready_voice(&self) -> bool {
        self.row()
            .is_some_and(|row| row.voices.iter().any(|v| v.ready))
    }

    /// True while a download of a voice of the language goes on: the picker asks for
    /// Speak again.
    pub fn downloads(&self) -> bool {
        let Some(row) = self.row() else {
            return false;
        };
        self.speak.packs.iter().any(|pack| {
            row.voices.iter().any(|v| v.pack == pack.id)
                && matches!(
                    pack.state,
                    DictionaryState::Downloading { .. } | DictionaryState::Finishing { .. }
                )
        })
    }

    /// The size of `pack`, for the question of the trash button: "64 MB".
    pub fn pack_size(&self, pack: &str) -> String {
        self.speak
            .packs
            .iter()
            .find(|p| p.id == pack)
            .map_or(String::new(), |p| ryn_api::server::size_label(p.size))
    }

    /// The trash button of `pack`: its row asks "Remove 64 MB?". One row asks at a time.
    pub fn ask_removal(&mut self, pack: &str) {
        self.removing = Some(pack.to_owned());
    }

    pub fn asks_removal(&self, pack: &str) -> bool {
        self.removing.as_deref() == Some(pack)
    }

    pub fn cancel_removal(&mut self) {
        self.removing = None;
    }

    /// Remove: the download to remove.
    pub fn confirm_removal(&mut self) -> Option<String> {
        self.removing.take()
    }
}

#[cfg(test)]
#[path = "picker_tests.rs"]
mod tests;
