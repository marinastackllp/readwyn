//! The slot of a job of the job list (`jobs::Slot`) as the job of an area crate
//! (`ryn_host::jobs::JobSlot`). Each method calls the method of the same name of `jobs::Slot`.
//! The work of an area becomes its variant of `jobs::Work` (`From`, in the glue file of the
//! area), so a handed job keeps its format.

use std::sync::Arc;

use ryn_api::{ApiResult, Job, JobState};
use ryn_host::jobs::{JobSlot, Slot as AreaSlot, SlotWork};

use crate::jobs::{Slot, Work};

impl<W: Into<Work> + 'static> JobSlot<W> for Slot {
    fn change(&self, f: &mut dyn FnMut(&mut Job)) {
        Slot::update(self, f);
    }

    fn snapshot(&self) -> Job {
        Slot::snapshot(self)
    }

    fn go_on(&self) -> bool {
        Slot::go_on(self)
    }

    fn finish(&self, state: JobState, message: Option<String>) {
        Slot::finish(self, state, message);
    }

    fn set_work(&self, work: Box<dyn Fn() -> W + Send + Sync>) {
        Slot::can_move(self, move || work().into());
    }

    fn spawn(self: Arc<Self>, name: &str, work: SlotWork<W>) -> ApiResult<()> {
        crate::jobs::spawn(name, self, move |slot| work(slot))
    }

    fn add_warnings(&self, warnings: Vec<String>) {
        Slot::warn(self, warnings);
    }

    fn set_last_write(&self, write: Box<dyn FnOnce(JobState) -> ApiResult<()> + Send>) {
        Slot::at_end(self, write);
    }

    fn run_here(&self, work: &mut dyn FnMut(&AreaSlot<W>)) {
        crate::jobs::run_on_caller(self, |slot| work(slot));
    }

    fn end_on_caller(&self) {
        Slot::end_on_caller(self);
    }
}
