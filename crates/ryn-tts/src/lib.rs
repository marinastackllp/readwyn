//! Reads a book aloud with a neural voice that runs on this computer, with no network.
//!
//! `docs/information/listening.md` gives the rules. The parts:
//!
//! - [`catalog`]: the curated voices and their downloads.
//! - [`text`]: the sentences of a chapter, with their places in the canonical text.
//! - [`phonemes`]: text to sounds; [`espeak`]: espeak-ng as a separate program.
//! - [`engine`]: Kokoro and Piper on ONNX Runtime; [`pocket`]: Pocket TTS.
//! - [`audio`]: the Ogg Opus files, with the AI mark, and the resampler.
//! - [`cache`]: the audio cache with its size limit, and the folder of an audiobook.
//! - [`stretch`]: the speed of listening.
//! - [`output`]: the sound output.
//! - [`narrator`]: listening from a place in a book.
//! - [`audiobook`]: Create audiobook, and the speed of a voice on this computer.
//!
//! The crate has no UI dependency.

#![cfg_attr(not(test), warn(clippy::unwrap_used))]

pub mod audio;
pub mod audiobook;
pub mod cache;
pub mod catalog;
mod clips;
pub mod engine;
pub mod espeak;
mod espeak_data;
pub mod narrator;
pub mod numbers;
pub mod output;
pub mod phonemes;
pub mod pinyin;
pub mod pocket;
mod pronunciation_data;
pub mod samples;
pub mod stretch;
pub mod text;

/// An error of the engines. The text of `Phonemes`, `Engine`, and `Missing` is the text of
/// a phonemizer, of ONNX Runtime, or of the file system: it is for developers, and only
/// `Debug` shows it. `Display` gives the message for the user, which the player bar shows.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TtsError {
    Phonemes(String),
    Engine(String),
    Missing(String),
    /// A finished message, for example the text of an error that a loader gives: it
    /// shows as it is.
    Message(String),
}

impl std::fmt::Display for TtsError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            TtsError::Phonemes(_) => f.write_str(ryn_text::text!("tts-text-not-sounds")),
            TtsError::Engine(_) => f.write_str(ryn_text::text!("tts-voice-did-not-speak")),
            TtsError::Missing(_) => f.write_str(ryn_text::text!("tts-voice-not-here")),
            TtsError::Message(e) => f.write_str(e),
        }
    }
}

impl std::error::Error for TtsError {}

#[cfg(test)]
#[path = "lib_tests.rs"]
mod tests;
