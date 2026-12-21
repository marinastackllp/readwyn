use super::*;

fn reload(list: SettingsList, publish: Option<SharedChange>) -> Reload {
    Reload { list, publish }
}

#[test]
fn a_saved_name_loads_its_list_again_and_tells_the_other_windows() {
    assert_eq!(
        NameSaved::Library.reload(),
        reload(SettingsList::Libraries, Some(SharedChange::Libraries))
    );
    assert_eq!(
        NameSaved::Ereader.reload(),
        reload(SettingsList::Ereaders, Some(SharedChange::Ereaders))
    );
}

#[test]
fn a_confirmed_call_loads_the_list_that_it_changed() {
    assert_eq!(
        Confirmed::DeviceRemoved.reload(),
        reload(SettingsList::Devices, Some(SharedChange::Server))
    );
    assert_eq!(
        Confirmed::ReaderAppRemoved.reload(),
        reload(SettingsList::ReaderApps, None)
    );
    assert_eq!(
        Confirmed::EreaderForgotten.reload(),
        reload(SettingsList::Ereaders, Some(SharedChange::Ereaders))
    );
    assert_eq!(
        Confirmed::DictionaryRemoved.reload(),
        reload(SettingsList::Dictionaries, None)
    );
    assert_eq!(
        Confirmed::ServiceDisconnected.reload(),
        reload(SettingsList::Services, Some(SharedChange::Services))
    );
    assert_eq!(
        Confirmed::OfflineRemoved.reload(),
        reload(SettingsList::Devices, Some(SharedChange::Libraries))
    );
}
