use std::sync::Mutex;

use ryn_api::{
    Accent, Accessibility, DictionaryInfo, DictionaryState, Library3dSettings, LibraryInfo,
    PageTheme, PartialBackend, ReaderSettings,
};

use super::*;

#[derive(Default)]
struct ThisMac {
    appearance: Mutex<Appearance>,
    reader: Mutex<ReaderSettings>,
    options: Mutex<DeviceOptions>,
    on_connect: Mutex<OnDeviceConnect>,
    library3d: Mutex<Library3dSettings>,
    libraries: Mutex<Vec<LibraryInfo>>,
    dictionaries: Mutex<Vec<DictionaryInfo>>,
}

fn store<T: Clone>(place: &Mutex<T>, value: &T) -> ApiResult<()> {
    *place.lock().unwrap() = value.clone();
    Ok(())
}

fn read<T: Clone>(place: &Mutex<T>) -> ApiResult<T> {
    Ok(place.lock().unwrap().clone())
}

impl PartialBackend for ThisMac {
    fn appearance(&self) -> ApiResult<Appearance> {
        read(&self.appearance)
    }

    fn set_appearance(&self, appearance: Appearance) -> ApiResult<()> {
        store(&self.appearance, &appearance)
    }

    fn reader_settings(&self) -> ApiResult<ReaderSettings> {
        read(&self.reader)
    }

    fn set_reader_settings(&self, settings: ReaderSettings) -> ApiResult<()> {
        store(&self.reader, &settings)
    }

    fn known_devices(&self) -> ApiResult<Vec<ryn_api::devices::KnownDevice>> {
        Ok(Vec::new())
    }

    fn device_options(&self) -> ApiResult<DeviceOptions> {
        read(&self.options)
    }

    fn set_device_options(&self, options: DeviceOptions) -> ApiResult<()> {
        store(&self.options, &options)
    }

    fn on_device_connect(&self) -> ApiResult<OnDeviceConnect> {
        read(&self.on_connect)
    }

    fn set_on_device_connect(&self, action: OnDeviceConnect) -> ApiResult<()> {
        store(&self.on_connect, &action)
    }

    fn library_3d_settings(&self) -> ApiResult<Library3dSettings> {
        read(&self.library3d)
    }

    fn set_library_3d_settings(&self, settings: &Library3dSettings) -> ApiResult<()> {
        store(&self.library3d, settings)
    }

    fn libraries(&self) -> ApiResult<Vec<LibraryInfo>> {
        read(&self.libraries)
    }

    fn set_library_order(&self, order: &[LibraryId]) -> ApiResult<()> {
        let place = |l: &LibraryInfo| order.iter().position(|id| *id == l.id);
        self.libraries.lock().unwrap().sort_by_key(place);
        Ok(())
    }

    fn dictionaries(&self) -> ApiResult<Vec<DictionaryInfo>> {
        read(&self.dictionaries)
    }

    fn set_dictionary_order(&self, order: &[String]) -> ApiResult<()> {
        let place = |d: &DictionaryInfo| order.iter().position(|name| *name == d.name);
        self.dictionaries.lock().unwrap().sort_by_key(place);
        Ok(())
    }
}

const ROUNDS: [bool; 4] = [true, false, true, false];

fn opened(
    cx: &mut gpui::TestAppContext,
    tab: Tab,
    backend: ThisMac,
) -> (
    Arc<ThisMac>,
    Entity<SettingsWindow>,
    &mut gpui::VisualTestContext,
) {
    let backend = Arc::new(backend);
    let shared: Arc<dyn Backend> = backend.clone();
    cx.update(|cx| {
        crate::install(cx);
        theme::apply(Appearance::default(), cx);
        shared::set_backend(shared.clone(), cx);
    });
    let (view, vcx) =
        cx.add_window_view(move |window, cx| SettingsWindow::new(shared, tab, window, cx));
    vcx.run_until_parked();
    (backend, view, vcx)
}

#[gpui::test(iterations = 3)]
fn the_last_of_quick_appearance_choices_is_stored(cx: &mut gpui::TestAppContext) {
    let (backend, view, vcx) = opened(cx, Tab::Appearance, ThisMac::default());
    for shapes in ROUNDS {
        for accent in [Accent::Mint, Accent::Ember] {
            view.update(vcx, |v, cx| {
                let now = theme::appearance(cx);
                v.set_appearance(Appearance { accent, ..now }, cx);
            });
        }
        vcx.run_until_parked();
        let shown = vcx.update(|_, cx| theme::appearance(cx));
        assert_eq!(shown.accent, Accent::Ember);
        assert_eq!(*backend.appearance.lock().unwrap(), shown);

        view.update(vcx, |v, cx| {
            v.set_appearance(
                Appearance {
                    larger_covers: !shown.larger_covers,
                    ..shown
                },
                cx,
            );
            crate::a11y::set_choices(
                Accessibility {
                    shapes: Some(shapes),
                    ..Accessibility::default()
                },
                cx,
            );
        });
        vcx.run_until_parked();
        let shown = vcx.update(|_, cx| theme::appearance(cx));
        assert_eq!(shown.accessibility.shapes, Some(shapes));
        assert_eq!(*backend.appearance.lock().unwrap(), shown);
    }
}

#[gpui::test(iterations = 3)]
fn the_last_of_quick_reader_settings_is_stored(cx: &mut gpui::TestAppContext) {
    let (backend, view, vcx) = opened(cx, Tab::Reading, ThisMac::default());
    for _ in ROUNDS {
        for page_theme in [PageTheme::Sepia, PageTheme::Dark] {
            view.update(vcx, |v, cx| {
                let next = ReaderSettings {
                    page_theme: Some(page_theme),
                    ..v.state.reader
                };
                v.set_reader(next, cx);
            });
        }
        vcx.run_until_parked();
        let stored = backend.reader.lock().unwrap().page_theme;
        assert_eq!(stored, Some(PageTheme::Dark));
    }
}

#[gpui::test(iterations = 3)]
fn the_last_of_quick_e_reader_choices_is_stored(cx: &mut gpui::TestAppContext) {
    let (backend, view, vcx) = opened(cx, Tab::Ereaders, ThisMac::default());
    let first = DeviceOptions {
        merge: !DeviceOptions::default().merge,
        ..DeviceOptions::default()
    };
    let last = DeviceOptions {
        convert_to_kepub: !first.convert_to_kepub,
        ..first
    };
    for _ in ROUNDS {
        view.update(vcx, |v, cx| {
            v.set_device_options(first, cx);
            v.set_device_options(last, cx);
            v.set_on_connect(OnDeviceConnect::ShowSync, cx);
            v.set_on_connect(OnDeviceConnect::Stay, cx);
        });
        vcx.run_until_parked();
        assert_eq!(*backend.options.lock().unwrap(), last);
        assert_eq!(*backend.on_connect.lock().unwrap(), OnDeviceConnect::Stay);
    }
    view.read_with(vcx, |v, _| {
        assert_eq!(v.state.device_options, last);
        assert_eq!(v.state.on_connect, OnDeviceConnect::Stay);
    });
}

#[gpui::test(iterations = 3)]
fn the_last_of_quick_look_speeds_is_stored(cx: &mut gpui::TestAppContext) {
    let (backend, view, vcx) = opened(cx, Tab::Library3d, ThisMac::default());
    for _ in ROUNDS {
        view.update(vcx, |v, cx| {
            v.set_look_speed(0.003, SlidBy::Press, cx);
            v.set_look_speed(0.004, SlidBy::Press, cx);
        });
        vcx.run_until_parked();
        assert_eq!(backend.library3d.lock().unwrap().look_speed, 0.004);
    }
}

#[gpui::test(iterations = 2)]
fn the_last_of_quick_moves_of_a_library_is_stored(cx: &mut gpui::TestAppContext) {
    let library = |id: &str| LibraryInfo {
        id: LibraryId(id.into()),
        name: id.into(),
        data_folder: Default::default(),
    };
    let this_mac = ThisMac {
        libraries: Mutex::new(vec![library("home"), library("kids"), library("comics")]),
        ..ThisMac::default()
    };
    let (backend, view, vcx) = opened(cx, Tab::Libraries, this_mac);
    let mut order = ["home", "kids", "comics"];
    for _ in ROUNDS {
        view.update(vcx, |v, cx| {
            v.move_library(0, 1, cx);
            v.move_library(1, 2, cx);
        });
        vcx.run_until_parked();
        order.rotate_left(1);
        let stored = backend.libraries.lock().unwrap();
        let stored: Vec<_> = stored.iter().map(|l| l.name.as_str()).collect();
        assert_eq!(stored, order, "the first one goes to the end");
    }
}

#[gpui::test(iterations = 3)]
fn the_last_of_quick_moves_of_a_dictionary_is_stored(cx: &mut gpui::TestAppContext) {
    let dictionary = |name: &str| DictionaryInfo {
        name: name.into(),
        state: DictionaryState::Ready,
        downloadable: false,
        download_size: None,
        disk_size: None,
        kept: 0,
        installed_at: None,
        language: None,
        attribution: None,
    };
    let this_mac = ThisMac {
        dictionaries: Mutex::new(vec![dictionary("a"), dictionary("b"), dictionary("c")]),
        ..ThisMac::default()
    };
    let (backend, view, vcx) = opened(cx, Tab::Reading, this_mac);
    let mut order = ["a", "b", "c"];
    for _ in ROUNDS {
        view.update(vcx, |v, cx| {
            v.move_dictionary(0, 1, cx);
            v.move_dictionary(1, 2, cx);
        });
        vcx.run_until_parked();
        order.rotate_left(1);
        let stored = backend.dictionaries.lock().unwrap();
        let stored: Vec<_> = stored.iter().map(|d| d.name.as_str()).collect();
        assert_eq!(stored, order, "the first one goes to the end");
    }
}
