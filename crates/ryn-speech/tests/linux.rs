//! The speech of a Linux system, through speech-dispatcher. The tests need the service
//! with its espeak-ng module (the packages `speech-dispatcher` and
//! `speech-dispatcher-espeak-ng`) and a sound card; `docs/platforms/linux.md`, "The Linux VMs",
//! gives the check setup of the Linux VM. The muted tests speak at the lowest volume.
//! `linux_speaks_until_a_stop` makes sound, so it is ignored: run it in the Linux VM with
//! `--ignored`.
//!
//! On the build server, the tests run in the Incus desktop VM `readwyn-linux-desktop`,
//! whose setup (`tools/linux-driver/guest/setup-vm.sh`) installs the same speech setup with
//! the ALSA dummy card. Build the binary in the work container (`tools/readwyn-linux box
//! cargo test -p ryn-speech --test linux --no-run`), copy it into the VM (`incus file pull`,
//! then `tools/readwyn-linux box up` and `incus file push --uid 1000`), and run it in the
//! desktop session: `tools/readwyn-linux box run --wait BINARY --test-threads=1`, and again
//! with `--ignored`. A work container and the robots VM have no sound card, so the timing
//! tests fail there.

#![cfg(target_os = "linux")]

use std::sync::Arc;
use std::time::{Duration, Instant};

use ryn_speech::linux::SpeechDispatcher;
use ryn_speech::{Speaker, Speech};

#[test]
fn linux_has_voices_by_language_and_none_for_an_unknown_language() {
    let speaker = SpeechDispatcher::default();
    let french = speaker.voice_for("fr").expect("a French voice");
    assert!(french.language.starts_with("fr"), "{french:?}");
    assert_eq!(speaker.voice_for("xx"), None);
    assert!(speaker.default_language().is_some());
    assert!(
        speaker.voices().iter().any(|v| v.language == "en-GB"),
        "a British voice with a BCP 47 tag"
    );
}

#[test]
fn without_a_linux_voice_for_the_language_the_default_voice_speaks() {
    let speech = Speech::new(Arc::new(SpeechDispatcher::default()));
    assert_eq!(speech.voice_for(Some("xx")), None);
    assert_eq!(speech.voice_for(None), None);
    let default = SpeechDispatcher::default().default_language().unwrap();
    assert_eq!(speech.voice_for(Some(&default)), None);
    let other = if default.starts_with("fr") {
        "de"
    } else {
        "fr"
    };
    let voice = speech.voice_for(Some(other)).expect("a voice");
    assert!(voice.language.starts_with(other), "{voice:?}");
}

#[test]
fn a_missing_service_has_no_voices_and_says_nothing() {
    let speaker = SpeechDispatcher::at("/nonexistent/speech-dispatcher/speechd.sock");
    let start = Instant::now();
    assert!(speaker.voices().is_empty());
    assert_eq!(speaker.voice_for("en"), None);
    speaker.start("forlorn", None);
    assert!(!speaker.is_speaking());
    let speech = Speech::new(Arc::new(speaker));
    speech.speak("forlorn", Some("en"));
    assert!(
        start.elapsed() < Duration::from_secs(1),
        "{:?}",
        start.elapsed()
    );
}

#[test]
fn the_muted_linux_speech_speaks_until_a_stop() {
    speaks_until_a_stop(&SpeechDispatcher::muted());
}

#[test]
#[ignore = "on request, the speech checks: makes sound; run in the Linux VM"]
fn linux_speaks_until_a_stop() {
    speaks_until_a_stop(&SpeechDispatcher::default());
}

fn speaks_until_a_stop(speaker: &SpeechDispatcher) {
    let voice = speaker.voice_for("en").map(|v| v.id);
    speaker.start(
        "It was the best of times, it was the worst of times, it was the age of wisdom, \
         it was the age of foolishness, it was the epoch of belief.",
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
/// puts the speak button back to rest when `speak` returns.
#[test]
fn the_linux_speech_ends_after_the_text_and_speak_returns() {
    let speaker = SpeechDispatcher::muted();
    speaker.start("forlorn", None);
    assert!(speaker.is_speaking());
    let start = Instant::now();
    while speaker.is_speaking() {
        assert!(start.elapsed() < Duration::from_secs(10), "the speech ends");
        std::thread::sleep(Duration::from_millis(20));
    }
    let speech = Speech::new(Arc::new(SpeechDispatcher::muted()));
    let start = Instant::now();
    speech.speak("perfunctory", Some("en"));
    let took = start.elapsed();
    assert!(took < Duration::from_secs(10), "speak returns: {took:?}");
    assert!(
        took > Duration::from_millis(100),
        "the text was spoken: {took:?}"
    );
}
