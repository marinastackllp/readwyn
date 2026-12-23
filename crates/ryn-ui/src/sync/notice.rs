use ryn_api::SyncNotice;

use crate::window::prelude::*;

pub(crate) fn sync_notice(t: &Theme, notice: &SyncNotice) -> Div {
    let colors = &t.colors;
    let mut title = div().flex().flex_wrap().items_center().gap(px(8.)).child(
        div()
            .font_weight(FontWeight(600.))
            .child(notice.title.clone()),
    );
    if notice.experimental {
        title = title.child(ui::experimental_tag(t));
    }
    job_notice::shell(t, Icon::Info)
        .mt(px(10.))
        .mb(px(8.))
        .text_size(px(13.5))
        .line_height(px(20.))
        .text_color(c(colors.ink))
        .child(
            div()
                .flex_1()
                .min_w_0()
                .flex()
                .flex_col()
                .child(title)
                .child(ui::sm(t).child(notice.text.clone())),
        )
}
