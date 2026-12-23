use gpui::InteractiveElement;
use gpui::{
    Context, IntoElement, ParentElement, Render, ScrollHandle, StatefulInteractiveElement, Styled,
    TestAppContext, Window, div, px,
};

struct Column {
    scroll: ScrollHandle,
    margins: (f32, f32),
}

impl Render for Column {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let (top, bottom) = self.margins;
        div().size_full().child(
            div()
                .id("scroll")
                .h(px(100.))
                .overflow_y_scroll()
                .track_scroll(&self.scroll)
                .px(px(18.))
                .pb(px(14.))
                .child(div().mt(px(top)).h(px(50.)))
                .child(div().h(px(50.)))
                .child(div().mb(px(bottom)).h(px(50.))),
        )
    }
}

fn max_offset(margins: (f32, f32)) -> f32 {
    let mut cx = TestAppContext::single();
    let scroll = ScrollHandle::new();
    let handle = scroll.clone();
    let (_view, vcx) = cx.add_window_view(move |_, _| Column {
        scroll: handle,
        margins,
    });
    vcx.run_until_parked();
    vcx.update(|window, _| window.refresh());
    vcx.run_until_parked();
    f32::from(scroll.max_offset().height)
}

#[test]
fn the_scroll_range_holds_the_margins_of_the_first_and_the_last_child() {
    assert_eq!(max_offset((0., 0.)), 64.);
    assert_eq!(max_offset((12., 8.)), 84.);
}
