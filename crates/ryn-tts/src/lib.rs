//! Reads a book aloud with a neural voice that runs on this computer, with no network.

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

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TtsError {
    Phonemes(String),
    Engine(String),
    Missing(String),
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
