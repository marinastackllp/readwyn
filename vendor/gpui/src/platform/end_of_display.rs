//! Readwyn: `blade-graphics` panics if the X server ends while it draws a frame, and gives no error
//! (READWYN.md, "the X server ends during a frame").

use std::{
    cell::RefCell,
    panic::{AssertUnwindSafe, catch_unwind, resume_unwind},
    rc::Rc,
};

type HasEnded = Rc<dyn Fn() -> bool>;

thread_local! {
    static DRAWING: RefCell<Option<HasEnded>> = const { RefCell::new(None) };
}

/// Whether the panic of this thread is the end of the display during a frame. GPUI catches that
/// panic, and the app quits. A panic hook can ask it.
pub fn is_end_of_display_panic() -> bool {
    DRAWING
        .try_with(|drawing| {
            let drawing = drawing.try_borrow().ok()?;
            Some(drawing.as_ref()?())
        })
        .ok()
        .flatten()
        .unwrap_or(false)
}

/// `None`: the display has ended, before `draw` or during it. Each other panic goes on.
pub fn draw_until_end_of_display<T>(has_ended: HasEnded, draw: impl FnOnce() -> T) -> Option<T> {
    // After a panic, the locks of `blade-graphics` are poisoned, and its next call panics too.
    if has_ended() {
        return None;
    }
    DRAWING.set(Some(has_ended.clone()));
    let drawn = catch_unwind(AssertUnwindSafe(draw));
    DRAWING.set(None);
    match drawn {
        Ok(drawn) => Some(drawn),
        Err(_) if has_ended() => {
            log::warn!("the display ended during a frame");
            None
        }
        Err(panic) => resume_unwind(panic),
    }
}
