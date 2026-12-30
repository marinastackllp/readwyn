use gpui::{RenderImage, TestAppContext};

use super::*;

struct Empty;

impl ryn_api::PartialBackend for Empty {}

fn holds(picture: &RenderImage, vcx: &mut gpui::VisualTestContext) -> bool {
    vcx.update(|window, _| window.holds_image(picture))
}

#[test]
fn a_closed_sheet_gives_the_memory_of_its_pictures_back() {
    let mut cx = TestAppContext::single();
    cx.update(|cx| {
        crate::install(cx);
        theme::apply(Appearance::default(), cx);
    });
    let (window, vcx) =
        cx.add_window_view(|window, cx| LibraryWindow::new(Arc::new(Empty), window, cx));
    let ends: [fn(&mut LibraryWindow, &mut Window, &mut Context<LibraryWindow>); 2] =
        [LibraryWindow::close_review_share, |view, _, cx| {
            view.close_library_sheets(cx)
        }];
    for end in ends {
        let picture = crate::picture::shown(image::RgbaImage::new(1, 1));
        window.update(vcx, |view, cx| {
            view.book.share = Some(ShareSheet {
                card: review_image::tests::card("A calm book.", false),
                pictures: ReviewShape::ALL.map(|s| (s, picture.clone())).into(),
                in_place: false,
                shape_focus: cx.focus_handle(),
                _painting: Task::ready(()),
            });
            cx.notify();
        });
        vcx.run_until_parked();
        assert!(holds(&picture, vcx), "the sheet draws its picture");
        window.update_in(vcx, end);
        vcx.run_until_parked();
        assert!(
            !holds(&picture, vcx),
            "the window keeps a picture of a closed sheet"
        );
    }
}
