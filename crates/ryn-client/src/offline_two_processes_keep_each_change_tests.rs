use std::sync::Mutex;
use std::thread;

use super::tests::{offline, word};
use super::*;

#[test]
fn a_change_queued_after_the_flush_of_another_process_is_not_lost() {
    ryn_test_rules::own_process!();
    let dir = tempfile::tempdir().unwrap();
    let (app, cli) = (offline(dir.path()), offline(dir.path()));
    app.push(&word("harbour")).unwrap();
    let sent = Mutex::new(Vec::new());
    let send = |change: &Queued| {
        sent.lock().unwrap().push(change.clone());
        Ok((None, ChangedNote::default()))
    };

    thread::scope(|s| {
        cli.flush_with(&|change, _, _| {
            if *change == word("harbour") {
                s.spawn(|| {
                    app.flush_with(&|change, _, _| send(change)).unwrap();
                    app.push(&word("lighthouse")).unwrap();
                });
                ryn_test_rules::waits::until_the_other_threads_wait();
            }
            send(change)
        })
        .unwrap();
    });

    let sent = sent.into_inner().unwrap();
    let waits = app.queued();
    assert!(
        sent.contains(&word("lighthouse")) || waits.contains(&word("lighthouse")),
        "the word left the queue and was never sent: sent {sent:?}, waits {waits:?}"
    );
    assert_eq!(
        sent.iter().filter(|c| **c == word("harbour")).count(),
        1,
        "one flush runs at a time: {sent:?}"
    );
}

#[test]
fn a_change_queued_while_another_process_rewrites_the_queue_is_not_lost() {
    let dir = tempfile::tempdir().unwrap();
    let (app, cli) = (offline(dir.path()), offline(dir.path()));
    let words: Vec<Queued> = (0..60).map(|i| word(&format!("word {i}"))).collect();
    let sent = Mutex::new(Vec::new());
    let send = |change: &Queued, _: &str, _: &dyn Fn(&str) -> String| {
        sent.lock().unwrap().push(change.clone());
        Ok((None, ChangedNote::default()))
    };

    thread::scope(|s| {
        let saves = s.spawn(|| {
            for word in &words {
                app.push(word).unwrap();
            }
        });
        while !saves.is_finished() {
            cli.flush_with(&send).unwrap();
        }
    });
    cli.flush_with(&send).unwrap();

    assert!(app.queued().is_empty());
    let sent = sent.into_inner().unwrap();
    let lost: Vec<&Queued> = words.iter().filter(|word| !sent.contains(word)).collect();
    assert!(lost.is_empty(), "never sent: {lost:?}");
    assert_eq!(sent, words, "each word goes once, in order");
}
