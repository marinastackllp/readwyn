use ryn_api::{Job, JobId, JobKind, JobState, LibraryId};

use super::note_import;
use crate::config::{Paths, Settings};

fn import(id: u64, library: &str, state: JobState) -> Job {
    let mut job = Job::running(JobId(id), JobKind::Import, &LibraryId(library.into()), 10);
    job.state = state;
    job
}

#[test]
fn an_import_stays_unseen_until_its_end_is_seen() {
    let folder = tempfile::tempdir().unwrap();
    let paths = Paths::for_home(folder.path());
    std::fs::create_dir_all(&paths.app_support).unwrap();
    let unseen = || {
        let settings = Settings::read(&paths).unwrap();
        Vec::from_iter(
            settings
                .unseen_imports
                .into_iter()
                .map(|(l, id)| (l.0, id.0)),
        )
    };
    note_import(&paths, &import(4, "home", JobState::Running)).unwrap();
    note_import(&paths, &import(5, "work", JobState::Running)).unwrap();
    assert_eq!(unseen(), [("home".into(), 4), ("work".into(), 5)]);

    note_import(&paths, &import(4, "home", JobState::Failed)).unwrap();
    assert_eq!(unseen(), [("work".into(), 5)]);

    note_import(&paths, &import(3, "work", JobState::Done)).unwrap();
    assert_eq!(
        unseen(),
        [("work".into(), 5)],
        "the end of an earlier import"
    );
}
