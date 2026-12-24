use std::sync::Mutex;
use std::sync::mpsc::channel;
use std::thread::JoinHandle;
use std::time::Duration;

use ryn_api::{ApiResult, Library3dBook, PartialBackend};
use ryn_view::store_order::StoreOrder;

use super::*;

struct ThisMac {
    stored: Arc<Mutex<Library3dSettings>>,
    order: StoreOrder,
    choice: Mutex<Option<JoinHandle<()>>>,
}

impl PartialBackend for ThisMac {
    fn library_3d_books(&self, _library: &LibraryId) -> ApiResult<Vec<Library3dBook>> {
        Ok(Vec::new())
    }

    fn library_3d_settings(&self) -> ApiResult<Library3dSettings> {
        let read = self.stored.lock().unwrap().clone();
        let chosen = Library3dSettings {
            look_speed: 0.004,
            ..read.clone()
        };
        let (stored, turn) = (self.stored.clone(), self.order.next());
        let (done, is_done) = channel();
        *self.choice.lock().unwrap() = Some(std::thread::spawn(move || {
            let store = || {
                *stored.lock().unwrap() = chosen;
                Ok(())
            };
            turn.store(store).unwrap();
            done.send(()).ok();
        }));
        is_done.recv_timeout(Duration::from_millis(300)).ok();
        Ok(read)
    }

    fn set_library_3d_settings(&self, settings: &Library3dSettings) -> ApiResult<()> {
        *self.stored.lock().unwrap() = settings.clone();
        Ok(())
    }
}

#[test]
fn a_look_speed_chosen_while_the_library_opens_stays_stored() {
    let mut cx = gpui::TestAppContext::single();
    let order = cx.update(|cx| {
        crate::install(cx);
        theme::apply(ryn_api::Appearance::default(), cx);
        crate::shared::store_orders(cx).library3d.clone()
    });
    let backend = Arc::new(ThisMac {
        stored: Arc::default(),
        order,
        choice: Mutex::default(),
    });
    let shared: Arc<dyn Backend> = backend.clone();
    // No window draws the view: a frame would start the renderer.
    let vcx = cx.add_empty_window();
    let view = vcx.update(|window, cx| {
        let library = LibraryId("home".into());
        cx.new(|cx| Library3dView::new(shared, library, Level::Admin, 0, None, window, cx))
    });
    while backend.choice.lock().unwrap().is_none() {
        assert!(vcx.executor().tick(), "the load runs");
    }
    view.update(vcx, |v, cx| {
        assert!(v.library.is_none());
        let chosen = Library3dSettings {
            look_speed: 0.004,
            ..Library3dSettings::default()
        };
        v.set_settings(chosen, cx);
    });
    vcx.run_until_parked();
    assert!(view.read_with(vcx, |v, _| v.library.is_some()));
    let choice = backend.choice.lock().unwrap().take().unwrap();
    choice.join().unwrap();
    assert_eq!(backend.stored.lock().unwrap().look_speed, 0.004);

    view.update(vcx, |v, cx| v.close_card(cx));
    vcx.run_until_parked();
    let stored = backend.stored.lock().unwrap().clone();
    assert!(stored.controls_shown);
    assert_eq!(stored.look_speed, 0.004);
    view.read_with(vcx, |v, _| assert_eq!(v.screen.settings, stored));
}
