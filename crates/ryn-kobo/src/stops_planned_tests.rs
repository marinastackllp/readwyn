use std::cell::RefCell;

use super::Step;
use crate::KoboError;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Fault {
    Fail,
    Stop,
}

type Change = Box<dyn FnOnce()>;

thread_local! {
    static PLANNED: RefCell<Vec<(Step, Fault)>> = const { RefCell::new(Vec::new()) };
    static CHANGES: RefCell<Vec<(Step, Change)>> = const { RefCell::new(Vec::new()) };
}

pub(crate) fn plan_change(step: Step, change: impl FnOnce() + 'static) {
    CHANGES.with(|changes| changes.borrow_mut().push((step, Box::new(change))));
}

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
            access: ryn_api::fault::Access::Write,
        }),
        Some(Fault::Stop) => {
            plan(&[]);
            panic!("the write stopped at {step:?}")
        }
    }
}
