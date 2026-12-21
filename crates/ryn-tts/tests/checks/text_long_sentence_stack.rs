//! The sentences of a chapter split a sentence longer than `MAX_CHARS` in a loop, so a
//! paragraph of millions of characters without a sentence end does not overflow the stack
//! of the narrator thread (`docs/security.md`).
//!
//! A stack overflow aborts the whole test binary, so the call runs in a child process: the
//! same test binary, with an environment variable that turns the child test on. The parent
//! test fails if the child does not exit with success.

use std::process::{Command, Stdio};
use std::sync::mpsc;
use std::time::Duration;

use ryn_api::{BlockRole, Inline, RenderBlock, RenderChapter, RunStyle, StyledRun, TextBlock};
use ryn_tts::text::{MAX_CHARS, chapter_sentences};

const CHILD_ENV: &str = "RYN_TTS_LONG_SENTENCE_CHILD";
const CHILD_TEST: &str =
    "text_long_sentence_stack::sentences_of_a_long_paragraph_on_a_default_stack";
/// The stack of a thread that Rust spawns without `stack_size`: the stack of the threads
/// "listen synthesis" (`crates/ryn-tts/src/narrator.rs`) and "create audiobook"
/// (`crates/ryn-listening/src/listening.rs`).
const THREAD_STACK: usize = 2 << 20;
/// The words of the paragraph: 6 million characters, about 24,000 parts of `MAX_CHARS`.
const WORDS: usize = 1_200_000;
/// The time that the child may take. The split of this paragraph takes well under a
/// second.
const TIME_LIMIT: Duration = Duration::from_secs(55);

/// One chapter with one paragraph of words and spaces, without a sentence end.
fn chapter() -> RenderChapter {
    let text = "word ".repeat(WORDS);
    let length = text.chars().count() as u32;
    RenderChapter {
        index: 0,
        path: "c0.xhtml".to_owned(),
        blocks: vec![RenderBlock::Text(TextBlock {
            role: BlockRole::Paragraph,
            inlines: vec![Inline::Text(StyledRun {
                text,
                start: 0,
                style: RunStyle {
                    scale: 1.0,
                    ..RunStyle::default()
                },
                ..StyledRun::default()
            })],
            ..TextBlock::default()
        })],
        length,
        ..RenderChapter::default()
    }
}

/// The child part. It does nothing unless the parent test sets `CHILD_ENV`.
#[test]
fn sentences_of_a_long_paragraph_on_a_default_stack() {
    if std::env::var_os(CHILD_ENV).is_none() {
        return;
    }
    let ch = chapter();
    let handle = std::thread::Builder::new()
        .stack_size(THREAD_STACK)
        .spawn(move || {
            let sentences = chapter_sentences(&ch);
            (
                sentences.len(),
                sentences
                    .iter()
                    .all(|s| s.text.chars().count() <= MAX_CHARS),
            )
        })
        .expect("the thread starts");
    let (count, short) = handle.join().expect("the thread ends");
    assert!(count > 1, "the paragraph splits into parts");
    assert!(short, "each part has at most MAX_CHARS characters");
}

#[test]
fn sec_a_long_paragraph_without_a_sentence_end_does_not_overflow_the_stack() {
    let exe = std::env::current_exe().expect("the test binary");
    let child = Command::new(exe)
        .args([CHILD_TEST, "--exact", "--nocapture", "--test-threads=1"])
        .env(CHILD_ENV, "1")
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("the child test starts");
    let (tx, rx) = mpsc::channel();
    std::thread::spawn(move || {
        let _ = tx.send(child.wait_with_output());
    });
    let output = rx
        .recv_timeout(TIME_LIMIT)
        .expect("the child test did not finish in time")
        .expect("the output of the child test");
    let stdout = String::from_utf8_lossy(&output.stdout);
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(
        output.status.success(),
        "the sentences of a paragraph of {} characters without a sentence end crashed the \
         process ({}): the split into parts of {MAX_CHARS} characters must not recurse once \
         for each part on the 2 MiB stack of the narrator thread\nstdout:\n{stdout}\nstderr:\n{stderr}",
        WORDS * 5,
        output.status
    );
    assert!(
        stdout.contains("1 passed"),
        "the child test did not run (filter `{CHILD_TEST}`)\nstdout:\n{stdout}"
    );
}
