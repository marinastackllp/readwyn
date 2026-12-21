//! The faults that a test plans at the steps of a write ([`super::Step`]).

use std::cell::RefCell;

use super::Step;
use crate::KoboError;

/// What a planned fault does at its step.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Fault {
    /// The step fails with an error, and the write handles the error.
    Fail,
    /// The process stops at the step: nothing after it runs.
    Stop,
}

/// A change of the device files that another program makes while a write runs.
type Change = Box<dyn FnOnce()>;

thread_local! {
    static PLANNED: RefCell<Vec<(Step, Fault)>> = const { RefCell::new(Vec::new()) };
    static CHANGES: RefCell<Vec<(Step, Change)>> = const { RefCell::new(Vec::new()) };
}

/// Plans `change` to run once, when a write of this thread reaches `step` and before the
/// fault of the step: a change of the device files between two steps of the write.
pub(crate) fn plan_change(step: Step, change: impl FnOnce() + 'static) {
    CHANGES.with(|changes| changes.borrow_mut().push((step, Box::new(change))));
}

/// Plans the faults of the writes of this thread, in place of the faults of an earlier
/// plan.
pub(crate) fn plan(faults: &[(Step, Fault)]) {
    PLANNED.with(|planned| *planned.borrow_mut() = faults.to_vec());
}

pub(crate) fn reached(step: Step) -> Result<(), KoboError> {
    let change = CHANGES.with(|changes| {
        let mut changes = changes.borrow_mut();
        let at = changes.iter().position(|(at, _)| *at == step)?;
        Some(changes.remove(at).1)
    });
    if let Some(change) = change {
        change();
    }
    let fault = PLANNED.with(|planned| {
        planned
            .borrow()
            .iter()
            .find(|(at, _)| *at == step)
            .map(|(_, fault)| *fault)
    });
    match fault {
        None => Ok(()),
        Some(Fault::Fail) => Err(KoboError::Io {
            path: format!("{step:?}").into(),
            source: std::io::Error::from_raw_os_error(5),
        }),
        Some(Fault::Stop) => {
            // The plan ends with the stop: the next write of the test runs whole.
            plan(&[]);
            panic!("the write stopped at {step:?}")
        }
    }
}
