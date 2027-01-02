use ryn_api::{BookId, LibraryId, PartialBackend};

use super::*;
use crate::open_stores::{Awaited, OpenStores, Touched};

struct Nothing;

impl PartialBackend for Nothing {}

const ALL: [LongTask; 17] = [
    LongTask::Merge,
    LongTask::Split,
    LongTask::AddBooks,
    LongTask::FetchDetails,
    LongTask::FindDetails,
    LongTask::FindCovers,
    LongTask::CountWords,
    LongTask::ConvertBooks,
    LongTask::CheckFiles,
    LongTask::SyncDevice,
    LongTask::SendToDevice,
    LongTask::RemoveFromDevice,
    LongTask::EjectDevice,
    LongTask::RestoreBackup,
    LongTask::SyncService,
    LongTask::ImportGoodreads,
    LongTask::KeepOffline,
];

fn running(tasks: &LongTasks) -> Vec<LongTask> {
    let running = tasks.stopped_by_quit(true);
    running.iter().map(|one| one.task).collect()
}

#[test]
fn a_task_runs_until_its_work_ends_or_is_dropped() {
    let tasks = LongTasks::default();
    let of_work = tasks.clone();
    let counts = tasks.during(LongTask::CountWords, Computer::default(), move |_| {
        running(&of_work)
    });
    let dropped = tasks.during(LongTask::SyncDevice, Computer::default(), |_| ());
    assert_eq!(
        running(&tasks),
        [LongTask::CountWords, LongTask::SyncDevice],
        "a task that waits for a thread runs already"
    );
    drop(dropped);
    assert_eq!(counts(&Nothing), [LongTask::CountWords]);
    assert_eq!(running(&tasks), []);
}

#[test]
fn a_merge_runs_until_its_store_ends_and_no_quit_waits_for_it_after_the_stop() {
    let (tasks, stores) = (LongTasks::default(), OpenStores::default());
    let touched = Touched::whole_books(&LibraryId("home".into()), [BookId(1)]);
    let merge = stores.begin_change_without_limit(touched, |_| ());
    tasks.of_store(LongTask::Merge, Computer::default(), merge.without_reply());
    let asked: Vec<TaskId> = tasks.stopped_by_quit(true).iter().map(|t| t.id).collect();
    assert_eq!(asked.len(), 1);
    assert!(!tasks.must_end(&asked), "a merge changes all or nothing");
    let awaited = [Awaited {
        store: merge.without_reply(),
        has_limit: false,
    }];
    assert!(stores.quit_waits_for_end(&awaited));
    assert!(tasks.let_go(&asked) == [merge.without_reply()]);
    assert!(!stores.quit_waits_for_end(&awaited));
    merge.run(&Nothing);
    assert_eq!(running(&tasks), []);
}

/// The other tasks go on in the server of the library.
#[test]
fn a_quit_beside_a_server_stops_only_the_tasks_that_need_the_app() {
    let tasks = LongTasks::default();
    let _works: Vec<_> = ALL
        .map(|task| tasks.during(task, Computer::default(), |_| ()))
        .into();
    let stopped = tasks.stopped_by_quit(false);
    let stopped: Vec<LongTask> = stopped.iter().map(|one| one.task).collect();
    let needs_app = [
        LongTask::AddBooks,
        LongTask::SyncDevice,
        LongTask::SendToDevice,
        LongTask::RemoveFromDevice,
        LongTask::EjectDevice,
        LongTask::RestoreBackup,
        LongTask::KeepOffline,
    ];
    assert_eq!(stopped, needs_app);
}

/// A half of these tasks stays on a device, or on the other side of a sync, until the next run.
#[test]
fn a_quit_waits_for_the_end_of_a_task_with_a_device_or_a_service() {
    for task in ALL {
        let tasks = LongTasks::default();
        let _work = tasks.during(task, Computer::default(), |_| ());
        let asked: Vec<TaskId> = tasks.stopped_by_quit(true).iter().map(|t| t.id).collect();
        let is_outside = matches!(
            task,
            LongTask::SyncDevice
                | LongTask::SendToDevice
                | LongTask::RemoveFromDevice
                | LongTask::EjectDevice
                | LongTask::RestoreBackup
                | LongTask::SyncService
                | LongTask::ImportGoodreads
        );
        assert_eq!(tasks.must_end(&asked), is_outside, "{task:?}");
        assert!(!tasks.must_end(&[]), "{task:?}: the user did not stop it");
    }
}

#[test]
fn the_question_names_one_task_and_keeps_a_device_connected() {
    assert_eq!(LongTask::question(&[]), None);
    for task in ALL {
        let (title, text) = LongTask::question(&[task]).expect("a question");
        assert!(title.starts_with("Stop ") && title.ends_with(" and quit?"));
        assert_ne!(title, text!("window-quit-tasks-title"), "{task:?}");
        assert_eq!(text.contains("device"), task.uses_device(), "{task:?}");
    }
    let of = |tasks: &[LongTask]| LongTask::question(tasks).expect("a question");
    let (title, text) = of(&[LongTask::Merge, LongTask::CountWords]);
    assert_eq!(title, "Stop these tasks and quit?");
    assert_eq!(text, "What is done so far stays.");
    let found =
        "What a search found so far does not go into your books. You can search again later.";
    for search in [LongTask::FindDetails, LongTask::FindCovers] {
        assert_eq!(of(&[search]).1, found, "{search:?}");
        assert_eq!(of(&[search, search]).1, found, "{search:?}");
    }
    let (_, text) = of(&[LongTask::FindCovers, LongTask::CountWords]);
    assert_eq!(text, format!("What is done so far stays. {found}"));
    let (_, text) = of(&[LongTask::FindDetails, LongTask::SyncDevice]);
    assert!(text.contains("keep it connected") && text.ends_with(found));
    let (title, text) = of(&[LongTask::CountWords, LongTask::SendToDevice]);
    assert_eq!(title, "Stop these tasks and quit?");
    assert!(text.contains("keep it connected"));
}
