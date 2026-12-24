use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};

use ryn_api::{
    ApiError, ApiResult, DictionaryState, Library3dBook, Library3dMaterials, PartialBackend,
};

use super::*;

const NOT_SAVED: &str = "The disk is full.";

#[derive(Default)]
struct ThisMac {
    accepted: bool,
    disk_full: AtomicBool,
    starts: AtomicUsize,
}

impl PartialBackend for ThisMac {
    fn library_3d_books(&self, _library: &LibraryId) -> ApiResult<Vec<Library3dBook>> {
        Ok(Vec::new())
    }

    fn library_3d_materials(&self, _tier: Option<&str>) -> ApiResult<Library3dMaterials> {
        let runs = self.starts.load(Ordering::SeqCst) > 0 && !self.disk_full.load(Ordering::SeqCst);
        Ok(Library3dMaterials {
            folder: "/m".to_owned(),
            missing: 84_000_000,
            kept: 0,
            download: if runs {
                DictionaryState::Downloading {
                    done: 21_000_000,
                    total: Some(84_000_000),
                    seconds_left: None,
                }
            } else {
                DictionaryState::NotDownloaded
            },
            accepted: self.accepted || runs,
            stopped: false,
        })
    }

    fn download_library_3d_materials(&self, _tier: &str) -> ApiResult<()> {
        self.starts.fetch_add(1, Ordering::SeqCst);
        if self.disk_full.load(Ordering::SeqCst) {
            return Err(ApiError::other(NOT_SAVED));
        }
        Ok(())
    }
}

fn enter<'a>(
    backend: &Arc<ThisMac>,
    cx: &'a mut gpui::TestAppContext,
) -> (Entity<Library3dView>, &'a mut gpui::VisualTestContext) {
    cx.update(|cx| {
        crate::install(cx);
        theme::apply(ryn_api::Appearance::default(), cx);
    });
    let shared: Arc<dyn Backend> = backend.clone();
    // No window draws the view: a frame would start the renderer.
    let vcx = cx.add_empty_window();
    let view = vcx.update(|window, cx| {
        let library = LibraryId("home".into());
        cx.new(|cx| Library3dView::new(shared, library, Level::Admin, 0, None, window, cx))
    });
    vcx.run_until_parked();
    (view, vcx)
}

fn after_some_polls(
    view: &Entity<Library3dView>,
    vcx: &mut gpui::VisualTestContext,
) -> MaterialsView {
    for _ in 0..4 {
        vcx.run_until_parked();
        vcx.executor().advance_clock(POLL);
    }
    vcx.run_until_parked();
    view.read_with(vcx, |v, _| v.screen.materials.clone())
}

#[test]
fn a_download_that_does_not_start_shows_the_reason_and_starts_at_the_next_try() {
    let backend = Arc::new(ThisMac {
        disk_full: AtomicBool::new(true),
        ..ThisMac::default()
    });
    let mut cx = gpui::TestAppContext::single();
    let (view, vcx) = enter(&backend, &mut cx);
    assert_eq!(
        view.read_with(vcx, |v, _| v.screen.materials.clone()),
        MaterialsView::Ask { bytes: 84_000_000 }
    );
    view.update(vcx, |v, cx| v.accept_materials(cx));
    assert_eq!(
        after_some_polls(&view, vcx),
        MaterialsView::Failed {
            message: NOT_SAVED.to_owned()
        }
    );

    backend.disk_full.store(false, Ordering::SeqCst);
    view.update(vcx, |v, cx| v.accept_materials(cx));
    assert_eq!(
        after_some_polls(&view, vcx),
        MaterialsView::Downloading {
            done: 21_000_000,
            total: 84_000_000,
            seconds_left: None,
        }
    );
}

#[test]
fn a_download_that_does_not_start_after_an_earlier_yes_shows_the_reason() {
    let backend = Arc::new(ThisMac {
        accepted: true,
        disk_full: AtomicBool::new(true),
        ..ThisMac::default()
    });
    let mut cx = gpui::TestAppContext::single();
    let (view, vcx) = enter(&backend, &mut cx);
    assert_eq!(
        after_some_polls(&view, vcx),
        MaterialsView::Failed {
            message: NOT_SAVED.to_owned()
        }
    );
    assert_eq!(backend.starts.load(Ordering::SeqCst), 1);
}

#[test]
fn stop_before_the_start_of_the_download_fails_shows_no_failure() {
    let backend = Arc::new(ThisMac {
        disk_full: AtomicBool::new(true),
        ..ThisMac::default()
    });
    let mut cx = gpui::TestAppContext::single();
    let (view, vcx) = enter(&backend, &mut cx);
    view.update(vcx, |v, cx| {
        v.accept_materials(cx);
        v.stop_materials(cx);
    });
    assert_eq!(after_some_polls(&view, vcx), MaterialsView::Declined);
}
