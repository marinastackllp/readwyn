//! The line of a progress bar and its label (`job_notice::progress_line`): the label wraps
//! beside the bar in the room of its column, for each caller (Settings › Libraries,
//! Reading, Language, 3D library, the voice picker, and the listen bar of the reader).

use crate::common;

use common::*;
use gpui::{Context, IntoElement, ParentElement, Render, Styled, TestAppContext, Window, div, px};
use ryn_api::Appearance;

/// The column of the line, 200 px wide.
const COLUMN: f32 = 200.;
/// The bar, as the row "Fiction archive" of `SettingsLibraries.dc.html`.
const BAR: f32 = 72.;

struct Line {
    label: &'static str,
}

impl Render for Line {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let t = ryn_ui::theme::active(cx);
        div()
            .size_full()
            .child(div().w(px(COLUMN)).child(ryn_ui::job_notice::progress_line(
                t,
                BAR,
                40.,
                "Compacting",
                self.label,
            )))
    }
}

/// A label that is wider than the room beside the bar wraps in that room. On 2026-12-02
/// the label of the bare text kept one line and ran past its column ("Compacting · 40%"
/// of the Linux capture `settings-libraries`; `docs/ui/gpui.md`, "Text that sizes its
/// parent").
#[test]
fn a_long_label_wraps_beside_the_bar_in_its_column() {
    let mut cx = TestAppContext::single();
    cx.update(|cx| {
        ryn_ui::install(cx);
        ryn_ui::theme::apply(Appearance::default(), cx);
    });
    let label = "Downloading the voice · 40%";
    let (_view, vcx) = cx.add_window_view(move |_, _| Line { label });
    settle(vcx);
    let bounds = bounds(vcx, "progress-line-label");
    assert!(f(bounds.right()) <= COLUMN, "past the column: {bounds:?}");
    // The letters of these tests are 0.6 em wide: the label does not fit one line of
    // the room beside the bar (the bar and the gap of 8 px).
    let one_line = 0.6 * 12.5 * label.chars().count() as f32;
    assert!(one_line > COLUMN - BAR - 8.);
    assert!(f(bounds.size.height) >= 2. * 17., "one line: {bounds:?}");
    // Without measured widths, the bar keeps its width, and the label takes the rest: in
    // the eighth capture check the bar shrank and the label of the voice offer stood one
    // letter in each line.
    let bar = vcx.debug_bounds("progress-line-bar").expect("the bar");
    assert_eq!(f(bar.size.width), BAR, "{bar:?}");
    assert!(f(bounds.size.width) >= COLUMN - BAR - 8. - 1., "{bounds:?}");
}
