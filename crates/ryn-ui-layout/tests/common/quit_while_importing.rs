use super::*;
use gpui::{Entity, TestAppContext, VisualTestContext};
use ryn_api::{Job, JobId, JobKind, JobState};
use ryn_ui::LibraryWindow;

pub fn open_with_jobs(
    cx: &mut TestAppContext,
    fake: Fake,
) -> (Entity<LibraryWindow>, &mut VisualTestContext, Shared<Job>) {
    let jobs = fake.jobs.clone();
    let (view, vcx) = open_with(cx, fake);
    // A quit waits for the jobs: the wait must take each task that waits already.
    vcx.executor().set_block_on_ticks(1000..=1000);
    (view, vcx, jobs)
}

pub fn import(view: &Entity<LibraryWindow>, vcx: &mut VisualTestContext, state: JobState) -> Job {
    Job {
        id: JobId(1),
        kind: JobKind::Import,
        library: view.read_with(vcx, |v, _| v.state.library.libraries[0].id.clone()),
        state,
        done: 412,
        total: 1206,
        percent: 34,
        current: Some("Middlemarch".into()),
        step: None,
        seconds_left: Some(600),
        message: None,
        warnings: vec![],
        problem_books: 0,
        device: None,
    }
}

pub fn importing(view: &Entity<LibraryWindow>, vcx: &mut VisualTestContext, jobs: &Shared<Job>) {
    let job = import(view, vcx, JobState::Running);
    *jobs.lock().unwrap() = vec![job.clone()];
    update(view, vcx, |v, _, cx| {
        v.state.library.extras.jobs = vec![job];
        cx.notify();
    });
}
