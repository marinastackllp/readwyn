//! The app and `readwyn-cli` use the same queue of changes at the same time: each has its
//! own `Offline` over one folder. A change leaves the queue only after one of them sent it.

use std::sync::Mutex;
use std::sync::mpsc;
use std::thread;
use std::time::Duration;

use super::*;

fn word(term: &str) -> Queued {
    Queued::Word {
        term: term.into(),
        library: LibraryId("library".into()),
        book: BookId(1),
    }
}

/// The offline files of the server "server" under `root`, as one process opens them.
fn process(root: &Path) -> Offline {
    let offline = Offline::new(root.to_owned());
    offline.set_server(Some("server"));
    offline
}

/// The command-line program sends the queue. While its first change is on the way, the app
/// flushes too, and then the user saves a new word in the app.
#[test]
fn a_change_queued_after_the_flush_of_another_process_is_not_lost() {
    let dir = tempfile::tempdir().unwrap();
    let (app, cli) = (process(dir.path()), process(dir.path()));
    app.push(&word("harbour")).unwrap();
    let sent = Mutex::new(Vec::new());
    let (on_the_way, first_on_the_way) = mpsc::channel();
    let (app_done, app_is_done) = mpsc::channel();
    let app_is_done = Mutex::new(app_is_done);

    thread::scope(|s| {
        let (sent, app) = (&sent, &app);
        s.spawn(move || {
            first_on_the_way.recv().unwrap();
            app.flush_with(&|change, _, _| {
                sent.lock().unwrap().push(change.clone());
                Ok(None)
            })
            .unwrap();
            app.push(&word("lighthouse")).unwrap();
            app_done.send(()).unwrap();
        });
        cli.flush_with(&|change, _, _| {
            if *change == word("harbour") {
                on_the_way.send(()).unwrap();
                // The app ends its flush now, or it waits for this flush: then the time
                // of this wait runs out.
                let _ = app_is_done
                    .lock()
                    .unwrap()
                    .recv_timeout(Duration::from_secs(1));
            }
            sent.lock().unwrap().push(change.clone());
            Ok(None)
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

/// The app adds words to the queue while the command-line program sends and removes them.
#[test]
fn a_change_queued_while_another_process_rewrites_the_queue_is_not_lost() {
    let dir = tempfile::tempdir().unwrap();
    let (app, cli) = (process(dir.path()), process(dir.path()));
    let words: Vec<Queued> = (0..300).map(|i| word(&format!("word {i}"))).collect();
    let sent = Mutex::new(Vec::new());
    let send = |change: &Queued, _: &str, _: &dyn Fn(&str) -> String| {
        sent.lock().unwrap().push(change.clone());
        Ok(None)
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
