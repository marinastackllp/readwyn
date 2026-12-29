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
    state.begin_server_switch(true);
    assert_eq!(state.server_parts().reset, None);

    let another_fault = SettingsState {
        server: Some(ServerStatus {
            running: true,
            listen_error: Some("The port 7313 is in use.".into()),
            ..ServerStatus::default()
        }),
        ..SettingsState::default()
    };
    assert_eq!(another_fault.server_parts().reset, None);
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

    let (title, message, _) = text(DamagedFile::PairedDevices);
    assert_eq!(title, "Reset the list of the paired devices?");
    assert!(message.contains("pair each one again"), "{message}");
    assert!(message.contains("keeps the old file"), "{message}");

    let (title, message, _) = text(DamagedFile::ReaderApps);
    assert_eq!(title, "Reset the list of the reader apps?");
    assert!(message.contains("add each one again"), "{message}");
    assert!(message.contains("keeps the old file"), "{message}");

    let (title, message, _) = text(DamagedFile::FolderAccess);
    assert_eq!(title, "Reset the access to your folders?");
    assert!(message.contains("forgets the folders"), "{message}");
    assert!(message.contains("keeps the old file"), "{message}");
}
