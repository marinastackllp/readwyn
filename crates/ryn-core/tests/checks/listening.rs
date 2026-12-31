use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::mpsc::{Receiver, Sender};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use crate::support::{Env, control, listen};
use ryn_api::calls::*;
use ryn_api::{
    AudiobookState, BookEdit, BookId, JobState, LibraryId, ListenControl, ListenRequest,
    ListenSource, ListenStart, ListenStatus, ListenTurn, ListenVoice, ReadingPosition,
    VoiceQuality, WordBook,
};
use ryn_core::Core;
use ryn_tts::TtsError;
use ryn_tts::engine::Synth;
use ryn_tts::output::{Clock, Manual, Output};

const PIRANESI: BookId = BookId(7);

struct FakeVoice(Arc<AtomicUsize>);

impl Synth for FakeVoice {
    fn speak(&mut self, _text: &str) -> Result<Vec<f32>, TtsError> {
        self.0.fetch_add(1, Ordering::SeqCst);
        Ok(vec![0.2; 4800])
    }
}

fn fake_parts(core: &Core, output: Arc<dyn Output>) -> Arc<AtomicUsize> {
    let calls = Arc::new(AtomicUsize::new(0));
    let c = calls.clone();
    core.set_listening_parts(
        output,
        Arc::new(move |_folder: &Path, _spec| Ok(Box::new(FakeVoice(c.clone())) as Box<dyn Synth>)),
    );
    calls
}

fn ready(env: &Env, pack: &str) {
    let folder = env.paths.voices_folder().join(pack);
    std::fs::create_dir_all(&folder).unwrap();
    let stamp = ryn_tts::catalog::pack(pack).unwrap().stamp();
    std::fs::write(folder.join("ready"), stamp).unwrap();
}

fn english(env: &Env) -> ryn_api::SpeakLanguage {
    env.core
        .speak_settings(&["eng".to_owned()])
        .unwrap()
        .languages
        .into_iter()
        .find(|l| l.language == "en")
        .unwrap()
}

fn request(env: &Env, lib: &ryn_api::LibraryId) -> ListenRequest {
    request_of(env, lib, PIRANESI)
}

fn request_of(env: &Env, lib: &ryn_api::LibraryId, book: BookId) -> ListenRequest {
    let opened = env.core.open_reader(lib, book).unwrap();
    ListenRequest {
        listening: ListenTurn::begin().listening,
        source: ListenSource::Book {
            library: lib.clone(),
            book,
        },
        from: ReadingPosition {
            chapter: opened.chapters[0].clone(),
            offset: 0,
        },
        word: false,
        chapters: opened.chapters,
        language: opened.language,
        voice: ListenVoice::OfBook,
        paused: false,
    }
}

fn small_book(env: &Env) -> (LibraryId, BookId) {
    let lib = env.core.create_library("Books").unwrap().id;
    let mut spec = ryn_fixtures::books::BookSpec::new("Harbour Sketches", "A. Writer");
    spec.chapters = (0..3)
        .map(|c| {
            (0..2)
                .map(|p| format!("Boat {c}{p} came in. Its lamp {c}{p} was lit."))
                .collect()
        })
        .collect();
    let book = env.add_new_book(&lib, "harbour.epub", &spec);
    (lib, book)
}

fn wait<T>(what: &str, mut f: impl FnMut() -> Option<T>) -> T {
    let start = Instant::now();
    loop {
        if let Some(found) = f() {
            return found;
        }
        assert!(start.elapsed() < Duration::from_secs(10), "{what}");
        std::thread::sleep(Duration::from_millis(10));
    }
}

#[test]
fn without_a_voice_the_row_and_the_reader_offer_the_natural_download() {
    let env = Env::new();
    let lib = env.imported_books(&[PIRANESI]);
    fake_parts(&env.core, Arc::new(Manual::new(24_000)));
    let row = english(&env);
    assert_eq!(row.voice, None);
    let offer = row.offer.expect("an offer");
    assert_eq!(offer.id, "natural");
    assert_eq!(offer.languages, ["en", "es", "fr", "pt", "it"]);
    assert!(offer.size < 300_000_000);
    assert_eq!(row.voices[0].quality, VoiceQuality::Natural);

    let japanese = env.core.speak_settings(&["jpn".to_owned()]).unwrap();
    let ja = &japanese.languages[0];
    assert_eq!(ja.language, "ja");
    assert!(ja.voices.is_empty() && ja.offer.is_none());

    match listen(&env.core, &request(&env, &lib)).unwrap() {
        ListenStart::NoVoice { language, offer } => {
            assert_eq!(language, "en");
            assert_eq!(offer.map(|o| o.id).as_deref(), Some("natural"));
        }
        other => panic!("{other:?}"),
    }
}

#[test]
fn a_book_whose_file_has_no_code_of_its_language_reads_aloud() {
    let env = Env::new();
    let lib = env.core.create_library("Main").unwrap().id;
    fake_parts(&env.core, Arc::new(Manual::new(24_000)));
    ready(&env, "natural");
    for (named, title, languages) in [
        ("und", "Harbour Sketches", &[][..]),
        ("English", "Night Tram", &["eng"][..]),
    ] {
        let mut spec = ryn_fixtures::books::BookSpec::new(title, "A. Writer");
        spec.language = named.to_owned();
        let book = env.add_new_book(&lib, &format!("{title}.epub"), &spec);
        let row = env.core.book(&lib, book).unwrap().row;
        assert_eq!(row.languages, languages, "{named}");
        let started = listen(&env.core, &request_of(&env, &lib, book)).unwrap();
        control(&env.core, &ListenControl::Stop).unwrap();
        assert!(
            matches!(started, ListenStart::Started(_)),
            "{named}: {started:?}"
        );
    }
}

#[test]
fn automatic_picks_the_nearest_natural_accent_and_a_standard_voice_on_a_slow_computer() {
    let env = Env::new();
    fake_parts(&env.core, Arc::new(Manual::new(24_000)));
    ready(&env, "natural");
    let row = english(&env);
    assert_eq!(row.voice.as_ref().map(|v| v.name.as_str()), Some("Heart"));
    assert!(!row.chosen && row.offer.is_none());
    let ready_voices = env.core.ready_voices("eng").unwrap();
    assert_eq!(ready_voices.len(), 6);
    assert!(ready_voices.iter().all(|v| v.ready));

    std::fs::write(
        env.paths.voices_folder().join("speeds.json"),
        r#"{"kokoro": 1.1, "piper": 30.0}"#,
    )
    .unwrap();
    assert!(english(&env).voices[0].prepares_ahead);
    ready(&env, "standard-cori");
    let row = english(&env);
    assert_eq!(row.voice.as_ref().map(|v| v.name.as_str()), Some("Cori"));
    let settings = env.core.speak_settings(&["eng".to_owned()]).unwrap();
    assert_eq!(settings.credits.len(), 1);
    assert_eq!(settings.credits[0].voices, ["Cori"]);
    assert_eq!(settings.credits[0].licence, "CC BY 4.0");
}

#[test]
fn the_voice_of_the_book_wins_over_the_language_and_automatic() {
    let env = Env::new();
    let lib = env.imported_books(&[PIRANESI]);
    fake_parts(&env.core, Arc::new(Manual::new(24_000)));
    ready(&env, "natural");
    env.core
        .set_language_voice("en", Some("natural-george"))
        .unwrap();
    let row = english(&env);
    assert!(row.chosen);
    assert_eq!(
        row.voice.as_ref().map(|v| v.id.as_str()),
        Some("natural-george")
    );
    match listen(&env.core, &request(&env, &lib)).unwrap() {
        ListenStart::Started(voice) => assert_eq!(voice.id, "natural-george"),
        other => panic!("{other:?}"),
    }
    env.core
        .edit_details(
            &lib,
            PIRANESI,
            &BookEdit {
                voice: Some(Some("natural-fable".to_owned())),
                ..BookEdit::default()
            },
        )
        .unwrap();
    assert_eq!(
        env.core
            .book_voice(&lib, PIRANESI)
            .unwrap()
            .chosen
            .as_deref(),
        Some("natural-fable")
    );
    match listen(&env.core, &request(&env, &lib)).unwrap() {
        ListenStart::Started(voice) => assert_eq!(voice.id, "natural-fable"),
        other => panic!("{other:?}"),
    }
    assert!(
        env.core
            .set_language_voice("en", Some("natural-siwis"))
            .is_err()
    );
}

#[test]
fn the_states_say_whether_the_voice_is_automatic_or_chosen_for_the_book() {
    let env = Env::new();
    let lib = env.imported_books(&[PIRANESI]);
    fake_parts(&env.core, Arc::new(Manual::new(24_000)));
    ready(&env, "natural");
    let automatic = |state: AudiobookState| match state {
        AudiobookState::None { automatic, .. } => automatic,
        other => panic!("{other:?}"),
    };
    assert!(automatic(env.core.audiobook(&lib, PIRANESI).unwrap()));
    assert!(matches!(
        listen(&env.core, &request(&env, &lib)).unwrap(),
        ListenStart::Started(_)
    ));
    assert!(env.core.listen_state().unwrap().automatic);
    control(&env.core, &ListenControl::Stop).unwrap();
    env.core
        .edit_details(
            &lib,
            PIRANESI,
            &BookEdit {
                voice: Some(Some("natural-fable".to_owned())),
                ..BookEdit::default()
            },
        )
        .unwrap();
    assert!(!automatic(env.core.audiobook(&lib, PIRANESI).unwrap()));
    match listen(&env.core, &request(&env, &lib)).unwrap() {
        ListenStart::Started(voice) => assert_eq!(voice.id, "natural-fable"),
        other => panic!("{other:?}"),
    }
    let state = env.core.listen_state().unwrap();
    assert_eq!(
        state.voice.as_ref().map(|v| v.id.as_str()),
        Some("natural-fable")
    );
    assert!(!state.automatic);
    control(&env.core, &ListenControl::Stop).unwrap();
    assert!(!env.core.listen_state().unwrap().automatic);
}

#[test]
fn listening_moves_through_the_book_and_follows_the_player_bar() {
    let env = Env::new();
    let lib = env.imported_books(&[PIRANESI]);
    let output = Arc::new(Manual::new(24_000));
    fake_parts(&env.core, output.clone());
    ready(&env, "natural");
    assert!(matches!(
        listen(&env.core, &request(&env, &lib)).unwrap(),
        ListenStart::Started(_)
    ));
    let first = wait("playing", || {
        let s = env.core.listen_state().unwrap();
        (s.status == ListenStatus::Playing).then_some(s)
    });
    assert_eq!(first.chapter, 0);
    assert!(first.end > first.start);
    assert!(first.chapter_seconds_left.is_some());
    let word = first.word.clone().expect("a word");
    assert_eq!(word.start, first.start);
    assert!(word.end > word.start && word.end <= first.end, "{word:?}");
    let len = output.playing().unwrap().len;
    output.advance(len);
    let second = wait("the next sentence", || {
        let s = env.core.listen_state().unwrap();
        (s.start >= first.end).then_some(s)
    });
    control(&env.core, &ListenControl::Pause).unwrap();
    assert_eq!(
        env.core.listen_state().unwrap().status,
        ListenStatus::Paused
    );
    control(&env.core, &ListenControl::Resume).unwrap();
    control(&env.core, &ListenControl::Back).unwrap();
    wait("back", || {
        let s = env.core.listen_state().unwrap();
        (s.start == first.start).then_some(())
    });
    control(&env.core, &ListenControl::Speed(1.5)).unwrap();
    wait("speed", || {
        (env.core.listen_state().unwrap().speed == 1.5).then_some(())
    });
    assert!(second.start > first.start);
    control(&env.core, &ListenControl::Stop).unwrap();
    assert_eq!(env.core.listen_state().unwrap().status, ListenStatus::Off);
}

#[test]
fn create_audiobook_keeps_the_whole_book_and_listening_reads_it() {
    let env = Env::new();
    let (lib, book) = small_book(&env);
    let output = Arc::new(Manual::new(24_000));
    let calls = fake_parts(&env.core, output.clone());
    match env.core.audiobook(&lib, book).unwrap() {
        AudiobookState::None { voice, voices, .. } => {
            assert_eq!(voice, None);
            assert!(voices.is_empty());
        }
        other => panic!("{other:?}"),
    }
    assert!(env.core.create_audiobook(&lib, book).is_err());
    ready(&env, "natural");
    match env.core.audiobook(&lib, book).unwrap() {
        AudiobookState::None { voice, .. } => {
            assert_eq!(voice.map(|v| v.name).as_deref(), Some("Heart"))
        }
        other => panic!("{other:?}"),
    }
    env.core.create_audiobook(&lib, book).unwrap();
    let bytes = wait("ready", || match env.core.audiobook(&lib, book).unwrap() {
        AudiobookState::Ready { bytes, voice, .. } => {
            assert_eq!(voice, "Heart");
            Some(bytes)
        }
        AudiobookState::Failed { message, .. } => panic!("{message}"),
        _ => None,
    });
    assert!(bytes > 0);
    let spoken = calls.load(Ordering::SeqCst);
    assert!(spoken >= 6, "each paragraph is spoken: {spoken}");
    let folder = env
        .paths
        .audiobooks_folder()
        .join(&lib.0)
        .join(book.0.to_string());
    let marked = walk(&folder)
        .into_iter()
        .filter(|p| p.extension().is_some_and(|e| e == "opus"))
        .all(|p| ryn_tts::audio::is_marked(&std::fs::read(p).unwrap()));
    assert!(marked);
    listen(&env.core, &request_of(&env, &lib, book)).unwrap();
    wait("playing", || {
        (env.core.listen_state().unwrap().status == ListenStatus::Playing).then_some(())
    });
    wait("the next sentences", || {
        (output.queued().len() > 1).then_some(())
    });
    assert_eq!(
        calls.load(Ordering::SeqCst),
        spoken,
        "listening reads the audiobook, not the voice"
    );
    control(&env.core, &ListenControl::Stop).unwrap();
    env.core.remove_audiobook(&lib, book).unwrap();
    assert!(matches!(
        env.core.audiobook(&lib, book).unwrap(),
        AudiobookState::None { .. }
    ));
    assert!(!folder.exists());
}

#[test]
fn sec_an_audiobook_of_another_server_stays_in_the_folder_of_the_audiobooks() {
    let env = Env::new();
    let (lib, book) = small_book(&env);
    fake_parts(&env.core, Arc::new(Manual::new(24_000)));
    ready(&env, "natural");
    let outside = tempfile::tempdir().unwrap();
    let above = env.paths.app_support.join("above");
    std::fs::create_dir_all(env.paths.audiobooks_folder()).unwrap();
    for (id, folder) in [
        (outside.path().to_str().unwrap(), outside.path()),
        ("../above", above.as_path()),
    ] {
        let library = ryn_api::LibraryId(id.to_owned());
        let book_folder = folder.join(book.0.to_string());
        let file = book_folder.join("letter.txt");
        std::fs::create_dir_all(&book_folder).unwrap();
        std::fs::write(&file, b"mine").unwrap();
        let state = || {
            let listening = env.core.listening();
            listening.audiobook_state_with(&env.core, &library, book, Some("en"), None)
        };
        let fetch = env
            .core
            .local_fetch(&ListenSource::Book {
                library: lib.clone(),
                book,
            })
            .unwrap();
        env.core
            .create_audiobook_with(
                env.core
                    .listening()
                    .begin_creation(&env.core, &library, book),
                fetch,
                Some("en"),
                None,
            )
            .unwrap();
        wait("ready", || match state() {
            AudiobookState::Ready { .. } => Some(()),
            AudiobookState::Failed { message, .. } => panic!("{message}"),
            _ => None,
        });
        let written = walk(folder);
        env.core.remove_audiobook(&library, book).unwrap();
        assert!(file.exists(), "{id}: the file of the user is gone");
        assert_eq!(written, [file], "{id}");
        assert!(matches!(state(), AudiobookState::None { .. }));
    }
}

#[test]
fn create_audiobook_offers_the_ready_voices_of_the_book_language() {
    let env = Env::new();
    let lib = env.imported_books(&[PIRANESI]);
    ready(&env, "natural");
    ready(&env, "standard-cori");
    match env.core.audiobook(&lib, PIRANESI).unwrap() {
        AudiobookState::None { voice, voices, .. } => {
            assert_eq!(voice.map(|v| v.name).as_deref(), Some("Heart"));
            let names: Vec<_> = voices.iter().map(|v| v.name.as_str()).collect();
            assert_eq!(
                names,
                [
                    "Heart", "Bella", "Michael", "Emma", "George", "Fable", "Cori"
                ]
            );
            assert!(voices.iter().all(|v| v.ready));
        }
        other => panic!("{other:?}"),
    }
}

#[test]
fn a_looked_up_term_speaks_in_the_downloaded_voice_of_its_book() {
    let env = Env::new();
    let lib = env.imported_books(&[PIRANESI]);
    let calls = fake_parts(&env.core, Arc::new(Clock::new()));
    let book = WordBook {
        library: lib.clone(),
        book: PIRANESI,
    };
    env.core.speak("forlorn", Some(&book)).unwrap();
    assert_eq!(calls.load(Ordering::SeqCst), 0);
    ready(&env, "natural");
    env.core.speak("forlorn", Some(&book)).unwrap();
    assert_eq!(calls.load(Ordering::SeqCst), 1);
    env.core.speak("forlorn", None).unwrap();
    assert_eq!(calls.load(Ordering::SeqCst), 1);
}

#[test]
fn the_system_voice_speaks_a_short_term_that_the_downloaded_voice_cannot_say() {
    use ryn_view::reader::{lookup::speaking_text, pages};
    let env = Env::new();
    let library = env.core.create_library("Home").unwrap().id;
    let mut spec = ryn_fixtures::books::BookSpec::new("Der Prozess", "Franz Kafka");
    spec.language = "de".into();
    let file = env.file("Prozess.epub", &ryn_fixtures::books::epub(&spec));
    let book = env.core.add_books(&library, &[file]).unwrap().added[0];
    let calls = fake_parts(&env.core, Arc::new(Clock::new()));
    ready(&env, "natural-de");
    let book = WordBook { library, book };
    let calls_after = |term: &str| {
        env.core.speak(term, Some(&book)).unwrap();
        calls.load(Ordering::SeqCst)
    };
    assert_eq!(calls_after("ja"), 0);
    assert_eq!(calls_after("auf der anderen Seite"), 0);
    assert_eq!(calls_after("auf der anderen Seite stehen"), 1);
    let line = |term: &str| {
        let request = pages::VoiceRequest {
            library: book.library.clone(),
            book: book.book,
            language: Some("deu".into()),
            term: term.into(),
        };
        speaking_text(pages::load_voice(&env.core, &request).as_deref())
    };
    assert_eq!(line("ja"), "Speaking, German", "the system voice");
    assert_eq!(line("auf der anderen Seite stehen"), "Speaking, Anna");
}

fn british_book_with_joe(env: &Env) -> WordBook {
    let library = env.core.create_library("Home").unwrap().id;
    let mut spec = ryn_fixtures::books::BookSpec::new("Mythos", "An Author");
    let text = "\u{2018}The colour of the harbour,\u{2019} she said, \u{2018}is a favourite of my neighbour.\u{2019}";
    spec.chapters = vec![vec![text.to_owned(); 10]];
    let file = env.file("Mythos.epub", &ryn_fixtures::books::epub(&spec));
    let book = env.core.add_books(&library, &[file]).unwrap().added[0];
    let edit = BookEdit {
        voice: Some(Some("standard-joe".to_owned())),
        ..BookEdit::default()
    };
    env.core.edit_details(&library, book, &edit).unwrap();
    let voice = env.core.book_voice(&library, book).unwrap();
    assert_eq!(voice.automatic.as_deref(), Some("en-GB"));
    WordBook { library, book }
}

#[test]
fn the_line_of_a_looked_up_term_names_the_voice_that_speaks_it() {
    use ryn_view::reader::{lookup::speaking_text, pages};
    let env = Env::new();
    let book = british_book_with_joe(&env);
    let used = Arc::new(Mutex::new(Vec::new()));
    let voices = used.clone();
    env.core.set_listening_parts(
        Arc::new(Clock::new()),
        Arc::new(move |_folder: &Path, spec| {
            voices.lock().unwrap().push(spec.name);
            Ok(Box::new(FakeVoice(Arc::default())) as Box<dyn Synth>)
        }),
    );
    let request = pages::VoiceRequest {
        library: book.library.clone(),
        book: book.book,
        language: Some("eng".into()),
        term: "one".into(),
    };
    let line = || speaking_text(pages::load_voice(&env.core, &request).as_deref());
    let choose = |voice: Option<&str>| {
        let edit = BookEdit {
            voice: Some(voice.map(str::to_owned)),
            ..BookEdit::default()
        };
        env.core
            .edit_details(&book.library, book.book, &edit)
            .unwrap();
    };
    let spoken = |term: &str| {
        env.core.speak(term, Some(&book)).unwrap();
        used.lock().unwrap().last().copied()
    };
    choose(Some("natural-heart"));
    assert_eq!(line(), "Speaking, English (UK)", "the system voice speaks");
    ready(&env, "natural");
    assert_eq!(spoken("one"), Some("Heart"));
    assert_eq!(line(), "Speaking, Heart", "the voice of the book");
    choose(Some("standard-joe"));
    assert_eq!(spoken("two"), Some("Emma"));
    assert_eq!(
        line(),
        "Speaking, Emma",
        "the voice of the book is not here"
    );
    choose(None);
    env.core
        .set_language_voice("en", Some("natural-george"))
        .unwrap();
    assert_eq!(spoken("three"), Some("George"));
    assert_eq!(line(), "Speaking, George", "the voice of Settings");
    choose(Some("en"));
    assert_eq!(
        line(),
        "Speaking, English",
        "the user chose the system voice"
    );
}

#[test]
fn a_looked_up_term_and_listening_have_one_voice_if_the_chosen_voice_is_not_here() {
    let env = Env::new();
    let book = british_book_with_joe(&env);
    let used = Arc::new(Mutex::new(Vec::new()));
    let voices = used.clone();
    env.core.set_listening_parts(
        Arc::new(Clock::new()),
        Arc::new(move |_folder: &Path, spec| {
            voices.lock().unwrap().push(spec.id);
            Ok(Box::new(FakeVoice(Arc::default())) as Box<dyn Synth>)
        }),
    );
    ready(&env, "natural");
    env.core.speak("colour", Some(&book)).unwrap();
    let spoken = used.lock().unwrap().clone();
    let request = request_of(&env, &book.library, book.book);
    match listen(&env.core, &request).unwrap() {
        ListenStart::Started(voice) => assert_eq!(spoken, [voice.id]),
        other => panic!("{other:?}"),
    }
}

#[test]
fn removing_a_pack_takes_its_voices_away() {
    let env = Env::new();
    fake_parts(&env.core, Arc::new(Manual::new(24_000)));
    ready(&env, "natural");
    assert!(english(&env).voice.is_some());
    env.core.remove_voice_pack("natural").unwrap();
    assert!(english(&env).voice.is_none());
    let left: Vec<_> = std::fs::read_dir(env.paths.voices_folder())
        .unwrap()
        .flatten()
        .map(|e| e.file_name())
        .collect();
    assert!(left.is_empty(), "the folder of the voices has {left:?}");
}

struct TiresOut {
    speaks: usize,
    calls: usize,
}

impl Synth for TiresOut {
    fn speak(&mut self, _text: &str) -> Result<Vec<f32>, TtsError> {
        self.calls += 1;
        if self.calls > self.speaks {
            return Err(TtsError::Engine("no sound".to_owned()));
        }
        Ok(vec![0.2; 4800])
    }
}

#[test]
fn a_run_that_the_voice_failed_keeps_its_part_of_the_audiobook() {
    let env = Env::new();
    let lib = env.imported_books(&[PIRANESI]);
    env.core.set_listening_parts(
        Arc::new(Manual::new(24_000)),
        Arc::new(|_folder: &Path, _spec| {
            Ok(Box::new(TiresOut {
                speaks: 5,
                calls: 0,
            }) as Box<dyn Synth>)
        }),
    );
    ready(&env, "natural");
    env.core.create_audiobook(&lib, PIRANESI).unwrap();
    let message = wait("failed", || {
        match env.core.audiobook(&lib, PIRANESI).unwrap() {
            AudiobookState::Failed { message, .. } => Some(message),
            AudiobookState::Ready { .. } => panic!("a voice that tired out made an audiobook"),
            _ => None,
        }
    });
    assert_eq!(message, TtsError::Engine("no sound".to_owned()).to_string());
    match env.core.audiobook(&lib, PIRANESI).unwrap() {
        AudiobookState::Failed {
            voice,
            voices,
            automatic,
            kept,
            ..
        } => {
            assert_eq!(voice.map(|v| v.name).as_deref(), Some("Heart"));
            assert!(voices.iter().any(|v| v.name == "Emma"), "{voices:?}");
            assert!(automatic);
            assert!(kept.is_some(), "the audio so far is kept");
        }
        other => panic!("{other:?}"),
    }
    let folder = env.paths.audiobooks_folder().join(&lib.0).join("7");
    let spoken = walk(&folder)
        .into_iter()
        .filter(|p| p.extension().is_some_and(|e| e == "opus"))
        .count();
    assert_eq!(spoken, 5, "{folder:?}");
}

#[test]
fn the_part_of_an_audiobook_from_before_a_new_audio_stamp_is_not_kept() {
    let env = Env::new();
    let (lib, book) = small_book(&env);
    fake_parts(&env.core, Arc::new(Manual::new(24_000)));
    ready(&env, "natural");
    let folder = env
        .paths
        .audiobooks_folder()
        .join(&lib.0)
        .join(book.0.to_string());
    let old = folder.join("cb").join("cb00.opus");
    std::fs::create_dir_all(folder.join("cb")).unwrap();
    std::fs::write(&old, b"OggS").unwrap();
    let progress = r#"{"voice":"natural-heart","revision":"1","percent":90}"#;
    std::fs::write(folder.join(ryn_tts::audiobook::PROGRESS), progress).unwrap();
    match env.core.audiobook(&lib, book).unwrap() {
        AudiobookState::None { voice, kept, .. } => {
            assert_eq!(voice.map(|v| v.id).as_deref(), Some("natural-heart"));
            assert_eq!(kept, None);
        }
        other => panic!("{other:?}"),
    }
    env.core.create_audiobook(&lib, book).unwrap();
    wait_for_the_audiobook(&env.core, &lib, book);
    assert!(!old.exists(), "the audio of the old stamp stays");
}

struct HeldVoice {
    calls: Arc<AtomicUsize>,
    go_on: Arc<Mutex<Receiver<()>>>,
}

impl Synth for HeldVoice {
    fn speak(&mut self, _text: &str) -> Result<Vec<f32>, TtsError> {
        if self.calls.fetch_add(1, Ordering::SeqCst) == 1 {
            let _ = self.go_on.lock().unwrap().recv();
        }
        Ok(vec![0.2; 4800])
    }
}

struct HeldRun {
    calls: Arc<AtomicUsize>,
    go_on: Arc<Mutex<Receiver<()>>>,
    held: Sender<()>,
}

impl HeldRun {
    fn start(env: &Env, lib: &LibraryId, book: BookId) -> HeldRun {
        ready(env, "natural");
        let calls = Arc::new(AtomicUsize::new(0));
        let (held, go_on) = std::sync::mpsc::channel();
        let go_on = Arc::new(Mutex::new(go_on));
        let (counted, waits) = (calls.clone(), go_on.clone());
        env.core.set_listening_parts(
            Arc::new(Manual::new(24_000)),
            Arc::new(move |_folder: &Path, _spec| {
                Ok(Box::new(HeldVoice {
                    calls: counted.clone(),
                    go_on: waits.clone(),
                }) as Box<dyn Synth>)
            }),
        );
        env.core.create_audiobook(lib, book).unwrap();
        wait("the second text", || {
            (calls.load(Ordering::SeqCst) == 2).then_some(())
        });
        HeldRun { calls, go_on, held }
    }

    fn end(self) -> usize {
        drop(self.held);
        // The test and the maker hold `go_on`; the voice of the run is the third holder.
        wait("the end of the run", || {
            (Arc::strong_count(&self.go_on) == 2).then_some(())
        });
        self.calls.load(Ordering::SeqCst)
    }
}

fn spoken(env: &Env, lib: &LibraryId, book: BookId) -> PathBuf {
    let folder = env
        .paths
        .audiobooks_folder()
        .join(&lib.0)
        .join(book.0.to_string());
    std::fs::create_dir_all(folder.join("cb")).unwrap();
    std::fs::write(folder.join("cb").join("cb00.opus"), b"OggS").unwrap();
    let manifest = r#"{"voice":"natural-heart","revision":"1"}"#;
    std::fs::write(folder.join("audiobook.json"), manifest).unwrap();
    folder
}

#[test]
fn a_deleted_library_takes_its_audiobooks_and_stops_the_one_that_is_made() {
    let env = Env::new();
    let lib = env.imported_books(&[PIRANESI]);
    let other = env.core.create_library("Other").unwrap().id;
    spoken(&env, &lib, BookId(3));
    let kept = spoken(&env, &other, BookId(3));
    let run = HeldRun::start(&env, &lib, PIRANESI);

    env.core.delete_library(&lib).unwrap();

    let audiobooks = env.paths.audiobooks_folder();
    assert!(!audiobooks.join(&lib.0).exists());
    assert_eq!(run.end(), 2, "the run went on");
    assert!(!audiobooks.join(&lib.0).exists());
    assert!(kept.join("audiobook.json").is_file());
    assert_eq!(std::fs::read_dir(&audiobooks).unwrap().count(), 1);
}

#[test]
fn an_audiobook_that_is_removed_while_it_is_made_does_not_come_back() {
    let env = Env::new();
    let lib = env.imported_books(&[PIRANESI]);
    let folder = env.paths.audiobooks_folder().join(&lib.0).join("7");
    let run = HeldRun::start(&env, &lib, PIRANESI);
    assert!(folder.is_dir());
    env.core.remove_book(&lib, PIRANESI).unwrap();
    env.core.compact(&lib).unwrap();
    assert_eq!(run.end(), 2, "the run went on");
    assert!(!folder.exists(), "{:?}", walk(&folder));
}

#[test]
fn another_process_shows_an_audiobook_that_is_made_and_its_stop_ends_it() {
    let env = Env::new();
    let lib = env.imported_books(&[PIRANESI]);
    let other = Env::core_with(&env.paths, &env.http, &env.secrets);
    let run = HeldRun::start(&env, &lib, PIRANESI);
    let creating = |core: &Core| {
        let state = core.audiobook(&lib, PIRANESI).unwrap();
        matches!(state, AudiobookState::Creating { .. })
    };
    wait("the audiobook in the other process", || {
        creating(&other).then_some(())
    });
    other.create_audiobook(&lib, PIRANESI).unwrap();

    other.stop_audiobook(&lib, PIRANESI).unwrap();
    assert!(!creating(&other));
    wait("the stop", || (!creating(&env.core)).then_some(()));
    assert_eq!(run.end(), 2, "the run went on");
    let state = other.audiobook(&lib, PIRANESI).unwrap();
    assert!(matches!(state, AudiobookState::None { .. }), "{state:?}");
}

#[test]
fn an_audiobook_that_another_process_removes_while_it_is_made_does_not_come_back() {
    let env = Env::new();
    let lib = env.imported_books(&[PIRANESI]);
    let other = Env::core_with(&env.paths, &env.http, &env.secrets);
    let folder = env.paths.audiobooks_folder().join(&lib.0).join("7");
    let run = HeldRun::start(&env, &lib, PIRANESI);
    std::thread::scope(|scope| {
        let removal = scope.spawn(|| other.remove_audiobook(&lib, PIRANESI));
        wait("the stop", || {
            let state = env.core.audiobook(&lib, PIRANESI).unwrap();
            (!matches!(state, AudiobookState::Creating { .. })).then_some(())
        });
        assert_eq!(run.end(), 2, "the run went on");
        removal.join().unwrap().unwrap();
    });
    assert!(!folder.exists(), "{:?}", walk(&folder));
}

fn choose(env: &Env, lib: &LibraryId, book: BookId, voice: &str) {
    let edit = BookEdit {
        voice: Some(Some(voice.to_owned())),
        ..BookEdit::default()
    };
    env.core.edit_details(lib, book, &edit).unwrap();
}

fn voice_of_the_audiobook(core: &Core, lib: &LibraryId, book: BookId) -> String {
    wait_for_the_audiobook(core, lib, book);
    match core.audiobook(lib, book).unwrap() {
        AudiobookState::Ready { voice_id, .. } => voice_id,
        other => panic!("{other:?}"),
    }
}

fn is_creating(core: &Core, lib: &LibraryId, book: BookId) -> bool {
    let state = core.audiobook(lib, book).unwrap();
    matches!(state, AudiobookState::Creating { .. })
}

#[derive(Debug, Clone, Copy)]
enum Step {
    Create(usize, &'static str),
    Stop(usize),
    Remove(usize),
    Pause,
}

const HEART: &str = "natural-heart";
const EMMA: &str = "natural-emma";
const BELLA: &str = "natural-bella";
const SENTENCES: usize = 12;

/// The two processes take the steps while a run in Heart speaks in process 0.
fn end_is_the_last_choice(env: &Env, steps: &[Step]) {
    let (lib, book) = small_book(env);
    let other = Env::core_with(&env.paths, &env.http, &env.secrets);
    let run = HeldRun::start(env, &lib, book);
    wait("the run in the other process", || {
        is_creating(&other, &lib, book).then_some(())
    });
    let cores = [&env.core, &other];
    let spoken = Arc::new(parking_lot::Mutex::new(Vec::new()));
    for core in cores {
        record_voices(core, &spoken);
    }
    std::thread::scope(|scope| {
        for step in steps {
            match *step {
                Step::Create(process, voice) => {
                    choose(env, &lib, book, voice);
                    cores[process].create_audiobook(&lib, book).unwrap();
                }
                Step::Stop(process) => cores[process].stop_audiobook(&lib, book).unwrap(),
                Step::Remove(process) => {
                    let (core, lib) = (cores[process], &lib);
                    scope.spawn(move || core.remove_audiobook(lib, book).unwrap());
                    wait("the stop of the removal", || {
                        (!is_creating(core, lib, book)).then_some(())
                    });
                }
                // Longer than the time in which a process sees the stop of another one.
                Step::Pause => std::thread::sleep(Duration::from_millis(700)),
            }
        }
        drop(run.held);
    });
    let folder = env
        .paths
        .audiobooks_folder()
        .join(&lib.0)
        .join(book.0.to_string());
    let last_step = steps
        .iter()
        .rfind(|step| !matches!(step, Step::Pause))
        .unwrap();
    let removed = steps
        .iter()
        .rfind(|step| !matches!(step, Step::Stop(_) | Step::Pause));
    let removed = matches!(removed, Some(Step::Remove(_)));
    let ended = || {
        if cores.iter().any(|core| is_creating(core, &lib, book)) {
            return false;
        }
        match (last_step, other.audiobook(&lib, book).unwrap()) {
            (Step::Create(_, voice), AudiobookState::Ready { voice_id, .. }) => voice_id == *voice,
            (Step::Create(..), _) => false,
            (_, state) if removed => {
                matches!(state, AudiobookState::None { .. }) && !folder.exists()
            }
            _ => true,
        }
    };
    let start = Instant::now();
    let mut since = start;
    // A run that waits takes the lock within 100 ms.
    while since.elapsed() < Duration::from_millis(300) {
        std::thread::sleep(Duration::from_millis(50));
        if !ended() {
            since = Instant::now();
        }
        let states = cores.map(|core| core.audiobook(&lib, book).unwrap());
        assert!(
            start.elapsed() < Duration::from_secs(20),
            "{steps:?}: {states:?}"
        );
    }
    let spoken = spoken.lock().clone();
    let last = match last_step {
        Step::Create(_, voice) => Some(*voice),
        _ => None,
    };
    let others: Vec<_> = spoken
        .iter()
        .filter(|(v, _)| Some(v.as_str()) != last)
        .collect();
    assert!(others.is_empty(), "{steps:?}: {others:?}");
    assert!(spoken.len() <= SENTENCES, "{steps:?}: {spoken:?}");
    if last.is_some() {
        let audio = walk(&folder)
            .into_iter()
            .filter(|p| p.extension().is_some_and(|e| e == "opus"))
            .count();
        assert_eq!(audio, SENTENCES, "{steps:?}");
    }
    env.core.delete_library(&lib).unwrap();
}

fn record_voices(core: &Core, spoken: &Arc<parking_lot::Mutex<Vec<(String, String)>>>) {
    let spoken = spoken.clone();
    core.set_listening_parts(
        Arc::new(Manual::new(24_000)),
        Arc::new(
            move |_folder: &Path, spec: &'static ryn_tts::catalog::VoiceSpec| {
                Ok(Box::new(Recording(spec.id, spoken.clone())) as Box<dyn Synth>)
            },
        ),
    );
}

fn each_end_is_the_last_choice(orders: &[Vec<Step>]) {
    std::thread::scope(|scope| {
        for orders in orders.chunks(orders.len().div_ceil(4)) {
            scope.spawn(move || {
                let env = Env::new();
                env.core.create_library("Other").unwrap();
                for steps in orders {
                    end_is_the_last_choice(&env, steps);
                }
            });
        }
    });
}

#[test]
fn two_processes_end_with_one_audiobook_in_the_voice_of_the_last_choice() {
    use Step::{Create, Pause};
    each_end_is_the_last_choice(&[
        vec![Create(0, EMMA)],
        vec![Create(0, HEART)],
        vec![Create(1, EMMA)],
        vec![Create(1, HEART)],
        vec![Create(1, EMMA), Create(0, BELLA)],
        vec![Create(0, EMMA), Create(1, BELLA)],
        vec![Create(0, EMMA), Create(1, HEART)],
        vec![Create(1, EMMA), Create(0, HEART), Pause],
        vec![Create(1, EMMA), Pause, Create(0, HEART)],
    ]);
}

#[test]
fn a_stop_or_a_removal_of_one_process_reaches_the_audiobook_of_the_other() {
    use Step::{Create, Remove, Stop};
    each_end_is_the_last_choice(&[
        vec![Stop(1)],
        vec![Remove(0)],
        vec![Remove(1)],
        vec![Create(0, EMMA), Stop(1)],
        vec![Create(1, EMMA), Stop(0)],
        vec![Create(0, EMMA), Remove(1)],
        vec![Create(1, EMMA), Remove(0)],
        vec![Stop(1), Create(0, HEART)],
        vec![Remove(1), Create(0, EMMA)],
        vec![Remove(1), Create(1, HEART)],
        vec![Remove(1), Stop(0)],
    ]);
}

#[test]
fn an_audiobook_starts_again_after_the_process_that_wanted_it_crashed() {
    for runs in [false, true] {
        let env = Env::new();
        let (lib, book) = small_book(&env);
        ready(&env, "natural");
        let run = runs.then(|| HeldRun::start(&env, &lib, book));
        let file = work_file(&env, &lib, book, "wanted");
        std::fs::create_dir_all(file.parent().unwrap()).unwrap();
        let record = format!(r#"{{"last":{0},"run":{0}}}"#, now());
        std::fs::write(file, record).unwrap();
        create_in(&env, &lib, book, EMMA);
        drop(run);
        let voice = voice_of_the_audiobook(&env.core, &lib, book);
        assert_eq!(voice, EMMA, "{runs}");
    }
}

fn now() -> u64 {
    let now = std::time::UNIX_EPOCH.elapsed().unwrap();
    now.as_nanos().try_into().unwrap()
}

fn work_file(env: &Env, lib: &LibraryId, book: BookId, kind: &str) -> PathBuf {
    let name = format!("{}.{}.{kind}", ryn_api::id_folder_name(&lib.0), book.0);
    env.paths.audiobook_work_folder().join(name)
}

fn create_in(env: &Env, lib: &LibraryId, book: BookId, voice: &str) {
    fake_parts(&env.core, Arc::new(Manual::new(24_000)));
    choose(env, lib, book, voice);
    env.core.create_audiobook(lib, book).unwrap();
}

fn create_stop_and_remove_work(env: &Env, lib: &LibraryId, book: BookId, what: &str) {
    for voice in [EMMA, BELLA, BELLA, HEART] {
        create_in(env, lib, book, voice);
        let made = voice_of_the_audiobook(&env.core, lib, book);
        assert_eq!(made, voice, "{what}");
    }
    env.core.remove_audiobook(lib, book).unwrap();
    let folder = env
        .paths
        .audiobooks_folder()
        .join(&lib.0)
        .join(book.0.to_string());
    assert!(!folder.exists(), "{what}");
    let run = HeldRun::start(env, lib, book);
    env.core.stop_audiobook(lib, book).unwrap();
    assert!(!is_creating(&env.core, lib, book), "{what}");
    assert_eq!(run.end(), 2, "{what}: the run went on");
    let run = HeldRun::start(env, lib, book);
    create_in(env, lib, book, EMMA);
    drop(run.held);
    // Only the voice of the run holds `go_on` with the test: `create_in` took the maker away.
    wait("the end of the replaced run", || {
        (Arc::strong_count(&run.go_on) == 1).then_some(())
    });
    let spoken = run.calls.load(Ordering::SeqCst);
    assert_eq!(spoken, 2, "{what}: the replaced run went on");
}

#[test]
fn an_audiobook_needs_no_record_of_the_last_choice() {
    let tomorrow = now() + 24 * 60 * 60 * 1_000_000_000;
    let of_a_clock_that_went_back = format!(r#"{{"last":{tomorrow},"run":null}}"#);
    for text in ["{\"last\":9,\"ru", &of_a_clock_that_went_back] {
        let env = Env::new();
        let (lib, book) = small_book(&env);
        ready(&env, "natural");
        let file = work_file(&env, &lib, book, "wanted");
        std::fs::create_dir_all(file.parent().unwrap()).unwrap();
        std::fs::write(file, text).unwrap();
        create_stop_and_remove_work(&env, &lib, book, text);
    }
    let env = Env::new();
    let (lib, book) = small_book(&env);
    ready(&env, "natural");
    std::fs::create_dir_all(work_file(&env, &lib, book, "wanted")).unwrap();
    create_stop_and_remove_work(&env, &lib, book, "a folder in its place");
    let env = Env::new();
    let (lib, book) = small_book(&env);
    ready(&env, "natural");
    let folder = env.paths.audiobook_work_folder();
    std::fs::create_dir_all(folder.parent().unwrap()).unwrap();
    std::fs::write(folder, b"").unwrap();
    create_stop_and_remove_work(&env, &lib, book, "no folder");
}

#[cfg(unix)]
#[test]
fn an_audiobook_is_made_while_the_record_reads_and_takes_no_change() {
    use std::os::unix::fs::PermissionsExt;
    let env = Env::new();
    let (lib, book) = small_book(&env);
    ready(&env, "natural");
    let file = work_file(&env, &lib, book, "wanted");
    let folder = file.parent().unwrap();
    std::fs::create_dir_all(folder).unwrap();
    std::fs::write(&file, r#"{"last":1,"run":1}"#).unwrap();
    let mode = std::fs::Permissions::from_mode;
    std::fs::set_permissions(folder, mode(0o500)).unwrap();
    if std::fs::write(folder.join("probe"), b"").is_ok() {
        ryn_test_rules::skip("the test runs as the superuser, who writes every folder");
        return;
    }
    create_in(&env, &lib, book, EMMA);
    let voice = voice_of_the_audiobook(&env.core, &lib, book);
    std::fs::set_permissions(folder, mode(0o700)).unwrap();
    assert_eq!(voice, EMMA);
}

/// The creation of a ticket that read the voice Emma.
fn create_late(
    env: &Env,
    lib: &LibraryId,
    book: BookId,
    late: ryn_core::listening::CreationTicket,
) {
    let source = ListenSource::Book {
        library: lib.clone(),
        book,
    };
    let fetch = env.core.local_fetch(&source).unwrap();
    choose(env, lib, book, EMMA);
    let emma = env.core.book_voice(lib, book).unwrap();
    env.core
        .create_audiobook_with(late, fetch, Some("en"), Some(&emma))
        .unwrap();
}

#[test]
fn a_late_creation_stays_late_after_the_record_was_lost() {
    let env = Env::new();
    let (lib, book) = small_book(&env);
    ready(&env, "natural");
    create_in(&env, &lib, book, HEART);
    voice_of_the_audiobook(&env.core, &lib, book);
    let late = env.core.listening().begin_creation(&env.core, &lib, book);
    std::fs::remove_file(work_file(&env, &lib, book, "wanted")).unwrap();
    create_in(&env, &lib, book, BELLA);
    voice_of_the_audiobook(&env.core, &lib, book);
    create_late(&env, &lib, book, late);
    assert_eq!(voice_of_the_audiobook(&env.core, &lib, book), BELLA);
}

#[test]
fn a_removal_that_waited_keeps_an_audiobook_that_the_user_created_after_it() {
    let env = Env::new();
    let (lib, book) = small_book(&env);
    ready(&env, "natural");
    let other = Env::core_with(&env.paths, &env.http, &env.secrets);
    create_in(&env, &lib, book, HEART);
    voice_of_the_audiobook(&env.core, &lib, book);
    let lock = std::fs::File::open(work_file(&env, &lib, book, "lock")).unwrap();
    lock.lock().unwrap();
    let file = work_file(&env, &lib, book, "wanted");
    let before = std::fs::read(&file).unwrap();
    let calls = fake_parts(&env.core, Arc::new(Manual::new(24_000)));
    std::thread::scope(|scope| {
        let removal = scope.spawn(|| other.remove_audiobook(&lib, book));
        wait("the start of the removal", || {
            (std::fs::read(&file).unwrap() != before).then_some(())
        });
        env.core.create_audiobook(&lib, book).unwrap();
        drop(lock);
        removal.join().unwrap().unwrap();
    });
    assert_eq!(voice_of_the_audiobook(&env.core, &lib, book), HEART);
    assert_eq!(calls.load(Ordering::SeqCst), 0, "the audio went");
}

#[cfg(unix)]
#[test]
fn a_removal_leaves_no_folder_of_a_run_that_only_starts() {
    let env = Env::new();
    let (lib, book) = small_book(&env);
    ready(&env, "natural");
    let folder = spoken(&env, &lib, book);
    let manifest = folder.join("audiobook.json");
    let pipe = env.home().join("pipe");
    std::fs::remove_file(&manifest).unwrap();
    let made = std::process::Command::new("mkfifo").arg(&pipe).status();
    assert!(made.unwrap().success());
    std::fs::hard_link(&pipe, &manifest).unwrap();
    create_in(&env, &lib, book, EMMA);
    // The open returns when the run reads the manifest, and the run waits for the end of the pipe.
    let held = std::fs::File::options().write(true).open(&pipe).unwrap();
    env.core.remove_audiobook(&lib, book).unwrap();
    assert!(!folder.exists());
    drop(held);
    let lock = std::fs::File::open(work_file(&env, &lib, book, "lock")).unwrap();
    lock.lock().unwrap();
    assert!(!folder.exists(), "the run made its folder again");
}

/// The first process stops between its record and its stop of the run in work, and the second one
/// creates in that time.
#[cfg(unix)]
fn acts_late(act: impl FnOnce(&Core, &LibraryId, BookId) + Send) {
    let env = Env::new();
    let (lib, book) = small_book(&env);
    ready(&env, "natural");
    let late = Env::core_with(&env.paths, &env.http, &env.secrets);
    fake_parts(&late, Arc::new(Manual::new(24_000)));
    let [lock, state, record, stop] =
        ["lock", "state", "wanted", "stop"].map(|kind| work_file(&env, &lib, book, kind));
    std::fs::create_dir_all(lock.parent().unwrap()).unwrap();
    let lock = std::fs::File::create(lock).unwrap();
    lock.lock().unwrap();
    late.create_audiobook(&lib, book).unwrap();
    let before = std::fs::read(&record).unwrap();
    let pipe = env.home().join("pipe");
    let made = std::process::Command::new("mkfifo").arg(&pipe).status();
    assert!(made.unwrap().success());
    std::fs::hard_link(&pipe, &state).unwrap();
    choose(&env, &lib, book, EMMA);
    let run = std::thread::scope(|scope| {
        scope.spawn(|| act(&late, &lib, book));
        // The open returns when the late process reads the state.
        let mut held = std::fs::File::options().write(true).open(&pipe).unwrap();
        assert_ne!(std::fs::read(&record).unwrap(), before);
        std::fs::remove_file(&state).unwrap();
        drop(lock);
        choose(&env, &lib, book, BELLA);
        let run = HeldRun::start(&env, &lib, book);
        std::io::Write::write_all(&mut held, &std::fs::read(&state).unwrap()).unwrap();
        run
    });
    assert!(!stop.exists(), "the late process stopped the newer run");
    drop(run.held);
    assert_eq!(voice_of_the_audiobook(&env.core, &lib, book), BELLA);
}

#[cfg(unix)]
#[test]
fn a_creation_that_sleeps_after_its_record_stops_no_newer_run() {
    acts_late(|late, lib, book| late.create_audiobook(lib, book).unwrap());
}

#[cfg(unix)]
#[test]
fn a_stop_that_sleeps_after_its_record_stops_no_newer_run() {
    acts_late(|late, lib, book| late.stop_audiobook(lib, book).unwrap());
}

#[test]
fn the_same_voice_again_keeps_the_run_that_works() {
    let env = Env::new();
    let (lib, book) = small_book(&env);
    let other = Env::core_with(&env.paths, &env.http, &env.secrets);
    let run = HeldRun::start(&env, &lib, book);
    let calls = fake_parts(&other, Arc::new(Manual::new(24_000)));
    other.create_audiobook(&lib, book).unwrap();
    assert!(!work_file(&env, &lib, book, "stop").exists());
    assert_eq!(run.end(), SENTENCES);
    assert_eq!(voice_of_the_audiobook(&other, &lib, book), HEART);
    assert_eq!(calls.load(Ordering::SeqCst), 0);
}

#[test]
fn the_same_voice_again_keeps_the_run_that_waits() {
    let env = Env::new();
    let (lib, book) = small_book(&env);
    let run = HeldRun::start(&env, &lib, book);
    create_in(&env, &lib, book, EMMA);
    env.core.create_audiobook(&lib, book).unwrap();
    drop(run.held);
    assert_eq!(voice_of_the_audiobook(&env.core, &lib, book), EMMA);
}

/// The test holds the lock, as a process that works.
#[test]
fn a_stop_ends_a_run_that_waits_and_keeps_the_folder_of_the_run_that_works() {
    let env = Env::new();
    let (lib, book) = small_book(&env);
    ready(&env, "natural");
    let other = Env::core_with(&env.paths, &env.http, &env.secrets);
    let lock = work_file(&env, &lib, book, "lock");
    std::fs::create_dir_all(lock.parent().unwrap()).unwrap();
    let lock = std::fs::File::create(lock).unwrap();
    lock.lock().unwrap();
    create_in(&env, &lib, book, EMMA);
    assert!(is_creating(&env.core, &lib, book));
    other.stop_audiobook(&lib, book).unwrap();
    wait("the end of the run that waits", || {
        (!is_creating(&env.core, &lib, book)).then_some(())
    });
    let folder = env.paths.audiobooks_folder().join(&lib.0);
    assert!(folder.join(book.0.to_string()).exists());
}

#[test]
fn a_stop_without_a_record_keeps_the_audiobook_that_was_ready() {
    let env = Env::new();
    let (lib, book) = small_book(&env);
    ready(&env, "natural");
    std::fs::create_dir_all(work_file(&env, &lib, book, "wanted")).unwrap();
    create_in(&env, &lib, book, HEART);
    voice_of_the_audiobook(&env.core, &lib, book);
    let lock = std::fs::File::open(work_file(&env, &lib, book, "lock")).unwrap();
    lock.lock().unwrap();
    create_in(&env, &lib, book, EMMA);
    env.core.stop_audiobook(&lib, book).unwrap();
    drop(lock);
    // Longer than the pause of a run that waits.
    std::thread::sleep(Duration::from_millis(300));
    assert_eq!(voice_of_the_audiobook(&env.core, &lib, book), HEART);
}

#[test]
fn a_full_disk_in_a_later_run_keeps_the_part_of_the_earlier_one() {
    let env = Env::new();
    let (lib, book) = small_book(&env);
    ready(&env, "natural");
    let failed = |maker: ryn_core::listening::VoiceMaker| {
        env.core
            .set_listening_parts(Arc::new(Manual::new(24_000)), maker);
        env.core.create_audiobook(&lib, book).unwrap();
        wait("the failure", || {
            match env.core.audiobook(&lib, book).unwrap() {
                AudiobookState::Failed { message, kept, .. } => Some((message, kept.is_some())),
                _ => None,
            }
        })
    };
    let tires = TiresOut {
        speaks: 5,
        calls: 0,
    };
    let tires = Mutex::new(Some(tires));
    let (_, kept) = failed(Arc::new(move |_: &Path, _| {
        Ok(Box::new(tires.lock().unwrap().take().unwrap()) as Box<dyn Synth>)
    }));
    assert!(kept);
    let full = ryn_api::fault::Fault::DiskFull.message();
    let message = full.clone();
    let failure = failed(Arc::new(move |_: &Path, _| Err(message.clone())));
    assert_eq!(failure, (full, true));
}

#[test]
fn another_voice_in_one_process_stops_the_run_of_the_other() {
    let env = Env::new();
    let (lib, book) = small_book(&env);
    let other = Env::core_with(&env.paths, &env.http, &env.secrets);
    let run = HeldRun::start(&env, &lib, book);
    fake_parts(&other, Arc::new(Manual::new(24_000)));
    choose(&env, &lib, book, EMMA);
    other.create_audiobook(&lib, book).unwrap();
    wait("the stop", || {
        (!is_creating(&env.core, &lib, book)).then_some(())
    });
    assert_eq!(run.end(), 2, "the run went on");
    assert_eq!(voice_of_the_audiobook(&env.core, &lib, book), EMMA);
}

struct FailsAfterWait(Receiver<()>);

impl Synth for FailsAfterWait {
    fn speak(&mut self, _text: &str) -> Result<Vec<f32>, TtsError> {
        let _ = self.0.recv();
        Err(TtsError::Engine("no sound".to_owned()))
    }
}

#[test]
fn a_failure_of_a_run_that_another_process_replaced_does_not_show() {
    let env = Env::new();
    let (lib, book) = small_book(&env);
    ready(&env, "natural");
    let other = Env::core_with(&env.paths, &env.http, &env.secrets);
    let (held, wait_for) = std::sync::mpsc::channel();
    let wait_for = Mutex::new(Some(wait_for));
    env.core.set_listening_parts(
        Arc::new(Manual::new(24_000)),
        Arc::new(move |_: &Path, _| {
            let wait_for = wait_for.lock().unwrap().take().unwrap();
            Ok(Box::new(FailsAfterWait(wait_for)) as Box<dyn Synth>)
        }),
    );
    env.core.create_audiobook(&lib, book).unwrap();
    wait("the run in the other process", || {
        is_creating(&other, &lib, book).then_some(())
    });
    fake_parts(&other, Arc::new(Manual::new(24_000)));
    choose(&env, &lib, book, EMMA);
    other.create_audiobook(&lib, book).unwrap();
    drop(held);
    assert_eq!(voice_of_the_audiobook(&other, &lib, book), EMMA);
    assert_eq!(voice_of_the_audiobook(&env.core, &lib, book), EMMA);
}

#[test]
fn a_voice_that_does_not_load_fails_and_the_next_choice_makes_the_audiobook() {
    let env = Env::new();
    let (lib, book) = small_book(&env);
    let run = HeldRun::start(&env, &lib, book);
    env.core.set_listening_parts(
        Arc::new(Manual::new(24_000)),
        Arc::new(|_: &Path, _| Err("damaged".to_owned())),
    );
    choose(&env, &lib, book, EMMA);
    env.core.create_audiobook(&lib, book).unwrap();
    drop(run.held);
    wait("the failure", || {
        let state = env.core.audiobook(&lib, book).unwrap();
        matches!(state, AudiobookState::Failed { .. }).then_some(())
    });
    fake_parts(&env.core, Arc::new(Manual::new(24_000)));
    choose(&env, &lib, book, HEART);
    env.core.create_audiobook(&lib, book).unwrap();
    assert_eq!(voice_of_the_audiobook(&env.core, &lib, book), HEART);
}

#[test]
fn an_audiobook_in_work_names_its_own_voice_beside_the_voice_of_the_book() {
    let env = Env::new();
    let (lib, book) = small_book(&env);
    let other = Env::core_with(&env.paths, &env.http, &env.secrets);
    let run = HeldRun::start(&env, &lib, book);
    choose(&env, &lib, book, EMMA);
    for core in [&env.core, &other] {
        let voices = wait("the run", || match core.audiobook(&lib, book).unwrap() {
            AudiobookState::Creating {
                voice, voice_id, ..
            } => Some((voice_id, voice.map(|v| v.id))),
            _ => None,
        });
        assert_eq!(voices, (HEART.to_owned(), Some(EMMA.to_owned())));
    }
    drop(run);
}

#[test]
fn a_creation_that_read_its_voice_late_does_not_stop_a_newer_one() {
    let env = Env::new();
    let (lib, book) = small_book(&env);
    let late = env.core.listening().begin_creation(&env.core, &lib, book);
    let run = HeldRun::start(&env, &lib, book);
    create_late(&env, &lib, book, late);
    let late = env.core.listening().begin_creation(&env.core, &lib, book);
    choose(&env, &lib, book, HEART);
    env.core.create_audiobook(&lib, book).unwrap();
    create_late(&env, &lib, book, late);
    drop(run.held);
    assert_eq!(voice_of_the_audiobook(&env.core, &lib, book), HEART);
}

#[test]
fn free_space_deletes_the_audiobooks_of_the_removed_books() {
    let env = Env::new();
    let lib = env.imported_books(&[BookId(3), PIRANESI]);
    let removed = spoken(&env, &lib, PIRANESI);
    let kept = spoken(&env, &lib, BookId(3));
    env.core.remove_book(&lib, PIRANESI).unwrap();
    env.core.compact(&lib).unwrap();
    assert!(!removed.exists());
    assert!(kept.join("cb").join("cb00.opus").is_file());

    env.core.remove_books(&lib, &[BookId(3)]).unwrap();
    let job = env.core.start_compact(&lib).unwrap();
    wait("the end of Free space", || {
        let jobs = env.core.jobs().unwrap();
        let state = jobs.into_iter().find(|j| j.id == job.id).unwrap().state;
        (state == JobState::Done).then_some(())
    });
    assert!(!kept.exists());
}

fn walk(dir: &Path) -> Vec<std::path::PathBuf> {
    let mut out = Vec::new();
    if let Ok(entries) = std::fs::read_dir(dir) {
        for entry in entries.flatten() {
            let path = entry.path();
            if path.is_dir() {
                out.extend(walk(&path));
            } else {
                out.push(path);
            }
        }
    }
    out
}

#[test]
#[ignore = "on request, the speech checks: downloads voices from the network"]
fn a_real_download_from_the_servers_speaks() {
    let home = tempfile::tempdir().unwrap();
    let paths = ryn_core::config::Paths::for_home(home.path());
    let core =
        Core::production_with_secrets(paths, Arc::new(ryn_core::MemorySecrets::default())).unwrap();
    let packs =
        std::env::var("RYN_REAL_PACKS").unwrap_or_else(|_| "standard-chaowen,natural".to_owned());
    for pack in packs.split(',') {
        core.download_voice_pack(pack).unwrap();
        let deadline = Instant::now() + Duration::from_secs(1800);
        loop {
            let state = core
                .speak_settings(&[])
                .unwrap()
                .packs
                .into_iter()
                .find(|p| p.id == pack)
                .unwrap()
                .state;
            match state {
                ryn_api::DictionaryState::Ready => break,
                ryn_api::DictionaryState::Failed { .. } => panic!("{pack}: {state:?}"),
                _ => {}
            }
            assert!(Instant::now() < deadline, "{pack}: {state:?}");
            std::thread::sleep(Duration::from_millis(500));
        }
        let folder = ryn_core::config::Paths::for_home(home.path())
            .voices_folder()
            .join(pack);
        assert!(folder.join("espeak-ng-data/en_dict").is_file(), "{pack}");
        let voices: Vec<_> = ryn_tts::catalog::voices()
            .iter()
            .filter(|v| v.pack == pack)
            .collect();
        let voice = voices
            .iter()
            .find(|v| ryn_tts::catalog::primary(v.tag) != "en")
            .or(voices.first())
            .unwrap();
        let text = ryn_tts::samples::text(&ryn_tts::catalog::primary(voice.tag));
        let samples = ryn_tts::engine::load(&folder, voice)
            .unwrap()
            .speak(text)
            .unwrap();
        eprintln!("{pack}: {} spoke {} samples", voice.id, samples.len());
        assert!(samples.len() > 12_000, "{pack}: {}", samples.len());
    }
}

#[test]
fn a_fresh_install_has_no_voice_and_no_model() {
    let env = Env::new();
    let settings = env.core.speak_settings(&["eng".to_owned()]).unwrap();
    assert!(!settings.packs.is_empty());
    for pack in &settings.packs {
        assert_eq!(
            pack.state,
            ryn_api::DictionaryState::NotDownloaded,
            "{}",
            pack.id
        );
        assert_eq!(pack.kept, 0, "{}", pack.id);
    }
    assert!(settings.languages.iter().all(|l| l.voice.is_none()));
    assert!(!env.paths.voices_folder().exists());
}

#[cfg(unix)]
#[test]
#[ignore = "on request, the speech checks: speaks a whole book with a real voice"]
fn a_full_book_audiobook_plays_after_a_restart() {
    let packs = std::path::PathBuf::from(std::env::var_os("RYN_TTS_PACKS").unwrap());
    let book_file = std::path::PathBuf::from(std::env::var_os("RYN_BOOK").unwrap());
    let mut env = Env::new();
    let lib = env.core.create_library("Books").unwrap().id;
    let pack = "standard-cori";
    let folder = env.paths.voices_folder().join(pack);
    std::fs::create_dir_all(env.paths.voices_folder()).unwrap();
    std::os::unix::fs::symlink(packs.join(pack), &folder).unwrap();
    ready(&env, pack);
    env.core
        .set_language_voice("en", Some("standard-cori"))
        .unwrap();
    let book = env.core.add_books(&lib, &[book_file]).unwrap().added[0];
    let started = Instant::now();
    env.core.create_audiobook(&lib, book).unwrap();
    let bytes = loop {
        match env.core.audiobook(&lib, book).unwrap() {
            AudiobookState::Ready { bytes, voice, .. } => {
                assert_eq!(voice, "Cori");
                break bytes;
            }
            AudiobookState::Failed { message, .. } => panic!("{message}"),
            _ => {}
        }
        assert!(
            started.elapsed() < Duration::from_secs(4 * 3600),
            "too slow"
        );
        std::thread::sleep(Duration::from_secs(1));
    };
    eprintln!(
        "audiobook: {} MB in {} s",
        bytes / 1_000_000,
        started.elapsed().as_secs()
    );
    env.core = Env::core_with(&env.paths, &env.http, &env.secrets);
    let calls = fake_parts(&env.core, Arc::new(Manual::new(24_000)));
    assert!(matches!(
        env.core.audiobook(&lib, book).unwrap(),
        AudiobookState::Ready { .. }
    ));
    let reader = env.core.open_reader(&lib, book).unwrap();
    listen(
        &env.core,
        &ListenRequest {
            listening: ListenTurn::begin().listening,
            source: ListenSource::Book {
                library: lib.clone(),
                book,
            },
            from: ReadingPosition {
                chapter: reader.chapters[0].clone(),
                offset: 0,
            },
            word: false,
            chapters: reader.chapters,
            language: reader.language,
            voice: ListenVoice::OfBook,
            paused: false,
        },
    )
    .unwrap();
    wait("playing", || {
        (env.core.listen_state().unwrap().status == ListenStatus::Playing).then_some(())
    });
    std::thread::sleep(Duration::from_millis(500));
    assert_eq!(calls.load(Ordering::SeqCst), 0, "the voice spoke again");
    control(&env.core, &ListenControl::Stop).unwrap();
}

struct WordVoice {
    id: &'static str,
    texts: Arc<std::sync::Mutex<Vec<(&'static str, String)>>>,
}

impl Synth for WordVoice {
    fn speak(&mut self, text: &str) -> Result<Vec<f32>, TtsError> {
        self.texts.lock().unwrap().push((self.id, text.to_owned()));
        Ok(vec![0.2; 1200 * text.chars().count()])
    }
}

#[test]
fn a_new_voice_goes_on_from_the_word_that_plays() {
    let env = Env::new();
    let lib = env.imported_books(&[PIRANESI]);
    let output = Arc::new(Manual::new(24_000));
    let texts = Arc::new(std::sync::Mutex::new(Vec::new()));
    let t = texts.clone();
    env.core.set_listening_parts(
        output.clone(),
        Arc::new(move |_folder: &Path, spec| {
            Ok(Box::new(WordVoice {
                id: spec.id,
                texts: t.clone(),
            }) as Box<dyn Synth>)
        }),
    );
    ready(&env, "natural");
    let state = || env.core.listen_state().unwrap();
    assert!(matches!(
        listen(&env.core, &request(&env, &lib)).unwrap(),
        ListenStart::Started(_)
    ));
    let mut playing = wait("playing", || {
        let s = state();
        (s.status == ListenStatus::Playing).then_some(s)
    });
    for _ in 0..30 {
        if playing.end - playing.start > 40 {
            break;
        }
        control(&env.core, &ListenControl::Forward).unwrap();
        let before = playing.start;
        playing = wait("the next sentence", || {
            let s = state();
            (s.status == ListenStatus::Playing && s.start != before).then_some(s)
        });
    }
    assert!(playing.end - playing.start > 40, "{playing:?}");
    let len = wait("its clip", || output.playing()).len;
    // Less than half leaves enough words for the new voice (`MIN_HEAD_WORDS`).
    output.advance(len * 4 / 10);
    control(
        &env.core,
        &ListenControl::Voice("natural-george".to_owned()),
    )
    .unwrap();
    let first = wait("the new voice", || {
        let texts = texts.lock().unwrap();
        texts
            .iter()
            .find(|(id, _)| *id == "natural-george")
            .map(|(_, text)| text.clone())
    });
    let texts = texts.lock().unwrap().clone();
    assert!(
        texts.iter().any(|(id, text)| *id != "natural-george"
            && text.ends_with(&first)
            && text.len() > first.len()),
        "{first:?} in {texts:?}"
    );
    let now = wait("playing again", || {
        let s = state();
        (s.status == ListenStatus::Playing).then_some(s)
    });
    assert_eq!((now.chapter, now.start), (playing.chapter, playing.start));
    control(&env.core, &ListenControl::Stop).unwrap();
}

#[test]
fn a_choice_before_the_text_is_there_reaches_the_voice() {
    let env = Env::new();
    let (lib, book) = small_book(&env);
    fake_parts(&env.core, Arc::new(Manual::new(24_000)));
    ready(&env, "natural");
    let mut request = request_of(&env, &lib, book);
    request.from.chapter = request.chapters[1].clone();
    let text = env.core.local_fetch(&request.source).unwrap();
    let gate = Arc::new(Mutex::new(()));
    let closed = gate.lock().unwrap();
    let opens = gate.clone();
    let fetch: ryn_core::listening::Fetch = Arc::new(move |chapter| {
        drop(opens.lock());
        text(chapter)
    });
    let start = env.core.listen_with(&request, fetch, None, None);
    assert!(matches!(start, Ok(ListenStart::Started(_))), "{start:?}");
    for call in [
        ListenControl::Pause,
        ListenControl::Voice("natural-george".to_owned()),
    ] {
        control(&env.core, &call).unwrap();
    }
    let state = || env.core.listen_state().unwrap();
    let voice = state().voice.map(|voice| voice.id);
    assert_eq!(voice.as_deref(), Some("natural-george"));
    assert_eq!(state().status, ListenStatus::Paused);
    drop(closed);
    control(&env.core, &ListenControl::Resume).unwrap();
    let playing = wait("playing", || {
        let now = state();
        (now.status == ListenStatus::Playing).then_some(now)
    });
    assert_eq!(playing.chapter, 1);
    control(&env.core, &ListenControl::Stop).unwrap();
}

#[test]
fn a_stop_while_listening_starts_cancels_only_that_start() {
    let env = Env::new();
    let lib = env.imported_books(&[PIRANESI]);
    let output = Arc::new(Manual::new(24_000));
    fake_parts(&env.core, output.clone());
    ready(&env, "natural");
    let request = request(&env, &lib);
    let state = || env.core.listen_state().unwrap().status;
    let start = |listening| {
        let request = ListenRequest {
            listening,
            ..request.clone()
        };
        let fetch = env.core.local_fetch(&request.source).unwrap();
        env.core.listen_with(&request, fetch, None, None).unwrap()
    };

    let slow = ListenTurn::begin().listening;
    env.core.listening().begin_start(slow);
    control(&env.core, &ListenControl::Stop).unwrap();
    let late = start(slow);
    assert_eq!(state(), ListenStatus::Off);
    assert_eq!(late, ListenStart::Stopped);

    let next = start(ListenTurn::begin().listening);
    assert!(matches!(next, ListenStart::Started(_)), "{next:?}");
    start(slow);
    wait("playing", || {
        (state() == ListenStatus::Playing).then_some(())
    });
    assert!(!output.queued().is_empty());
    control(&env.core, &ListenControl::Stop).unwrap();
    assert_eq!(state(), ListenStatus::Off);
}

#[test]
fn a_seek_to_a_chapter_that_does_not_load_says_why_and_the_voice_reads_on() {
    let env = Env::new();
    let lib = env.imported_books(&[PIRANESI]);
    fake_parts(&env.core, Arc::new(Manual::new(24_000)));
    ready(&env, "natural");
    let mut request = request(&env, &lib);
    let last = request.chapters.len() + 10;
    let more = (request.chapters.len()..=last).map(|i| format!("after-{i}.xhtml"));
    request.chapters.extend(more);
    let book = env.core.local_fetch(&request.source).unwrap();
    let fetch: ryn_core::listening::Fetch = Arc::new(move |index| {
        if index as usize == last {
            return Err(ryn_api::ApiError::other("The computer is away."));
        }
        book(index)
    });
    env.core.listen_with(&request, fetch, None, None).unwrap();
    let playing = || {
        let state = env.core.listen_state().unwrap();
        (state.status == ListenStatus::Playing).then_some(state)
    };
    let before = wait("playing", playing);
    let seek = control(
        &env.core,
        &ListenControl::Seek(ReadingPosition {
            chapter: request.chapters[last].clone(),
            offset: 0,
        }),
    );
    let after = env.core.listen_state().unwrap();
    control(&env.core, &ListenControl::Stop).unwrap();
    assert_eq!(seek.unwrap_err().message, "The computer is away.");
    assert_eq!(after.status, ListenStatus::Playing);
    assert_eq!((after.chapter, after.start), (before.chapter, before.start));
}

fn narrated_book(env: &Env, lib: &ryn_api::LibraryId) -> (BookId, ListenRequest) {
    use ryn_fixtures::narration::{self, Audio, Voice};
    let file = env.file(
        "night-crossing.epub",
        &narration::epub_in(&Voice::Tone, Audio::Aac).unwrap(),
    );
    let book = env.core.add_books(lib, &[file]).unwrap().added[0];
    let opened = env.core.open_reader(lib, book).unwrap();
    let request = ListenRequest {
        listening: ListenTurn::begin().listening,
        source: ListenSource::Book {
            library: lib.clone(),
            book,
        },
        from: ReadingPosition {
            chapter: opened.chapters[0].clone(),
            offset: 0,
        },
        word: false,
        chapters: opened.chapters,
        language: opened.language,
        voice: ListenVoice::OfBook,
        paused: false,
    };
    (book, request)
}

fn part_ranges(chapter: usize) -> Vec<std::ops::Range<u32>> {
    use ryn_fixtures::narration::{self, Voice};
    let files = narration::files(&Voice::Tone).unwrap();
    let name = format!("OEBPS/text/chapter{}.xhtml", chapter + 1);
    let (_, html) = files.iter().find(|(path, _)| *path == name).unwrap();
    let text = ryn_formats::ChapterText::parse_for_reading(&String::from_utf8_lossy(html));
    narration::parts()
        .into_iter()
        .filter(|p| p.chapter == chapter)
        .map(|p| {
            let range = text.element(&p.id).unwrap();
            range.start as u32..range.end as u32
        })
        .collect()
}

#[test]
fn a_narrated_book_plays_its_narration_with_no_voice_and_the_mark_follows_its_parts() {
    let env = Env::new();
    let lib = env.core.create_library("Books").unwrap().id;
    let output = Arc::new(Manual::new(24_000));
    let calls = fake_parts(&env.core, output.clone());
    let (_, request) = narrated_book(&env, &lib);
    assert_eq!(listen(&env.core, &request).unwrap(), ListenStart::Narration);
    let state = || env.core.listen_state().unwrap();
    let first = wait("playing", || {
        let s = state();
        (s.status == ListenStatus::Playing).then_some(s)
    });
    assert!(first.narration && first.narrated && first.passage);
    assert_eq!(first.voice, None);
    let ranges = part_ranges(0);
    let marked = |s: &ryn_api::ListenState| s.word.clone().expect("a mark");
    assert_eq!(marked(&first), ranges[0]);
    let len = wait("its clip", || output.playing()).len;
    output.advance(len);
    let next = wait("the next part", || {
        let s = state();
        (s.start != first.start).then_some(s)
    });
    assert_eq!(marked(&next), ranges[1]);
    assert_eq!(calls.load(Ordering::SeqCst), 0, "no voice speaks");
    control(&env.core, &ListenControl::Forward).unwrap();
    let third = wait("forward", || {
        let s = state();
        (s.start > next.start).then_some(s)
    });
    assert_eq!(marked(&third), ranges[2]);
    control(&env.core, &ListenControl::Stop).unwrap();
    assert_eq!(state().status, ListenStatus::Off);
}

#[test]
fn a_seek_in_a_narrated_book_goes_to_the_part_of_the_place() {
    let env = Env::new();
    let lib = env.core.create_library("Books").unwrap().id;
    let output = Arc::new(Manual::new(24_000));
    fake_parts(&env.core, output.clone());
    let (_, request) = narrated_book(&env, &lib);
    listen(&env.core, &request).unwrap();
    let ranges = part_ranges(1);
    let offset = ranges[2].start + 3;
    control(
        &env.core,
        &ListenControl::Seek(ReadingPosition {
            chapter: request.chapters[1].clone(),
            offset,
        }),
    )
    .unwrap();
    let state = wait("the part of the place", || {
        let s = env.core.listen_state().unwrap();
        (s.chapter == 1 && s.status == ListenStatus::Playing).then_some(s)
    });
    assert_eq!(state.word, Some(ranges[2].clone()));
}

#[test]
fn a_chosen_voice_reads_a_narrated_book_and_the_voice_chip_goes_back_to_the_narration() {
    let env = Env::new();
    let lib = env.core.create_library("Books").unwrap().id;
    let output = Arc::new(Manual::new(24_000));
    let calls = fake_parts(&env.core, output.clone());
    ready(&env, "natural");
    let (book, request) = narrated_book(&env, &lib);
    let state = || env.core.listen_state().unwrap();
    assert_eq!(listen(&env.core, &request).unwrap(), ListenStart::Narration);
    wait("playing", || {
        (state().status == ListenStatus::Playing).then_some(())
    });
    control(
        &env.core,
        &ListenControl::Voice("natural-george".to_owned()),
    )
    .unwrap();
    let voiced = wait("the voice", || {
        let s = state();
        (s.status == ListenStatus::Playing && !s.narration).then_some(s)
    });
    assert!(voiced.narrated, "the chip still offers the narration");
    assert!(!voiced.passage, "a voice gives word times");
    assert_eq!(
        voiced.voice.map(|v| v.id).as_deref(),
        Some("natural-george")
    );
    wait("the voice speaks", || {
        (calls.load(Ordering::SeqCst) > 0).then_some(())
    });
    control(&env.core, &ListenControl::Narration).unwrap();
    let narrated = wait("the narration again", || {
        let s = state();
        (s.status == ListenStatus::Playing && s.narration).then_some(s)
    });
    assert_eq!(narrated.voice, None);
    env.core
        .edit_details(
            &lib,
            book,
            &BookEdit {
                voice: Some(Some("natural-fable".to_owned())),
                ..BookEdit::default()
            },
        )
        .unwrap();
    match listen(&env.core, &request).unwrap() {
        ListenStart::Started(voice) => assert_eq!(voice.id, "natural-fable"),
        other => panic!("{other:?}"),
    }
    let s = wait("the chosen voice", || {
        let s = state();
        (s.status == ListenStatus::Playing).then_some(s)
    });
    assert!(!s.narration && s.narrated);
    control(&env.core, &ListenControl::Stop).unwrap();
}

fn voice_that_reads(core: &Core, request: &ListenRequest) -> ryn_api::VoiceOption {
    let start = listen(core, request).unwrap();
    control(core, &ListenControl::Stop).unwrap();
    match start {
        ListenStart::Started(voice) => voice,
        other => panic!("{other:?}"),
    }
}

fn wait_for_the_audiobook(core: &Core, lib: &LibraryId, book: BookId) {
    wait("ready", || match core.audiobook(lib, book).unwrap() {
        AudiobookState::Ready { .. } => Some(()),
        AudiobookState::Failed { message, .. } => panic!("{message}"),
        _ => None,
    });
}

#[test]
fn the_line_of_listen_names_the_voice_that_reads_a_narrated_book_with_an_audiobook() {
    use ryn_view::listen::model::{listen_item_line, voice_label};
    let env = Env::new();
    let lib = env.core.create_library("Books").unwrap().id;
    ready(&env, "natural");
    let (book, request) = narrated_book(&env, &lib);
    let chosen = BookEdit {
        voice: Some(Some("natural-emma".to_owned())),
        ..BookEdit::default()
    };
    env.core.edit_details(&lib, book, &chosen).unwrap();
    let run = HeldRun::start(&env, &lib, book);
    let line = || {
        let detail = env.core.book(&lib, book).unwrap();
        let state = env.core.audiobook(&lib, book).unwrap();
        listen_item_line(detail.narrated, Some(&state)).map(|(line, _)| line)
    };
    let creating = line();
    run.end();
    wait_for_the_audiobook(&env.core, &lib, book);
    let emma = voice_that_reads(&env.core, &request);
    assert_eq!(emma.id, "natural-emma");
    assert_eq!(line(), Some(voice_label(&emma)));
    assert_eq!(creating, Some(voice_label(&emma)));
}

fn page_of(env: &Env, lib: &LibraryId, book: BookId) -> ryn_view::state::ViewState {
    let mut state = ryn_view::state::ViewState::default();
    state.library.current = Some(lib.clone());
    state.book.selected = Some(book);
    state.book.detail = Some(env.core.book(lib, book).unwrap());
    let target = state.book_target().unwrap();
    state.apply_audiobook(&target, env.core.audiobook(lib, book).unwrap());
    state
}

#[test]
fn an_audiobook_of_a_narrated_book_in_its_automatic_voice_plays_in_the_reader() {
    use ryn_view::listen::actions::{begin_voice_of_audiobook, create_audiobook_in};
    let env = Env::new();
    let lib = env.core.create_library("Books").unwrap().id;
    fake_parts(&env.core, Arc::new(Manual::new(24_000)));
    ready(&env, "natural");
    let (book, request) = narrated_book(&env, &lib);
    let mut state = page_of(&env, &lib, book);
    assert!(state.book.ask_audiobook_voice(book));
    let voice = state.book.take_audiobook_voice().unwrap();
    let stores = ryn_view::open_stores::OpenStores::default();
    let voice = begin_voice_of_audiobook(&stores, lib.clone(), book, voice);
    create_audiobook_in(&env.core, &lib, book, Some(voice)).unwrap();
    wait_for_the_audiobook(&env.core, &lib, book);
    assert_eq!(voice_that_reads(&env.core, &request).name, "Heart");
}

#[test]
fn listen_in_the_reader_plays_the_audiobook_after_the_user_went_back_to_the_narration() {
    let env = Env::new();
    let lib = env.core.create_library("Books").unwrap().id;
    let calls = fake_parts(&env.core, Arc::new(Manual::new(24_000)));
    ready(&env, "natural");
    let (book, request) = narrated_book(&env, &lib);
    let choose = |voice: Option<&str>| {
        let edit = BookEdit {
            voice: Some(voice.map(str::to_owned)),
            ..BookEdit::default()
        };
        env.core.edit_details(&lib, book, &edit).unwrap();
    };
    choose(Some("natural-emma"));
    env.core.create_audiobook(&lib, book).unwrap();
    wait_for_the_audiobook(&env.core, &lib, book);
    choose(None);
    let spoken = calls.load(Ordering::SeqCst);
    let page = page_of(&env, &lib, book);
    let asked = ListenRequest {
        voice: page
            .book
            .audiobook_voice_over_narration(book)
            .map_or(ListenVoice::OfBook, ListenVoice::Voice),
        ..request.clone()
    };
    match listen(&env.core, &asked).unwrap() {
        ListenStart::Started(voice) => assert_eq!(voice.id, "natural-emma"),
        other => panic!("{other:?}"),
    }
    wait("playing", || {
        (env.core.listen_state().unwrap().status == ListenStatus::Playing).then_some(())
    });
    assert_eq!(calls.load(Ordering::SeqCst), spoken, "the audiobook plays");
    assert_eq!(env.core.book_voice(&lib, book).unwrap().chosen, None);
    assert_eq!(listen(&env.core, &request).unwrap(), ListenStart::Narration);
    control(&env.core, &ListenControl::Stop).unwrap();
}

#[test]
fn a_book_without_media_overlays_is_not_narrated() {
    let env = Env::new();
    let lib = env.imported_books(&[PIRANESI]);
    fake_parts(&env.core, Arc::new(Manual::new(24_000)));
    ready(&env, "natural");
    assert!(matches!(
        listen(&env.core, &request(&env, &lib)).unwrap(),
        ListenStart::Started(_)
    ));
    let s = wait("playing", || {
        let s = env.core.listen_state().unwrap();
        (s.status == ListenStatus::Playing).then_some(s)
    });
    assert!(!s.narration && !s.narrated);
    control(&env.core, &ListenControl::Stop).unwrap();
}

#[test]
fn a_narrated_book_file_outside_the_libraries_plays_its_narration() {
    use ryn_api::{FileContent, FileOpening};
    use ryn_fixtures::narration::{self, Audio, Voice};
    let env = Env::new();
    fake_parts(&env.core, Arc::new(Manual::new(24_000)));
    let path = env.file(
        "night-crossing.epub",
        &narration::epub_in(&Voice::Tone, Audio::Aac).unwrap(),
    );
    let FileOpening::Outside(file) = env.core.open_file(&path, None).unwrap() else {
        panic!("not opened outside the libraries");
    };
    let FileContent::Book(book) = &file.content else {
        panic!("not a book");
    };
    let request = ListenRequest {
        listening: ListenTurn::begin().listening,
        source: ListenSource::File(file.id),
        from: ReadingPosition {
            chapter: book.chapters[1].clone(),
            offset: 0,
        },
        word: false,
        chapters: book.chapters.clone(),
        language: book.language.clone(),
        voice: ListenVoice::OfBook,
        paused: false,
    };
    assert_eq!(listen(&env.core, &request).unwrap(), ListenStart::Narration);
    let s = wait("playing", || {
        let s = env.core.listen_state().unwrap();
        (s.status == ListenStatus::Playing).then_some(s)
    });
    assert_eq!(s.chapter, 1);
    assert_eq!(s.word, Some(part_ranges(1)[0].clone()));
    control(&env.core, &ListenControl::Stop).unwrap();
}

#[test]
fn a_pack_without_a_folder_of_voices_is_removed_already() {
    let env = Env::new();
    std::fs::create_dir_all(&env.paths.app_support).unwrap();
    env.core.remove_voice_pack("natural").unwrap();
    assert!(!env.paths.voices_folder().exists());
}

#[test]
fn a_pack_in_an_app_folder_that_is_gone_gives_the_message_of_the_fault() {
    let env = Env::new();
    ready(&env, "natural");
    let away = env.dir.path().join("away");
    std::fs::rename(&env.paths.app_support, &away).unwrap();
    let error = env.core.remove_voice_pack("natural").unwrap_err();
    assert_eq!(
        error.message,
        ryn_api::fault::Fault::FolderGone.message(),
        "{error:?}"
    );
    assert!(!env.paths.app_support.exists());
}

#[test]
fn the_start_deletes_a_pack_that_a_stopped_removal_renamed() {
    let mut env = Env::new();
    let stopped = env.paths.voices_folder().join(".natural.2147483000-1.tmp");
    std::fs::create_dir_all(&stopped).unwrap();
    std::fs::write(stopped.join("model.onnx"), b"a").unwrap();
    env.restart();
    assert!(!stopped.exists());
}

#[test]
fn the_start_deletes_the_temporary_file_of_a_stopped_ready_marker() {
    let mut env = Env::new();
    ready(&env, "natural");
    let stopped = env
        .paths
        .voices_folder()
        .join("natural")
        .join(".ready.2147483000-1.tmp");
    std::fs::write(&stopped, b"a").unwrap();
    env.restart();
    assert!(!stopped.exists());
    assert!(
        env.paths
            .voices_folder()
            .join("natural")
            .join("ready")
            .exists()
    );
}

fn pack_state(env: &Env, pack: &str) -> ryn_api::DictionaryState {
    env.core
        .speak_settings(&[])
        .unwrap()
        .packs
        .into_iter()
        .find(|p| p.id == pack)
        .unwrap()
        .state
}

#[test]
fn a_pack_whose_marker_does_not_read_says_why() {
    let env = Env::new();
    ready(&env, "natural");
    let mark = env.paths.voices_folder().join("natural").join("ready");
    std::fs::remove_file(&mark).unwrap();
    std::fs::create_dir(&mark).unwrap();
    let state = pack_state(&env, "natural");
    assert!(
        matches!(state, ryn_api::DictionaryState::Failed { .. }),
        "{state:?}"
    );
}

#[test]
fn a_pack_in_an_app_folder_that_is_gone_says_why() {
    let env = Env::new();
    ready(&env, "natural");
    std::fs::rename(&env.paths.app_support, env.dir.path().join("away")).unwrap();
    assert_eq!(
        pack_state(&env, "natural"),
        ryn_api::DictionaryState::Failed {
            message: ryn_api::fault::Fault::FolderGone.message()
        }
    );
}

#[test]
fn a_ready_pack_is_ready_again_after_a_download_try_in_an_app_folder_that_was_gone() {
    let env = Env::new();
    ready(&env, "natural");
    let away = env.dir.path().join("away");
    std::fs::rename(&env.paths.app_support, &away).unwrap();
    env.core.download_voice_pack("natural").unwrap();
    wait("the failed try", || {
        matches!(
            pack_state(&env, "natural"),
            ryn_api::DictionaryState::Failed { .. }
        )
        .then_some(())
    });
    std::fs::rename(&away, &env.paths.app_support).unwrap();
    env.core.download_voice_pack("natural").unwrap();
    assert_eq!(pack_state(&env, "natural"), ryn_api::DictionaryState::Ready);
}

struct Recording(&'static str, Arc<parking_lot::Mutex<Vec<(String, String)>>>);

impl Synth for Recording {
    fn speak(&mut self, text: &str) -> Result<Vec<f32>, TtsError> {
        self.1.lock().push((self.0.to_owned(), text.to_owned()));
        Ok(vec![0.2; 4800])
    }
}

fn said(
    packs: &[&str],
    language: &str,
    body: &str,
    last: &str,
    audiobook: bool,
) -> Vec<(String, String)> {
    use ryn_api::{FileContent, FileOpening};
    let env = Env::new();
    let spoken = Arc::new(parking_lot::Mutex::new(Vec::new()));
    let s = spoken.clone();
    env.core.set_listening_parts(
        Arc::new(Manual::new(24_000)),
        Arc::new(
            move |_folder: &Path, spec: &'static ryn_tts::catalog::VoiceSpec| {
                Ok(Box::new(Recording(spec.id, s.clone())) as Box<dyn Synth>)
            },
        ),
    );
    for pack in packs {
        ready(&env, pack);
    }
    let mut spec = ryn_fixtures::books::BookSpec::new("Eline Vere", "Louis Couperus");
    spec.language = language.to_owned();
    spec.chapters = vec![Vec::new()];
    spec.blocks = vec![(0, 0, body.to_owned())];
    spec.images = vec![(
        "letter.jpg".to_owned(),
        ryn_fixtures::books::cover_jpeg([0; 3], [255; 3]),
    )];
    let path = env.file("eline-vere.epub", &ryn_fixtures::books::epub(&spec));
    let FileOpening::Outside(file) = env.core.open_file(&path, None).unwrap() else {
        panic!("not opened outside the libraries");
    };
    let FileContent::Book(book) = &file.content else {
        panic!("not a book");
    };
    let source = ListenSource::File(file.id);
    if audiobook {
        let fetch = env.core.local_fetch(&source).unwrap();
        env.core
            .create_audiobook_with(
                env.core.listening().begin_creation(
                    &env.core,
                    &LibraryId("a-library".to_owned()),
                    PIRANESI,
                ),
                fetch,
                book.language.as_deref(),
                None,
            )
            .unwrap();
    } else {
        let request = ListenRequest {
            listening: ListenTurn::begin().listening,
            source,
            from: ReadingPosition {
                chapter: book.chapters[0].clone(),
                offset: 0,
            },
            word: false,
            chapters: book.chapters.clone(),
            language: book.language.clone(),
            voice: ListenVoice::OfBook,
            paused: false,
        };
        assert!(matches!(
            listen(&env.core, &request).unwrap(),
            ListenStart::Started(_)
        ));
    }
    let said = wait(last, || {
        let said = spoken.lock().clone();
        said.iter()
            .any(|(_, text): &(String, String)| text.ends_with(last))
            .then_some(said)
    });
    control(&env.core, &ListenControl::Stop).unwrap();
    said
}

fn by_language(said: &[(String, String)]) -> Vec<(String, &str)> {
    said.iter()
        .map(|(voice, text)| {
            let tag = ryn_tts::catalog::voice(voice).unwrap().tag;
            (ryn_tts::catalog::primary(tag), text.as_str())
        })
        .collect()
}

#[test]
fn a_passage_that_the_book_marks_as_french_reads_in_the_french_voice() {
    let said = said(
        &["standard-pim", "natural"],
        "nl",
        "<p>—Maar ik verveel je met mijn klachten, <span lang=\"fr\">parlons autre chose</span>! viel hij zichzelven met veranderde stem in de rede.</p>",
        "in de rede.",
        false,
    );
    assert_eq!(
        by_language(&said),
        [
            ("nl".to_owned(), "—Maar ik verveel je met mijn klachten,"),
            ("fr".to_owned(), "parlons autre chose!"),
            (
                "nl".to_owned(),
                "viel hij zichzelven met veranderde stem in de rede."
            ),
        ]
    );
}

#[test]
fn the_natural_german_voice_gets_no_text_of_a_few_words() {
    for audiobook in [false, true] {
        let word = said(
            &["natural", "natural-de"],
            "en",
            "<p>The <i lang=\"de\">Zeitgeist</i> of the age had changed. <i lang=\"de\">Das war der Geist der Zeit.</i> So he said.</p>",
            "So he said.",
            audiobook,
        );
        assert_eq!(
            by_language(&word),
            [
                ("en".to_owned(), "The"),
                ("en".to_owned(), "Zeitgeist"),
                ("en".to_owned(), "of the age had changed."),
                ("de".to_owned(), "Das war der Geist der Zeit."),
                ("en".to_owned(), "So he said."),
            ],
            "audiobook: {audiobook}"
        );
        let german = said(
            &["natural", "natural-de"],
            "de",
            "<p>Er kam an diesem Abend spät nach Hause. Das <i lang=\"en\">rocking chair by the window</i> stand still und leer im Zimmer. Die Band spielte <i lang=\"en\">rock music</i>.</p>",
            "rock music.",
            audiobook,
        );
        assert_eq!(
            by_language(&german),
            [
                (
                    "de".to_owned(),
                    "Er kam an diesem Abend spät nach Hause, Das"
                ),
                ("en".to_owned(), "rocking chair by the window"),
                (
                    "de".to_owned(),
                    "stand still und leer im Zimmer, Die Band spielte"
                ),
                ("en".to_owned(), "rock music."),
            ],
            "audiobook: {audiobook}"
        );
    }
}

#[test]
fn a_picture_of_a_letter_in_a_paragraph_is_a_word_of_its_own() {
    let letter = |alt: &str| format!("<img src=\"../images/letter.jpg\" alt=\"{alt}\"/>");
    let (a, x, m) = (letter("A"), letter("X"), letter("M"));
    let said = said(
        &["natural"],
        "en",
        &format!(
            "<p>Let {a} be the centre of the circle.</p>\
             <p>We draw the line to {x}</p><p>Then we stop there.</p>\
             <p>We draw it to {x} </p><p>So we go on.</p>\
             <ul><li>the point {a}</li><li>the line and more</li></ul>\
             <h2>Appendix {a}</h2><p>The tables follow here.</p>\
             <p>{m}R. BENNET was among them.</p>"
        ),
        "among them.",
        false,
    );
    let texts: Vec<&str> = said.iter().map(|(_, text)| text.as_str()).collect();
    assert_eq!(
        texts,
        [
            "Let",
            "A be the centre of the circle.",
            "We draw the line to",
            "Then we stop there.",
            "We draw it to",
            "So we go on.",
            "the point",
            "the line and more",
            "Appendix",
            "The tables follow here.",
            "MR. BENNET was among them."
        ]
    );
}

#[test]
fn an_abbreviation_that_starts_a_chapter_keeps_its_capitals() {
    for (language, text) in [
        ("en", "AI is changing the way we work."),
        ("en", "UN troops arrived in the morning."),
        ("fr", "Un homme entra dans la salle."),
    ] {
        let written = match language {
            "fr" => text.replacen("Un", "UN", 1),
            _ => text.to_owned(),
        };
        let said = said(
            &["natural"],
            language,
            &format!("<h2>1865</h2><p>{written}</p>"),
            ".",
            false,
        );
        assert_eq!(said.last().unwrap().1, text);
    }
}

struct Gate(Arc<Mutex<()>>);

/// The book, whose chapter `held` loads only while the gate is open.
fn gated(env: &Env, request: &ListenRequest, held: u32) -> (Gate, ryn_core::listening::Fetch) {
    let text = env.core.local_fetch(&request.source).unwrap();
    let gate = Arc::new(Mutex::new(()));
    let opens = gate.clone();
    let fetch: ryn_core::listening::Fetch = Arc::new(move |chapter| {
        if chapter == held {
            drop(opens.lock());
        }
        let mut read = text(chapter)?;
        if chapter == 1
            && let Some(read) = &mut read
        {
            read.blocks.clear();
        }
        Ok(read)
    });
    (Gate(gate), fetch)
}

fn at(request: &ListenRequest, chapter: usize) -> ListenControl {
    ListenControl::Seek(ReadingPosition {
        chapter: request.chapters[chapter].clone(),
        offset: 0,
    })
}

fn plays(env: &Env) -> ryn_api::ListenState {
    wait("playing", || {
        let now = env.core.listen_state().unwrap();
        (now.status == ListenStatus::Playing).then_some(now)
    })
}

#[test]
fn a_new_voice_goes_on_at_the_last_jump_while_its_text_loads() {
    let env = Env::new();
    let (lib, book) = small_book(&env);
    fake_parts(&env.core, Arc::new(Manual::new(24_000)));
    ready(&env, "natural");
    let request = request_of(&env, &lib, book);
    let (gate, fetch) = gated(&env, &request, 2);
    let closed = gate.0.lock().unwrap();
    env.core.listen_with(&request, fetch, None, None).unwrap();
    assert_eq!(plays(&env).chapter, 0);
    control(&env.core, &at(&request, 1)).unwrap();
    let george = ListenControl::Voice("natural-george".to_owned());
    control(&env.core, &george).unwrap();
    let now = env.core.listen_state().unwrap();
    assert_eq!(now.voice.unwrap().id, "natural-george");
    drop(closed);
    assert_eq!(plays(&env).chapter, 2, "chapter 1 has no text");
    control(&env.core, &ListenControl::Stop).unwrap();
}

#[test]
fn a_jump_before_the_text_of_the_start_wins_over_the_start() {
    let env = Env::new();
    let (lib, book) = small_book(&env);
    fake_parts(&env.core, Arc::new(Manual::new(24_000)));
    ready(&env, "natural");
    let request = request_of(&env, &lib, book);
    let (gate, fetch) = gated(&env, &request, 0);
    let closed = gate.0.lock().unwrap();
    env.core.listen_with(&request, fetch, None, None).unwrap();
    control(&env.core, &at(&request, 2)).unwrap();
    drop(closed);
    assert_eq!(plays(&env).chapter, 2);
    control(&env.core, &ListenControl::Stop).unwrap();
}

#[test]
fn the_calls_of_a_listening_have_the_same_result_in_each_order() {
    let env = Env::new();
    let (lib, book) = small_book(&env);
    let output = Arc::new(Manual::new(24_000));
    fake_parts(&env.core, output.clone());
    ready(&env, "natural");
    let request = request_of(&env, &lib, book);
    let voice = |id: &str| ListenControl::Voice(id.to_owned());
    let calls = [
        None,
        Some(ListenControl::Pause),
        Some(voice("natural-george")),
        Some(ListenControl::Resume),
        Some(voice("natural-emma")),
        Some(ListenControl::Pause),
        Some(at(&request, 2)),
    ];
    for shift in 0..calls.len() {
        for reversed in [false, true] {
            let turn = ListenTurn::begin();
            let mut order: Vec<_> = calls
                .iter()
                .scan(turn, |turn, call| {
                    *turn = turn.next();
                    Some((*turn, call))
                })
                .collect();
            if reversed {
                order.reverse();
            }
            order.rotate_left(shift);
            for (turn, call) in order {
                match call {
                    Some(call) => env.core.listen_control(turn, call).unwrap(),
                    None => {
                        let request = ListenRequest {
                            listening: turn.listening,
                            ..request.clone()
                        };
                        env.core.listen(&request).unwrap();
                    }
                }
            }
            let now = wait("the text", || {
                let now = env.core.listen_state().unwrap();
                (now.end > 0).then_some(now)
            });
            let case = format!("shift {shift}, reversed: {reversed}");
            assert_eq!(now.status, ListenStatus::Paused, "{case}");
            assert_eq!(now.voice.unwrap().id, "natural-emma", "{case}");
            assert_eq!(now.chapter, 2, "{case}");
            wait("a clip", || output.playing());
            output.advance(100);
            let played = output.playing().unwrap().played;
            assert_eq!(played, 0, "{case}: a sound of a paused voice");
        }
    }
    control(&env.core, &ListenControl::Stop).unwrap();
}

#[test]
fn an_older_listening_changes_nothing_and_a_refused_start_ends_it() {
    let env = Env::new();
    let (lib, book) = small_book(&env);
    let output = Arc::new(Manual::new(24_000));
    fake_parts(&env.core, output.clone());
    ready(&env, "natural");
    let request = request_of(&env, &lib, book);
    let old = ListenTurn {
        listening: request.listening,
        order: request.listening,
    };
    let stop = ListenTurn::begin();
    listen(&env.core, &request).unwrap();
    for (turn, call) in [
        (stop, ListenControl::Stop),
        (old.next(), ListenControl::Pause),
        (old.next(), at(&request, 2)),
    ] {
        env.core.listen_control(turn, &call).unwrap();
        assert_eq!(env.core.listen(&request).unwrap(), ListenStart::Stopped);
        assert_eq!(plays(&env).chapter, 0, "{call:?}");
    }
    let emma = ListenControl::Voice("natural-emma".to_owned());
    control(&env.core, &emma).unwrap();
    assert_eq!(
        plays(&env).voice.unwrap().id,
        "natural-emma",
        "no old pause"
    );

    let mut gone = request;
    gone.listening = ListenTurn::begin().listening;
    gone.source = ListenSource::Book {
        library: LibraryId("gone".into()),
        book,
    };
    env.core.listen(&gone).unwrap_err();
    assert_eq!(env.core.listen_state().unwrap().status, ListenStatus::Off);
    assert!(output.queued().is_empty());
}
