//! The speech of Windows (`Windows.Media.SpeechSynthesis`). The voice tests are silent and
//! run in the job of `tools/readwyn-windows test`. The speech tests play through the audio
//! device of the desktop session, so they are ignored: run them in a Windows VM with
//! `--ignored` (`docs/platforms/vm-windows.md`, "Known traps", "Sound in a VM").

#![cfg(windows)]

use std::sync::Arc;
use std::time::{Duration, Instant};

use ryn_speech::windows::WindowsSpeaker;
use ryn_speech::{Speaker, Speech};

#[test]
fn windows_has_an_english_voice_and_none_for_an_unknown_language() {
    let speaker = WindowsSpeaker::default();
    let english = speaker.voice_for("en").expect("an English voice");
    assert!(english.language.starts_with("en"), "{english:?}");
    assert_eq!(speaker.voice_for("xx"), None);
    assert!(speaker.default_language().is_some());
}

#[test]
fn without_a_windows_voice_for_the_language_the_default_voice_speaks() {
    let speech = Speech::new(Arc::new(WindowsSpeaker::default()));
    assert_eq!(speech.voice_for(Some("xx")), None);
    assert_eq!(speech.voice_for(None), None);
    let default = WindowsSpeaker::default().default_language().unwrap();
    assert_eq!(speech.voice_for(Some(&default)), None);
}

#[test]
#[ignore = "on request, the speech checks: plays through the audio device; run in a test VM"]
fn windows_speaks_until_a_stop() {
    let speaker = WindowsSpeaker::default();
    let voice = speaker.voice_for("en").map(|v| v.id);
    speaker.start(
        "It was the best of times, it was the worst of times.",
        voice.as_deref(),
    );
    assert!(speaker.is_speaking());
    std::thread::sleep(Duration::from_millis(800));
    assert!(speaker.is_speaking(), "the speech goes on");
    speaker.stop();
    let start = Instant::now();
    while speaker.is_speaking() {
        assert!(start.elapsed() < Duration::from_secs(2), "the stop ends it");
        std::thread::sleep(Duration::from_millis(20));
    }
    std::thread::sleep(Duration::from_millis(300));
    assert!(!speaker.is_speaking(), "the speech stays stopped");
}

/// The speech ends by itself after the text, and `Speech::speak` returns then: the UI puts
/// the speak button back to rest when `speak` returns. Muted, so it makes no sound.
#[test]
#[ignore = "on request, the speech checks: plays through the audio device; run in a test VM"]
fn windows_speech_ends_after_the_text_and_speak_returns() {
    let speaker = WindowsSpeaker::muted();
    speaker.start("forlorn", None);
    assert!(speaker.is_speaking());
    let start = Instant::now();
    while speaker.is_speaking() {
        assert!(start.elapsed() < Duration::from_secs(10), "the speech ends");
        std::thread::sleep(Duration::from_millis(20));
    }
    let speech = Speech::new(Arc::new(WindowsSpeaker::muted()));
    let start = Instant::now();
    speech.speak("perfunctory", Some("en"));
    let took = start.elapsed();
    assert!(took < Duration::from_secs(10), "speak returns: {took:?}");
    assert!(
        took > Duration::from_millis(100),
        "the text was spoken: {took:?}"
    );
}
