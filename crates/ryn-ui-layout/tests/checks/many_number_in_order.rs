use crate::common;

use std::sync::Arc;

use common::Shared;
use common::*;
use gpui::{Modifiers, TestAppContext};
use ryn_api::*;
use ryn_ui::LibraryWindow;

#[derive(Clone, Default)]
struct TwoSeries {
    numbered: Shared<Vec<BookId>>,
}

fn book(id: u64, title: &str, series: &str, index: f64) -> BookRow {
    let mut book = row(id, title, &["Anon"]);
    let name = series.to_owned();
    book.series = Some(SeriesRef { name, index });
    book
}

impl PartialBackend for TwoSeries {
    fn libraries(&self) -> ApiResult<Vec<LibraryInfo>> {
        Ok(vec![library("home", "Home library")])
    }
    fn connection(&self) -> ApiResult<Connection> {
        Ok(Connection::this_mac("This Mac"))
    }
    fn device_options(&self) -> ApiResult<DeviceOptions> {
        Ok(DeviceOptions::default())
    }
    fn facets(&self, _: &LibraryId) -> ApiResult<Facets> {
        Ok(Facets {
            total: 4,
            ..Facets::default()
        })
    }
    fn list_books(&self, _: &LibraryId, query: &BookQuery) -> ApiResult<Vec<BookRow>> {
        let by_title = vec![
            book(1, "Alpha", "Xylem", 2.),
            book(2, "Beta", "Yarrow", 2.),
            book(3, "Gamma", "Yarrow", 1.),
            book(4, "Omega", "Xylem", 1.),
        ];
        Ok(if series::groups(query) {
            series::group_kept_rows(by_title, query)
        } else {
            by_title
        })
    }
    fn books_details(&self, _: &LibraryId, books: &[BookId]) -> ApiResult<BooksDetails> {
        Ok(BooksDetails {
            books: books.len() as u32,
            authors: ryn_api::Shared::Mixed,
            series: ryn_api::Shared::Mixed,
            publisher: ryn_api::Shared::Mixed,
            pubdate: ryn_api::Shared::Mixed,
            language: ryn_api::Shared::Mixed,
            genres: ryn_api::Shared::Mixed,
            tags: ryn_api::Shared::Mixed,
            section: ryn_api::Shared::Mixed,
        })
    }
    fn edit_books(
        &self,
        _: &LibraryId,
        books: &[BookId],
        _: &BooksEdit,
    ) -> ApiResult<BooksEditReport> {
        self.numbered.lock().unwrap().push(books.to_vec());
        Ok(BooksEditReport {
            books_changed: books.len() as u32,
            ..Default::default()
        })
    }
}

#[test]
fn number_in_order_follows_the_sort_of_the_library_with_the_books_of_a_series_in_one_tile() {
    let mut cx = TestAppContext::single();
    let library = TwoSeries::default();
    let backend: Arc<dyn Backend> = Arc::new(library.clone());
    cx.update(|cx| {
        ryn_ui::install(cx);
        ryn_ui::theme::apply(Appearance::default(), cx);
    });
    let (view, vcx) = cx.add_window_view(move |window, cx| LibraryWindow::new(backend, window, cx));
    vcx.simulate_resize(gpui::size(gpui::px(1280.), gpui::px(800.)));
    update(&view, vcx, |v, _, cx| {
        v.state.appearance.group_series = true;
        v.state.library.query.sort = SortKey::Title;
        v.state.library.query.descending = false;
        v.refresh(cx);
    });
    settle(vcx);
    for tile in ["series-tile 4", "series-tile 3"] {
        let at = bounds(vcx, tile).center();
        vcx.simulate_click(at, Modifiers::secondary_key());
        settle(vcx);
    }
    press(vcx, &shortcut("cmd-e"));
    view.read_with(vcx, |v, _| {
        let form = v.many_form().expect("the sheet is open");
        assert_eq!(form.order, "Title, A to Z");
        assert_eq!(form.titles, ["Alpha", "Beta", "Gamma"]);
    });
    update(&view, vcx, |v, window, cx| {
        v.many_form_mut().unwrap().number_in_order = true;
        v.save_many(window, cx);
    });
    settle(vcx);
    assert_eq!(
        *library.numbered.lock().unwrap(),
        [[1, 2, 3, 4].map(BookId).to_vec()]
    );
}
