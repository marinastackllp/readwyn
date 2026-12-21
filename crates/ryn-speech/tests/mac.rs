//! The macOS system speech. The voice tests and the muted speech test are silent and run
//! on a Mac host. `the_mac_speaks_until_a_stop` makes sound, so it is ignored: run it in
//! the VM with `--ignored`.

#![cfg(target_os = "macos")]

use std::time::{Duration, Instant};

use std::sync::Arc;

use ryn_speech::macos::MacSpeaker;
use ryn_speech::{Speaker, Speech};

#[test]
fn the_mac_has_voices_by_language_and_none_for_an_unknown_language() {
    let speaker = MacSpeaker::default();
    let french = speaker.voice_for("fr").expect("a French voice");
    assert!(french.language.starts_with("fr"), "{french:?}");
    assert_eq!(speaker.voice_for("xx"), None);
    assert!(speaker.default_language().is_some());
}

#[test]
fn without_a_mac_voice_for_the_language_the_default_voice_speaks() {
    let speech = Speech::new(Arc::new(MacSpeaker::default()));
    // No voice for an unknown language, nor for a text without a language: the system
    // default voice speaks.
    assert_eq!(speech.voice_for(Some("xx")), None);
    assert_eq!(speech.voice_for(None), None);
    // The language of the default voice is spoken by the default voice too.
    let default = MacSpeaker::default().default_language().unwrap();
    assert_eq!(speech.voice_for(Some(&default)), None);
    // A language with a voice that is not the default one gets that voice.
    let other = if default.starts_with("fr") {
        "de"
    } else {
        "fr"
    };
    let voice = speech.voice_for(Some(other)).expect("a voice");
    assert!(voice.language.starts_with(other), "{voice:?}");
}

#[test]
#[ignore = "on request, the speech checks: makes sound; run in the VM"]
fn the_mac_speaks_until_a_stop() {
    let speaker = MacSpeaker::default();
    let voice = speaker.voice_for("en").map(|v| v.id);
    speaker.start(
        "It was the best of times, it was the worst of times.",
        voice.as_deref(),
    );
    assert!(speaker.is_speaking());
    std::thread::sleep(Duration::from_millis(500));
    assert!(speaker.is_speaking(), "the speech goes on");
    speaker.stop();
    assert!(!speaker.is_speaking());
    std::thread::sleep(Duration::from_millis(300));
    assert!(!speaker.is_speaking(), "the speech stays stopped");
}

/// The speech ends by itself after the text, and `Speech::speak` returns then: the UI
/// puts the speak button back to rest when `speak` returns. Muted, so it makes no
/// sound. The VM's virtual sound device never ends a speech (AVSpeechSynthesizer says
/// that it speaks for as long as one waits), so this test runs on the host only.
#[test]
fn the_mac_speech_ends_after_the_text_and_speak_returns() {
    let speaker = MacSpeaker::muted();
    speaker.start("forlorn", None);
    assert!(speaker.is_speaking());
    let start = Instant::now();
    while speaker.is_speaking() {
        assert!(start.elapsed() < Duration::from_secs(10), "the speech ends");
        std::thread::sleep(Duration::from_millis(20));
    }
    let speech = Speech::new(Arc::new(MacSpeaker::muted()));
    let start = Instant::now();
    speech.speak("perfunctory", Some("en"));
    let took = start.elapsed();
    assert!(took < Duration::from_secs(10), "speak returns: {took:?}");
    assert!(
        took > Duration::from_millis(100),
        "the text was spoken: {took:?}"
    );
}
