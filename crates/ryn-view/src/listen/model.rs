//! What the screens of listening show (`docs/reading/listening.md`): the rows of Settings ›
//! Reading › Listen, the voice picker, the credits, the player bar, the offer of the
//! reader, and the line of Create audiobook. The boards are `SettingsSpeak`,
//! `SettingsSpeakPicker`, `ReaderListening`, `ReaderListenOffer`, and `BookAudiobook*`.

use ryn_api::server::size_label;
use ryn_api::{
    AudiobookState, DictionaryState, SpeakLanguage, SpeakSettings, VoiceCredit, VoiceOption,
    VoicePack, VoiceQuality, language_name,
};
use ryn_text::text;

use crate::download_line::DownloadLine;
use crate::format::{spoken_line, time_left};
use crate::settings::state::bytes_of;

/// The button of a row.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RowAction {
    /// "Change…": opens the voice picker of the language.
    Change,
    /// A button that starts the download of a pack, with its label: "Download", or "Try
    /// again" after a failure.
    Download(String, &'static str),
    /// "Stop" while the pack downloads.
    Stop(String),
    /// "Remove…" of a ready pack.
    Remove(String),
    Nothing,
}

/// One language of the Speak section.
#[derive(Debug, Clone, PartialEq)]
pub struct SpeakRow {
    pub language: String,
    /// "English".
    pub name: String,
    /// The line under the name.
    pub line: DownloadLine,
    /// What a screen reader hears of the row: its language and its line, as a sentence
    /// ("English: Natural, 330 MB.").
    pub spoken: String,
    pub action: RowAction,
    /// The voice whose sample the play button plays. `None`: no play button.
    pub sample: Option<String>,
    /// The row has "Voices…" before its button: it opens the voice picker of a language
    /// that has voices but no ready voice. A row with a voice opens it with "Change…".
    pub voices: bool,
}

/// "Heart · Natural".
pub fn voice_label(voice: &VoiceOption) -> String {
    format!("{} · {}", voice.name, voice.quality.label())
}

/// The label of the voice chip of the player bar: the voice that reads ("Heart ·
/// Natural"), or "Narration" while the book's own narration plays
/// (`ReaderNarration.dc.html`).
pub fn chip_label(state: &ryn_api::ListenState) -> String {
    match &state.voice {
        Some(voice) if !state.narration => voice_label(voice),
        _ if state.narration => text!("listen-narration").to_owned(),
        _ => String::new(),
    }
}

/// What a screen reader hears of a voice: its name, its accent, and its quality ("Emma,
/// British, Natural"). Every spoken place of the player bar and of the book menu says this
/// name, so that the chip ("Emma · Natural") and the voice menu ("Emma British") match.
pub fn spoken_voice(voice: &VoiceOption) -> String {
    text!(
        "listen-voice-name-spoken",
        voice = voice.name.as_str(),
        accent = voice.accent.as_str(),
        quality = voice.quality.label()
    )
}

/// What a screen reader hears of a voice of the player bar: its spoken name, and
/// "(Automatic)" after it if the book has no voice of its own (`automatic`), as Edit
/// details says. The voice chip and the item of the voice menu say the same.
pub fn spoken_voice_choice(voice: &VoiceOption, automatic: bool) -> String {
    if automatic {
        text!("listen-voice-automatic", voice = spoken_voice(voice))
    } else {
        spoken_voice(voice)
    }
}

/// What a screen reader hears of the voice that reads: its spoken name ("Emma, British,
/// Natural"), or "Narration" while the book's own narration plays.
pub fn spoken_voice_of(state: &ryn_api::ListenState) -> String {
    match &state.voice {
        Some(voice) if !state.narration => spoken_voice(voice),
        _ => chip_label(state),
    }
}

/// What a screen reader hears of the voice chip: the spoken name of the voice, and
/// "(Automatic)" if the book has no voice of its own ("Heart, American, Natural
/// (Automatic)"), as Edit details says. Otherwise the automatic voice sounds like the voice
/// of the book.
pub fn spoken_chip_label(state: &ryn_api::ListenState) -> String {
    match &state.voice {
        Some(voice) if !state.narration => spoken_voice_choice(voice, state.automatic),
        _ => chip_label(state),
    }
}

/// The sizes of a group of downloads: "63 MB", or "63–64 MB" if their labels differ.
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

/// "A", "A and B", "A, B and C".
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

/// The line of a pack that downloads, or `None` for a pack that does not. `prefix` goes
/// first ("Natural · ").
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

/// The button of a pack that is not ready.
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

/// The rows of the Speak section, in the order of the backend.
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
            // The drawn line names no accent, and it does not tell the British voice. The
            // spoken row says it, as the voice picker names the voice.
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

/// What a screen reader hears of the row of a language without a voice. A line that names
/// the language already ("No voices for Tamil yet.") is said alone. Without the full stop,
/// Orca reads the next row into the line.
fn spoken_row(name: &str, line: &DownloadLine) -> String {
    let line = spoken_line(line.text());
    let line = line.trim_end_matches('.');
    if line.contains(name) {
        text!("settings-speak-line-spoken", line = line)
    } else {
        text!("settings-speak-row-spoken", language = name, line = line)
    }
}

/// The name of the download `pack` in the alert of "Remove…", and its size: "the Natural
/// voices" for a download of several voices, the name of its voice for one voice.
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

/// A credit under the list: its text, then a link to its licence, then its end: the full
/// stop of the language ("." in English, "。" in Japanese, `listen-credit-end`).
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

/// One voice of the picker.
#[derive(Debug, Clone, PartialEq)]
pub struct PickerRow {
    pub voice: VoiceOption,
    /// The voice that speaks the language now.
    pub checked: bool,
    /// True if a click chooses it: the voice is ready.
    pub choosable: bool,
    /// "Slower on this Mac: can pause while it prepares", or the progress of the download
    /// of the voice.
    pub line: Option<DownloadLine>,
    /// The size before the button of a voice that is not downloaded: "63 MB".
    pub size: Option<String>,
    pub action: RowAction,
}

/// One group of the picker: Natural or Standard.
#[derive(Debug, Clone, PartialEq)]
pub struct PickerGroup {
    pub quality: VoiceQuality,
    pub title: &'static str,
    /// "92 MB · also adds French, Spanish and Portuguese", or "63 MB for each voice".
    pub note: String,
    /// The name of the group for a screen reader, with what its download holds: "Natural
    /// voices: one download of 92 MB that also adds French, Spanish and Portuguese". The
    /// title and the note alone say "Natural" and a run of sizes without their voices.
    pub spoken: String,
    /// The progress of the download of the group (Natural), if it downloads.
    pub line: Option<DownloadLine>,
    /// The button of the download of the group (Natural): Remove…, Download, or Stop.
    pub action: RowAction,
    pub rows: Vec<PickerRow>,
}

pub fn picker_title(language: &str) -> String {
    text!("listen-picker-title", language = language_name(language))
}

pub fn picker_note(language: &str) -> String {
    text!("listen-picker-note", language = language_name(language))
}

/// The note of the picker over the reader of the book `title`: with `own`, the name of the
/// ready voice of its own of the book, which the picker does not change
/// (`ReaderVoicePicker.dc.html`).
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

/// The note of the voice menu of the player bar and of the Voice field of Edit details
/// while the book has an audiobook in `voice` ("Heart"): the reader plays it only in that
/// voice (`ReaderListeningVoiceAudiobook.dc.html`).
pub fn audiobook_voice_note(voice: &str) -> String {
    text!("listen-audiobook-voice-note", voice = voice)
}

/// The groups of the picker of `language`, with the state of each pack of `packs`.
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
                // A group whose voices are downloaded says that they are ready, without the
                // size of a download ("one download of 123 MB" for voices that are on the
                // computer).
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

/// The line of a natural voice that prepares the text ahead. `system` is the value of
/// `$system`: "mac", "windows", or "linux" (`docs/ui/text.md`, "Arguments").
pub fn prepares_ahead(system: &str) -> String {
    text!("listen-prepares-ahead", system = system)
}

/// The note of the Speak section.
pub fn speak_note(system: &str) -> String {
    text!("listen-speak-note", system = system)
}

/// The note on looked-up words under the list.
pub fn words_note() -> &'static str {
    text!("listen-words-note")
}

// The player bar.

/// The speeds of the speed menu.
pub const SPEEDS: [f32; 6] = [0.75, 1.0, 1.25, 1.5, 1.75, 2.0];

/// "14 min left in chapter".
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

/// The text of the slot of the time left in the player bar: the error, the end of the
/// book, "Preparing the voice…" while the audio of the sentence is not ready, else the
/// time left in the chapter.
pub fn player_left(state: &ryn_api::ListenState) -> Option<String> {
    match &state.status {
        ryn_api::ListenStatus::Failed(message) => Some(message.clone()),
        ryn_api::ListenStatus::Ended => Some(text!("reader-listen-ended").to_owned()),
        ryn_api::ListenStatus::Preparing => Some(text!("listen-preparing").to_owned()),
        _ => chapter_left(state.chapter_seconds_left),
    }
}

/// "1×", "0.75×", "1.5×".
pub fn speed_label(speed: f32) -> String {
    let text = format!("{speed:.2}");
    let text = text.trim_end_matches('0').trim_end_matches('.');
    format!("{text}×")
}

// The offer of the reader.

/// "Listen with a natural English voice?"
pub fn offer_title(language: &str, pack: &VoicePack) -> String {
    text!(
        "listen-offer-title",
        quality = quality_key(pack.quality),
        language = language_name(language)
    )
}

/// The key of a quality for the selector of a message.
pub fn quality_key(quality: VoiceQuality) -> &'static str {
    match quality {
        VoiceQuality::Natural => "natural",
        VoiceQuality::Standard => "standard",
    }
}

pub fn offer_size(pack: &VoicePack) -> String {
    size_label(pack.size)
}

/// "It reads on this Mac with no network, and adds French, Spanish and Portuguese."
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

/// "Downloading a natural English voice"
pub fn downloading_title(language: &str, pack: &VoicePack) -> String {
    text!(
        "listen-downloading-title",
        quality = quality_key(pack.quality),
        language = language_name(language)
    )
}

/// The progress line of the offer while its pack downloads: "40 of 92 MB · about 1 min
/// left", with the share of the bar.
pub fn offer_progress(pack: &VoicePack) -> Option<DownloadLine> {
    download_line(pack, "")
}

/// The languages of the books of all libraries, the language with the most books first:
/// the rows of Settings › Reading › Listen (`SettingsSpeak.dc.html`). Equal counts keep
/// the order of the libraries.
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

/// The languages that "Another language…" offers: each language of a download that has
/// no row yet, by its name.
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

// Create audiobook.

/// The line of the book screen and the share of its bar: "Creating audiobook · 34%",
/// "Audiobook ready · 290 MB", "Audiobook stopped at 12%". `None` without an audiobook.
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
        AudiobookState::Failed { message } => Some((message.clone(), None)),
        AudiobookState::None {
            kept: Some(percent),
            ..
        } => Some((text!("listen-audiobook-stopped", percent = *percent), None)),
        AudiobookState::None { kept: None, .. } => None,
    }
}

/// The muted line of the block under the cover, under its bar or its buttons
/// (`BookAudiobookCreating.dc.html`, `BookAudiobookReady.dc.html`,
/// `BookAudiobookStopped.dc.html`): "Starting…" before the voice spoke a sentence, then
/// the time left; where a ready audiobook plays; that a stopped one keeps its audio.
pub fn audiobook_detail(state: &AudiobookState) -> Option<String> {
    match state {
        AudiobookState::Creating {
            seconds_left: Some(seconds),
            ..
        } => Some(audiobook_left(*seconds)),
        AudiobookState::Creating {
            percent: 0,
            seconds_left: None,
        } => Some(text!("listen-audiobook-starting").to_owned()),
        AudiobookState::Ready { .. } => Some(text!("listen-audiobook-ready-note").to_owned()),
        AudiobookState::None { kept: Some(_), .. } => {
            Some(text!("listen-audiobook-stopped-note").to_owned())
        }
        _ => None,
    }
}

/// "About 6 h left", "About 13 min left": hours to the nearest hour, minutes rounded up.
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

/// The note of the sheet "Create audiobook" (`BookAudiobookVoice.dc.html`). With `kept`
/// (the percent and the name of the voice of a stopped run), it says that another voice
/// removes that audio (`docs/reading/listening.md`, section 9).
pub fn voice_sheet_note(kept: Option<(u32, &str)>) -> String {
    match kept {
        // A stopped run kept `percent` of the book in `voice`: another voice removes it.
        Some((percent, voice)) => text!(
            "listen-voice-sheet-note-kept",
            percent = percent,
            voice = voice
        ),
        None => text!("listen-voice-sheet-note").to_owned(),
    }
}

/// What a screen reader hears of the line of an audiobook, as a live status: while the app
/// makes it, only that it makes it (the meter says the percent; a status with the percent
/// would speak each step), then the end, with the size and the button that plays it, or the
/// failure.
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

/// The line under "Create audiobook" in the menu: "Read by Heart · Natural".
pub fn read_by(voice: &VoiceOption) -> String {
    text!("listen-read-by", voice = voice_label(voice))
}

/// The second line of "Create audiobook": the voice that reads it, or the step that
/// is missing if no voice of the book's language is ready.
pub fn create_audiobook_line(voice: Option<&VoiceOption>) -> String {
    voice.map_or_else(|| text!("listen-first-download-voice").to_owned(), read_by)
}

/// What a screen reader hears of the second line of "Create audiobook": the voice, named as
/// a voice with its spoken name ("voice: Emma, British, Natural", [`spoken_voice`]), and
/// "(Automatic)" after it if the book has no voice of its own (`automatic`, as Edit details
/// says). "Read by Emma" sounds like the voice of the book, and "Read by Heart" like "by
/// heart".
pub fn spoken_create_audiobook_line(voice: Option<&VoiceOption>, automatic: bool) -> String {
    match voice {
        Some(voice) if automatic => {
            text!("listen-voice-automatic-spoken", voice = spoken_voice(voice))
        }
        Some(voice) => text!("listen-voice-spoken", voice = spoken_voice(voice)),
        None => create_audiobook_line(voice),
    }
}

/// The name of the item "Create audiobook" for a screen reader: its label and its second
/// line in one name, as the other items of the menu say theirs ("Fetch metadata From Open
/// Library and Google Books"). As a description, the line comes after a pause, and sounds
/// like another item.
pub fn spoken_create_audiobook_item(label: &str, line: &str) -> String {
    text!("listen-create-audiobook-spoken", label = label, line = line)
}

/// The name of the item "Listen" of the menu of a book for a screen reader: its label and
/// the voice that reads, named as a voice, with "(Automatic)" after it if the book has no
/// voice of its own ("Listen, voice: Heart, American, Natural (Automatic)"), as "Create
/// audiobook" says it. The screen shows "Heart · Natural" under "Listen"
/// (`BookMenu.dc.html`): "Listen, Heart · Natural" sounds like the voice of the book.
pub fn spoken_listen_item(voice: &VoiceOption, automatic: bool) -> String {
    spoken_create_audiobook_item(
        text!("book-menu-listen"),
        &spoken_create_audiobook_line(Some(voice), automatic),
    )
}

/// The second line of the item "Listen" of the menu of a book (`BookMenu.dc.html`), and the
/// name of the item for a screen reader. A book whose reading file has a recorded narration
/// (`narrated`) plays it, unless the user chose a voice for the book that is ready here
/// (`docs/reading/listening.md`): the line says "Narration · From the book", and a screen reader
/// hears "Listen, Narration, from the book". Else the voice that reads: "Heart · Natural"
/// ([`spoken_listen_item`]). `None` without a narration before the audiobook state of the
/// book (`state`) loads, or without a ready voice.
pub fn listen_item_line(
    narrated: bool,
    state: Option<&AudiobookState>,
) -> Option<(String, String)> {
    let voice = match state {
        Some(AudiobookState::None {
            voice: Some(voice),
            automatic,
            ..
        }) => Some((voice, *automatic)),
        _ => None,
    };
    // A voice of the book's own choice reads in place of the narration.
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

/// The label of the item of the "…" menu: "Create audiobook…" when it asks for the
/// voice (more than one ready voice of the book's language), else "Create audiobook".
pub fn create_audiobook_label(state: &AudiobookState) -> &'static str {
    match state {
        AudiobookState::None { voices, .. } if voices.len() > 1 => {
            text!("listen-create-audiobook-ask")
        }
        _ => text!("listen-create-audiobook"),
    }
}

/// The title and the text of the alert of "Remove…" of an audiobook.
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
