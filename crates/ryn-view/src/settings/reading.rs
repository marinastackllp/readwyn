use ryn_api::{
    ApiResult, Backend, DictionaryInfo, DictionaryState, LineSpacing, ReaderMargins,
    ReaderSettings, Timestamp,
};

use crate::download_line::DownloadLine;

use super::state::{SettingsState, dictionary_line, size_at, size_share, stop_at, stop_share};

pub fn set_reader(backend: &dyn Backend, settings: ReaderSettings) -> ApiResult<()> {
    backend.set_reader_settings(settings)
}

pub fn download_dictionary(backend: &dyn Backend, name: &str) -> ApiResult<()> {
    backend.download_dictionary(name)
}

pub fn stop_dictionary_download(backend: &dyn Backend, name: &str) -> ApiResult<()> {
    backend.stop_dictionary_download(name)
}

pub fn move_dictionary(backend: &dyn Backend, names: &[String]) -> ApiResult<()> {
    backend.set_dictionary_order(names)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum TextSlider {
    Size,
    Spacing,
    Margins,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DictionaryAction {
    Remove,
    Ready,
    Download(&'static str),
    Stop,
    Nothing,
}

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

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DictionaryCredit {
    pub text: String,
    pub licence: Option<(String, String)>,
    pub notice: Option<(String, std::path::PathBuf)>,
}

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

    pub fn retry_spoken(&self) -> Option<&'static str> {
        self.retry
            .goes_on()
            .then(|| ryn_text::text!("settings-state-trying-again"))
    }

    pub fn begin_move_dictionary(&mut self, from: usize, to: usize) -> Option<Vec<String>> {
        if from == to || from >= self.dictionaries.len() || to >= self.dictionaries.len() {
            return None;
        }
        let moved = self.dictionaries.remove(from);
        self.dictionaries.insert(to, moved);
        Some(self.dictionaries.iter().map(|d| d.name.clone()).collect())
    }

    pub fn text_slider_share(&self, slider: TextSlider, zoom: f32) -> f32 {
        let settings = &self.reader;
        match slider {
            TextSlider::Size => size_share(settings.screen_size(zoom)),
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

    pub fn slid(&self, slider: TextSlider, share: f32, zoom: f32) -> ReaderSettings {
        let mut next = self.reader;
        match slider {
            TextSlider::Size => {
                next.font_size = ReaderSettings::chosen_size_at(size_at(share), zoom)
            }
            TextSlider::Spacing => next.line_spacing = LineSpacing::ALL[stop_at(share, 3)],
            TextSlider::Margins => next.margins = ReaderMargins::ALL[stop_at(share, 3)],
        }
        next
    }
}

#[cfg(test)]
#[path = "reading_tests.rs"]
mod tests;
