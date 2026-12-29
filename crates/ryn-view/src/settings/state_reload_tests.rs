use ryn_api::DamagedFile;

use super::*;

#[test]
fn a_change_loads_its_list_again_and_tells_the_windows_that_show_it() {
    let libraries = Some(SharedChange::Libraries);
    let ereaders = Some(SharedChange::Ereaders);
    let server = Some(SharedChange::Server);
    let services = Some(SharedChange::Services);
    for (change, reload, list, publish) in [
        (
            "the name of a library",
            NameSaved::Library.reload(),
            SettingsList::Libraries,
            libraries,
        ),
        (
            "the name of an e-reader",
            NameSaved::Ereader.reload(),
            SettingsList::Ereaders,
            ereaders,
        ),
        (
            "the order of the libraries",
            library_order_set(),
            SettingsList::Libraries,
            libraries,
        ),
    ] {
        assert_eq!(reload, Reload { list, publish }, "{change}");
    }
    let reset = Confirmed::FileReset;
    for (change, list, publish) in [
        (Confirmed::DeviceRemoved, SettingsList::Devices, server),
        (Confirmed::ReaderAppRemoved, SettingsList::ReaderApps, None),
        (
            Confirmed::EreaderForgotten,
            SettingsList::Ereaders,
            ereaders,
        ),
        (
            Confirmed::DictionaryRemoved,
            SettingsList::Dictionaries,
            None,
        ),
        (Confirmed::VoicesRemoved, SettingsList::Speak, None),
        (
            Confirmed::ServiceDisconnected,
            SettingsList::Services,
            services,
        ),
        (Confirmed::OfflineRemoved, SettingsList::Devices, libraries),
        (Confirmed::MaterialsRemoved, SettingsList::Materials, None),
        (Confirmed::ScriptFontRemoved, SettingsList::Languages, None),
        (
            Confirmed::LibraryDeleted,
            SettingsList::Libraries,
            libraries,
        ),
        (
            reset(DamagedFile::ServerSettings),
            SettingsList::Devices,
            server,
        ),
        (reset(DamagedFile::ServerKey), SettingsList::Devices, server),
        (
            reset(DamagedFile::PairedDevices),
            SettingsList::Devices,
            server,
        ),
        (
            reset(DamagedFile::ReaderApps),
            SettingsList::ReaderApps,
            None,
        ),
        (
            reset(DamagedFile::FolderAccess),
            SettingsList::Libraries,
            None,
        ),
    ] {
        assert_eq!(change.reload(), Reload { list, publish }, "{change:?}");
    }
}
