use std::path::{Path, PathBuf};
use std::sync::Mutex;

use ryn_api::{
    Accent, ApiError, DamagedFile, DeveloperKeyState, DictionaryInfo, DictionaryState, Job,
    Library3dSettings, LibraryInfo, NewReaderApp, PageTheme, PartialBackend, RestoreReport, Script,
    ScriptFontUse, ServiceInfo, ServiceKey, SpeakSettings,
};

use super::*;
use crate::LibraryWindow;

#[derive(Default)]
pub(super) struct ThisMac {
    stored: Mutex<Vec<String>>,
    pub(super) refusal: Mutex<Option<ApiError>>,
    pub(super) refusal_of_voices: Mutex<Option<ApiError>>,
}

impl ThisMac {
    fn keep(&self, choice: impl Into<String>) -> ApiResult<()> {
        if let Some(refusal) = self.refusal.lock().unwrap().clone() {
            return Err(refusal);
        }
        self.stored.lock().unwrap().push(choice.into());
        Ok(())
    }

    fn connect(&self, choice: &str) -> ApiResult<Connection> {
        self.keep(choice)?;
        PartialBackend::connection(self)
    }

    fn stored(&self) -> Vec<String> {
        self.stored.lock().unwrap().clone()
    }
}

fn library(id: &str) -> LibraryInfo {
    LibraryInfo {
        id: LibraryId(id.into()),
        name: id.into(),
        data_folder: Default::default(),
    }
}

fn dictionary(name: &str) -> DictionaryInfo {
    DictionaryInfo {
        name: name.into(),
        state: DictionaryState::Ready,
        downloadable: false,
        download_size: None,
        disk_size: None,
        kept: 0,
        installed_at: None,
        language: None,
        attribution: None,
    }
}

impl PartialBackend for ThisMac {
    fn known_devices(&self) -> ApiResult<Vec<ryn_api::devices::KnownDevice>> {
        Ok(Vec::new())
    }

    fn libraries(&self) -> ApiResult<Vec<LibraryInfo>> {
        Ok(vec![library("home"), library("kids")])
    }

    fn speak_settings(&self, _: &[String]) -> ApiResult<SpeakSettings> {
        let refusal = self.refusal_of_voices.lock().unwrap().clone();
        refusal.map_or_else(|| Ok(SpeakSettings::default()), Err)
    }

    fn dictionaries(&self) -> ApiResult<Vec<DictionaryInfo>> {
        Ok(vec![dictionary("a"), dictionary("b")])
    }

    fn set_appearance(&self, appearance: Appearance) -> ApiResult<()> {
        self.keep(format!("accent {:?}", appearance.accent))
    }

    fn set_reader_settings(&self, settings: ReaderSettings) -> ApiResult<()> {
        self.keep(format!("page {:?}", settings.page_theme))
    }

    fn set_library_3d_settings(&self, settings: &Library3dSettings) -> ApiResult<()> {
        self.keep(format!("look speed {}", settings.look_speed))
    }

    fn set_device_options(&self, options: DeviceOptions) -> ApiResult<()> {
        self.keep(format!("merge {}", options.merge))
    }

    fn set_on_device_connect(&self, action: OnDeviceConnect) -> ApiResult<()> {
        self.keep(format!("on connect {action:?}"))
    }

    fn set_library_order(&self, order: &[LibraryId]) -> ApiResult<()> {
        let ids: Vec<&str> = order.iter().map(|id| id.0.as_str()).collect();
        self.keep(format!("libraries {}", ids.join(" ")))
    }

    fn set_dictionary_order(&self, order: &[String]) -> ApiResult<()> {
        self.keep(format!("dictionaries {}", order.join(" ")))
    }

    fn create_library(&self, name: &str) -> ApiResult<LibraryInfo> {
        self.keep(format!("new library {name}"))?;
        Ok(library(name))
    }

    fn rename_library(&self, id: &LibraryId, name: &str) -> ApiResult<LibraryInfo> {
        self.keep(format!("library {} is {name}", id.0))?;
        Ok(library(name))
    }

    fn delete_library(&self, id: &LibraryId) -> ApiResult<()> {
        self.keep(format!("no library {}", id.0))
    }

    fn rename_device(&self, key: &str, name: Option<&str>) -> ApiResult<()> {
        self.keep(format!("e-reader {key} is {name:?}"))
    }

    fn forget_device(&self, key: &str) -> ApiResult<()> {
        self.keep(format!("no e-reader {key}"))
    }

    fn remove_mac(&self, id: &str) -> ApiResult<()> {
        self.keep(format!("no computer {id}"))
    }

    fn remove_reader_app(&self, id: &str) -> ApiResult<()> {
        self.keep(format!("no reader app {id}"))
    }

    fn set_reader_app_names(&self, names: &[String]) -> ApiResult<()> {
        self.keep(format!("reader app names {}", names.join(" ")))
    }

    fn remove_dictionary(&self, name: &str) -> ApiResult<()> {
        self.keep(format!("no dictionary {name}"))
    }

    fn remove_offline_books(&self) -> ApiResult<()> {
        self.keep("no offline books")
    }

    fn remove_library_3d_materials(&self) -> ApiResult<()> {
        self.keep("no 3D materials")
    }

    fn reset_damaged_file(&self, file: DamagedFile) -> ApiResult<()> {
        self.keep(format!("new file {file:?}"))
    }

    fn set_language(&self, language: Option<&str>) -> ApiResult<()> {
        self.keep(format!("language {language:?}"))
    }

    fn download_script_font(&self, _: Script) -> ApiResult<()> {
        Err(ApiError::other("The disk is full."))
    }

    fn set_script_font_use(&self, script: Script, used: ScriptFontUse) -> ApiResult<()> {
        self.keep(format!("font {script:?} {used:?}"))
    }

    fn remove_script_font(&self, script: Script) -> ApiResult<()> {
        self.keep(format!("no font {script:?}"))
    }

    fn allow_command_line_folder(&self, folder: &Path) -> ApiResult<Vec<PathBuf>> {
        self.keep(format!("folder {}", folder.display()))?;
        Ok(Vec::new())
    }

    fn finish_connect(&self, service: &str) -> ApiResult<()> {
        self.keep(format!("service {service}"))
    }

    fn disconnect_service(&self, service: &str) -> ApiResult<()> {
        self.keep(format!("no service {service}"))
    }

    fn set_service_key(&self, service: &str, key: &ServiceKey) -> ApiResult<()> {
        self.keep(format!("key of {service}: {}", key.key))
    }

    fn remove_service_key(&self, service: &str) -> ApiResult<()> {
        self.keep(format!("no key of {service}"))
    }

    fn add_speak_language(&self, language: &str) -> ApiResult<()> {
        self.keep(format!("voices of {language}"))
    }

    fn set_language_voice(&self, language: &str, voice: Option<&str>) -> ApiResult<()> {
        self.keep(format!("voice of {language}: {voice:?}"))
    }

    fn remove_voice_pack(&self, pack: &str) -> ApiResult<()> {
        self.keep(format!("no pack {pack}"))
    }

    fn download_voice_pack(&self, _: &str) -> ApiResult<()> {
        self.keep("download")
    }

    fn set_menu_bar_icon(&self, on: bool) -> ApiResult<()> {
        self.keep(format!("menu bar icon {on}"))
    }

    fn set_server_enabled(&self, on: bool) -> ApiResult<()> {
        self.keep(format!("server {on}"))
    }

    fn set_mac_level(&self, id: &str, level: Level) -> ApiResult<()> {
        self.keep(format!("level of {id}: {level:?}"))
    }

    fn connect_to(&self, address: &str) -> ApiResult<Connection> {
        self.connect(&format!("connect to {address}"))
    }

    fn use_this_mac(&self) -> ApiResult<Connection> {
        self.connect("this computer")
    }

    fn forget_server(&self, id: &str) -> ApiResult<Connection> {
        self.connect(&format!("no server {id}"))
    }

    fn ask_to_pair(&self) -> ApiResult<Connection> {
        self.connect("ask to pair")
    }

    fn ask_for_level(&self, level: Level) -> ApiResult<Connection> {
        self.connect(&format!("ask for {level:?}"))
    }

    fn start_compact(&self, _: &LibraryId) -> ApiResult<Job> {
        self.keep("compact")?;
        Err(ApiError::other("no job in this test"))
    }

    fn download_dictionary(&self, name: &str) -> ApiResult<()> {
        self.keep(format!("download {name}"))
    }

    fn add_reader_app(&self, _: &str, _: bool) -> ApiResult<NewReaderApp> {
        self.keep("new reader app")?;
        Err(ApiError::other("no reader app in this test"))
    }

    fn restore_device_backup(&self, _: &Path, _: &str) -> ApiResult<RestoreReport> {
        self.keep("backup")?;
        Err(ApiError::other("no backup in this test"))
    }
}

pub(super) type Choice = fn(&mut SettingsWindow, &mut Window, &mut Context<SettingsWindow>);

pub(super) fn opened(
    cx: &mut gpui::TestAppContext,
) -> (
    Arc<ThisMac>,
    WindowHandle<SettingsWindow>,
    WindowHandle<LibraryWindow>,
) {
    let backend = Arc::new(ThisMac::default());
    let shared: Arc<dyn Backend> = backend.clone();
    cx.update(|cx| {
        crate::install(cx);
        theme::apply(Appearance::default(), cx);
        shared::set_backend(shared.clone(), cx);
    });
    let of_settings = shared.clone();
    let settings =
        cx.add_window(move |window, cx| SettingsWindow::new(of_settings, Tab::Reading, window, cx));
    let main = cx.add_window(move |window, cx| LibraryWindow::new(shared, window, cx));
    cx.run_until_parked();
    settings
        .update(cx, |view, _, cx| {
            view.state.libraries = vec![library("home"), library("kids")];
            view.state.dictionaries = vec![dictionary("a"), dictionary("b")];
            view.state.reader_read = true;
            view.state.device_options_read = true;
            view.state.library3d_read = true;
            cx.notify();
        })
        .unwrap();
    (backend, settings, main)
}

fn stored_at_the_end(choices: &[(Choice, &str)], quit: bool) -> Vec<String> {
    let mut cx = gpui::TestAppContext::single();
    let (backend, settings, main) = opened(&mut cx);
    assert_eq!(backend.stored(), [""; 0], "no choice is made yet");
    settings
        .update(&mut cx, |view, window, cx| {
            for (choice, _) in choices {
                choice(view, window, cx);
            }
        })
        .unwrap();
    assert_eq!(backend.stored(), [""; 0], "a store must not have run yet");
    if quit {
        cx.quit();
    } else {
        main.update(&mut cx, |_, window, _| window.remove_window())
            .unwrap();
    }
    let mut stored = backend.stored();
    stored.sort_unstable();
    stored
}

#[track_caller]
fn each_is_stored_at_the_end(choices: &[(Choice, &str)]) {
    let mut expected: Vec<_> = choices.iter().map(|(_, stored)| *stored).collect();
    expected.sort_unstable();
    for quit in [true, false] {
        assert_eq!(stored_at_the_end(choices, quit), expected, "quit: {quit}");
    }
}

fn confirm(view: &mut SettingsWindow, question: Confirm, cx: &mut Context<SettingsWindow>) {
    view.ask(question, cx);
    view.confirmed(cx);
}

fn name(view: &mut SettingsWindow, editing: Editing, name: &str, cx: &mut Context<SettingsWindow>) {
    view.state.editing = Some(editing);
    view.save_name(name.into(), cx);
}

fn service_with_a_key() -> ServiceInfo {
    ServiceInfo {
        id: "goodreads".into(),
        name: "Goodreads".into(),
        connected: false,
        unreadable: false,
        last_synced: None,
        developer_key: DeveloperKeyState::Saved,
    }
}

pub(super) const SETTINGS: &[(Choice, &str)] = &[
    (
        |v, _, cx| {
            let now = theme::appearance(cx);
            let accent = Accent::Mint;
            v.set_appearance(Appearance { accent, ..now }, cx);
        },
        "accent Mint",
    ),
    (
        |v, _, cx| {
            let next = ReaderSettings {
                page_theme: Some(PageTheme::Sepia),
                ..v.state.reader
            };
            v.set_reader(next, cx);
        },
        "page Some(Sepia)",
    ),
    (
        |v, _, cx| v.set_look_speed(0.004, SlidBy::Press, cx),
        "look speed 0.004",
    ),
    (
        |v, _, cx| {
            let next = DeviceOptions {
                merge: true,
                ..DeviceOptions::default()
            };
            v.set_device_options(next, cx);
        },
        "merge true",
    ),
    (
        |v, _, cx| v.set_on_connect(OnDeviceConnect::ShowSync, cx),
        "on connect ShowSync",
    ),
    (|v, _, cx| v.move_library(0, 1, cx), "libraries kids home"),
    (|v, _, cx| v.move_dictionary(0, 1, cx), "dictionaries b a"),
    (
        |v, _, cx| v.choose_language(Some("en".into()), cx),
        "language Some(\"en\")",
    ),
    (
        |v, _, cx| v.set_script_font_use(Script::Tamil, ScriptFontUse::System, cx),
        "font Tamil System",
    ),
    (
        |v, _, cx| v.remove_script_font(Script::Tamil, cx),
        "no font Tamil",
    ),
    (
        |v, _, cx| {
            v.change_command_line_folders(
                Setting::FolderAllowed(Path::new("books")),
                |backend| backend.allow_command_line_folder(Path::new("books")),
                cx,
            )
        },
        "folder books",
    ),
    (
        |v, _, cx| v.add_speak_language("de".into(), cx),
        "voices of de",
    ),
];

#[test]
fn the_end_of_the_app_stores_a_setting_whose_store_did_not_run() {
    each_is_stored_at_the_end(SETTINGS);
}

pub(super) const NAMES: &[(Choice, &str)] = &[
    (
        |v, _, cx| name(v, Editing::NewLibrary, "Comics", cx),
        "new library Comics",
    ),
    (
        |v, _, cx| name(v, Editing::Library(LibraryId("home".into())), "Novels", cx),
        "library home is Novels",
    ),
    (
        |v, _, cx| name(v, Editing::Ereader("kobo".into()), "Libra", cx),
        "e-reader kobo is Some(\"Libra\")",
    ),
];

#[test]
fn the_end_of_the_app_stores_a_name_whose_store_did_not_run() {
    each_is_stored_at_the_end(NAMES);
}

pub(super) const REMOVALS: &[(Choice, &str)] = &[
    (
        |v, _, cx| {
            let (id, name) = ("mac".into(), "Mac".into());
            confirm(v, Confirm::RemoveDevice { id, name }, cx)
        },
        "no computer mac",
    ),
    (
        |v, _, cx| {
            let (id, name) = ("app".into(), "App".into());
            confirm(v, Confirm::RemoveReaderApp { id, name }, cx)
        },
        "no reader app app",
    ),
    (
        |v, _, cx| {
            let (key, name) = ("kobo".into(), "Kobo".into());
            confirm(v, Confirm::ForgetEreader { key, name }, cx)
        },
        "no e-reader kobo",
    ),
    (
        |v, _, cx| {
            let (name, size) = ("a".into(), None);
            confirm(v, Confirm::RemoveDictionary { name, size }, cx)
        },
        "no dictionary a",
    ),
    (
        |v, _, cx| {
            let (pack, name, size) = ("pack".into(), "Pack".into(), 1);
            confirm(v, Confirm::RemoveVoices { pack, name, size }, cx)
        },
        "no pack pack",
    ),
    (
        |v, _, cx| {
            let (id, name) = ("goodreads".into(), "Goodreads".into());
            confirm(v, Confirm::DisconnectService { id, name }, cx)
        },
        "no service goodreads",
    ),
    (
        |v, _, cx| confirm(v, Confirm::RemoveOffline, cx),
        "no offline books",
    ),
    (
        |v, _, cx| confirm(v, Confirm::RemoveMaterials { size: 1 }, cx),
        "no 3D materials",
    ),
    (
        |v, _, cx| {
            let (id, name) = (LibraryId("kids".into()), "kids".into());
            let stats = None;
            confirm(v, Confirm::DeleteLibrary { id, name, stats }, cx)
        },
        "no library kids",
    ),
    (
        |v, _, cx| {
            let file = DamagedFile::ReaderApps;
            confirm(v, Confirm::ResetFile { file }, cx)
        },
        "new file ReaderApps",
    ),
];

#[test]
fn the_end_of_the_app_does_a_confirmed_removal_that_did_not_run() {
    each_is_stored_at_the_end(REMOVALS);
}

pub(super) const SERVICES: &[(Choice, &str)] = &[
    (
        |v, _, cx| v.finish_connect("goodreads".into(), cx),
        "service goodreads",
    ),
    (
        |v, window, cx| {
            v.open_service_key(&service_with_a_key(), window, cx);
            v.type_service_key("typed", "secret", cx);
            v.save_service_key(cx);
        },
        "key of goodreads: typed",
    ),
    (
        |v, window, cx| {
            v.open_service_key(&service_with_a_key(), window, cx);
            v.remove_service_key(cx);
        },
        "no key of goodreads",
    ),
];

#[test]
fn the_end_of_the_app_stores_a_change_of_a_service_that_did_not_run() {
    each_is_stored_at_the_end(SERVICES);
}

pub(super) const SERVER: &[(Choice, &str)] = &[
    (
        |v, _, cx| {
            v.server_call(
                Setting::TrayIcon,
                |backend| backend.set_menu_bar_icon(true),
                cx,
            )
        },
        "menu bar icon true",
    ),
    (|v, _, cx| v.switch_server(true, cx), "server true"),
    (
        |v, _, cx| {
            v.answer_call(
                Setting::DeviceLevel("mac"),
                |backend| backend.set_mac_level("mac", Level::Reading),
                cx,
            )
        },
        "level of mac: Reading",
    ),
    (
        |v, _, cx| {
            v.reader_app_call(
                Setting::ReaderAppNames,
                |backend| backend.set_reader_app_names(&["reader.example".into()]),
                cx,
            )
        },
        "reader app names reader.example",
    ),
    (
        |v, _, cx| v.ask_for_level(Level::Admin, cx),
        "ask for Admin",
    ),
];

#[test]
fn the_end_of_the_app_stores_a_change_of_the_server_that_did_not_run() {
    each_is_stored_at_the_end(SERVER);
}

pub(super) const CONNECTIONS: &[(Choice, &str)] = &[
    (
        |v, _, cx| {
            v.address_input
                .update(cx, |input, cx| input.set_text("study.local", cx));
            v.connect_to_address(cx);
        },
        "connect to study.local",
    ),
    (|v, _, cx| v.use_this_mac(cx), "this computer"),
    (
        |v, _, cx| v.forget_server("study".into(), cx),
        "no server study",
    ),
    (|v, _, cx| v.ask_to_pair(cx), "ask to pair"),
];

#[test]
fn the_end_of_the_app_does_a_change_of_the_connection_that_did_not_run() {
    each_is_stored_at_the_end(CONNECTIONS);
}

#[test]
fn the_end_of_the_app_stores_a_choice_of_a_voice_that_did_not_run() {
    fn in_picker(
        view: &mut SettingsWindow,
        cx: &mut Context<SettingsWindow>,
        choose: impl FnOnce(&mut VoicePickerSheet, &mut Context<VoicePickerSheet>),
    ) {
        let (backend, theme) = (view.backend.clone(), theme::active(cx));
        let sheet = cx.new(|cx| VoicePickerSheet::new(backend, theme, "de", cx));
        sheet.update(cx, choose);
    }
    each_is_stored_at_the_end(&[
        (
            |v, _, cx| in_picker(v, cx, |sheet, cx| sheet.choose("anna".into(), cx)),
            "voice of de: Some(\"anna\")",
        ),
        (
            |v, _, cx| {
                in_picker(v, cx, |sheet, cx| {
                    sheet.ask_removal("pack", cx);
                    sheet.remove_asked_pack(cx);
                })
            },
            "no pack pack",
        ),
    ]);
}
