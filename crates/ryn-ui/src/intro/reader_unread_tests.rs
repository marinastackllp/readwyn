//! A choice of the first-run sheet while the reader settings did not read: it reads them
//! again and does not store the defaults over the settings of the user.

use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, Ordering};

use ryn_api::{ApiError, ApiResult, PartialBackend};

use super::*;

/// The reader settings of this computer. While `away` is true, they do not read.
struct ThisMac {
    reader: Mutex<ReaderSettings>,
    away: AtomicBool,
}

impl PartialBackend for ThisMac {
    fn reader_settings(&self) -> ApiResult<ReaderSettings> {
        if self.away.load(Ordering::SeqCst) {
            return Err(ApiError::other("settings.json does not read"));
        }
        Ok(*self.reader.lock().unwrap())
    }

    fn set_reader_settings(&self, settings: ReaderSettings) -> ApiResult<()> {
        *self.reader.lock().unwrap() = settings;
        Ok(())
    }
}

#[test]
fn easy_to_read_over_settings_that_did_not_read_keeps_the_other_ones() {
    let of_the_user = ReaderSettings {
        always_one_page: true,
        ..ReaderSettings::default()
    };
    let backend = std::sync::Arc::new(ThisMac {
        reader: Mutex::new(of_the_user),
        away: AtomicBool::new(true),
    });
    let mut cx = gpui::TestAppContext::single();
    cx.update(|cx| {
        crate::install(cx);
        crate::theme::apply(ryn_api::Appearance::default(), cx);
    });
    let shared: std::sync::Arc<dyn ryn_api::Backend> = backend.clone();
    let (view, vcx) = cx.add_window_view(move |window, cx| LibraryWindow::new(shared, window, cx));
    view.update(vcx, |v, cx| v.open_intro(Intro::first_run(), cx));
    vcx.run_until_parked();

    // The settings read again, and the user turns on "Easy-to-read books".
    backend.away.store(false, Ordering::SeqCst);
    view.update(vcx, |v, cx| v.toggle_intro_choice("a11y-easy", cx));
    vcx.run_until_parked();
    assert_eq!(*backend.reader.lock().unwrap(), of_the_user);

    // The sheet now holds the settings of the user, and the next press is stored.
    view.update(vcx, |v, cx| v.toggle_intro_choice("a11y-easy", cx));
    vcx.run_until_parked();
    let mut easy = of_the_user;
    easy.toggle_easy_to_read();
    assert_eq!(*backend.reader.lock().unwrap(), easy);
}
