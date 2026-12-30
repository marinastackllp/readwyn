use ryn_api::{
    CommandLine, CommandLineState, DamagedFile, JobKind, PartialBackend, Scheme, Script,
};

use super::*;
use crate::settings::state::{CONNECTION_LOAD, SettingsState};

struct Stored(Appearance);

impl PartialBackend for Stored {
    fn appearance(&self) -> ApiResult<Appearance> {
        Ok(self.0)
    }
}

#[test]
fn the_stored_appearance_comes_from_the_backend() {
    let dark = Appearance {
        scheme: Scheme::Dark,
        accent: Accent::Mint,
        ..Appearance::default()
    };
    assert_eq!(AppearanceStore::default().read(&Stored(dark)), dark);
}

#[derive(Default)]
struct Removals(Mutex<Vec<String>>);

impl Removals {
    fn note(&self, call: &str, item: &str) -> ApiResult<()> {
        self.0.lock().push(format!("{call} {item}"));
        Ok(())
    }
}

impl PartialBackend for Removals {
    fn remove_mac(&self, id: &str) -> ApiResult<()> {
        self.note("remove device", id)
    }

    fn remove_reader_app(&self, id: &str) -> ApiResult<()> {
        self.note("remove reader app", id)
    }

    fn forget_device(&self, key: &str) -> ApiResult<()> {
        self.note("forget e-reader", key)
    }

    fn remove_dictionary(&self, name: &str) -> ApiResult<()> {
        self.note("remove dictionary", name)
    }

    fn remove_voice_pack(&self, pack: &str) -> ApiResult<()> {
        self.note("remove voices", pack)
    }

    fn disconnect_service(&self, service: &str) -> ApiResult<()> {
        self.note("disconnect service", service)
    }

    fn remove_offline_books(&self) -> ApiResult<()> {
        self.note("remove", "offline books")
    }

    fn remove_library_3d_materials(&self) -> ApiResult<()> {
        self.note("remove", "materials")
    }

    fn remove_script_font(&self, script: Script) -> ApiResult<()> {
        self.note("remove font", &format!("{script:?}"))
    }

    fn delete_library(&self, library: &LibraryId) -> ApiResult<()> {
        self.note("delete library", &library.0)
    }

    fn reset_damaged_file(&self, file: DamagedFile) -> ApiResult<()> {
        self.note("reset", &format!("{file:?}"))
    }
}

#[test]
fn each_confirmed_alert_removes_only_its_own_item() {
    let id = || "7".to_owned();
    for (call, done, confirmed_as) in [
        (
            ConfirmCall::RemoveDevice(id()),
            "remove device 7",
            Confirmed::DeviceRemoved,
        ),
        (
            ConfirmCall::RemoveReaderApp(id()),
            "remove reader app 7",
            Confirmed::ReaderAppRemoved,
        ),
        (
            ConfirmCall::ForgetEreader(id()),
            "forget e-reader 7",
            Confirmed::EreaderForgotten,
        ),
        (
            ConfirmCall::RemoveDictionary(id()),
            "remove dictionary 7",
            Confirmed::DictionaryRemoved,
        ),
        (
            ConfirmCall::RemoveVoicePack(id()),
            "remove voices 7",
            Confirmed::VoicesRemoved,
        ),
        (
            ConfirmCall::DisconnectService(id()),
            "disconnect service 7",
            Confirmed::ServiceDisconnected,
        ),
        (
            ConfirmCall::RemoveOffline,
            "remove offline books",
            Confirmed::OfflineRemoved,
        ),
        (
            ConfirmCall::RemoveMaterials,
            "remove materials",
            Confirmed::MaterialsRemoved,
        ),
        (
            ConfirmCall::RemoveScriptFont(Script::Tamil),
            "remove font Tamil",
            Confirmed::ScriptFontRemoved,
        ),
        (
            ConfirmCall::DeleteLibrary(LibraryId(id())),
            "delete library 7",
            Confirmed::LibraryDeleted,
        ),
        (
            ConfirmCall::ResetDamagedFile(DamagedFile::FolderAccess),
            "reset FolderAccess",
            Confirmed::FileReset(DamagedFile::FolderAccess),
        ),
    ] {
        let backend = Removals::default();
        assert_eq!(confirmed(&backend, &call), Ok(confirmed_as), "{call:?}");
        assert_eq!(*backend.0.lock(), [done], "{call:?}");
    }
}

fn home() -> LibraryId {
    LibraryId("home".into())
}

struct TwoLibraries;

impl PartialBackend for TwoLibraries {
    fn version(&self, _: Option<&LibraryId>) -> ApiResult<u64> {
        Ok(7)
    }

    fn libraries(&self) -> ApiResult<Vec<LibraryInfo>> {
        let library = |name: &str| LibraryInfo {
            id: LibraryId(name.into()),
            name: name.into(),
            data_folder: PathBuf::from("/libraries").join(name),
        };
        Ok(vec![library("home"), library("shelf")])
    }

    fn library_stats(&self, library: &LibraryId) -> ApiResult<LibraryStats> {
        if *library != home() {
            return Err(ApiError::other("The disk “Shelf” is not connected."));
        }
        Ok(LibraryStats {
            books: 412,
            ..LibraryStats::default()
        })
    }

    fn unread_libraries(&self) -> ApiResult<Vec<String>> {
        Ok(vec!["Old library".into()])
    }

    fn jobs(&self) -> ApiResult<Vec<Job>> {
        Ok(vec![Job::running(JobId(1), JobKind::Compact, &home(), 10)])
    }

    fn sandboxed(&self) -> bool {
        true
    }

    fn command_line_folders(&self) -> ApiResult<Vec<PathBuf>> {
        Ok(vec!["/books/Exports".into()])
    }

    fn command_line(&self) -> ApiResult<Option<CommandLine>> {
        Ok(Some(CommandLine {
            program: "/app/ryn".into(),
            link: "/usr/local/bin/ryn".into(),
            state: CommandLineState::Installed,
            can_install: false,
        }))
    }
}

#[test]
fn the_tab_libraries_shows_what_reads_and_why_a_library_does_not() {
    let mut state = SettingsState::default();
    state.apply_libraries(load_libraries(&TwoLibraries).unwrap());

    let names: Vec<&str> = state.libraries.iter().map(|l| l.name.as_str()).collect();
    assert_eq!(names, ["home", "shelf"]);
    let shelf = LibraryId("shelf".into());
    assert_eq!(state.stats.get(&home()).map(|s| s.books), Some(412));
    assert_eq!(state.stats.get(&shelf), None);
    assert_eq!(
        state.stats_unread.get(&shelf).map(String::as_str),
        Some("The disk “Shelf” is not connected.")
    );
    assert_eq!(state.stats_unread.get(&home()), None);
    assert_eq!(state.unread_libraries, ["Old library"]);
    assert_eq!(state.jobs.len(), 1);
    assert!(state.command_line.shown().is_some());
    let folders = state.command_line.shown_folders().expect("the folders");
    assert_eq!(folders.rows[0].name, "Exports");

    let version = load_libraries_version(&TwoLibraries);
    assert!(!state.libraries_changed(version), "nothing changed");
    assert!(state.libraries_changed(Some(8)));
}

struct OtherMac {
    shown: bool,
}

impl PartialBackend for OtherMac {
    fn connection(&self) -> ApiResult<Connection> {
        if !self.shown {
            return Err(ApiError::other("The settings do not read."));
        }
        Ok(Connection {
            target: ryn_api::Target::AnotherMac {
                address: "192.168.1.20:7313".into(),
            },
            ..Connection::this_mac("Sid’s iMac")
        })
    }

    fn server_status(&self) -> ApiResult<ServerStatus> {
        Ok(ServerStatus {
            enabled: true,
            ..ServerStatus::default()
        })
    }

    fn this_mac_libraries(&self) -> ApiResult<Vec<LibraryInfo>> {
        PartialBackend::libraries(&TwoLibraries)
    }

    fn offline_storage(&self) -> ApiResult<OfflineBooks> {
        Ok(OfflineBooks {
            books: 12,
            bytes: 40_000_000,
        })
    }

    fn pending_changes(&self) -> ApiResult<PendingChanges> {
        Ok(PendingChanges {
            books: 5,
            ..PendingChanges::default()
        })
    }
}

#[test]
fn the_tab_other_devices_shows_what_this_computer_keeps_of_another_device() {
    let mut state = SettingsState::default();
    let applied = state.apply_devices(load_devices(&OtherMac { shown: true }));
    assert_eq!(
        applied.connection.map(|c| c.name).as_deref(),
        Some("Sid’s iMac")
    );
    assert!(state.server.as_ref().is_some_and(|server| server.enabled));
    assert_eq!(state.this_mac_libraries, Some(2));
    assert_eq!(state.offline.books, 12);
    assert_eq!(state.pending.books, 5);
    assert_eq!(state.error(), None);

    let applied = state.apply_devices(load_devices(&OtherMac { shown: false }));
    assert_eq!(applied.connection, None);
    let not_loaded = "The settings did not load. The settings do not read.";
    assert_eq!(state.error(), Some(not_loaded));
    assert!(state.load_errors.contains_key(CONNECTION_LOAD));
    assert_eq!(state.this_mac_libraries, None);
    assert_eq!(state.offline, OfflineBooks::default());
    assert_eq!(state.pending, PendingChanges::default());
}
