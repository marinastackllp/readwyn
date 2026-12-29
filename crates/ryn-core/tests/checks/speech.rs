use crate::support;

use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::thread;
use std::time::{Duration, Instant};

use crate::support::Env;
use ryn_api::calls::*;
use ryn_api::{
    BookEdit, BookId, BookVoice, BooksEdit, Format, LibraryId, Timestamp, VoiceSource, WordBook,
};
use ryn_core::{Core, Services};
use ryn_speech::FakeSpeaker;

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

fn library(env: &Env) -> LibraryId {
    env.imported_books(&[DUNE, ARAM])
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
    let library = library(&env);
    let core = core(&env, &speaker);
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
    let library = library(&env);
    let core = core(&env, &speaker);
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

/// A British book whose records come from a version of Readwyn that detected no voice.
fn undetected_book(env: &mut Env, chosen: Option<&str>) -> (LibraryId, BookId, PathBuf) {
    let library = env.core.create_library("Speech").unwrap().id;
    let data = env.core.libraries().unwrap()[0].data_folder.clone();
    let epub = ryn_fixtures::books::epub(&spec("Mythos", BRITISH, ""));
    let blob: ryn_store::BlobRef = format!("{}.epub", ryn_hash::sha256_hex(&epub))
        .parse()
        .unwrap();
    let file = data.join("blobs").join(blob.file_name());
    std::fs::create_dir_all(file.parent().unwrap()).unwrap();
    std::fs::write(&file, &epub).unwrap();
    let (book, at) = (BookId(1), Timestamp(support::START));
    let mut events = vec![
        ryn_store::Event::BookAdded {
            book,
            title: "Mythos".into(),
            authors: vec!["An Author".into()],
            added_at: at,
        },
        ryn_store::Event::FormatAdded {
            book,
            format: Format::Epub,
            blob,
            size: epub.len() as u64,
            original_name: None,
        },
    ];
    if let Some(voice) = chosen {
        events.push(ryn_store::Event::VoiceChosen {
            book,
            voice: Some(voice.into()),
        });
    }
    support::write_records(&data, at, &events);
    env.restart();
    (library, book, file)
}

#[test]
fn a_book_without_a_detected_voice_is_detected_when_it_speaks_or_shows_its_voice() {
    for speaks in [false, true] {
        let mut env = Env::new();
        let (library, book, _) = undetected_book(&mut env, None);
        let speaker = englishes();
        let core = core(&env, &speaker);
        let stored = || core.book(&library, book).unwrap().voice;
        assert_eq!(stored(), BookVoice::default());
        if speaks {
            let words = WordBook {
                library: library.clone(),
                book,
            };
            assert_eq!(
                spoken(&core, &speaker, "colour", Some(words)).as_deref(),
                Some("en-GB.Daniel")
            );
        } else {
            let shown = core.book_voice(&library, book).unwrap();
            assert_eq!(shown.automatic.as_deref(), Some("en-GB"));
        }
        assert_eq!(
            stored().automatic.as_deref(),
            Some("en-GB"),
            "speaks: {speaks}"
        );
    }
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
fn the_system_voice_of_edit_details_speaks_in_the_accent_that_its_line_names() {
    let env = Env::new();
    let speaker = englishes();
    let core = core(&env, &speaker);
    let (library, book) = add(&env, &core, spec("Mythos", BRITISH, ""));
    let pack = env.paths.voices_folder().join("natural");
    std::fs::create_dir_all(&pack).unwrap();
    let stamp = ryn_tts::catalog::pack("natural").unwrap().stamp();
    std::fs::write(pack.join("ready"), stamp).unwrap();
    let detail = core.book(&library, book).unwrap();
    let mut form = ryn_view::edit::EditForm::new(library.clone(), &detail, "", None);
    let menu = form.voice_menu();
    assert_eq!(menu.system_line, "Only for looked-up words · English (UK)");
    form.set_voice(Some(menu.system));
    let edit = form.edit().unwrap();
    core.edit_details(&library, book, &edit).unwrap();
    let words = WordBook { library, book };
    assert_eq!(
        spoken(&core, &speaker, "colour", Some(words)).as_deref(),
        Some("en-GB.Daniel")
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

fn away_and_back(file: &Path, while_away: impl FnOnce()) {
    let aside = file.with_extension("aside");
    std::fs::rename(file, &aside).unwrap();
    while_away();
    std::fs::rename(&aside, file).unwrap();
}

#[test]
fn a_book_file_that_did_not_read_gives_the_voice_when_it_reads_again() {
    let mut env = Env::new();
    let (library, book, file) = undetected_book(&mut env, Some("en-AU"));
    let speaker = englishes();
    let core = core(&env, &speaker);

    away_and_back(&file, || {
        let voice = core.book_voice(&library, book).unwrap();
        assert_eq!(voice.automatic, None);
        let words = WordBook {
            library: library.clone(),
            book,
        };
        assert_eq!(
            spoken(&core, &speaker, "colour", Some(words)).as_deref(),
            Some("en-AU.Karen")
        );
    });
    let voice = core.book_voice(&library, book).unwrap();
    assert_eq!(voice.automatic.as_deref(), Some("en-GB"));
}

#[test]
fn a_change_of_language_while_the_book_file_does_not_read_detects_the_voice_later() {
    let english = Some(Some("eng".to_owned()));
    let one = |core: &Core, library: &LibraryId, book: BookId| {
        let edit = BookEdit {
            language: english.clone(),
            ..BookEdit::default()
        };
        core.edit_details(library, book, &edit).unwrap();
    };
    let many = |core: &Core, library: &LibraryId, book: BookId| {
        let edit = BooksEdit {
            language: english.clone(),
            ..BooksEdit::default()
        };
        core.edit_books(library, &[book], &edit).unwrap();
    };
    for change in [&one as &dyn Fn(&Core, &LibraryId, BookId), &many] {
        let env = Env::new();
        let core = core(&env, &englishes());
        let mut tamil = spec("Mixed", BRITISH, "");
        tamil.language = "ta".into();
        let (library, book) = add(&env, &core, tamil);
        let detail = core.book(&library, book).unwrap();
        let file = detail.reading_epub().unwrap().path.clone();
        away_and_back(&file, || {
            change(&core, &library, book);
            core.book_voice(&library, book).unwrap();
        });
        assert_eq!(core.book(&library, book).unwrap().row.languages[0], "eng");
        let voice = core.book_voice(&library, book).unwrap();
        assert_eq!(voice.automatic.as_deref(), Some("en-GB"));
    }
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
