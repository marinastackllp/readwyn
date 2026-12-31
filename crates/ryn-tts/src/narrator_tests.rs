use std::sync::atomic::AtomicUsize;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Instant;

use super::*;
use crate::output::{Manual, OutputState};

const LIMIT: Duration = Duration::from_secs(60);

struct FakeBook(Vec<Vec<&'static str>>);

impl Book for FakeBook {
    fn sentences(&self, chapter: u32) -> Result<Option<Vec<Sentence>>, String> {
        let mut offset = 0;
        let Some(texts) = self.0.get(chapter as usize) else {
            return Ok(None);
        };
        Ok(Some(
            texts
                .iter()
                .map(|t| {
                    let start = offset;
                    offset += t.chars().count() as u32 + 1;
                    Sentence::from_text(chapter, start, t)
                })
                .collect(),
        ))
    }
}

struct FakeSynth {
    calls: Arc<AtomicUsize>,
    texts: Arc<Mutex<Vec<String>>>,
    per_char: usize,
    fails: Vec<&'static str>,
}

impl Synth for FakeSynth {
    fn speak(&mut self, text: &str) -> Result<Vec<f32>, TtsError> {
        self.calls.fetch_add(1, Ordering::SeqCst);
        self.texts.lock().push(text.to_owned());
        if self.fails.contains(&text) {
            return Err(TtsError::Engine(format!("no sound for {text}")));
        }
        let len = match self.per_char {
            0 => (RATE / 10) as usize,
            n => n * text.chars().count(),
        };
        // `vec![0.25; len]` takes a step for each sample in a build without optimization.
        let mut pcm = [0.25; 1024].repeat(len.div_ceil(1024));
        pcm.truncate(len);
        Ok(pcm)
    }
}

const CLIP: usize = (RATE / 10) as usize + (RATE as f32 * PAUSE_SENTENCE) as usize;

const PAUSE: usize = (RATE as f32 * PAUSE_SENTENCE) as usize;

const LONG: &str = "Alpha beta gamma delta epsilon zeta eta theta.";

const PER_CHAR: usize = 480;

struct Run {
    narrator: Narrator,
    output: Arc<Manual>,
    calls: Arc<AtomicUsize>,
    texts: Arc<Mutex<Vec<String>>>,
}

impl Run {
    fn spoke(&self, text: &str) -> usize {
        self.texts.lock().iter().filter(|t| *t == text).count()
    }
}

fn book() -> Arc<FakeBook> {
    Arc::new(FakeBook(vec![
        vec!["One.", "Two.", "Three."],
        vec![],
        vec!["Four.", "Five."],
    ]))
}

fn long_book() -> Arc<FakeBook> {
    Arc::new(FakeBook(vec![vec![LONG, "Next one."]]))
}

struct Opts {
    book: Arc<dyn Book>,
    chapter: u32,
    offset: u32,
    word: bool,
    per_char: usize,
    cache: Option<Arc<AudioCache>>,
    audiobook: Option<(Arc<dyn Store>, String)>,
    voice: bool,
    narration: Option<Arc<dyn Narration>>,
    fails: Vec<&'static str>,
    paused: bool,
}

fn opts() -> Opts {
    Opts {
        book: book(),
        chapter: 0,
        offset: 0,
        word: false,
        per_char: 0,
        cache: None,
        audiobook: None,
        voice: true,
        narration: None,
        fails: Vec::new(),
        paused: false,
    }
}

fn start(
    chapter: u32,
    offset: u32,
    cache: Option<Arc<AudioCache>>,
    audiobook: Option<(Arc<dyn Store>, String)>,
) -> Run {
    start_with(Opts {
        chapter,
        offset,
        cache,
        audiobook,
        ..opts()
    })
}

fn start_with(opts: Opts) -> Run {
    let output = Arc::new(Manual::new(RATE));
    start_on(output.clone(), output, opts)
}

fn start_on(output: Arc<Manual>, heard: Arc<dyn Output>, opts: Opts) -> Run {
    let calls = Arc::new(AtomicUsize::new(0));
    let texts = Arc::new(Mutex::new(Vec::new()));
    let synth = FakeSynth {
        calls: calls.clone(),
        texts: texts.clone(),
        per_char: opts.per_char,
        fails: opts.fails,
    };
    let voice = opts.voice;
    let narrator = Narrator::start(Setup {
        book: opts.book,
        chapter: opts.chapter,
        offset: opts.offset,
        word: opts.word,
        voice: "natural-heart".to_owned(),
        revision: "r1".to_owned(),
        mark: Mark {
            voice: "natural-heart".to_owned(),
            model: "fake".to_owned(),
        },
        loader: Box::new(move || {
            if voice {
                Ok(Box::new(synth) as Box<dyn Synth>)
            } else {
                Err(TtsError::Missing("no voice".to_owned()))
            }
        }),
        others: HashMap::new(),
        cache: opts.cache,
        audiobook: opts.audiobook,
        output: heard,
        speed: 1.0,
        paused: opts.paused,
        narration: opts.narration,
    });
    Run {
        narrator,
        output,
        calls,
        texts,
    }
}

fn wait_len(run: &Run, len: usize) {
    let started = Instant::now();
    loop {
        let now = run.output.playing().map(|p| p.len).unwrap_or(0);
        if now == len {
            return;
        }
        assert!(started.elapsed() < LIMIT, "{now} for {len}");
        std::thread::sleep(Duration::from_millis(5));
    }
}

fn wait(run: &Run, what: &str, done: impl Fn(&NarratorState) -> bool) -> NarratorState {
    let started = Instant::now();
    loop {
        let state = run.narrator.state();
        if done(&state) {
            return state;
        }
        assert!(started.elapsed() < LIMIT, "{what}: still {state:?}");
        std::thread::sleep(Duration::from_millis(5));
    }
}

fn wait_all_made(run: &Run) {
    wait(run, "the audio ahead is ready", |_| {
        matches!(run.narrator.shared.wanted(), Ok(None))
    });
}

/// The output has the clip that plays and the next one, so a turn of the feeder adds none.
fn wait_fed(run: &Run) {
    wait(run, "two clips", |s| {
        s.status == Status::Playing && run.output.queued().len() == 2
    });
}

fn text(state: &NarratorState) -> Option<&str> {
    state.sentence.as_ref().map(|s| s.text.as_str())
}

#[test]
fn listening_starts_at_the_sentence_of_the_place() {
    let run = start(0, 6, None, None);
    let state = wait(&run, "playing", |s| s.status == Status::Playing);
    assert_eq!(text(&state), Some("Two."));
    wait(&run, "two clips", |_| run.output.queued().len() == 2);
}

#[test]
fn the_cursor_follows_the_output_across_an_empty_chapter_to_the_end() {
    let run = start(0, 0, None, None);
    wait(&run, "playing", |s| s.status == Status::Playing);
    let mut heard = Vec::new();
    for _ in 0..5 {
        let last = heard.last().cloned();
        let s = wait(&run, "the next sentence", |s| {
            !run.output.queued().is_empty() && text(s) != last.as_deref()
        });
        heard.push(text(&s).unwrap_or_default().to_owned());
        run.output.advance(CLIP);
    }
    assert_eq!(heard, ["One.", "Two.", "Three.", "Four.", "Five."]);
    wait(&run, "the end", |s| s.status == Status::Ended);
}

fn listening_after_the_last_text() -> Run {
    let run = start_with(Opts {
        book: Arc::new(FakeBook(vec![vec!["One.", "Two."], vec![], vec![]])),
        chapter: 1,
        ..opts()
    });
    wait(&run, "the end", |s| s.status == Status::Ended);
    run
}

#[test]
fn listening_that_starts_after_the_last_text_reads_from_a_later_place() {
    let run = listening_after_the_last_text();
    run.narrator.seek(0, 0).unwrap();
    let state = wait(&run, "playing", |s| s.status == Status::Playing);
    assert_eq!(text(&state), Some("One."));
    assert_eq!(run.spoke("One."), 1);

    let run = listening_after_the_last_text();
    run.narrator.back();
    let state = wait(&run, "playing", |s| s.status == Status::Playing);
    assert_eq!(text(&state), Some("Two."));
}

#[test]
fn a_seek_into_a_chapter_with_no_text_reads_the_next_text_or_ends() {
    let run = start(0, 0, None, None);
    wait(&run, "playing", |s| s.status == Status::Playing);
    run.narrator.seek(1, 0).unwrap();
    wait(&run, "the next text", |s| {
        s.status == Status::Playing && text(s) == Some("Four.")
    });

    let run = listening_after_the_last_text();
    run.narrator.seek(2, 0).unwrap();
    wait(&run, "the end", |s| s.status == Status::Ended);
}

#[test]
fn a_paused_voice_that_goes_to_the_end_of_the_book_speaks_again_after_a_seek() {
    let run = start_with(Opts {
        book: Arc::new(FakeBook(vec![vec!["One."], vec![]])),
        ..opts()
    });
    wait(&run, "playing", |s| s.status == Status::Playing);
    run.narrator.pause();
    run.narrator.seek(1, 0).unwrap();
    wait(&run, "the end", |s| s.status == Status::Ended);
    run.narrator.seek(0, 0).unwrap();
    wait(&run, "playing", |s| s.status == Status::Playing);
    run.output.advance(CLIP);
    wait(&run, "the clip played", |s| s.status == Status::Ended);
}

struct SlowEnd {
    asked: Arc<AtomicBool>,
    load: Arc<Mutex<()>>,
}

impl Book for SlowEnd {
    fn sentences(&self, chapter: u32) -> Result<Option<Vec<Sentence>>, String> {
        if chapter == 0 {
            return Ok(Some(Vec::new()));
        }
        self.asked.store(true, Ordering::SeqCst);
        drop(self.load.lock());
        Ok(None)
    }
}

fn wait_threads_end(run: &Run) {
    let deadline = Instant::now() + LIMIT;
    while Arc::strong_count(&run.narrator.shared) > 1 {
        assert!(Instant::now() < deadline, "the threads of the voice end");
        std::thread::sleep(Duration::from_millis(5));
    }
}

#[test]
fn a_stopped_voice_that_comes_to_the_end_leaves_the_pause_of_the_next_voice() {
    let load = Arc::new(Mutex::new(()));
    let loads = load.lock();
    let asked = Arc::new(AtomicBool::new(false));
    let run = start_with(Opts {
        book: Arc::new(SlowEnd {
            asked: asked.clone(),
            load: load.clone(),
        }),
        ..opts()
    });
    wait(&run, "the load of the next chapter", |_| {
        asked.load(Ordering::SeqCst)
    });
    run.narrator.stop();
    run.output.set_paused(true);
    drop(loads);
    wait_threads_end(&run);
    run.output.push(1000, vec![0.25; CLIP]);
    run.output.advance(CLIP);
    assert_eq!(run.output.queued(), [1000], "the output is still paused");
}

struct SlowRate {
    output: Arc<Manual>,
    asked: AtomicBool,
    answer: Arc<Mutex<()>>,
}

impl Output for SlowRate {
    fn rate(&self) -> u32 {
        self.asked.store(true, Ordering::SeqCst);
        drop(self.answer.lock());
        self.output.rate()
    }
    fn push(&self, id: u64, samples: Vec<f32>) {
        self.output.push(id, samples);
    }
    fn clear(&self) {
        self.output.clear();
    }
    fn set_paused(&self, paused: bool) {
        self.output.set_paused(paused);
    }
    fn playing(&self) -> Option<crate::output::Playing> {
        self.output.playing()
    }
    fn queued(&self) -> Vec<u64> {
        self.output.queued()
    }
}

#[test]
fn a_stop_while_the_next_clip_is_made_leaves_the_output_empty() {
    let output = Arc::new(Manual::new(RATE));
    let answer = Arc::new(Mutex::new(()));
    let answers = answer.lock();
    let slow = Arc::new(SlowRate {
        output: output.clone(),
        asked: AtomicBool::new(false),
        answer: answer.clone(),
    });
    let run = start_on(output, slow.clone(), opts());
    wait(&run, "a clip is made", |_| {
        slow.asked.load(Ordering::SeqCst)
    });
    run.narrator.stop();
    drop(answers);
    wait_threads_end(&run);
    assert!(run.output.queued().is_empty(), "a clip after the stop");
}

#[test]
fn pause_holds_the_place_and_resume_goes_on() {
    let run = start(0, 0, None, None);
    wait_fed(&run);
    run.narrator.pause();
    run.output.advance(CLIP * 2);
    run.narrator.shared.step();
    let state = run.narrator.state();
    assert_eq!(state.status, Status::Paused);
    assert_eq!(text(&state), Some("One."));
    run.narrator.resume();
    run.output.advance(CLIP);
    wait(&run, "the next sentence", |s| text(s) == Some("Two."));
}

#[test]
fn forward_and_back_move_one_sentence() {
    let run = start(0, 0, None, None);
    wait(&run, "playing", |s| s.status == Status::Playing);
    run.narrator.forward();
    wait(&run, "forward", |s| {
        text(s) == Some("Two.") && s.status == Status::Playing
    });
    run.narrator.forward();
    run.narrator.forward();
    wait(&run, "across chapters", |s| text(s) == Some("Four."));
    run.narrator.back();
    wait(&run, "back", |s| text(s) == Some("Three."));
}

#[test]
fn a_russian_book_has_as_much_audio_ready_as_an_english_one() {
    let ready = |sentence: &'static str| {
        assert_eq!(sentence.chars().count(), 40);
        let run = start_with(Opts {
            book: Arc::new(FakeBook(vec![vec![sentence; 400]])),
            per_char: (SECONDS_PER_CHAR * RATE as f32) as usize,
            ..opts()
        });
        wait_all_made(&run);
        run.calls.load(Ordering::SeqCst)
    };
    let english = ready("The old man sat by the window and waited");
    let russian = ready("Старик сидел у окна и ждал вечера с утра");
    assert!(english < 400, "the book is longer than the audio ahead");
    assert_eq!(russian, english);
}

#[test]
fn the_time_left_counts_the_rest_of_the_chapter() {
    let run = start_with(Opts {
        per_char: RATE as usize,
        ..opts()
    });
    wait_all_made(&run);
    wait_fed(&run);
    let left = || run.narrator.state().chapter_seconds_left;
    // "One.", "Two.", and "Three." are 14 s, and a pause of 0.25 s follows each.
    assert_eq!(left(), Some(15));
    run.output.advance(2 * RATE as usize);
    assert_eq!(left(), Some(13));
}

#[test]
fn the_cache_and_the_audiobook_spare_the_voice() {
    let dir = tempfile::tempdir().expect("dir");
    let cache = Arc::new(AudioCache::new(dir.path().join("cache"), 1 << 20));
    let first = start(0, 0, Some(cache.clone()), None);
    wait(&first, "ready", |_| first.output.queued().len() == 2);
    // The voice speaks before the file is written.
    let cached = || {
        std::fs::read_dir(dir.path().join("cache"))
            .into_iter()
            .flatten()
            .flatten()
            .filter_map(|fan| std::fs::read_dir(fan.path()).ok())
            .flatten()
            .flatten()
            .filter(|f| f.path().extension().is_some_and(|e| e == "opus"))
            .count()
    };
    let started = Instant::now();
    while first.calls.load(Ordering::SeqCst) < 5 || cached() < 5 {
        assert!(started.elapsed() < LIMIT);
        std::thread::sleep(Duration::from_millis(5));
    }
    drop(first);
    let again = start(0, 0, Some(cache), None);
    wait_all_made(&again);
    assert_eq!(again.calls.load(Ordering::SeqCst), 0);

    let folder = crate::cache::Folder::new(dir.path().join("book"));
    std::fs::create_dir(folder.dir()).expect("folder");
    let mark = Mark {
        voice: "natural-heart".to_owned(),
        model: "fake".to_owned(),
    };
    for t in ["One.", "Two.", "Three.", "Four.", "Five."] {
        let bytes = audio::encode(&[0.1; 2400], &mark).expect("encode");
        folder
            .put(&audio_key(t, "natural-heart", "r0"), &bytes)
            .expect("put");
    }
    let from_book = start(0, 0, None, Some((Arc::new(folder), "r0".to_owned())));
    wait_all_made(&from_book);
    assert_eq!(from_book.calls.load(Ordering::SeqCst), 0);
}

#[test]
fn a_place_after_the_last_sentence_starts_on_the_last_one() {
    let sentences = FakeBook(vec![vec!["A.", "B."]])
        .sentences(0)
        .expect("sentences")
        .expect("chapter");
    assert_eq!(sentence_at(&sentences, 0), 0);
    assert_eq!(sentence_at(&sentences, 2), 1);
    assert_eq!(sentence_at(&sentences, 99), 1);
}

#[test]
fn one_short_sentence_hardly_moves_the_estimate_of_the_time_left() {
    let mut spoken = Spoken::default();
    spoken.add(1.65, 4);
    let per_char = spoken.per_char();
    assert!(per_char < SECONDS_PER_CHAR * 1.1, "{per_char}");
    for _ in 0..200 {
        spoken.add(10.0, 100);
    }
    assert!(
        (spoken.per_char() - 0.1).abs() < 0.005,
        "{}",
        spoken.per_char()
    );
}

#[test]
fn a_long_time_left_waits_for_the_speed_of_the_voice() {
    let mut spoken = Spoken::default();
    assert_eq!(spoken.time_left(32_700.0, true, 1.0), None);
    assert_eq!(spoken.time_left(32_700.0, false, 1.0), Some(32_700));
    assert_eq!(spoken.time_left(600.0, true, 1.0), Some(600));
    assert_eq!(spoken.time_left(3_600.0, true, 2.0), None);
    for _ in 0..5 {
        spoken.add(6.0, 100);
    }
    assert!(!spoken.measured());
    assert_eq!(spoken.time_left(32_700.0, true, 1.0), None);
    spoken.add(6.0, 100);
    assert!(spoken.measured());
    assert!(
        (spoken.per_char() - 0.06).abs() < 1e-6,
        "{}",
        spoken.per_char()
    );
    assert_eq!(spoken.time_left(3_600.0, true, 2.0), Some(1_800));
}

#[test]
fn a_new_speed_goes_on_from_the_place_that_played() {
    let run = start_with(Opts {
        book: long_book(),
        per_char: PER_CHAR,
        ..opts()
    });
    wait(&run, "two clips", |_| run.output.queued().len() == 2);
    let whole = LONG.len() * PER_CHAR + PAUSE;
    wait_len(&run, whole);
    run.output.advance(12_000);
    run.narrator.set_speed(2.0);
    let skipped = 12_000 - QUIET_WINDOW / 2;
    wait_len(&run, ((whole - skipped) as f32 / 2.0).round() as usize);
    let state = run.narrator.state();
    assert_eq!(text(&state), Some(LONG));
    assert_eq!(state.speed, 2.0);
    assert_eq!(run.spoke(LONG), 1);
}

#[test]
fn a_restart_steps_back_to_the_quietest_moment() {
    let mut pcm = vec![0.5f32; RATE as usize];
    pcm[4800..5280].fill(0.0);
    let at = quiet_before(&pcm, 12_000);
    assert!((4800..5280).contains(&at), "{at}");
    assert_eq!(quiet_before(&pcm, 20_000), 20_000 - QUIET_WINDOW / 2);
    assert_eq!(quiet_before(&pcm, 100), 0);
}

#[test]
fn seek_starts_at_the_word_of_the_place() {
    let run = start_with(Opts {
        book: long_book(),
        ..opts()
    });
    wait(&run, "playing", |s| s.status == Status::Playing);
    run.narrator.seek(0, 25).unwrap();
    let partial = "epsilon zeta eta theta.";
    wait(&run, "the partial text", |_| run.spoke(partial) == 1);
    wait_len(&run, CLIP);
    let state = run.narrator.state();
    assert_eq!(text(&state), Some(LONG));
    assert_eq!(run.narrator.place(), Some((0, 23)));
    run.narrator.seek(0, 2).unwrap();
    wait(&run, "the whole sentence", |_| run.spoke(LONG) == 2);
}

#[test]
fn place_names_the_word_that_plays() {
    let run = start_with(Opts {
        book: long_book(),
        per_char: PER_CHAR,
        ..opts()
    });
    wait(&run, "two clips", |_| run.output.queued().len() == 2);
    assert_eq!(run.narrator.place(), Some((0, 0)));
    run.output.advance(18_000);
    assert_eq!(run.narrator.place(), Some((0, 23)));
    let again = start_with(Opts {
        book: long_book(),
        offset: 23,
        word: true,
        ..opts()
    });
    wait(&again, "from the word", |_| {
        again.spoke("epsilon zeta eta theta.") == 1
    });
    assert_eq!(again.spoke(LONG), 0);
}

#[test]
fn a_jump_away_from_a_partial_sentence_speaks_it_whole_again() {
    let run = start_with(Opts {
        book: Arc::new(FakeBook(vec![vec!["First one here.", LONG]])),
        ..opts()
    });
    wait(&run, "both sentences", |_| run.spoke(LONG) == 1);
    run.narrator.seek(0, 41).unwrap();
    wait(&run, "the partial text", |s| {
        run.spoke("epsilon zeta eta theta.") == 1 && text(s) == Some(LONG)
    });
    run.narrator.back();
    wait(&run, "the whole sentence again", |s| {
        run.spoke(LONG) == 2 && text(s) == Some("First one here.")
    });
}

#[test]
fn an_audiobook_plays_from_a_word_with_the_audio_of_the_whole_sentence() {
    let dir = tempfile::tempdir().expect("dir");
    let folder = crate::cache::Folder::new(dir.path().join("book"));
    std::fs::create_dir(folder.dir()).expect("folder");
    let mark = Mark {
        voice: "natural-heart".to_owned(),
        model: "fake".to_owned(),
    };
    let pcm: Vec<f32> = (0..LONG.len() * PER_CHAR)
        .map(|i| 0.3 * (i as f32 * 0.05).sin())
        .collect();
    let bytes = audio::encode(&pcm, &mark).expect("encode");
    for t in [LONG, "Next one."] {
        folder
            .put(&audio_key(t, "natural-heart", "r0"), &bytes)
            .expect("put");
    }
    let run = start_with(Opts {
        book: long_book(),
        offset: 23,
        word: true,
        audiobook: Some((Arc::new(folder), "r0".to_owned())),
        voice: false,
        ..opts()
    });
    wait(&run, "playing", |s| {
        s.status == Status::Playing && !run.output.queued().is_empty()
    });
    let len = run.output.playing().map(|p| p.len).unwrap_or(0);
    let half = pcm.len() / 2;
    let reach = RATE as usize * 4 / 10;
    assert!(
        len > pcm.len() - half + PAUSE - 500 && len < pcm.len() - half + reach + PAUSE + 500,
        "{len}"
    );
    assert_eq!(run.calls.load(Ordering::SeqCst), 0);
    assert!(text(&run.narrator.state()) == Some(LONG));
}

#[test]
fn a_seek_into_the_last_words_of_a_sentence_speaks_it_whole() {
    let run = start_with(Opts {
        book: long_book(),
        per_char: PER_CHAR,
        ..opts()
    });
    let whole = LONG.len() * PER_CHAR + PAUSE;
    wait_len(&run, whole);
    run.output.advance(12_000);
    run.narrator.seek(0, 36).unwrap();
    wait(&run, "the whole clip again", |_| {
        run.output
            .playing()
            .is_some_and(|p| p.played == 0 && p.len == whole)
    });
    wait_all_made(&run);
    assert_eq!(run.spoke("eta theta."), 0);
    assert_eq!(run.spoke(LONG), 1);
    let again = start_with(Opts {
        book: long_book(),
        offset: 32,
        word: true,
        ..opts()
    });
    wait(&again, "the whole sentence", |_| again.spoke(LONG) == 1);
    assert_eq!(again.spoke("zeta eta theta."), 0);
}

fn word(run: &Run) -> Option<std::ops::Range<u32>> {
    run.narrator.state().word
}

#[test]
fn the_word_that_plays_follows_the_audio() {
    let run = start_with(Opts {
        book: long_book(),
        per_char: PER_CHAR,
        ..opts()
    });
    let pcm = LONG.len() * PER_CHAR;
    wait_len(&run, pcm + PAUSE);
    assert_eq!(word(&run), Some(0..5));
    run.output.advance(pcm / 2);
    assert_eq!(word(&run), Some(23..30));
    run.narrator.pause();
    run.output.advance(pcm / 4);
    assert_eq!(word(&run), Some(23..30));
    run.narrator.resume();
    run.output.advance(pcm / 2);
    assert_eq!(word(&run), Some(40..46));
}

#[test]
fn the_word_that_plays_counts_the_head_of_the_sentence() {
    let run = start_with(Opts {
        book: long_book(),
        per_char: PER_CHAR,
        ..opts()
    });
    wait_len(&run, LONG.len() * PER_CHAR + PAUSE);
    run.narrator.seek(0, 25).unwrap();
    let pcm = 23 * PER_CHAR;
    wait_len(&run, pcm + PAUSE);
    assert_eq!(word(&run), Some(23..30));
    run.output.advance(pcm / 2);
    assert_eq!(word(&run), Some(36..39));
}

#[test]
fn a_chinese_character_is_a_word_that_plays() {
    let run = start_with(Opts {
        book: Arc::new(FakeBook(vec![vec!["他走进了房间。"]])),
        per_char: PER_CHAR,
        ..opts()
    });
    let pcm = 7 * PER_CHAR;
    wait_len(&run, pcm + PAUSE);
    assert_eq!(word(&run), Some(0..1));
    run.output.advance(pcm * 3 / 10);
    assert_eq!(word(&run), Some(3..4));
}

struct FakeNarration(Arc<AtomicUsize>);

impl Narration for FakeNarration {
    fn clip(&self, _chapter: u32, index: usize) -> Result<Vec<f32>, String> {
        self.0.fetch_add(1, Ordering::SeqCst);
        Ok(vec![0.25; (index + 1) * 1_000])
    }
}

fn narrated() -> (Run, Arc<AtomicUsize>) {
    let clips = Arc::new(AtomicUsize::new(0));
    let run = start_with(Opts {
        narration: Some(Arc::new(FakeNarration(clips.clone()))),
        voice: false,
        ..opts()
    });
    (run, clips)
}

#[test]
fn a_narration_plays_the_clips_of_the_book_one_after_the_other_with_no_pause() {
    let (run, clips) = narrated();
    wait(&run, "playing", |s| s.status == Status::Playing);
    wait_len(&run, 1_000);
    let mut heard = Vec::new();
    for len in [1_000, 2_000, 3_000, 1_000, 2_000] {
        let last = heard.last().cloned();
        let s = wait(&run, "the next part", |s| {
            run.output.playing().is_some_and(|p| p.len == len) && text(s) != last.as_deref()
        });
        heard.push(text(&s).unwrap_or_default().to_owned());
        run.output.advance(len);
    }
    assert_eq!(heard, ["One.", "Two.", "Three.", "Four.", "Five."]);
    wait(&run, "the end", |s| s.status == Status::Ended);
    assert_eq!(
        run.calls.load(Ordering::SeqCst),
        0,
        "the voice never speaks"
    );
    assert!(clips.load(Ordering::SeqCst) >= 5);
}

#[test]
fn a_narration_marks_the_whole_text_of_the_part_that_plays() {
    let (run, _) = narrated();
    wait_fed(&run);
    assert_eq!(run.narrator.state().word, Some(0..4));
    run.output.advance(500);
    run.narrator.shared.step();
    assert_eq!(
        run.narrator.state().word,
        Some(0..4),
        "half the clip played"
    );
    run.output.advance(500);
    let state = wait(&run, "the next part", |s| text(s) == Some("Two."));
    assert_eq!(state.word, Some(5..9));
    assert!(state.passage);
}

#[test]
fn the_time_left_of_a_narration_counts_its_clips_with_no_pauses() {
    struct TwoSeconds;
    impl Narration for TwoSeconds {
        fn clip(&self, _chapter: u32, _index: usize) -> Result<Vec<f32>, String> {
            Ok(vec![0.25; 2 * RATE as usize])
        }
    }
    let run = start_with(Opts {
        narration: Some(Arc::new(TwoSeconds)),
        voice: false,
        ..opts()
    });
    wait_all_made(&run);
    assert_eq!(run.narrator.state().chapter_seconds_left, Some(6));
}

#[test]
fn a_seek_into_a_narrated_part_skips_the_head_of_its_clip() {
    let clips = Arc::new(AtomicUsize::new(0));
    let run = start_with(Opts {
        book: long_book(),
        offset: 23,
        word: true,
        narration: Some(Arc::new(FakeNarration(clips))),
        voice: false,
        ..opts()
    });
    wait(&run, "playing", |s| s.status == Status::Playing);
    let len = run.output.playing().map(|p| p.len).unwrap_or(0);
    assert!(len > 400 && len < 1_000, "{len}");
    assert_eq!(run.calls.load(Ordering::SeqCst), 0);
}

#[test]
fn a_narration_that_fails_to_give_a_clip_fails_listening() {
    struct Broken;
    impl Narration for Broken {
        fn clip(&self, _chapter: u32, _index: usize) -> Result<Vec<f32>, String> {
            Err("The audio of the book is not readable.".to_owned())
        }
    }
    let run = start_with(Opts {
        narration: Some(Arc::new(Broken)),
        voice: false,
        ..opts()
    });
    let state = wait(&run, "failed", |s| matches!(s.status, Status::Failed(_)));
    assert_eq!(
        state.status,
        Status::Failed("The audio of the book is not readable.".to_owned())
    );
}

fn play_until(run: &Run, wanted: &str) {
    let started = Instant::now();
    loop {
        let state = run.narrator.state();
        assert!(
            !matches!(state.status, Status::Failed(_)),
            "listening failed before {wanted}: {state:?}"
        );
        if text(&state) == Some(wanted) {
            return;
        }
        assert!(started.elapsed() < LIMIT, "{wanted}: still {state:?}");
        run.output.advance(PAUSE / 6);
        std::thread::sleep(Duration::from_millis(10));
    }
}

#[test]
fn one_sentence_that_does_not_speak_is_skipped_and_listening_goes_on() {
    let run = start_with(Opts {
        fails: vec!["Two."],
        ..opts()
    });
    wait(&run, "playing", |s| s.status == Status::Playing);
    play_until(&run, "Three.");
    play_until(&run, "Five.");
    assert_eq!(run.spoke("Two."), 1);
    assert_eq!(run.spoke("Three."), 1);
}

#[test]
fn a_voice_that_fails_sentence_after_sentence_fails_listening() {
    let run = start_with(Opts {
        fails: vec!["One.", "Two.", "Three.", "Four.", "Five."],
        ..opts()
    });
    let state = wait(&run, "failed", |s| matches!(s.status, Status::Failed(_)));
    assert_eq!(
        state.status,
        Status::Failed(TtsError::Engine("no sound for Three.".to_owned()).to_string())
    );
    assert_eq!(run.calls.load(Ordering::SeqCst), UNSPOKEN_IN_A_ROW);
}

#[test]
fn one_clip_of_a_narration_that_does_not_read_is_skipped() {
    struct OneBroken;
    impl Narration for OneBroken {
        fn clip(&self, chapter: u32, index: usize) -> Result<Vec<f32>, String> {
            if (chapter, index) == (0, 1) {
                Err("The audio of the book is not readable.".to_owned())
            } else {
                Ok(vec![0.25; 1_000])
            }
        }
    }
    let run = start_with(Opts {
        narration: Some(Arc::new(OneBroken)),
        voice: false,
        ..opts()
    });
    wait(&run, "playing", |s| s.status == Status::Playing);
    play_until(&run, "Three.");
}

fn two_chapters() -> Arc<FakeBook> {
    Arc::new(FakeBook(vec![
        vec!["One.", "Two.", "Three."],
        vec!["Four.", "Five.", "Six."],
    ]))
}

struct DamagedSecondChapter {
    tries: AtomicUsize,
    repaired: AtomicBool,
}

impl Narration for DamagedSecondChapter {
    fn clip(&self, chapter: u32, _index: usize) -> Result<Vec<f32>, String> {
        if chapter == 0 || self.repaired.load(Ordering::SeqCst) {
            return Ok(vec![0.25; 10_000]);
        }
        self.tries.fetch_add(1, Ordering::SeqCst);
        Err("The audio of the book is not readable.".to_owned())
    }
}

fn damaged_second_chapter() -> (Run, Arc<DamagedSecondChapter>) {
    let narration = Arc::new(DamagedSecondChapter {
        tries: AtomicUsize::new(0),
        repaired: AtomicBool::new(false),
    });
    let run = start_with(Opts {
        book: two_chapters(),
        narration: Some(narration.clone()),
        voice: false,
        ..opts()
    });
    // The voice takes the silent clips back before it waits at the first damaged part.
    wait(&run, "the damaged parts are read ahead", |_| {
        narration.tries.load(Ordering::SeqCst) == UNSPOKEN_IN_A_ROW
            && !run.narrator.shared.inner.lock().audio.contains_key(&(1, 0))
    });
    (run, narration)
}

#[test]
fn the_audio_before_damaged_parts_plays_and_then_listening_fails() {
    let (run, narration) = damaged_second_chapter();
    play_until(&run, "Three.");
    run.output.advance(10_000);
    let state = wait(&run, "failed", |s| matches!(s.status, Status::Failed(_)));
    assert_eq!(
        state.status,
        Status::Failed("The audio of the book is not readable.".to_owned())
    );
    assert_eq!(text(&state), Some("Four."));
    assert_eq!(narration.tries.load(Ordering::SeqCst), UNSPOKEN_IN_A_ROW);
}

#[test]
fn a_seek_before_the_voice_comes_to_damaged_parts_reads_them_again() {
    let (run, narration) = damaged_second_chapter();
    narration.repaired.store(true, Ordering::SeqCst);
    run.narrator.seek(0, 5).unwrap();
    play_until(&run, "Six.");
}

struct UnreadSecondChapter {
    book: Arc<FakeBook>,
    tries: AtomicUsize,
    repaired: AtomicBool,
}

impl Book for UnreadSecondChapter {
    fn sentences(&self, chapter: u32) -> Result<Option<Vec<Sentence>>, String> {
        if chapter == 1 && !self.repaired.load(Ordering::SeqCst) {
            self.tries.fetch_add(1, Ordering::SeqCst);
            return Err("The disk could not read a file.".to_owned());
        }
        self.book.sentences(chapter)
    }
}

fn unread_second_chapter() -> (Run, Arc<UnreadSecondChapter>) {
    let book = Arc::new(UnreadSecondChapter {
        book: two_chapters(),
        tries: AtomicUsize::new(0),
        repaired: AtomicBool::new(false),
    });
    let run = start_with(Opts {
        book: book.clone(),
        ..opts()
    });
    wait(&run, "the next chapter is read ahead", |_| {
        book.tries.load(Ordering::SeqCst) > 0
    });
    (run, book)
}

#[test]
fn the_chapter_before_one_that_does_not_read_plays_and_then_listening_fails() {
    let (run, book) = unread_second_chapter();
    play_until(&run, "Three.");
    run.narrator.shared.step();
    assert_eq!(book.tries.load(Ordering::SeqCst), 1, "the reads of it");
    run.output.advance(CLIP);
    let state = wait(&run, "failed", |s| matches!(s.status, Status::Failed(_)));
    assert_eq!(
        state.status,
        Status::Failed("The disk could not read a file.".to_owned())
    );
    assert_eq!(text(&state), Some("Three."));
}

#[test]
fn a_chapter_that_reads_again_before_the_voice_comes_to_it_plays() {
    let (run, book) = unread_second_chapter();
    book.repaired.store(true, Ordering::SeqCst);
    play_until(&run, "Six.");
}

struct UnreadAfterTheCover;

impl Book for UnreadAfterTheCover {
    fn sentences(&self, chapter: u32) -> Result<Option<Vec<Sentence>>, String> {
        match chapter {
            0 => Ok(Some(Vec::new())),
            _ => Err("The disk could not read a file.".to_owned()),
        }
    }
}

#[test]
fn a_chapter_after_the_cover_that_does_not_read_fails_listening() {
    let run = start_with(Opts {
        book: Arc::new(UnreadAfterTheCover),
        ..opts()
    });
    let state = wait(&run, "stopped", |s| s.status != Status::Preparing);
    assert_eq!(
        state.status,
        Status::Failed("The disk could not read a file.".to_owned())
    );
}

struct PassageBook;

impl Book for PassageBook {
    fn sentences(&self, chapter: u32) -> Result<Option<Vec<Sentence>>, String> {
        if chapter > 0 {
            return Ok(None);
        }
        Ok(Some(vec![
            Sentence::from_text(0, 0, "Hij zeide:"),
            Sentence {
                lang: Some("fr".to_owned()),
                ..Sentence::from_text(0, 11, "mais non!")
            },
            Sentence::from_text(0, 21, "En ging."),
        ]))
    }
}

#[test]
fn a_passage_of_another_language_speaks_in_the_voice_of_that_language() {
    for loads in [true, false] {
        let fake = |texts: &Arc<Mutex<Vec<String>>>| FakeSynth {
            calls: Arc::new(AtomicUsize::new(0)),
            texts: texts.clone(),
            per_char: 0,
            fails: Vec::new(),
        };
        let book_texts = Arc::new(Mutex::new(Vec::new()));
        let french_texts = Arc::new(Mutex::new(Vec::new()));
        let (book_synth, french_synth) = (fake(&book_texts), fake(&french_texts));
        let mark = |voice: &str| Mark {
            voice: voice.to_owned(),
            model: "fake".to_owned(),
        };
        let french = OtherVoice {
            voice: "natural-siwis".to_owned(),
            revision: "r2".to_owned(),
            mark: mark("natural-siwis"),
            min_words: 0,
            loader: Box::new(move || {
                if loads {
                    Ok(Box::new(french_synth) as Box<dyn Synth>)
                } else {
                    Err(TtsError::Missing("no voice".to_owned()))
                }
            }),
        };
        let narrator = Narrator::start(Setup {
            book: Arc::new(PassageBook),
            chapter: 0,
            offset: 0,
            word: false,
            voice: "standard-pim".to_owned(),
            revision: "r1".to_owned(),
            mark: mark("standard-pim"),
            loader: Box::new(move || Ok(Box::new(book_synth) as Box<dyn Synth>)),
            others: HashMap::from([("fr".to_owned(), french)]),
            cache: None,
            audiobook: None,
            output: Arc::new(Manual::new(RATE)),
            speed: 1.0,
            paused: false,
            narration: None,
        });
        let started = Instant::now();
        while book_texts.lock().len() + french_texts.lock().len() < 3 {
            assert!(started.elapsed() < LIMIT);
            std::thread::sleep(Duration::from_millis(5));
        }
        if loads {
            assert_eq!(*book_texts.lock(), ["Hij zeide:", "En ging."]);
            assert_eq!(*french_texts.lock(), ["mais non!"]);
        } else {
            assert_eq!(*book_texts.lock(), ["Hij zeide:", "mais non!", "En ging."]);
            assert!(french_texts.lock().is_empty());
        }
        let status = narrator.state().status;
        assert!(!matches!(status, Status::Failed(_)), "{status:?}");
        drop(narrator);
    }
}

#[test]
fn an_empty_clip_of_a_narration_is_passed() {
    struct OneEmpty;
    impl Narration for OneEmpty {
        fn clip(&self, chapter: u32, index: usize) -> Result<Vec<f32>, String> {
            let len = if (chapter, index) == (0, 1) { 0 } else { 1_000 };
            Ok(vec![0.25; len])
        }
    }
    let run = start_with(Opts {
        narration: Some(Arc::new(OneEmpty)),
        voice: false,
        ..opts()
    });
    wait(&run, "playing", |s| s.status == Status::Playing);
    play_until(&run, "Three.");
}

#[test]
fn listening_fails_with_a_message_if_the_sound_output_goes_away() {
    let no_answer = Status::Failed(text!("tts-output-not-answering").to_owned());
    let run = start_with(opts());
    wait(&run, "playing", |s| s.status == Status::Playing);
    run.output.set_state(OutputState::Outdated);
    play_until(&run, "Two.");
    run.output.set_state(OutputState::Lost);
    wait(&run, "failed", |s| s.status == no_answer);
}

#[test]
fn a_paused_voice_whose_sound_output_goes_away_keeps_its_place_until_it_goes_on() {
    let run = start_with(opts());
    wait_fed(&run);
    run.narrator.pause();
    run.output.set_state(OutputState::Lost);
    run.narrator.shared.step();
    assert_eq!(run.narrator.state().status, Status::Paused);
    run.narrator.resume();
    wait(&run, "failed", |s| matches!(s.status, Status::Failed(_)));
}

/// The first load, of the start, waits for the gate.
struct SlowStart {
    /// By the number of the load.
    fails: fn(usize) -> bool,
    loads: AtomicUsize,
    gate: Mutex<()>,
}

impl SlowStart {
    fn new(fails: fn(usize) -> bool) -> Arc<SlowStart> {
        Arc::new(SlowStart {
            fails,
            loads: AtomicUsize::new(0),
            gate: Mutex::new(()),
        })
    }

    /// The narrator waits in the load of the start.
    fn start(self: &Arc<Self>, opts: Opts) -> Run {
        let run = start_with(Opts {
            book: self.clone(),
            ..opts
        });
        wait(&run, "the first load", |_| {
            self.loads.load(Ordering::SeqCst) > 0
        });
        run
    }
}

impl Book for SlowStart {
    fn sentences(&self, chapter: u32) -> Result<Option<Vec<Sentence>>, String> {
        let load = self.loads.fetch_add(1, Ordering::SeqCst);
        if load == 0 {
            drop(self.gate.lock());
        }
        if (self.fails)(load) {
            return Err("The connection is down.".to_owned());
        }
        book().sentences(chapter)
    }
}

#[test]
fn a_control_never_hides_that_the_text_of_the_start_did_not_load() {
    type Press = fn(&Narrator);
    let presses: [(&str, Press); 6] = [
        ("nothing", |_| {}),
        ("back", Narrator::back),
        ("forward", Narrator::forward),
        ("a jump", |n| assert!(n.seek(1, 0).is_err())),
        ("pause", Narrator::pause),
        ("a speed", |n| n.set_speed(1.5)),
    ];
    for chapter in [0, 2] {
        for (what, press) in &presses {
            let book = SlowStart::new(|_| true);
            let closed = book.gate.lock();
            let run = book.start(Opts { chapter, ..opts() });
            press(&run.narrator);
            drop(closed);
            let state = wait(&run, what, |s| matches!(s.status, Status::Failed(_)));
            let down = Status::Failed("The connection is down.".to_owned());
            assert_eq!(state.status, down, "{what}");
        }
    }
}

#[test]
fn the_state_names_no_sentence_before_the_place_of_the_start() {
    let book = SlowStart::new(|_| false);
    let closed = book.gate.lock();
    let run = book.start(Opts {
        offset: 11,
        paused: true,
        ..opts()
    });
    run.narrator.shared.chapter(0).unwrap();
    let state = run.narrator.state();
    assert_eq!((text(&state), state.word.clone()), (None, None));
    drop(closed);
    let state = wait(&run, "the place", |s| s.sentence.is_some());
    assert_eq!(text(&state), Some("Three."));
}

#[test]
fn a_step_whose_text_did_not_load_leaves_the_place_of_the_start() {
    for step in [Narrator::back, Narrator::forward] {
        let book = SlowStart::new(|load| load == 1);
        let closed = book.gate.lock();
        let run = book.start(Opts {
            offset: 11,
            ..opts()
        });
        step(&run.narrator);
        drop(closed);
        let state = wait(&run, "playing", |s| s.status == Status::Playing);
        assert_eq!(text(&state), Some("Three."));
    }
}

#[test]
fn another_voice_starts_at_the_place_of_a_start_whose_text_still_loads() {
    let book = SlowStart::new(|_| false);
    let closed = book.gate.lock();
    let run = book.start(Opts {
        offset: 6,
        word: true,
        ..opts()
    });
    assert_eq!(run.narrator.goes_on_at(), (0, 6, true));
    drop(closed);
}

#[test]
fn a_voice_that_starts_paused_makes_no_sound() {
    let run = start_with(Opts {
        paused: true,
        ..opts()
    });
    wait(&run, "two clips", |_| run.output.queued().len() == 2);
    run.output.advance(100);
    assert_eq!(run.output.playing().map(|p| p.played), Some(0));
    assert_eq!(run.narrator.state().status, Status::Paused);
    run.narrator.resume();
    run.output.advance(100);
    assert_eq!(run.output.playing().map(|p| p.played), Some(100));
}
