//! "Reset…" of a file of the app that does not parse: Settings › Other devices offers it
//! beside the message of `server.json` or of the stored key of the server
//! (`SettingsMacsDamaged.dc.html`, `SettingsMacsKeyDamaged.dc.html`), and an alert says what
//! goes before the reset (`SettingsMacsResetSettings.dc.html`,
//! `SettingsMacsResetKey.dc.html`, `SettingsLibrariesCommandLineReset.dc.html`).

use ryn_api::{DamagedFile, ListenAddress, OfflineBooks, ServerStatus};

use super::*;

fn damaged(file: DamagedFile) -> SettingsState {
    SettingsState {
        server: Some(ServerStatus {
            running: true,
            listen: ListenAddress::ThisMac,
            listen_error: Some("Readwyn can’t read /x/server.json.".into()),
            damaged: Some(file),
            ..ServerStatus::default()
        }),
        ..SettingsState::default()
    }
}

#[test]
fn the_server_group_offers_a_reset_beside_the_message_of_a_damaged_file() {
    let mut state = damaged(DamagedFile::ServerSettings);
    let parts = state.server_parts();
    assert_eq!(
        parts.listen_error.as_deref(),
        Some("Readwyn can’t read /x/server.json.")
    );
    assert_eq!(parts.reset, Some(DamagedFile::ServerSettings));
    assert_eq!(
        damaged(DamagedFile::ServerKey).server_parts().reset,
        Some(DamagedFile::ServerKey)
    );
    // While the switch changes, the message and its button wait.
    state.begin_server_switch(true);
    assert_eq!(state.server_parts().reset, None);
}

/// A message of another failure (a port in use) offers no reset.
#[test]
fn another_failure_offers_no_reset() {
    let state = SettingsState {
        server: Some(ServerStatus {
            running: true,
            listen_error: Some("The port 7313 is in use.".into()),
            ..ServerStatus::default()
        }),
        ..SettingsState::default()
    };
    assert_eq!(state.server_parts().reset, None);
}

#[test]
fn each_alert_of_a_reset_says_what_goes() {
    let text = |file| {
        confirm_text(
            &Confirm::ResetFile { file },
            &Connection::default(),
            &OfflineBooks::default(),
        )
    };
    let (title, message, action) = text(DamagedFile::ServerSettings);
    assert_eq!(title, "Reset the settings of Readwyn server?");
    assert!(message.contains("default settings"), "{message}");
    assert!(message.contains("keeps the old file"), "{message}");
    assert_eq!(action, "Reset");

    let (title, message, _) = text(DamagedFile::ServerKey);
    assert_eq!(title, "Reset the key of this server?");
    assert!(message.contains("pair again"), "{message}");
    assert!(message.contains("keeps the old key"), "{message}");

    let (title, message, _) = text(DamagedFile::FolderAccess);
    assert_eq!(title, "Reset the access to your folders?");
    assert!(message.contains("forgets the folders"), "{message}");
    assert!(message.contains("keeps the old file"), "{message}");
}

#[test]
fn a_confirmed_reset_calls_the_backend_and_loads_its_list_again() {
    let mut state = SettingsState {
        confirm: Some(Confirm::ResetFile {
            file: DamagedFile::ServerKey,
        }),
        ..SettingsState::default()
    };
    assert_eq!(
        state.begin_confirmed(),
        Some(ConfirmRun::Call(ConfirmCall::ResetDamagedFile(
            DamagedFile::ServerKey
        )))
    );
    assert_eq!(
        Confirmed::FileReset(DamagedFile::ServerSettings).reload(),
        Reload::shared(SettingsList::Devices, SharedChange::Server)
    );
    assert_eq!(
        Confirmed::FileReset(DamagedFile::ServerKey).reload(),
        Reload::shared(SettingsList::Devices, SharedChange::Server)
    );
    assert_eq!(
        Confirmed::FileReset(DamagedFile::FolderAccess).reload(),
        Reload::only(SettingsList::Libraries)
    );
}
