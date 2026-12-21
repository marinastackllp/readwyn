use std::sync::Mutex;

use ryn_api::{ApiError, DeveloperKeyState, PartialBackend, ServiceInfo};

use super::*;

fn goodreads(developer_key: DeveloperKeyState, connected: bool) -> ServiceInfo {
    ServiceInfo {
        id: "goodreads".to_owned(),
        name: "Goodreads".to_owned(),
        connected,
        last_synced: None,
        developer_key,
    }
}

/// A backend that refuses one key and keeps the other, and records each call.
#[derive(Default)]
struct Keys {
    calls: Mutex<Vec<String>>,
}

impl PartialBackend for Keys {
    fn set_service_key(&self, service: &str, key: &ServiceKey) -> ApiResult<()> {
        self.calls
            .lock()
            .unwrap()
            .push(format!("set {service} {}", key.key));
        if key.key == "wrong" {
            return Err(ApiError::invalid(
                "Goodreads did not accept this key and secret. Check both, then save again.",
            ));
        }
        Ok(())
    }

    fn remove_service_key(&self, service: &str) -> ApiResult<()> {
        self.calls.lock().unwrap().push(format!("remove {service}"));
        Ok(())
    }

    fn services(&self) -> ApiResult<Vec<ServiceInfo>> {
        Ok(vec![goodreads(DeveloperKeyState::Saved, false)])
    }
}

#[test]
fn the_sheet_knows_a_saved_key_and_a_connected_account() {
    let mut state = ServiceKeyState::default();
    state.open(&goodreads(DeveloperKeyState::Missing, false));
    let sheet = state.sheet.clone().unwrap();
    assert_eq!(sheet.service, "goodreads");
    assert_eq!(sheet.name, "Goodreads");
    assert!(!sheet.saved && !sheet.connected);
    assert_eq!(sheet.title(), "Goodreads developer key");
    assert_eq!(sheet.disconnect_note(), None);

    state.open(&goodreads(DeveloperKeyState::Saved, true));
    let sheet = state.sheet.clone().unwrap();
    assert!(sheet.saved && sheet.connected);
    assert_eq!(
        sheet.disconnect_note(),
        Some(
            "Your Goodreads account is connected with the key in use. Another key \
             disconnects it: connect again after you save."
                .to_owned()
        )
    );
    // The key of `config.json` is no saved key: the sheet offers no Remove key.
    state.open(&goodreads(DeveloperKeyState::Configured, false));
    assert!(!state.sheet.unwrap().saved);
}

#[test]
fn save_needs_the_sheet_a_key_and_a_secret_and_waits_for_its_reply() {
    let mut state = ServiceKeyState::default();
    assert_eq!(state.save_request("k", "s"), None, "no sheet");
    state.open(&goodreads(DeveloperKeyState::Missing, false));
    assert!(!state.can_save(" ", "s"));
    assert!(!state.can_save("k", "\n"));
    assert!(state.can_save(" k ", " s "));
    let request = state.save_request("k", "s").unwrap();
    assert_eq!(request.service, "goodreads");
    assert_eq!(request.key.key, "k");
    assert_eq!(request.key.secret, "s");
    assert!(state.sheet.as_ref().unwrap().busy);
    assert_eq!(state.save_request("k", "s"), None, "a save runs");
    assert!(!state.can_save("k", "s"));
}

#[test]
fn a_refused_key_keeps_the_sheet_with_the_message_and_a_kept_key_closes_it() {
    let backend = Keys::default();
    let mut state = ServiceKeyState::default();
    state.open(&goodreads(DeveloperKeyState::Missing, false));

    let request = state.save_request("wrong", "s").unwrap();
    let reply = save_service_key(&backend, &request).unwrap();
    assert_eq!(state.apply_key_saved(reply), None);
    let sheet = state.sheet.clone().unwrap();
    assert!(!sheet.busy);
    assert_eq!(
        sheet.error.as_deref(),
        Some("Goodreads did not accept this key and secret. Check both, then save again.")
    );

    let request = state.save_request("right", "s").unwrap();
    let reply = save_service_key(&backend, &request).unwrap();
    let services = state.apply_key_saved(reply).unwrap();
    assert_eq!(services[0].developer_key, DeveloperKeyState::Saved);
    assert_eq!(state.sheet, None);
    assert_eq!(
        *backend.calls.lock().unwrap(),
        ["set goodreads wrong", "set goodreads right"]
    );
}

#[test]
fn remove_key_needs_a_saved_key_and_closes_the_sheet() {
    let backend = Keys::default();
    let mut state = ServiceKeyState::default();
    state.open(&goodreads(DeveloperKeyState::Configured, false));
    assert_eq!(state.remove_request(), None, "no saved key");

    state.open(&goodreads(DeveloperKeyState::Saved, false));
    let service = state.remove_request().unwrap();
    assert_eq!(service, "goodreads");
    assert_eq!(state.remove_request(), None, "a removal runs");
    let reply = remove_service_key(&backend, &service).unwrap();
    assert!(state.apply_key_saved(reply).is_some());
    assert_eq!(state.sheet, None);
    assert_eq!(*backend.calls.lock().unwrap(), ["remove goodreads"]);
}

#[test]
fn the_sheet_names_where_the_key_goes() {
    let sheet = ServiceKeySheet {
        service: "goodreads".to_owned(),
        name: "Goodreads".to_owned(),
        saved: false,
        connected: false,
        error: None,
        busy: false,
    };
    let here = Connection::this_mac("This Mac");
    let expected = if ryn_text::SYSTEM == "mac" {
        "Readwyn checks the key with Goodreads, and keeps it in the Keychain of this Mac."
    } else {
        "Readwyn checks the key with Goodreads, and keeps it in the secret store of this computer."
    };
    assert_eq!(sheet.kept_line(&here), expected);
    let there = Connection {
        target: ryn_api::Target::AnotherMac {
            address: "192.168.1.20:7313".into(),
        },
        state: ryn_api::LinkState::Connected,
        name: "Sid’s iMac".into(),
        level: Some(ryn_api::Level::Admin),
        ..Connection::this_mac("This Mac")
    };
    assert_eq!(
        sheet.kept_line(&there),
        "Readwyn checks the key with Goodreads, and keeps it on Sid’s iMac."
    );
}
