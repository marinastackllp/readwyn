use gpui::prelude::FluentBuilder;
use gpui::{
    Context, InteractiveElement, IntoElement, ParentElement, Render, Styled, TestAppContext,
    Window, div, px,
};

struct Note {
    open: bool,
}

impl Render for Note {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div().size_full().when(self.open, |page| {
            page.child(div().size(px(50.)).debug_selector(|| "note".into()))
        })
    }
}

#[test]
fn an_element_that_the_last_frame_does_not_draw_has_no_bounds() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = cx.add_window_view(|_, _| Note { open: true });
    // GPUI draws into two frames in turn: each of them must hold the note.
    for _ in 0..2 {
        vcx.update(|window, _| window.refresh());
        vcx.run_until_parked();
        assert!(vcx.debug_bounds("note").is_some());
    }

    view.update(vcx, |note, cx| {
        note.open = false;
        cx.notify();
    });
    vcx.run_until_parked();
    assert!(vcx.debug_bounds("note").is_none());
}
