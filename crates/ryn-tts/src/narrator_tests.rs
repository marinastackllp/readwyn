use std::sync::atomic::AtomicUsize;
use std::time::Instant;

use super::*;
use crate::output::Manual;

/// A book of chapters of short sentences.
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

/// A voice that says each sentence as a constant level, and counts its calls and keeps
/// their texts. With `per_char` 0 a sentence is 0.1 s, else `per_char` samples for each
/// character. It fails to speak the texts of `fails`.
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
        Ok(vec![0.25; len])
    }
}

/// The samples of one clip: the sentence and its pause.
const CLIP: usize = (RATE / 10) as usize + (RATE as f32 * PAUSE_SENTENCE) as usize;

/// The samples of the pause after a sentence.
const PAUSE: usize = (RATE as f32 * PAUSE_SENTENCE) as usize;

/// A sentence of 46 characters. "epsilon" is at index 23.
const LONG: &str = "Alpha beta gamma delta epsilon zeta eta theta.";

/// The samples of each character of the voice in the tests of a place in a sentence:
/// [`LONG`] is 0.92 s.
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
    book: Arc<FakeBook>,
    chapter: u32,
    offset: u32,
    word: bool,
    per_char: usize,
    cache: Option<Arc<AudioCache>>,
    audiobook: Option<(Arc<dyn Store>, String)>,
    /// False: the voice does not load.
    voice: bool,
    /// The narration of the book: its clips play instead of the voice.
    narration: Option<Arc<dyn Narration>>,
    /// The texts that the voice fails to speak.
    fails: Vec<&'static str>,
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
        output: output.clone(),
        speed: 1.0,
        narration: opts.narration,
    });
    Run {
        narrator,
        output,
        calls,
        texts,
    }
}

/// Waits until the clip that plays has `len` samples.
fn wait_len(run: &Run, len: usize) {
    let started = Instant::now();
    loop {
        let now = run.output.playing().map(|p| p.len).unwrap_or(0);
        if now == len {
            return;
        }
        assert!(
            started.elapsed() < Duration::from_secs(5),
            "{now} for {len}"
        );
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
        assert!(
            started.elapsed() < Duration::from_secs(5),
            "{what}: still {state:?}"
        );
        std::thread::sleep(Duration::from_millis(5));
    }
}

fn text(state: &NarratorState) -> Option<&str> {
    state.sentence.as_ref().map(|s| s.text.as_str())
}

#[test]
fn listening_starts_at_the_sentence_of_the_place() {
    let run = start(0, 6, None, None);
    let state = wait(&run, "playing", |s| s.status == Status::Playing);
    assert_eq!(text(&state), Some("Two."));
    // The sentence and the one after it are in the output.
    wait(&run, "two clips", |_| run.output.queued().len() == 2);
}

#[test]
fn the_cursor_follows_the_output_across_an_empty_chapter_to_the_end() {
    let run = start(0, 0, None, None);
    wait(&run, "playing", |s| s.status == Status::Playing);
    let mut heard = Vec::new();
    for _ in 0..5 {
        // The feeder moves the cursor at its next turn after the clip ends: the test waits
        // for that move, not for a fixed time.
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

#[test]
fn pause_holds_the_place_and_resume_goes_on() {
    let run = start(0, 0, None, None);
    wait(&run, "playing", |s| s.status == Status::Playing);
    run.narrator.pause();
    run.output.advance(CLIP * 2);
    std::thread::sleep(Duration::from_millis(60));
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
fn a_new_speed_plays_the_clip_at_that_speed() {
    let run = start(0, 0, None, None);
    wait(&run, "playing", |s| s.status == Status::Playing);
    run.narrator.set_speed(2.0);
    let started = Instant::now();
    loop {
        let len = run.output.playing().map(|p| p.len).unwrap_or(0);
        if len == (CLIP as f32 / 2.0).round() as usize {
            break;
        }
        assert!(started.elapsed() < Duration::from_secs(5), "{len}");
        std::thread::sleep(Duration::from_millis(5));
    }
    assert_eq!(run.narrator.state().speed, 2.0);
}

#[test]
fn the_time_left_counts_the_rest_of_the_chapter() {
    let run = start(0, 0, None, None);
    let state = wait(&run, "every sentence ready", |s| {
        s.status == Status::Playing && run.output.queued().len() == 2
    });
    // Three sentences of 0.1 s with their pauses, before the first played.
    let left = state.chapter_seconds_left.expect("time left");
    assert!(left <= 2, "{left}");
}

#[test]
fn the_cache_and_the_audiobook_spare_the_voice() {
    let dir = tempfile::tempdir().expect("dir");
    let cache = Arc::new(AudioCache::new(dir.path().join("cache"), 1 << 20));
    let first = start(0, 0, Some(cache.clone()), None);
    wait(&first, "ready", |_| first.output.queued().len() == 2);
    // Every sentence of the book is ready ahead, and its file is in the cache: the voice
    // speaks before the file is written.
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
        assert!(started.elapsed() < Duration::from_secs(5));
        std::thread::sleep(Duration::from_millis(5));
    }
    drop(first);
    let again = start(0, 0, Some(cache), None);
    wait(&again, "ready again", |_| again.output.queued().len() == 2);
    std::thread::sleep(Duration::from_millis(100));
    assert_eq!(again.calls.load(Ordering::SeqCst), 0);

    // An audiobook holds the audio of every sentence, made with an older audio stamp
    // ("r0"): its manifest names it, and listening finds its files.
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
    wait(&from_book, "ready", |_| {
        from_book.output.queued().len() == 2
    });
    std::thread::sleep(Duration::from_millis(100));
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
    // "121." takes 1.65 s: 0.41 s for each of its 4 characters.
    spoken.add(1.65, 4);
    let per_char = spoken.per_char();
    assert!(per_char < SECONDS_PER_CHAR * 1.1, "{per_char}");
    // A long run of speech wins over the first estimate.
    for _ in 0..200 {
        spoken.add(10.0, 100);
    }
    assert!(
        (spoken.per_char() - 0.1).abs() < 0.005,
        "{}",
        spoken.per_char()
    );
}

/// The time left of a long chapter does not jump (for example from "9 h 5 min" to "8 h 20
/// min") when the speech of the voice replaces the first guess. A long time left waits
/// until the voice has spoken enough, and then counts on its speech alone. A time left
/// without a guess, or a short one, needs no wait.
#[test]
fn a_long_time_left_waits_for_the_speed_of_the_voice() {
    let mut spoken = Spoken::default();
    assert_eq!(spoken.time_left(32_700.0, true, 1.0), None);
    assert_eq!(spoken.time_left(32_700.0, false, 1.0), Some(32_700));
    assert_eq!(spoken.time_left(600.0, true, 1.0), Some(600));
    // At speed 2, an hour of speech is half an hour: it waits.
    assert_eq!(spoken.time_left(3_600.0, true, 2.0), None);
    // Five sentences of 100 characters: not enough yet.
    for _ in 0..5 {
        spoken.add(6.0, 100);
    }
    assert!(!spoken.measured());
    assert_eq!(spoken.time_left(32_700.0, true, 1.0), None);
    spoken.add(6.0, 100);
    assert!(spoken.measured());
    // The speech alone: 0.06 s for each character, not a blend with the first guess.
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
    // The clip starts at the place that played, less half a window of 10 ms: the level
    // of the voice is constant, so the latest window is the quietest.
    let skipped = 12_000 - QUIET_WINDOW / 2;
    wait_len(&run, ((whole - skipped) as f32 / 2.0).round() as usize);
    let state = run.narrator.state();
    assert_eq!(text(&state), Some(LONG));
    assert_eq!(state.speed, 2.0);
    // The audio of the sentence is kept.
    assert_eq!(run.spoke(LONG), 1);
}

#[test]
fn a_restart_steps_back_to_the_quietest_moment() {
    let mut pcm = vec![0.5f32; RATE as usize];
    // 20 ms of silence at 0.2 s.
    pcm[4800..5280].fill(0.0);
    let at = quiet_before(&pcm, 12_000);
    assert!((4800..5280).contains(&at), "{at}");
    // The silence is more than 0.4 s back: the latest window wins on a tie.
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
    // Offset 25 is in "epsilon".
    run.narrator.seek(0, 25);
    let partial = "epsilon zeta eta theta.";
    wait(&run, "the partial text", |_| run.spoke(partial) == 1);
    wait_len(&run, CLIP);
    let state = run.narrator.state();
    assert_eq!(text(&state), Some(LONG));
    assert_eq!(run.narrator.place(), Some((0, 23)));
    // A place in the first word starts the whole sentence.
    run.narrator.seek(0, 2);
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
    // 0.75 s played: 0.45 s after 0.3 s back, of 0.92 s, is character 22.5.
    run.output.advance(18_000);
    assert_eq!(run.narrator.place(), Some((0, 23)));
    // A narrator that starts at that word speaks from it.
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
    // LONG starts at 16: offset 41 is in "epsilon".
    run.narrator.seek(0, 41);
    wait(&run, "the partial text", |s| {
        run.spoke("epsilon zeta eta theta.") == 1 && text(s) == Some(LONG)
    });
    // Back, with less than 2 s played, goes to the sentence before. The partial audio
    // goes, and the whole sentence is spoken again.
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
    for t in [LONG, "Next one."] {
        let bytes = audio::encode(&pcm, &mark).expect("encode");
        folder
            .put(&audio_key(t, "natural-heart", "r0"), &bytes)
            .expect("put");
    }
    // The voice does not load: the audiobook alone plays.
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
    // 23 of 46 characters are skipped: about half of the audio, less up to 0.4 s.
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
    // Offset 36 is "eta": "eta theta." has two words, too few for a voice alone. The
    // whole clip plays again from its start, with the audio that the voice made.
    run.narrator.seek(0, 36);
    wait(&run, "the whole clip again", |_| {
        run.output
            .playing()
            .is_some_and(|p| p.played == 0 && p.len == whole)
    });
    std::thread::sleep(Duration::from_millis(50));
    assert_eq!(run.spoke("eta theta."), 0);
    assert_eq!(run.spoke(LONG), 1);
    // A place in "zeta" leaves three words: the whole sentence too.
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
    // Half of the audio: "epsilon". The full stop takes the time of six characters.
    run.output.advance(pcm / 2);
    assert_eq!(word(&run), Some(23..30));
    // Paused, the word that played last stays.
    run.narrator.pause();
    run.output.advance(pcm / 4);
    assert_eq!(word(&run), Some(23..30));
    run.narrator.resume();
    // The end of the audio: the last word, with its stop.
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
    // "epsilon zeta eta theta." is 23 characters.
    run.narrator.seek(0, 25);
    let pcm = 23 * PER_CHAR;
    wait_len(&run, pcm + PAUSE);
    assert_eq!(word(&run), Some(23..30));
    // Half of the partial audio: "eta", at 13 in the partial text.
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

/// The narration of a book: the clip of sentence `index` of a chapter has
/// `(index + 1) * 1_000` samples at [`RATE`], and counts its calls.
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
        // The voice does not load: a narrated book needs none.
        voice: false,
        ..opts()
    });
    (run, clips)
}

#[test]
fn a_narration_plays_the_clips_of_the_book_one_after_the_other_with_no_pause() {
    let (run, clips) = narrated();
    wait(&run, "playing", |s| s.status == Status::Playing);
    // The clip of "One." has no pause after it: the recording has its own.
    wait_len(&run, 1_000);
    let mut heard = Vec::new();
    for len in [1_000, 2_000, 3_000, 1_000, 2_000] {
        // The output plays the next clip at once; the cursor follows at the next turn of the
        // feeder.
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
    wait(&run, "playing", |s| s.status == Status::Playing);
    // "One." is 0..4 and "Two." is 5..9 of chapter 0.
    let state = wait(&run, "the mark", |s| s.word.is_some());
    assert_eq!(state.word, Some(0..4));
    run.output.advance(500);
    std::thread::sleep(Duration::from_millis(60));
    assert_eq!(
        run.narrator.state().word,
        Some(0..4),
        "half the clip played"
    );
    run.output.advance(500);
    let state = wait(&run, "the next part", |s| text(s) == Some("Two."));
    assert_eq!(state.word, Some(5..9));
}

#[test]
fn the_time_left_of_a_narration_counts_its_clips_with_no_pauses() {
    let (run, _) = narrated();
    // Once every clip is ready: 6,000 samples at 24 kHz, a quarter of a second. With the
    // pauses of a voice it would be more than one second.
    wait(&run, "every clip ready", |s| {
        s.status == Status::Playing && s.chapter_seconds_left == Some(0)
    });
}

#[test]
fn a_seek_into_a_narrated_part_skips_the_head_of_its_clip() {
    // "Alpha beta gamma delta epsilon zeta eta theta." is the first part of its chapter.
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
    // 23 of 46 characters are before "epsilon": about half of the 1,000 samples go,
    // stepped back to a quiet moment of the constant clip.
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

/// Plays the output in small steps until the sentence `wanted` plays. Listening must not
/// fail on the way.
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
        assert!(
            started.elapsed() < Duration::from_secs(5),
            "{wanted}: still {state:?}"
        );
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

/// A chapter of a Dutch book whose second sentence is a passage in French.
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
    // The French voice loads, or it does not: then the voice of the book reads it.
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
            narration: None,
        });
        let started = Instant::now();
        while book_texts.lock().len() + french_texts.lock().len() < 3 {
            assert!(started.elapsed() < Duration::from_secs(5));
            std::thread::sleep(Duration::from_millis(5));
        }
        if loads {
            assert_eq!(*book_texts.lock(), ["Hij zeide:", "En ging."]);
            assert_eq!(*french_texts.lock(), ["mais non!"]);
        } else {
            assert_eq!(*book_texts.lock(), ["Hij zeide:", "mais non!", "En ging."]);
            assert!(french_texts.lock().is_empty());
        }
        assert_ne!(narrator.state().status, Status::Failed(String::new()));
        drop(narrator);
    }
}
