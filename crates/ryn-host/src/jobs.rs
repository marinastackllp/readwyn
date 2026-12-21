//! A job of the job list of the host, as an area crate runs it. The list and its threads are
//! in `ryn-core` (`jobs::Slot`, `jobs::spawn`): `ryn-core` implements [`JobSlot`] for its slot
//! once for the work of each area that runs jobs (`W`: what a job needs to start again in
//! another core), and the host trait of the area gives a new slot.

use std::sync::Arc;

use ryn_api::{ApiResult, Job, JobState};

/// One job of the list of the host, its stop request, and its thread (`jobs::Slot` of
/// `ryn-core`). `W` is the work of the area: what a job needs to start again in another core.
pub trait JobSlot<W>: Send + Sync {
    /// Changes the job with `f`.
    fn change(&self, f: &mut dyn FnMut(&mut Job));
    /// The job as it is now.
    fn snapshot(&self) -> Job;
    /// Waits while the jobs are held, then tells if the job may go on.
    fn go_on(&self) -> bool;
    /// Ends the job. A job that stopped for the hand-over stays running: another core goes on
    /// with it.
    fn finish(&self, state: JobState, message: Option<String>);
    /// Sets what the job needs to start again in another core (`W`).
    fn set_work(&self, work: Box<dyn Fn() -> W + Send + Sync>);
    /// Runs `work` on its own thread with the name `name`. A panic fails the job.
    fn spawn(self: Arc<Self>, name: &str, work: SlotWork<W>) -> ApiResult<()>;
    /// Adds `warnings` to the job, as far as the job keeps warnings, and counts the rest.
    fn add_warnings(&self, warnings: Vec<String>);
    /// Sets the last write of the job: [`JobSlot::finish`] runs it once with the final state,
    /// before the list shows the job as ended. A job that stops for the hand-over does not run
    /// it: the job goes on in another process.
    fn set_last_write(&self, write: Box<dyn FnOnce(JobState) -> ApiResult<()> + Send>);
    /// Runs `work` of a job that a call runs on its own thread. A panic fails the job, as on a
    /// thread of its own ([`JobSlot::spawn`]).
    fn run_here(&self, work: &mut dyn FnMut(&Slot<W>));
    /// Ends the job of a call that runs it on its own thread for the hand-over: the hand-over
    /// waits for it ([`OnCaller`]).
    fn end_on_caller(&self);
}

/// A job of the list of the host, as the runs of an area name it.
pub type Slot<W> = dyn JobSlot<W>;

/// The work of a job on its own thread ([`JobSlot::spawn`]).
pub type SlotWork<W> = Box<dyn FnOnce(&Slot<W>) + Send>;

impl<W> Slot<W> {
    /// Changes the job with `f` ([`JobSlot::change`]).
    pub fn update(&self, f: impl FnOnce(&mut Job)) {
        let mut f = Some(f);
        self.change(&mut |job| {
            if let Some(f) = f.take() {
                f(job);
            }
        });
    }

    /// Sets what the job needs to start again in another core ([`JobSlot::set_work`]). A job
    /// without it stops for good when the core gives up the libraries.
    pub fn can_move(&self, work: impl Fn() -> W + Send + Sync + 'static) {
        self.set_work(Box::new(work));
    }

    /// Adds `warnings` to the job ([`JobSlot::add_warnings`]).
    pub fn warn(&self, warnings: impl IntoIterator<Item = String>) {
        self.add_warnings(warnings.into_iter().collect());
    }

    /// Sets the last write of the job ([`JobSlot::set_last_write`]).
    pub fn at_end(&self, write: impl FnOnce(JobState) -> ApiResult<()> + Send + 'static) {
        self.set_last_write(Box::new(write));
    }
}

/// Runs `work` of `slot` on its own thread ([`JobSlot::spawn`]).
pub fn spawn<W>(
    name: &str,
    slot: Arc<Slot<W>>,
    work: impl FnOnce(&Slot<W>) + Send + 'static,
) -> ApiResult<()> {
    slot.spawn(name, Box::new(work))
}

/// Runs `work` of `slot` on the thread of its call ([`JobSlot::run_here`]).
pub fn run_on_caller<W>(slot: &Arc<Slot<W>>, work: impl FnOnce(&Slot<W>)) {
    let mut work = Some(work);
    slot.run_here(&mut |slot| {
        if let Some(work) = work.take() {
            work(slot);
        }
    });
}

/// The job of a call that runs it on its own thread. The job ends for the hand-over when the
/// call drops this, after its last write ([`JobSlot::end_on_caller`]).
pub struct OnCaller<W: 'static>(pub Arc<Slot<W>>);

impl<W: 'static> Drop for OnCaller<W> {
    fn drop(&mut self) {
        self.0.end_on_caller();
    }
}
