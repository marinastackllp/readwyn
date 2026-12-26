use std::cell::RefCell;

type Step = Box<dyn FnMut()>;

thread_local! {
    static STEP: RefCell<Option<Step>> = const { RefCell::new(None) };
}

/// Each read of the versions of a highlight that `run` makes on this thread runs `step` first.
pub fn at_each_read_of_highlight_versions<T>(
    step: impl FnMut() + 'static,
    run: impl FnOnce() -> T,
) -> T {
    STEP.set(Some(Box::new(step)));
    let result = run();
    STEP.set(None);
    result
}

pub(crate) fn run() {
    STEP.with_borrow_mut(|step| {
        if let Some(step) = step {
            step();
        }
    });
}
