use crate::common;

use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

use common::*;
use gpui::{TestAppContext, px, size};
use ryn_api::*;
use ryn_ui::settings::SettingsWindow;
use ryn_view::settings::state::Tab;

struct StoppedDownload {
    accepted: AtomicBool,
}

impl PartialBackend for StoppedDownload {
    fn connection(&self) -> ApiResult<Connection> {
        Ok(Connection::this_mac("Sid’s iMac"))
    }
    fn library_3d_materials(&self, _: Option<&str>) -> ApiResult<Library3dMaterials> {
        Ok(Library3dMaterials {
            folder: "/m".into(),
            missing: 84_000_000,
            kept: 0,
            download: DictionaryState::NotDownloaded,
            accepted: self.accepted.load(Ordering::SeqCst),
            stopped: false,
        })
    }
    fn remove_library_3d_materials(&self) -> ApiResult<()> {
        self.accepted.store(false, Ordering::SeqCst);
        Ok(())
    }
}

#[test]
fn a_stopped_download_of_the_3d_materials_can_ask_again() {
    const GOES_ON: &str = "The 3D library downloads the materials when you open it.";
    const ASKS: &str = "The 3D library asks when you open it.";
    let mut cx = TestAppContext::single();
    cx.update(|cx| {
        ryn_ui::install(cx);
        ryn_ui::theme::apply(Appearance::default(), cx);
    });
    let backend = Arc::new(StoppedDownload {
        accepted: AtomicBool::new(true),
    });
    let shown = backend.clone();
    let (_view, vcx) = cx
        .add_window_view(move |window, cx| SettingsWindow::new(shown, Tab::Library3d, window, cx));
    vcx.simulate_resize(size(px(880.), px(1000.)));
    vcx.update(|window, _| {
        window.activate_window();
        window.set_a11y_forced(true)
    });
    settle(vcx);
    assert!(times_said(&tree(vcx), GOES_ON) > 0);
    press_button(vcx, "Ask first");
    settle(vcx);
    assert!(!backend.accepted.load(Ordering::SeqCst));
    assert!(times_said(&tree(vcx), ASKS) > 0);
}
