use crate::common;

use std::sync::Arc;

use common::*;
use gpui::TestAppContext;
use ryn_api::*;
use ryn_ui::LibraryWindow;
use ryn_view::state::BookTab;

const AWAY: &str = "Can't reach the Mac.";

struct Away;

fn middlemarch() -> BookRow {
    row(1, "Middlemarch", &["George Eliot"])
}

impl PartialBackend for Away {
    fn libraries(&self) -> ApiResult<Vec<LibraryInfo>> {
        Ok(vec![library("home", "Home library")])
    }
    fn list_books(&self, _: &LibraryId, _: &BookQuery) -> ApiResult<Vec<BookRow>> {
        Ok(vec![middlemarch()])
    }
    fn facets(&self, _: &LibraryId) -> ApiResult<Facets> {
        Ok(Facets::default())
    }
    fn connection(&self) -> ApiResult<Connection> {
        Ok(Connection::this_mac("This Mac"))
    }
    fn book(&self, _: &LibraryId, _: BookId) -> ApiResult<BookDetail> {
        Ok(detail(middlemarch()))
    }
    fn device_options(&self) -> ApiResult<DeviceOptions> {
        Ok(DeviceOptions::default())
    }
    fn set_review_spoilers(&self, _: &LibraryId, _: BookId, _: bool) -> ApiResult<()> {
        Err(ApiError::new(ErrorKind::Network, AWAY))
    }
}

#[test]
fn a_refused_spoiler_flag_goes_back_and_the_toast_says_why() {
    let mut cx = TestAppContext::single();
    let backend: Arc<dyn Backend> = Arc::new(Away);
    cx.update(|cx| {
        ryn_ui::install(cx);
        ryn_ui::theme::apply(Appearance::default(), cx);
    });
    let (view, vcx) = cx.add_window_view(move |window, cx| LibraryWindow::new(backend, window, cx));
    vcx.simulate_resize(gpui::size(gpui::px(1280.), gpui::px(1200.)));
    settle(vcx);
    vcx.update(|window, _| window.set_a11y_forced(true));
    update(&view, vcx, |v, _, cx| v.select_book(BookId(1), cx));
    update(&view, vcx, |v, w, cx| {
        v.set_book_tab(BookTab::Review, w, cx)
    });
    let flag = |vcx: &mut gpui::VisualTestContext| {
        view.read_with(vcx, |v, _| {
            v.state.book.detail.as_ref().map(|d| d.review_spoilers)
        })
    };
    assert_eq!(flag(vcx), Some(false));

    assert!(tab_to_named(vcx, "Contains spoilers", 80));
    press(vcx, "space");
    let message = view.read_with(vcx, |v, _| v.state.notices.message.clone());
    assert!(
        message.as_deref().is_some_and(|m| m.contains(AWAY)),
        "{message:?}"
    );
    assert_eq!(flag(vcx), Some(false), "the box shows the stored value");
}
