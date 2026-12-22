//! The actions of Settings › Reading: the settings of the reader and the dictionaries of
//! Look up.

use ryn_api::{
    ApiResult, Backend, DictionaryInfo, DictionaryState, LineSpacing, ReaderMargins,
    ReaderSettings, Timestamp,
};

use crate::download_line::DownloadLine;

use super::state::{SettingsState, dictionary_line, size_at, size_share, stop_at, stop_share};

pub fn set_reader(backend: &dyn Backend, settings: ReaderSettings) -> ApiResult<()> {
    backend.set_reader_settings(settings)
}

/// Starts or resumes the download of the dictionary `name`.
pub fn download_dictionary(backend: &dyn Backend, name: &str) -> ApiResult<()> {
    backend.download_dictionary(name)
}

pub fn stop_dictionary_download(backend: &dyn Backend, name: &str) -> ApiResult<()> {
    backend.stop_dictionary_download(name)
}

/// Saves the order of the dictionaries.
pub fn move_dictionary(backend: &dyn Backend, names: &[String]) -> ApiResult<()> {
    backend.set_dictionary_order(names)
}

/// A slider of the text of the reader in Settings › Reading.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum TextSlider {
    Size,
    Spacing,
    Margins,
}

/// The button of a row of the dictionaries of Look up.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DictionaryAction {
    /// "Ready" and "Remove…": a dictionary that the user downloaded.
    Remove,
    /// "Ready" only: a dictionary of the system.
    Ready,
    /// A button that starts the download, with its label: "Download", or "Try again"
    /// after a download failed.
    Download(&'static str),
    /// "Stop" while the download runs.
    Stop,
    /// No button while the dictionary gets ready.
    Nothing,
}

/// The button of the row of `info`.
pub fn dictionary_action(info: &DictionaryInfo) -> DictionaryAction {
    match &info.state {
        DictionaryState::Ready if info.downloadable => DictionaryAction::Remove,
        DictionaryState::Ready => DictionaryAction::Ready,
        DictionaryState::NotDownloaded => {
            DictionaryAction::Download(ryn_text::text!("settings-reading-download"))
        }
        DictionaryState::Failed { .. } => {
            DictionaryAction::Download(ryn_text::text!("settings-reading-try-again"))
        }
        DictionaryState::Downloading { .. } => DictionaryAction::Stop,
        DictionaryState::Finishing { .. } => DictionaryAction::Nothing,
    }
}

/// The credit of a dictionary under the list.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DictionaryCredit {
    pub text: String,
    /// The name of the licence and its address. `None` if one of the two is empty.
    pub licence: Option<(String, String)>,
    /// The name of the licence text on this computer and its file, which the system
    /// opens. `None` if the dictionary keeps no licence text.
    pub notice: Option<(String, std::path::PathBuf)>,
}

/// The credits of the dictionaries that the lookup can show: each ready dictionary that
/// asks for a credit, in the order of the list.
pub fn dictionary_credits(dictionaries: &[DictionaryInfo]) -> Vec<DictionaryCredit> {
    dictionaries
        .iter()
        .filter(|d| d.state == DictionaryState::Ready)
        .filter_map(|d| d.attribution.as_ref())
        .map(|credit| DictionaryCredit {
            text: credit.text.clone(),
            licence: (!credit.licence.is_empty() && !credit.licence_url.is_empty())
                .then(|| (credit.licence.clone(), credit.licence_url.clone())),
            notice: credit
                .notice
                .as_ref()
                .map(|notice| (notice.name.clone(), notice.path.clone())),
        })
        .collect()
}

impl SettingsState {
    /// The line and the button of the row of `info`. After "Try again", the line says "Trying
    /// again…" until a server answers ([`super::retry`]), and "Stop" stops the try.
    pub fn dictionary_row(
        &self,
        info: &DictionaryInfo,
        now: Timestamp,
    ) -> (DownloadLine, DictionaryAction) {
        if self.retry.shows(info) {
            let line = ryn_text::text!("settings-state-trying-again").to_owned();
            return (DownloadLine::Plain(line), DictionaryAction::Stop);
        }
        (dictionary_line(info, now), dictionary_action(info))
    }

    /// The live status of the dictionaries for a screen reader: "Trying again…".
    pub fn retry_spoken(&self) -> Option<&'static str> {
        self.retry
            .goes_on()
            .then(|| ryn_text::text!("settings-state-trying-again"))
    }

    /// Moves the dictionary at `from` to `to`. Returns the names in the new order, for
    /// [`move_dictionary`]. A move to the same place, or from or to a row that does not
    /// exist, changes nothing and returns `None`.
    pub fn begin_move_dictionary(&mut self, from: usize, to: usize) -> Option<Vec<String>> {
        if from == to || from >= self.dictionaries.len() || to >= self.dictionaries.len() {
            return None;
        }
        let moved = self.dictionaries.remove(from);
        self.dictionaries.insert(to, moved);
        Some(self.dictionaries.iter().map(|d| d.name.clone()).collect())
    }

    /// The share (0 to 1) of the knob of `slider`. A line spacing or margins that is not
    /// one of the three stops shows at the middle stop.
    pub fn text_slider_share(&self, slider: TextSlider) -> f32 {
        let settings = &self.reader;
        match slider {
            TextSlider::Size => size_share(settings),
            TextSlider::Spacing => {
                let at = LineSpacing::ALL
                    .iter()
                    .position(|s| *s == settings.line_spacing)
                    .unwrap_or(1);
                stop_share(at, 3)
            }
            TextSlider::Margins => {
                let at = ReaderMargins::ALL
                    .iter()
                    .position(|m| *m == settings.margins)
                    .unwrap_or(1);
                stop_share(at, 3)
            }
        }
    }

    /// The reader settings with `slider` at the share `share` (0 to 1) of its track.
    pub fn slid(&self, slider: TextSlider, share: f32) -> ReaderSettings {
        let mut next = self.reader;
        match slider {
            TextSlider::Size => next.font_size = ReaderSettings::chosen_size(size_at(share)),
            TextSlider::Spacing => next.line_spacing = LineSpacing::ALL[stop_at(share, 3)],
            TextSlider::Margins => next.margins = ReaderMargins::ALL[stop_at(share, 3)],
        }
        next
    }
}

#[cfg(test)]
#[path = "reading_tests.rs"]
mod tests;
