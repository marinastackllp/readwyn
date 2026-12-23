#[path = "../support/mod.rs"]
mod support;

use std::sync::Arc;
use std::thread;
use std::time::{Duration, Instant};

use ryn_api::calls::*;
use ryn_api::{BookEdit, BookId, BookVoice, LibraryId, VoiceSource, WordBook};
use ryn_core::{Core, Services};
use ryn_speech::FakeSpeaker;
use support::Env;

const DUNE: BookId = BookId(1);
const ARAM: BookId = BookId(9);

fn core(env: &Env, speaker: &Arc<FakeSpeaker>) -> Arc<Core> {
    Arc::new(
        Core::new(
            env.paths.clone(),
            Services {
                clock: Arc::new(ryn_store::SystemClock),
                secrets: env.secrets.clone(),
                http: env.http.clone(),
                metadata_sources: Vec::new(),
                sync_services: Vec::new(),
                dictionaries: ryn_dict::Dictionaries::default(),
                speaker: speaker.clone(),
            },
        )
        .unwrap(),
    )
}

fn library(env: &Env, core: &Core) -> LibraryId {
    env.calibre_library();
    core.import_calibre(None).unwrap().library.id
}

fn spoken(
    core: &Arc<Core>,
    speaker: &Arc<FakeSpeaker>,
    text: &str,
    book: Option<WordBook>,
) -> Option<String> {
    let before = speaker.started().len();
    let handle = {
        let (core, text) = (core.clone(), text.to_owned());
        thread::spawn(move || core.speak(&text, book.as_ref()))
    };
    let start = Instant::now();
    while speaker.started().len() == before {
        assert!(
            start.elapsed() < Duration::from_secs(5),
            "the speech starts"
        );
        thread::sleep(Duration::from_millis(1));
    }
    speaker.finish();
    handle.join().unwrap().unwrap();
    let (said, voice) = speaker.started().pop().unwrap();
    assert_eq!(said, text);
    voice
}

fn voices(tamil: bool) -> Arc<FakeSpeaker> {
    let mut voices = vec![("fr-FR.Thomas", "fr-FR")];
    if tamil {
        voices.push(("ta-IN.Vani", "ta-IN"));
    }
    Arc::new(FakeSpeaker::new(&voices, "en-US"))
}

#[test]
fn a_term_is_spoken_in_the_language_of_its_book() {
    let env = Env::new();
    let speaker = voices(true);
    let core = core(&env, &speaker);
    let library = library(&env, &core);
    let aram = WordBook {
        library: library.clone(),
        book: ARAM,
    };
    assert_eq!(
        spoken(&core, &speaker, "அறம்", Some(aram)).as_deref(),
        Some("ta-IN.Vani")
    );
    let dune = WordBook {
        library,
        book: DUNE,
    };
    assert_eq!(spoken(&core, &speaker, "forlorn", Some(dune)), None);
}

#[test]
fn without_a_voice_for_the_language_of_the_book_the_default_voice_speaks() {
    let env = Env::new();
    let speaker = voices(false);
    let core = core(&env, &speaker);
    let library = library(&env, &core);
    let aram = WordBook {
        library: library.clone(),
        book: ARAM,
    };
    assert_eq!(spoken(&core, &speaker, "அறம்", Some(aram)), None);
    assert_eq!(spoken(&core, &speaker, "forlorn", None), None);
    let gone = WordBook {
        library,
        book: BookId(999),
    };
    assert_eq!(spoken(&core, &speaker, "forlorn", Some(gone)), None);
}

#[test]
fn a_stop_ends_the_speech_and_speak_returns() {
    let env = Env::new();
    let speaker = voices(true);
    let core = core(&env, &speaker);
    let handle = {
        let core = core.clone();
        thread::spawn(move || core.speak("perfunctory", None))
    };
    let start = Instant::now();
    while speaker.started().is_empty() {
        assert!(
            start.elapsed() < Duration::from_secs(5),
            "the speech starts"
        );
        thread::sleep(Duration::from_millis(1));
    }
    core.stop_speaking().unwrap();
    while !handle.is_finished() {
        assert!(start.elapsed() < Duration::from_secs(5), "speak returns");
        thread::sleep(Duration::from_millis(1));
    }
    handle.join().unwrap().unwrap();
    assert_eq!(speaker.stops(), 1);
    core.stop_speaking().unwrap();
}

fn englishes() -> Arc<FakeSpeaker> {
    Arc::new(FakeSpeaker::new(
        &[
            ("en-IN.Rishi", "en-IN"),
            ("en-GB.Daniel", "en-GB"),
            ("en-AU.Karen", "en-AU"),
            ("en-US.Samantha", "en-US"),
            ("ta-IN.Vani", "ta-IN"),
        ],
        "en-IN",
    ))
}

const BRITISH: &str = "\u{2018}The colour of the harbour,\u{2019} she said, \u{2018}is a favourite of my neighbour.\u{2019}";
const AMERICAN: &str = "\u{201c}The color of the harbor,\u{201d} she said, \u{201c}is a favorite of my neighbor.\u{201d}";

fn add(env: &Env, core: &Core, spec: ryn_fixtures::books::BookSpec) -> (LibraryId, BookId) {
    let library = core.create_library("Speech").unwrap().id;
    let path = env.file(
        &format!("{}.epub", spec.title),
        &ryn_fixtures::books::epub(&spec),
    );
    let report = core.add_books(&library, &[path]).unwrap();
    (library, report.added[0])
}

fn spec(title: &str, paragraph: &str, extra: &str) -> ryn_fixtures::books::BookSpec {
    let mut spec = ryn_fixtures::books::BookSpec::new(title, "An Author");
    let mut paragraphs = vec![paragraph.to_owned(); 10];
    if !extra.is_empty() {
        paragraphs.push(extra.to_owned());
    }
    spec.chapters = vec![paragraphs];
    spec
}

#[test]
fn an_added_book_gets_its_voice_from_its_text() {
    let env = Env::new();
    let speaker = englishes();
    let core = core(&env, &speaker);
    let (library, book) = add(
        &env,
        &core,
        spec(
            "The Thorn Birds",
            AMERICAN,
            "The jackaroo went to the dunny in the arvo, then took a smoko by the billabong.",
        ),
    );
    let voice = core.book(&library, book).unwrap().voice;
    assert_eq!(voice.automatic.as_deref(), Some("en-AU"));
    assert_eq!(voice.source, Some(VoiceSource::Setting));
    assert_eq!(voice.chosen, None);
    let words = WordBook { library, book };
    assert_eq!(
        spoken(&core, &speaker, "jackaroo", Some(words)).as_deref(),
        Some("en-AU.Karen")
    );
}

#[test]
fn a_british_book_speaks_in_a_british_voice_over_an_indian_default() {
    let env = Env::new();
    let speaker = englishes();
    let core = core(&env, &speaker);
    let (library, book) = add(&env, &core, spec("Mythos", BRITISH, ""));
    let words = WordBook { library, book };
    assert_eq!(
        spoken(&core, &speaker, "colour", Some(words)).as_deref(),
        Some("en-GB.Daniel")
    );
}

#[test]
fn a_book_without_a_detected_voice_is_detected_when_it_speaks_or_shows_its_voice() {
    let env = Env::new();
    let speaker = englishes();
    let core = core(&env, &speaker);
    let library = library(&env, &core);
    assert_eq!(
        core.book(&library, DUNE).unwrap().voice,
        BookVoice::default()
    );
    let voice = core.book_voice(&library, DUNE).unwrap();
    assert_eq!(core.book(&library, DUNE).unwrap().voice, voice);
    let aram = core.book_voice(&library, ARAM).unwrap();
    assert_eq!(aram.automatic, None);
    let words = WordBook {
        library,
        book: ARAM,
    };
    assert_eq!(
        spoken(&core, &speaker, "அறம்", Some(words)).as_deref(),
        Some("ta-IN.Vani")
    );
}

#[test]
fn a_chosen_voice_speaks_until_the_book_returns_to_automatic() {
    let env = Env::new();
    let speaker = englishes();
    let core = core(&env, &speaker);
    let (library, book) = add(&env, &core, spec("Circe", AMERICAN, ""));
    let words = WordBook {
        library: library.clone(),
        book,
    };
    assert_eq!(
        spoken(&core, &speaker, "color", Some(words.clone())).as_deref(),
        Some("en-US.Samantha")
    );
    let edit = BookEdit {
        voice: Some(Some("en-GB".into())),
        ..BookEdit::default()
    };
    let report = core.edit_details(&library, book, &edit).unwrap();
    assert_eq!(report.changed_fields, ["voice"]);
    assert_eq!(
        core.book(&library, book).unwrap().voice.chosen.as_deref(),
        Some("en-GB")
    );
    assert_eq!(
        spoken(&core, &speaker, "color", Some(words.clone())).as_deref(),
        Some("en-GB.Daniel")
    );
    let edit = BookEdit {
        voice: Some(Some("en".into())),
        ..BookEdit::default()
    };
    core.edit_details(&library, book, &edit).unwrap();
    assert_eq!(spoken(&core, &speaker, "color", Some(words.clone())), None);
    let edit = BookEdit {
        voice: Some(None),
        ..BookEdit::default()
    };
    core.edit_details(&library, book, &edit).unwrap();
    assert_eq!(core.book(&library, book).unwrap().voice.chosen, None);
    assert_eq!(
        spoken(&core, &speaker, "color", Some(words)).as_deref(),
        Some("en-US.Samantha")
    );
}

#[test]
fn without_the_chosen_downloaded_voice_the_system_speaks_in_the_accent_of_the_book() {
    let env = Env::new();
    let speaker = englishes();
    let core = core(&env, &speaker);
    let (library, book) = add(&env, &core, spec("Mythos", BRITISH, ""));
    let edit = BookEdit {
        voice: Some(Some("standard-joe".into())),
        ..BookEdit::default()
    };
    core.edit_details(&library, book, &edit).unwrap();
    let words = WordBook { library, book };
    assert_eq!(
        spoken(&core, &speaker, "colour", Some(words)).as_deref(),
        Some("en-GB.Daniel")
    );
}

#[test]
fn a_change_of_language_detects_the_voice_again() {
    let env = Env::new();
    let speaker = englishes();
    let core = core(&env, &speaker);
    let mut tamil = spec("Mixed", BRITISH, "");
    tamil.language = "ta".into();
    let (library, book) = add(&env, &core, tamil);
    assert_eq!(core.book(&library, book).unwrap().voice.automatic, None);
    let edit = BookEdit {
        language: Some(Some("eng".into())),
        ..BookEdit::default()
    };
    core.edit_details(&library, book, &edit).unwrap();
    let voice = core.book(&library, book).unwrap().voice;
    assert_eq!(voice.automatic.as_deref(), Some("en-GB"));
    assert_eq!(voice.source, Some(VoiceSource::Spelling));
}

#[test]
fn the_voices_of_a_language_are_the_varieties_this_computer_has() {
    let env = Env::new();
    let core = core(&env, &englishes());
    assert_eq!(
        core.voices("eng").unwrap(),
        ["en-AU", "en-GB", "en-IN", "en-US"]
    );
    assert_eq!(core.voices("tam").unwrap(), ["ta-IN"]);
    assert!(core.voices("fra").unwrap().is_empty());
}
