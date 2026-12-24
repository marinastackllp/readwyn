use std::thread;
use std::time::Instant;

use super::*;

fn fake() -> Arc<FakeSpeaker> {
    Arc::new(FakeSpeaker::new(
        &[
            ("fr-FR.Thomas", "fr-FR"),
            ("en-GB.Daniel", "en-GB"),
            ("de-DE.Anna", "de-DE"),
        ],
        "en-US",
    ))
}

fn speaking(
    speech: &Arc<Speech>,
    fake: &Arc<FakeSpeaker>,
    text: &'static str,
    language: Option<&'static str>,
) -> thread::JoinHandle<()> {
    let before = fake.started().len();
    let s = speech.clone();
    let handle = thread::spawn(move || s.begin(|| ()).speak(text, language));
    let start = Instant::now();
    while fake.started().len() == before {
        assert!(
            start.elapsed() < Duration::from_secs(5),
            "the speech starts"
        );
        thread::sleep(Duration::from_millis(1));
    }
    handle
}

fn joins_soon(handle: thread::JoinHandle<()>) {
    let start = Instant::now();
    while !handle.is_finished() {
        assert!(
            start.elapsed() < Duration::from_secs(5),
            "the speech returns"
        );
        thread::sleep(Duration::from_millis(1));
    }
    handle.join().unwrap();
}

#[test]
fn a_text_is_spoken_in_a_voice_of_its_language() {
    let fake = fake();
    let speech = Arc::new(Speech::new(fake.clone()));
    let handle = speaking(&speech, &fake, "forlornness", Some("fr"));
    fake.finish();
    joins_soon(handle);
    assert_eq!(
        fake.started(),
        vec![("forlornness".to_owned(), Some("fr-FR.Thomas".to_owned()))]
    );
}

#[test]
fn the_default_voice_speaks_its_own_language() {
    let speech = Speech::new(fake());
    assert_eq!(speech.voice_for(Some("en")), None);
    assert_eq!(speech.voice_for(Some("en-US")), None);
    assert_eq!(
        speech.voice_for(Some("en-GB")).map(|v| v.id),
        Some("en-GB.Daniel".to_owned())
    );
    assert_eq!(
        speech.voice_for(Some("de")).map(|v| v.id),
        Some("de-DE.Anna".to_owned())
    );
}

#[test]
fn without_a_voice_for_the_language_the_default_voice_speaks() {
    let fake = fake();
    let speech = Arc::new(Speech::new(fake.clone()));
    assert_eq!(speech.voice_for(Some("ta")), None);
    assert_eq!(speech.voice_for(None), None);
    assert_eq!(speech.voice_for(Some(" ")), None);
    let handle = speaking(&speech, &fake, "பொன்னியின்", Some("ta"));
    fake.finish();
    joins_soon(handle);
    assert_eq!(fake.started(), vec![("பொன்னியின்".to_owned(), None)]);
}

#[test]
fn a_speech_returns_when_it_ends() {
    let fake = fake();
    let speech = Arc::new(Speech::new(fake.clone()));
    let handle = speaking(&speech, &fake, "forlorn", None);
    thread::sleep(POLL * 2);
    assert!(!handle.is_finished(), "the speech goes on");
    fake.finish();
    joins_soon(handle);
    assert_eq!(fake.stops(), 0);
}

#[test]
fn a_stop_stops_the_speech_and_the_speech_returns() {
    let fake = fake();
    let speech = Arc::new(Speech::new(fake.clone()));
    let handle = speaking(&speech, &fake, "forlorn", None);
    speech.stop(|| ());
    joins_soon(handle);
    assert_eq!(fake.stops(), 1);
    assert!(!fake.is_speaking());
}

#[test]
fn a_new_speech_ends_the_one_that_goes_on() {
    let fake = fake();
    let speech = Arc::new(Speech::new(fake.clone()));
    let first = speaking(&speech, &fake, "gave up", None);
    let second = speaking(&speech, &fake, "gave", None);
    joins_soon(first);
    assert!(!second.is_finished(), "the new speech goes on");
    speech.stop(|| ());
    joins_soon(second);
    assert_eq!(
        fake.started()
            .into_iter()
            .map(|(t, _)| t)
            .collect::<Vec<_>>(),
        ["gave up", "gave"]
    );
}

#[test]
fn a_stop_without_speech_does_nothing_harmful() {
    let fake = fake();
    let speech = Speech::new(fake.clone());
    speech.stop(|| ());
    assert!(!fake.is_speaking());
    assert!(fake.started().is_empty());
}

#[test]
fn a_region_gets_a_voice_of_that_region_even_with_a_default_of_the_language() {
    let fake = Arc::new(FakeSpeaker::new(
        &[
            ("en-IN.Rishi", "en-IN"),
            ("en-GB.Daniel", "en-GB"),
            ("en-AU.Karen", "en-AU"),
            ("en-US.Samantha", "en-US"),
        ],
        "en-IN",
    ));
    let speech = Speech::new(fake);
    assert_eq!(
        speech.voice_for(Some("en-AU")).map(|v| v.id),
        Some("en-AU.Karen".into())
    );
    assert_eq!(
        speech.voice_for(Some("en_gb")).map(|v| v.id),
        Some("en-GB.Daniel".into())
    );
    assert_eq!(speech.voice_for(Some("en-IN")), None);
    assert_eq!(speech.voice_for(Some("en")), None);
}

#[test]
fn a_region_without_a_voice_falls_back_to_the_default_voice() {
    let fake = Arc::new(FakeSpeaker::new(&[("en-US.Samantha", "en-US")], "en-IN"));
    let speech = Speech::new(fake);
    assert_eq!(speech.voice_for(Some("en-CA")), None);
    assert!(!speech.has_voice("en-CA"));
    assert!(speech.has_voice("en-US"));
}

#[test]
fn a_region_without_a_voice_never_gets_a_default_voice_of_another_language() {
    let fake = Arc::new(FakeSpeaker::new(
        &[("de-DE.Anna", "de-DE"), ("en-US.Samantha", "en-US")],
        "de-DE",
    ));
    let speech = Arc::new(Speech::new(fake.clone()));
    let handle = speaking(&speech, &fake, "forlornness", Some("en-GB"));
    fake.finish();
    joins_soon(handle);
    assert_eq!(
        fake.started(),
        vec![("forlornness".to_owned(), Some("en-US.Samantha".to_owned()))]
    );
    assert_eq!(speech.voice_for(Some("fr-CA")), None);
    assert_eq!(speech.voice_for(Some("de-AT")), None);
}

#[test]
fn the_varieties_of_a_language_are_the_regions_of_its_voices() {
    let fake = Arc::new(FakeSpeaker::new(
        &[
            ("a", "en-US"),
            ("b", "en-GB"),
            ("c", "en_AU"),
            ("d", "en-US"),
            ("e", "fr-CA"),
            ("f", "en"),
        ],
        "en-IN",
    ));
    let speech = Speech::new(fake);
    assert_eq!(speech.varieties("en"), ["en-AU", "en-GB", "en-US"]);
    assert_eq!(speech.varieties("fr"), ["fr-CA"]);
    assert!(speech.varieties("ta").is_empty());
}

#[test]
fn languages_compare_by_their_primary_tag() {
    assert!(same_language("en", "en-GB"));
    assert!(same_language("EN_us", "en"));
    assert!(!same_language("en", "eng"));
    assert!(!same_language("", ""));
}
