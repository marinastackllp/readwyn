use ryn_api::server::size_label;
use ryn_api::{
    AudiobookState, DictionaryState, SpeakLanguage, SpeakSettings, VoiceCredit, VoiceOption,
    VoicePack, VoiceQuality, language_name,
};
use ryn_text::text;

use crate::download_line::DownloadLine;
use crate::format::{spoken_line, time_left};
use crate::settings::state::bytes_of;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RowAction {
    Change,
    Download(String, &'static str),
    Stop(String),
    Remove(String),
    Nothing,
}

#[derive(Debug, Clone, PartialEq)]
pub struct SpeakRow {
    pub language: String,
    pub name: String,
    pub line: DownloadLine,
    pub spoken: String,
    pub action: RowAction,
    pub sample: Option<String>,
    pub voices: bool,
}

pub fn voice_label(voice: &VoiceOption) -> String {
    format!("{} · {}", voice.name, voice.quality.label())
}

pub fn chip_label(state: &ryn_api::ListenState) -> String {
    match &state.voice {
        Some(voice) if !state.narration => voice_label(voice),
        _ if state.narration => text!("listen-narration").to_owned(),
        _ => String::new(),
    }
}

pub fn spoken_voice(voice: &VoiceOption) -> String {
    text!(
        "listen-voice-name-spoken",
        voice = voice.name.as_str(),
        accent = voice.accent.as_str(),
        quality = voice.quality.label()
    )
}

pub fn spoken_voice_choice(voice: &VoiceOption, automatic: bool) -> String {
    if automatic {
        text!("listen-voice-automatic", voice = spoken_voice(voice))
    } else {
        spoken_voice(voice)
    }
}

pub fn spoken_voice_of(state: &ryn_api::ListenState) -> String {
    match &state.voice {
        Some(voice) if !state.narration => spoken_voice(voice),
        _ => chip_label(state),
    }
}

pub fn spoken_chip_label(state: &ryn_api::ListenState) -> String {
    match &state.voice {
        Some(voice) if !state.narration => spoken_voice_choice(voice, state.automatic),
        _ => chip_label(state),
    }
}

pub fn size_range(sizes: &[u64]) -> String {
    let (Some(min), Some(max)) = (sizes.iter().min(), sizes.iter().max()) else {
        return String::new();
    };
    let (low, high) = (size_label(*min), size_label(*max));
    if low == high {
        return low;
    }
    match (
        ryn_api::server::size_value_and_unit(&low),
        ryn_api::server::size_value_and_unit(&high),
    ) {
        (Some((low, unit)), Some((_, high_unit))) if unit == high_unit => {
            format!("{low}–{high}")
        }
        _ => format!("{low}–{high}"),
    }
}

pub fn and_list<S: AsRef<str>>(items: &[S]) -> String {
    let items: Vec<String> = items.iter().map(|i| i.as_ref().to_owned()).collect();
    crate::book::join_and(&items)
}

fn share_of(done: u64, total: u64) -> f32 {
    if total == 0 {
        return 0.0;
    }
    let share = (done as f64 / total as f64).clamp(0.0, 1.0);
    ((share * 100.0).round() / 100.0) as f32
}

fn download_line(pack: &VoicePack, prefix: &str) -> Option<DownloadLine> {
    match &pack.state {
        DictionaryState::Downloading {
            done,
            total,
            seconds_left,
        } => {
            let total = total.unwrap_or(pack.size);
            let mut line = format!("{prefix}{}", bytes_of(*done, total));
            if let Some(left) = time_left(*seconds_left) {
                line.push_str(&format!(" · {left}"));
            }
            Some(DownloadLine::Progress(share_of(*done, total), line))
        }
        DictionaryState::Finishing { done, total } => {
            let share = share_of(*done, *total);
            Some(DownloadLine::Progress(
                share,
                format!(
                    "{prefix}{}",
                    text!(
                        "listen-getting-ready",
                        percent = format!("{:.0}", (share * 100.0).floor())
                    )
                ),
            ))
        }
        DictionaryState::Failed { message } => Some(DownloadLine::Error(message.clone())),
        DictionaryState::Ready | DictionaryState::NotDownloaded => None,
    }
}

fn pack_action(pack: &VoicePack) -> RowAction {
    match &pack.state {
        DictionaryState::Ready => RowAction::Remove(pack.id.clone()),
        DictionaryState::NotDownloaded => {
            RowAction::Download(pack.id.clone(), text!("listen-download"))
        }
        DictionaryState::Failed { .. } => {
            RowAction::Download(pack.id.clone(), text!("listen-try-again"))
        }
        DictionaryState::Downloading { .. } => RowAction::Stop(pack.id.clone()),
        DictionaryState::Finishing { .. } => RowAction::Nothing,
    }
}

pub fn speak_rows(settings: &SpeakSettings) -> Vec<SpeakRow> {
    settings.languages.iter().map(speak_row).collect()
}

fn speak_row(language: &SpeakLanguage) -> SpeakRow {
    let name = language_name(&language.language).to_owned();
    if let Some(voice) = &language.voice {
        return SpeakRow {
            language: language.language.clone(),
            spoken: text!(
                "settings-speak-voice-spoken",
                language = name.as_str(),
                voice = voice.name.as_str(),
                accent = voice.accent.as_str(),
                quality = voice.quality.label()
            ),
            name,
            line: DownloadLine::Plain(voice_label(voice)),
            action: RowAction::Change,
            sample: Some(voice.id.clone()),
            voices: false,
        };
    }
    let Some(offer) = &language.offer else {
        let line = DownloadLine::Plain(text!("listen-no-voices", language = name.as_str()));
        return SpeakRow {
            language: language.language.clone(),
            spoken: spoken_row(&name, &line),
            line,
            name,
            action: RowAction::Nothing,
            sample: None,
            voices: false,
        };
    };
    let quality = offer.quality.label();
    let line = download_line(offer, &format!("{quality} · "))
        .unwrap_or_else(|| DownloadLine::Plain(format!("{quality} · {}", size_label(offer.size))));
    let sample = (offer.state == DictionaryState::NotDownloaded)
        .then(|| {
            language
                .voices
                .iter()
                .find(|v| v.pack == offer.id)
                .map(|v| v.id.clone())
        })
        .flatten();
    SpeakRow {
        language: language.language.clone(),
        spoken: spoken_row(&name, &line),
        name,
        line,
        action: pack_action(offer),
        sample,
        voices: !language.voices.is_empty(),
    }
}

/// Without the full stop at the end, Orca reads the next row into the line.
fn spoken_row(name: &str, line: &DownloadLine) -> String {
    let line = spoken_line(line.text());
    let line = line.trim_end_matches('.');
    if line.contains(name) {
        text!("settings-speak-line-spoken", line = line)
    } else {
        text!("settings-speak-row-spoken", language = name, line = line)
    }
}

pub fn pack_name(settings: &SpeakSettings, pack: &str) -> (String, u64) {
    let size = settings
        .packs
        .iter()
        .find(|p| p.id == pack)
        .map_or(0, |p| p.size);
    let voices: Vec<&str> = settings
        .languages
        .iter()
        .flat_map(|l| l.voices.iter())
        .filter(|v| v.pack == pack)
        .map(|v| v.name.as_str())
        .collect();
    let name = match voices.as_slice() {
        [one] => (*one).to_owned(),
        _ => text!("settings-speak-the-natural-voices").to_owned(),
    };
    (name, size)
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CreditLine {
    pub text: String,
    pub licence: String,
    pub url: String,
    pub end: &'static str,
}

pub fn credit_line(credit: &VoiceCredit) -> CreditLine {
    CreditLine {
        text: text!(
            "listen-credit",
            voices = and_list(&credit.voices),
            source = credit.source.as_str()
        ),
        licence: credit.licence.clone(),
        url: credit.licence_url.clone(),
        end: text!("listen-credit-end"),
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct PickerRow {
    pub voice: VoiceOption,
    pub checked: bool,
    pub choosable: bool,
    pub line: Option<DownloadLine>,
    pub size: Option<String>,
    pub action: RowAction,
}

#[derive(Debug, Clone, PartialEq)]
pub struct PickerGroup {
    pub quality: VoiceQuality,
    pub title: &'static str,
    pub note: String,
    pub spoken: String,
    pub line: Option<DownloadLine>,
    pub action: RowAction,
    pub rows: Vec<PickerRow>,
}

pub fn picker_title(language: &str) -> String {
    text!("listen-picker-title", language = language_name(language))
}

pub fn picker_note(language: &str) -> String {
    text!("listen-picker-note", language = language_name(language))
}

pub fn picker_book_note(language: &str, title: &str, own: Option<&str>) -> String {
    match own {
        Some(voice) => text!(
            "listen-picker-note-own-voice",
            language = language_name(language),
            title = title,
            voice = voice
        ),
        None => text!(
            "listen-picker-note-book",
            language = language_name(language),
            title = title
        ),
    }
}

pub fn picker_voice_reads(title: &str, voice: &str) -> String {
    text!("listen-picker-voice-reads", voice = voice, title = title)
}

pub fn picker_narration_plays(title: &str) -> String {
    text!("listen-picker-narration-plays", title = title)
}

pub fn audiobook_voice_note(voice: &str) -> String {
    text!("listen-audiobook-voice-note", voice = voice)
}

pub fn picker_groups(
    language: &SpeakLanguage,
    packs: &[VoicePack],
    system: &str,
) -> Vec<PickerGroup> {
    let pack_of = |id: &str| packs.iter().find(|p| p.id == id);
    let current = language.voice.as_ref().map(|v| v.id.as_str());
    let mut groups = Vec::new();
    for quality in [VoiceQuality::Natural, VoiceQuality::Standard] {
        let voices: Vec<&VoiceOption> = language
            .voices
            .iter()
            .filter(|v| v.quality == quality)
            .collect();
        let Some(first) = voices.first() else {
            continue;
        };
        let group_pack = pack_of(&first.pack);
        let (note, spoken, line, action) = match quality {
            VoiceQuality::Natural => {
                let size = group_pack.map_or(String::new(), |p| size_label(p.size));
                let others: Vec<&str> = group_pack
                    .map(|p| {
                        p.languages
                            .iter()
                            .filter(|l| **l != language.language)
                            .map(|l| language_name(l))
                            .collect()
                    })
                    .unwrap_or_default();
                let ready = group_pack.is_some_and(|p| p.state == DictionaryState::Ready);
                let languages = and_list(&others);
                let note = if others.is_empty() {
                    size.clone()
                } else {
                    text!(
                        "listen-natural-note",
                        size = size.as_str(),
                        languages = languages.as_str()
                    )
                };
                let spoken = if ready {
                    text!("listen-picker-natural-ready-spoken").to_owned()
                } else if others.is_empty() {
                    text!("listen-picker-natural-alone-spoken", size = size.as_str())
                } else {
                    text!(
                        "listen-picker-natural-spoken",
                        size = size.as_str(),
                        languages = languages.as_str()
                    )
                };
                (
                    note,
                    spoken,
                    group_pack.and_then(|p| download_line(p, "")),
                    group_pack.map_or(RowAction::Nothing, pack_action),
                )
            }
            VoiceQuality::Standard => {
                let sizes: Vec<u64> = voices
                    .iter()
                    .filter_map(|v| pack_of(&v.pack))
                    .map(|p| p.size)
                    .collect();
                let sizes = size_range(&sizes);
                (
                    text!("listen-standard-note", sizes = sizes.as_str()),
                    text!("listen-picker-standard-spoken", sizes = sizes.as_str()),
                    None,
                    RowAction::Nothing,
                )
            }
        };
        let rows = voices
            .iter()
            .map(|voice| {
                let pack = pack_of(&voice.pack);
                let (line, size, row_action) = match quality {
                    VoiceQuality::Natural => (
                        voice
                            .prepares_ahead
                            .then(|| DownloadLine::Plain(prepares_ahead(system))),
                        None,
                        RowAction::Nothing,
                    ),
                    VoiceQuality::Standard => {
                        let state = pack.map(|p| &p.state);
                        let size = matches!(state, Some(DictionaryState::NotDownloaded))
                            .then(|| pack.map_or(String::new(), |p| size_label(p.size)));
                        (
                            pack.and_then(|p| download_line(p, "")),
                            size,
                            pack.map_or(RowAction::Nothing, pack_action),
                        )
                    }
                };
                PickerRow {
                    voice: (*voice).clone(),
                    checked: current == Some(voice.id.as_str()),
                    choosable: voice.ready,
                    line,
                    size,
                    action: row_action,
                }
            })
            .collect();
        groups.push(PickerGroup {
            quality,
            title: quality.label(),
            note,
            spoken,
            line,
            action,
            rows,
        });
    }
    groups
}

pub fn prepares_ahead(system: &str) -> String {
    text!("listen-prepares-ahead", system = system)
}

pub fn speak_note(system: &str) -> String {
    text!("listen-speak-note", system = system)
}

pub fn words_note() -> &'static str {
    text!("listen-words-note")
}

pub const SPEEDS: [f32; 6] = [0.75, 1.0, 1.25, 1.5, 1.75, 2.0];

pub fn chapter_left(seconds: Option<u32>) -> Option<String> {
    let seconds = seconds?;
    Some(if seconds < 60 {
        text!("listen-chapter-left-under-minute").to_owned()
    } else if seconds >= 3600 {
        text!(
            "listen-chapter-left-hours",
            hours = seconds / 3600,
            minutes = (seconds % 3600) / 60
        )
    } else {
        text!("listen-chapter-left-minutes", minutes = seconds / 60)
    })
}

pub fn player_left(state: &ryn_api::ListenState) -> Option<String> {
    match &state.status {
        ryn_api::ListenStatus::Failed(message) => Some(message.clone()),
        ryn_api::ListenStatus::Ended => Some(text!("reader-listen-ended").to_owned()),
        ryn_api::ListenStatus::Preparing => Some(text!("listen-preparing").to_owned()),
        _ => chapter_left(state.chapter_seconds_left),
    }
}

pub fn speed_label(speed: f32) -> String {
    let text = format!("{speed:.2}");
    let text = text.trim_end_matches('0').trim_end_matches('.');
    format!("{text}×")
}

pub fn offer_title(language: &str, pack: &VoicePack) -> String {
    text!(
        "listen-offer-title",
        quality = quality_key(pack.quality),
        language = language_name(language)
    )
}

pub fn quality_key(quality: VoiceQuality) -> &'static str {
    match quality {
        VoiceQuality::Natural => "natural",
        VoiceQuality::Standard => "standard",
    }
}

pub fn offer_size(pack: &VoicePack) -> String {
    size_label(pack.size)
}

pub fn offer_note(language: &str, pack: &VoicePack, system: &str) -> String {
    let others: Vec<&str> = pack
        .languages
        .iter()
        .filter(|l| **l != language)
        .map(|l| language_name(l))
        .collect();
    if others.is_empty() {
        text!("listen-offer-note", system = system)
    } else {
        text!(
            "listen-offer-note-adds",
            languages = and_list(&others),
            system = system
        )
    }
}

pub fn downloading_title(language: &str, pack: &VoicePack) -> String {
    text!(
        "listen-downloading-title",
        quality = quality_key(pack.quality),
        language = language_name(language)
    )
}

pub fn offer_pack(settings: SpeakSettings, language: &str, offered: &str) -> Option<VoicePack> {
    let rank = |pack: &VoicePack| match pack.state {
        DictionaryState::Ready => 0,
        DictionaryState::Downloading { .. } | DictionaryState::Finishing { .. } => 1,
        _ => 2,
    };
    settings
        .packs
        .into_iter()
        .filter(|pack| {
            pack.id == offered || (rank(pack) < 2 && pack.languages.iter().any(|l| l == language))
        })
        .min_by_key(|pack| (rank(pack), pack.id != offered))
}

pub fn offer_progress(pack: &VoicePack) -> Option<DownloadLine> {
    download_line(pack, "")
}

pub fn languages_by_books(libraries: Vec<Vec<ryn_api::FacetValue>>) -> Vec<String> {
    let mut counts: Vec<(String, u64)> = Vec::new();
    for value in libraries.into_iter().flatten() {
        match counts
            .iter_mut()
            .find(|(language, _)| *language == value.value)
        {
            Some((_, count)) => *count += u64::from(value.count),
            None => counts.push((value.value, u64::from(value.count))),
        }
    }
    counts.sort_by_key(|(_, count)| std::cmp::Reverse(*count));
    counts.into_iter().map(|(language, _)| language).collect()
}

pub fn other_languages(settings: &SpeakSettings) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    for language in settings.packs.iter().flat_map(|p| &p.languages) {
        let shown = settings.languages.iter().any(|l| &l.language == language);
        if !shown && !out.contains(language) {
            out.push(language.clone());
        }
    }
    out.sort_by_key(|l| ryn_api::language_name(l).to_owned());
    out
}

pub fn audiobook_line(state: &AudiobookState) -> Option<(String, Option<f32>)> {
    match state {
        AudiobookState::Creating { percent, .. } => Some((
            text!("listen-audiobook-creating", percent = *percent),
            Some(*percent as f32 / 100.0),
        )),
        AudiobookState::Ready { bytes, .. } => Some((
            text!("listen-audiobook-ready", size = size_label(*bytes)),
            None,
        )),
        AudiobookState::Failed { message, .. } => Some((
            text!("listen-audiobook-not-made", reason = message.as_str()),
            None,
        )),
        AudiobookState::None {
            kept: Some(percent),
            ..
        } => Some((text!("listen-audiobook-stopped", percent = *percent), None)),
        AudiobookState::None { kept: None, .. } => None,
    }
}

pub fn audiobook_detail(state: &AudiobookState) -> Option<String> {
    match state {
        AudiobookState::Creating {
            seconds_left: Some(seconds),
            ..
        } => Some(audiobook_left(*seconds)),
        AudiobookState::Creating {
            percent: 0,
            seconds_left: None,
            ..
        } => Some(text!("listen-audiobook-starting").to_owned()),
        AudiobookState::Ready { .. } => Some(text!("listen-audiobook-ready-note").to_owned()),
        AudiobookState::None { kept: Some(_), .. } => {
            Some(text!("listen-audiobook-stopped-note").to_owned())
        }
        _ => None,
    }
}

fn audiobook_left(seconds: u64) -> String {
    if seconds >= 3600 {
        text!(
            "listen-audiobook-left-hours",
            hours = seconds.saturating_add(1800) / 3600
        )
    } else {
        text!(
            "listen-audiobook-left-minutes",
            minutes = seconds.div_ceil(60).max(1)
        )
    }
}

/// The reader plays the narration of a book, and not its audiobook, until the user chooses a voice
/// for the book.
pub fn narration_hides_the_voice(detail: &ryn_api::BookDetail) -> bool {
    detail.narrated && detail.voice.chosen.is_none()
}

pub fn voice_that_narration_hides<'a>(
    detail: &ryn_api::BookDetail,
    audiobook: &'a AudiobookState,
) -> Option<&'a str> {
    match audiobook {
        AudiobookState::None {
            voice: Some(voice),
            automatic: true,
            ..
        }
        | AudiobookState::Failed {
            voice: Some(voice),
            automatic: true,
            ..
        } if narration_hides_the_voice(detail) => Some(&voice.id),
        _ => None,
    }
}

pub fn voice_sheet_note(kept: Option<(u32, &str)>) -> String {
    match kept {
        Some((percent, voice)) => text!(
            "listen-voice-sheet-note-kept",
            percent = percent,
            voice = voice
        ),
        None => text!("listen-voice-sheet-note").to_owned(),
    }
}

/// A live status: with the percent in it, a screen reader would speak each step.
pub fn spoken_audiobook(state: &AudiobookState) -> Option<String> {
    match state {
        AudiobookState::Creating { .. } => {
            Some(text!("listen-audiobook-creating-spoken").to_owned())
        }
        AudiobookState::Ready { bytes, .. } => Some(text!(
            "listen-audiobook-ready-spoken",
            size = size_label(*bytes)
        )),
        other => audiobook_line(other).map(|(line, _)| line),
    }
}

pub fn read_by(voice: &VoiceOption) -> String {
    text!("listen-read-by", voice = voice_label(voice))
}

pub fn create_audiobook_line(voice: Option<&VoiceOption>) -> String {
    voice.map_or_else(|| text!("listen-first-download-voice").to_owned(), read_by)
}

/// "Read by Heart" sounds like "by heart", so the spoken line says "voice:".
pub fn spoken_create_audiobook_line(voice: Option<&VoiceOption>, automatic: bool) -> String {
    match voice {
        Some(voice) if automatic => {
            text!("listen-voice-automatic-spoken", voice = spoken_voice(voice))
        }
        Some(voice) => text!("listen-voice-spoken", voice = spoken_voice(voice)),
        None => create_audiobook_line(voice),
    }
}

/// As a description, the line comes after a pause and sounds like another item.
pub fn spoken_create_audiobook_item(label: &str, line: &str) -> String {
    text!("listen-create-audiobook-spoken", label = label, line = line)
}

pub fn spoken_listen_item(voice: &VoiceOption, automatic: bool) -> String {
    spoken_create_audiobook_item(
        text!("book-menu-listen"),
        &spoken_create_audiobook_line(Some(voice), automatic),
    )
}

pub fn listen_item_line(
    narrated: bool,
    state: Option<&AudiobookState>,
) -> Option<(String, String)> {
    let voice = match state {
        Some(
            AudiobookState::None {
                voice: Some(voice),
                automatic,
                ..
            }
            | AudiobookState::Creating {
                voice: Some(voice),
                automatic,
                ..
            }
            | AudiobookState::Ready {
                book_voice: Some(voice),
                automatic,
                ..
            }
            | AudiobookState::Failed {
                voice: Some(voice),
                automatic,
                ..
            },
        ) => Some((voice, *automatic)),
        _ => None,
    };
    let chosen = voice.is_some_and(|(_, automatic)| !automatic);
    if narrated && !chosen {
        return Some((
            text!("listen-narration-line").to_owned(),
            spoken_create_audiobook_item(
                text!("book-menu-listen"),
                text!("listen-narration-spoken"),
            ),
        ));
    }
    let (voice, automatic) = voice?;
    Some((voice_label(voice), spoken_listen_item(voice, automatic)))
}

pub fn create_audiobook_label(state: &AudiobookState, admin: bool) -> &'static str {
    match state {
        AudiobookState::None { voices, .. } | AudiobookState::Failed { voices, .. }
            if admin && voices.len() > 1 =>
        {
            text!("listen-create-audiobook-ask")
        }
        _ => text!("listen-create-audiobook"),
    }
}

pub fn audiobook_remove_alert(title: &str, bytes: u64, system: &str) -> (String, String) {
    (
        text!("listen-audiobook-remove-title", title = title),
        text!(
            "listen-audiobook-remove-text",
            size = size_label(bytes),
            system = system
        ),
    )
}

#[cfg(test)]
#[path = "model_audiobook_item_tests.rs"]
mod audiobook_item_tests;
#[cfg(test)]
#[path = "model_listen_line_tests.rs"]
mod listen_line_tests;
#[cfg(test)]
#[path = "model_spoken_row_tests.rs"]
mod spoken_row_tests;
#[cfg(test)]
#[path = "model_tests.rs"]
mod tests;
