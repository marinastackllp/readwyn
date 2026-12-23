use super::*;

#[derive(Default)]
struct Places(std::sync::Mutex<Vec<ryn_api::ReadingPosition>>);

impl ryn_api::PartialBackend for Places {
    fn set_reading_position(
        &self,
        _: &LibraryId,
        _: BookId,
        position: &ryn_api::ReadingPosition,
    ) -> ApiResult<()> {
        self.0.lock().unwrap().push(position.clone());
        Ok(())
    }
}

#[gpui::test(iterations = 20)]
fn the_newest_page_is_stored_last_after_quick_turns(cx: &mut gpui::TestAppContext) {
    let page = |n: usize| ryn_api::ComicPage {
        name: format!("{n}.jpg"),
        width: 1000,
        height: 1500,
        spread: false,
    };
    let comic = ComicBook {
        book: BookId(7),
        title: "A comic".into(),
        pages: (0..6).map(page).collect(),
        direction: ReadingDirection::LeftToRight,
        position: None,
        series: None,
        bookmarks: Vec::new(),
    };
    let backend = Arc::new(Places::default());
    let view = cx.new(|cx| {
        ComicView::new(
            backend.clone(),
            LibraryId("a".into()),
            comic.clone(),
            ReaderSettings::default(),
            cx,
        )
    });
    let turn_to = |page: usize, cx: &mut gpui::TestAppContext| {
        view.update(cx, |view, cx| {
            view.state.page = page;
            view.save_position(cx);
        });
    };
    for page in [1, 2, 3] {
        turn_to(page, cx);
    }
    cx.run_until_parked();
    let last = || backend.0.lock().unwrap().last().cloned();
    assert_eq!(last(), Some(comic.position_of(3)));
    for page in [4, 5] {
        turn_to(page, cx);
    }
    view.update(cx, |view, cx| view.close(cx));
    cx.run_until_parked();
    assert_eq!(last(), Some(comic.position_of(5)));
}
