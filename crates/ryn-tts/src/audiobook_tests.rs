use std::sync::Arc;
use std::sync::atomic::AtomicUsize;

use super::*;
use crate::TtsError;
use crate::text::Sentence;

struct TwoChapters;

impl Book for TwoChapters {
    fn sentences(&self, chapter: u32) -> Result<Option<Vec<Sentence>>, String> {
        if chapter > 1 {
            return Ok(None);
        }
        let texts: &[&str] = if chapter == 0 {
            &["Aa.", "Bb."]
        } else {
            &["Cc."]
        };
        Ok(Some(
            texts
                .iter()
                .enumerate()
                .map(|(i, t)| Sentence::from_text(chapter, i as u32 * 4, t))
                .collect(),
        ))
    }
}

struct Counting(Arc<AtomicUsize>);

impl Synth for Counting {
    fn speak(&mut self, _text: &str) -> Result<Vec<f32>, TtsError> {
        self.0.fetch_add(1, Ordering::SeqCst);
        Ok(vec![0.2; RATE as usize / 2])
    }
}

fn mark() -> Mark {
    Mark {
        voice: "v".to_owned(),
        model: "m".to_owned(),
    }
}

fn run(folder: &Folder, cache: Option<&AudioCache>, stop: &AtomicBool) -> (Outcome, usize, u32) {
    let calls = Arc::new(AtomicUsize::new(0));
    let c = calls.clone();
    let progress = Progress::default();
    let outcome = create(Job {
        book: &TwoChapters,
        folder,
        voice: "v",
        revision: "r",
        mark: &mark(),
        loader: Box::new(move || Ok(Box::new(Counting(c)) as Box<dyn Synth>)),
        others: HashMap::new(),
        cache,
        stop,
        progress: &progress,
    })
    .expect("create");
    (outcome, calls.load(Ordering::SeqCst), progress.percent())
}

#[test]
fn every_sentence_goes_into_the_folder_and_the_manifest_comes_last() {
    let dir = tempfile::tempdir().expect("dir");
    let folder = Folder::new(dir.path().join("book"));
    assert!(manifest(&folder).is_none());
    let (outcome, calls, percent) = run(&folder, None, &AtomicBool::new(false));
    let Outcome::Done(done) = outcome else {
        panic!("stopped")
    };
    assert_eq!(calls, 3);
    assert_eq!(percent, 100);
    assert_eq!(manifest(&folder), Some(done));
    for t in ["Aa.", "Bb.", "Cc."] {
        let bytes = folder.get(&audio_key(t, "v", "r")).expect("file");
        assert!(audio::is_marked(&bytes));
    }
}

#[test]
fn a_new_run_goes_on_from_the_files_and_the_cache() {
    let dir = tempfile::tempdir().expect("dir");
    let folder = Folder::new(dir.path().join("book"));
    let cache = AudioCache::new(dir.path().join("cache"), 1 << 20);
    let bytes = audio::encode(&[0.1; 1200], &mark()).expect("encode");
    folder
        .put(&audio_key("Aa.", "v", "r"), &bytes)
        .expect("put");
    cache.put(&audio_key("Bb.", "v", "r"), &bytes).expect("put");
    let (outcome, calls, _) = run(&folder, Some(&cache), &AtomicBool::new(false));
    assert!(matches!(outcome, Outcome::Done(_)));
    assert_eq!(calls, 1);
    assert!(folder.has(&audio_key("Bb.", "v", "r")));
}

#[test]
fn a_stop_writes_no_manifest() {
    let dir = tempfile::tempdir().expect("dir");
    let folder = Folder::new(dir.path().join("book"));
    let (outcome, _, _) = run(&folder, None, &AtomicBool::new(true));
    assert!(matches!(outcome, Outcome::Stopped));
    assert!(manifest(&folder).is_none());
    // Nothing was done: the book screen says nothing of a stopped run.
    assert_eq!(kept(&folder), None);
}

#[test]
fn the_real_time_factor_compares_speech_with_work() {
    let rtf = real_time_factor(&mut Counting(Arc::new(AtomicUsize::new(0)))).expect("rtf");
    assert!(rtf > KEEPS_UP, "{rtf}");
}

/// A voice that asks the run to stop after its first sentence.
struct StopsAfterOne(Arc<AtomicBool>);

impl Synth for StopsAfterOne {
    fn speak(&mut self, _text: &str) -> Result<Vec<f32>, TtsError> {
        self.0.store(true, Ordering::SeqCst);
        Ok(vec![0.2; RATE as usize / 2])
    }
}

#[test]
fn a_stopped_run_keeps_its_voice_and_percent_until_the_audiobook_is_done() {
    let dir = tempfile::tempdir().expect("dir");
    let folder = Folder::new(dir.path().join("book"));
    assert_eq!(kept(&folder), None);
    let stop = Arc::new(AtomicBool::new(false));
    let s = stop.clone();
    let progress = Progress::default();
    let outcome = create(Job {
        book: &TwoChapters,
        folder: &folder,
        voice: "v",
        revision: "r",
        mark: &mark(),
        loader: Box::new(move || Ok(Box::new(StopsAfterOne(s)) as Box<dyn Synth>)),
        others: HashMap::new(),
        cache: None,
        stop: &stop,
        progress: &progress,
    })
    .expect("create");
    assert!(matches!(outcome, Outcome::Stopped));
    // "Aa." is 3 of the 9 characters of the book.
    assert_eq!(
        kept(&folder),
        Some(Kept {
            voice: "v".to_owned(),
            percent: 33
        })
    );
    let (outcome, calls, _) = run(&folder, None, &AtomicBool::new(false));
    assert!(matches!(outcome, Outcome::Done(_)));
    assert_eq!(calls, 2);
    assert_eq!(kept(&folder), None);
}

#[test]
fn the_time_left_comes_from_the_speed_of_the_voice_in_this_run() {
    let progress = Progress::default();
    assert_eq!(progress.seconds_left(), None);
    progress.total.store(1000, Ordering::Relaxed);
    progress.done.store(100, Ordering::Relaxed);
    // Files that were there count as done, but say nothing of the speed.
    assert_eq!(progress.seconds_left(), None);
    // 50 characters in 2 s: the 900 characters left take 36 s.
    progress.spoken.store(50, Ordering::Relaxed);
    progress.spoken_ms.store(2000, Ordering::Relaxed);
    assert_eq!(progress.seconds_left(), Some(36));
    progress.done.store(1000, Ordering::Relaxed);
    assert_eq!(progress.seconds_left(), Some(0));
}

#[test]
fn a_run_measures_the_speech_of_the_voice_only() {
    let dir = tempfile::tempdir().expect("dir");
    let folder = Folder::new(dir.path().join("book"));
    let bytes = audio::encode(&[0.1; 1200], &mark()).expect("encode");
    folder
        .put(&audio_key("Aa.", "v", "r"), &bytes)
        .expect("put");
    let calls = Arc::new(AtomicUsize::new(0));
    let c = calls.clone();
    let progress = Progress::default();
    create(Job {
        book: &TwoChapters,
        folder: &folder,
        voice: "v",
        revision: "r",
        mark: &mark(),
        loader: Box::new(move || Ok(Box::new(Counting(c)) as Box<dyn Synth>)),
        others: HashMap::new(),
        cache: None,
        stop: &AtomicBool::new(false),
        progress: &progress,
    })
    .expect("create");
    // "Bb." and "Cc." were spoken; "Aa." was in the folder.
    assert_eq!(progress.spoken.load(Ordering::Relaxed), 6);
}

/// A voice that fails to speak the texts of its list, and counts its calls.
struct Fails(&'static [&'static str], Arc<AtomicUsize>);

impl Synth for Fails {
    fn speak(&mut self, text: &str) -> Result<Vec<f32>, TtsError> {
        self.1.fetch_add(1, Ordering::SeqCst);
        if self.0.contains(&text) {
            return Err(TtsError::Engine(format!("no sound for {text}")));
        }
        Ok(vec![0.2; RATE as usize / 2])
    }
}

/// A run of [`TwoChapters`] with a voice that fails to speak `fails`.
fn run_failing(
    folder: &Folder,
    fails: &'static [&'static str],
) -> (Result<Outcome, String>, usize, u32) {
    let calls = Arc::new(AtomicUsize::new(0));
    let c = calls.clone();
    let progress = Progress::default();
    let outcome = create(Job {
        book: &TwoChapters,
        folder,
        voice: "v",
        revision: "r",
        mark: &mark(),
        loader: Box::new(move || Ok(Box::new(Fails(fails, c)) as Box<dyn Synth>)),
        others: HashMap::new(),
        cache: None,
        stop: &AtomicBool::new(false),
        progress: &progress,
    });
    (outcome, calls.load(Ordering::SeqCst), progress.percent())
}

#[test]
fn one_sentence_that_does_not_speak_is_skipped_and_the_run_goes_on() {
    let dir = tempfile::tempdir().expect("dir");
    let folder = Folder::new(dir.path().join("book"));
    let (outcome, calls, percent) = run_failing(&folder, &["Bb."]);
    let Ok(Outcome::Done(_)) = outcome else {
        panic!("the run did not end as done")
    };
    assert_eq!(calls, 3);
    assert_eq!(percent, 100);
    assert!(folder.has(&audio_key("Aa.", "v", "r")));
    assert!(!folder.has(&audio_key("Bb.", "v", "r")));
    assert!(folder.has(&audio_key("Cc.", "v", "r")));
}

#[test]
fn a_voice_that_fails_sentence_after_sentence_fails_the_run() {
    let dir = tempfile::tempdir().expect("dir");
    let folder = Folder::new(dir.path().join("book"));
    // "Aa." is in the folder from an earlier run: two sentences in a row that fail after
    // it do not fail the run.
    let bytes = audio::encode(&[0.1; 1200], &mark()).expect("encode");
    folder
        .put(&audio_key("Aa.", "v", "r"), &bytes)
        .expect("put");
    let (outcome, _, _) = run_failing(&folder, &["Bb.", "Cc."]);
    assert!(matches!(outcome, Ok(Outcome::Done(_))));
    let dir = tempfile::tempdir().expect("dir");
    let folder = Folder::new(dir.path().join("book"));
    let (outcome, calls, _) = run_failing(&folder, &["Aa.", "Bb.", "Cc."]);
    match outcome {
        Err(message) => assert_eq!(
            message,
            TtsError::Engine("no sound for Cc.".to_owned()).to_string()
        ),
        Ok(_) => panic!("a voice that speaks nothing made an audiobook"),
    }
    assert_eq!(calls, crate::narrator::UNSPOKEN_IN_A_ROW);
    assert!(manifest(&folder).is_none());
}

/// `audiobook.json` marks a complete audiobook. The app reads only the voice and the
/// revision of it: the other fields are a note. A manifest that a later version writes
/// without them, or with fields of its own, still marks the audiobook complete
/// (`docs/storage.md`, "Voices").
#[test]
fn a_manifest_with_only_the_voice_and_the_revision_marks_a_complete_audiobook() {
    let dir = tempfile::tempdir().expect("dir");
    let folder = Folder::new(dir.path().join("book"));
    std::fs::create_dir_all(folder.dir()).expect("folder");
    std::fs::write(
        folder.dir().join(MANIFEST),
        r#"{"voice":"af_heart","revision":"r1 0123456789abcdef","chapters":12}"#,
    )
    .expect("manifest");
    let read = manifest(&folder).expect("a complete audiobook");
    assert_eq!(read.voice, "af_heart");
    assert_eq!(read.revision, "r1 0123456789abcdef");
    assert_eq!(kept(&folder), None);
}

/// The manifest holds what the app reads, and nothing else: the voice and the revision
/// (`docs/storage.md`, "Voices").
#[test]
fn the_manifest_holds_the_voice_and_the_revision() {
    let dir = tempfile::tempdir().expect("dir");
    let folder = Folder::new(dir.path().join("book"));
    let (outcome, _, _) = run(&folder, None, &AtomicBool::new(false));
    assert!(matches!(outcome, Outcome::Done(_)));
    let written: serde_json::Value =
        serde_json::from_slice(&std::fs::read(folder.dir().join(MANIFEST)).expect("manifest"))
            .expect("JSON");
    assert_eq!(written, serde_json::json!({"voice": "v", "revision": "r"}));
}
