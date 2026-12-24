use super::*;

use std::path::PathBuf;
use std::sync::Mutex;

struct FewFiles {
    folder: PathBuf,
    newest_last: Mutex<Vec<PathBuf>>,
    keep: usize,
    lost_once: Mutex<Option<u32>>,
}

impl FewFiles {
    fn new(name: &str, keep: usize) -> Arc<FewFiles> {
        let folder =
            std::env::temp_dir().join(format!("ryn-ui-comic-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&folder);
        std::fs::create_dir_all(&folder).unwrap();
        Arc::new(FewFiles {
            folder,
            newest_last: Mutex::default(),
            keep,
            lost_once: Mutex::default(),
        })
    }
}

impl Drop for FewFiles {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.folder);
    }
}

impl ryn_api::PartialBackend for FewFiles {
    fn comic_page(&self, _: &LibraryId, _: BookId, index: u32) -> ApiResult<PathBuf> {
        let path = self.folder.join(format!("{index}.png"));
        let mut files = self.newest_last.lock().unwrap();
        files.retain(|file| *file != path);
        if self
            .lost_once
            .lock()
            .unwrap()
            .take_if(|lost| *lost == index)
            .is_some()
        {
            return Ok(path);
        }
        if !path.is_file() {
            image::RgbaImage::new(4, 6).save(&path).unwrap();
        }
        files.push(path.clone());
        while files.len() > self.keep {
            std::fs::remove_file(files.remove(0)).unwrap();
        }
        Ok(path)
    }
}

fn frames(vcx: &mut gpui::VisualTestContext) {
    for _ in 0..4 {
        vcx.run_until_parked();
        vcx.simulate_next_frame();
        vcx.update(|window, _| window.refresh());
    }
    vcx.run_until_parked();
}

fn opened(
    cx: &mut gpui::TestAppContext,
    backend: Arc<FewFiles>,
) -> (Entity<ComicView>, &mut gpui::VisualTestContext) {
    let pages = (0..40).map(|n| ryn_api::ComicPage {
        name: format!("{n}.png"),
        width: 1000,
        height: 1500,
        spread: false,
    });
    let comic = ComicBook {
        book: BookId(7),
        title: "A comic".into(),
        pages: pages.collect(),
        direction: ReadingDirection::LeftToRight,
        position: None,
        series: None,
        bookmarks: Vec::new(),
    };
    cx.update(|cx| {
        crate::install(cx);
        theme::apply(ryn_api::Appearance::default(), cx);
    });
    let (view, vcx) = cx.add_window_view(move |_, cx| {
        ComicView::new(
            backend,
            LibraryId("a".into()),
            comic,
            ReaderSettings::default(),
            cx,
        )
    });
    frames(vcx);
    (view, vcx)
}

#[gpui::test]
fn a_page_shows_again_after_the_backend_removed_its_file(cx: &mut gpui::TestAppContext) {
    let (view, vcx) = opened(cx, FewFiles::new("again", 6));
    let turns = std::iter::repeat_n(1, 10).chain(std::iter::repeat_n(-1, 10));
    for delta in turns {
        view.update(vcx, |view, cx| view.turn(delta, cx));
        frames(vcx);
        let page = view.read_with(vcx, |view, _| view.state.page);
        assert_eq!(
            vcx.debug_bounds("comic-placeholder"),
            None,
            "page {page} after a turn of {delta}"
        );
        view.read_with(vcx, |view, cx| {
            let Some(Ok(path)) = view.state.files.get(&page) else {
                panic!("page {page} has no file");
            };
            assert!(view.images.read(cx).contains(path), "page {page} draws");
        });
    }
}

#[gpui::test]
fn a_page_whose_file_went_before_it_was_drawn_shows_on_the_next_spread(
    cx: &mut gpui::TestAppContext,
) {
    let backend = FewFiles::new("lost", 6);
    *backend.lost_once.lock().unwrap() = Some(2);
    let (view, vcx) = opened(cx, backend);
    view.update(vcx, |view, cx| view.turn(1, cx));
    frames(vcx);
    assert!(vcx.debug_bounds("comic-page-2").is_some());
    assert_eq!(vcx.debug_bounds("comic-placeholder"), None);
}
