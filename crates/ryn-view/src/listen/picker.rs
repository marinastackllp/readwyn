use ryn_api::{DictionaryState, SpeakLanguage, SpeakSettings, VoiceOption};

use super::model::{self, PickerGroup};
use super::sample::VoiceSample;

#[derive(Debug, Clone, PartialEq)]
pub enum BookReads {
    Voice(VoiceOption),
    Narration,
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct PickerBook {
    pub title: String,
    pub own_voice: Option<String>,
    pub reads: Option<BookReads>,
}

#[derive(Debug, Clone, Default)]
pub struct VoicePicker {
    pub language: String,
    pub speak: SpeakSettings,
    book: Option<PickerBook>,
    pub sample: VoiceSample,
    removing: Option<String>,
    cursor: Option<String>,
}

impl VoicePicker {
    pub fn new(language: &str) -> VoicePicker {
        VoicePicker {
            language: language.to_owned(),
            ..VoicePicker::default()
        }
    }

    pub fn title(&self) -> String {
        model::picker_title(&self.language)
    }

    pub fn note(&self) -> String {
        let plain = model::picker_note(&self.language);
        let Some(book) = &self.book else {
            return plain;
        };
        if let Some(reads) = self.reads_without_the_check() {
            return ryn_text::join_sentences([plain, reads]);
        }
        let own = book.own_voice.as_deref().and_then(|id| {
            self.row()?
                .voices
                .iter()
                .find(|v| v.id == id && v.ready)
                .map(|v| v.name.as_str())
        });
        let check_reads = self
            .row()
            .is_some_and(|row| row.chosen || book.reads.is_some());
        if own.is_none() && !check_reads {
            return plain;
        }
        model::picker_book_note(&self.language, &book.title, own)
    }

    fn reads_without_the_check(&self) -> Option<String> {
        let checked = self.row()?.voice.as_ref();
        let book = self.book.as_ref()?;
        match book.reads.as_ref()? {
            BookReads::Narration => Some(model::picker_narration_plays(&book.title)),
            BookReads::Voice(voice) => (checked.is_none_or(|v| v.id != voice.id)
                && book.own_voice.as_ref() != Some(&voice.id))
            .then(|| model::picker_voice_reads(&book.title, &voice.name)),
        }
    }

    pub fn set_book(&mut self, book: PickerBook) {
        self.book = Some(book);
    }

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
        let reads = self.reads_without_the_check();
        let automatic = self
            .row()
            .is_some_and(|row| !row.chosen)
            .then(|| ryn_text::text!("listen-picker-automatic-spoken"));
        let sentences = [
            Some(note.as_str()),
            automatic,
            reads.as_deref(),
            Some(ryn_text::text!("listen-picker-keys-spoken")),
        ];
        ryn_text::join_sentences(sentences.into_iter().flatten())
    }

    pub fn stop(&self, system: &str) -> Option<String> {
        let groups = self.groups(system);
        let rows: Vec<&model::PickerRow> = groups.iter().flat_map(|g| g.rows.iter()).collect();
        rows.iter()
            .find(|r| self.cursor.as_deref() == Some(r.voice.id.as_str()))
            .or_else(|| rows.iter().find(|r| r.checked))
            .or_else(|| rows.first())
            .map(|r| r.voice.id.clone())
    }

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

    pub fn point_at(&mut self, voice: &str) {
        self.cursor = Some(voice.to_owned());
    }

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

    pub fn has_ready_voice(&self) -> bool {
        self.row()
            .is_some_and(|row| row.voices.iter().any(|v| v.ready))
    }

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

    pub fn pack_size(&self, pack: &str) -> String {
        self.speak
            .packs
            .iter()
            .find(|p| p.id == pack)
            .map_or(String::new(), |p| ryn_api::server::size_label(p.size))
    }

    pub fn ask_removal(&mut self, pack: &str) {
        self.removing = Some(pack.to_owned());
    }

    pub fn asks_removal(&self, pack: &str) -> bool {
        self.removing.as_deref() == Some(pack)
    }

    pub fn cancel_removal(&mut self) {
        self.removing = None;
    }

    pub fn confirm_removal(&mut self) -> Option<String> {
        self.removing.take()
    }
}

#[cfg(test)]
#[path = "picker_tests.rs"]
mod tests;
