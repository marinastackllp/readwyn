//! The sheet "<service> developer key" of Settings › Reading services: the developer key
//! and its secret that the user enters for a reading service (`SettingsServiceKey.dc.html`,
//! `SettingsServiceKeyRefused.dc.html`, `docs/library/sync-services.md`).

use ryn_api::{ApiResult, Backend, Connection, DeveloperKeyState, ServiceInfo, ServiceKey};

/// The sheet of one service, without its two fields.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ServiceKeySheet {
    /// The id of the service, for example `goodreads`.
    pub service: String,
    /// The name of the service, for example "Goodreads".
    pub name: String,
    /// The user saved a key: the sheet offers Remove key.
    pub saved: bool,
    /// An account is connected: another key disconnects it.
    pub connected: bool,
    /// The message of the last save that failed, for example a key that the service refused.
    pub error: Option<String>,
    /// A save or a removal waits for its reply.
    pub busy: bool,
}

impl ServiceKeySheet {
    pub fn title(&self) -> String {
        ryn_text::text!("settings-service-key-title", service = self.name.as_str())
    }

    pub fn intro(&self) -> String {
        ryn_text::text!("settings-service-key-intro", service = self.name.as_str())
    }

    /// The line under the fields: where the key goes. The computer that holds the libraries
    /// keeps the key, also when it is another Mac.
    pub fn kept_line(&self, connection: &Connection) -> String {
        if connection.shows_another_mac() {
            ryn_text::text!(
                "settings-service-key-kept-there",
                service = self.name.as_str(),
                name = connection.name.as_str()
            )
        } else {
            ryn_text::text!("settings-service-key-kept", service = self.name.as_str())
        }
    }

    /// The note of a connected account: another key disconnects it.
    pub fn disconnect_note(&self) -> Option<String> {
        self.connected.then(|| {
            ryn_text::text!(
                "settings-service-key-disconnects",
                service = self.name.as_str()
            )
        })
    }
}

/// What the sheet shows, if it is open.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct ServiceKeyState {
    pub sheet: Option<ServiceKeySheet>,
}

/// The request of Save.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SaveServiceKey {
    pub service: String,
    pub key: ServiceKey,
}

/// The reply of a save or a removal.
#[derive(Debug, Clone, PartialEq)]
pub enum KeySaved {
    /// The backend kept the change: the services as they are now.
    Kept(Vec<ServiceInfo>),
    /// The backend refused the key, for example a key that the service did not accept. The
    /// sheet shows the message and stays open.
    Refused(String),
}

/// Checks and keeps the key of the request, then reads the services again. A refusal of the
/// key is a reply, not an error: the sheet shows it.
pub fn save_service_key(backend: &dyn Backend, request: &SaveServiceKey) -> ApiResult<KeySaved> {
    match backend.set_service_key(&request.service, &request.key) {
        Ok(()) => Ok(KeySaved::Kept(backend.services()?)),
        Err(error) => Ok(KeySaved::Refused(error.message)),
    }
}

/// Removes the key that the user saved, then reads the services again.
pub fn remove_service_key(backend: &dyn Backend, service: &str) -> ApiResult<KeySaved> {
    match backend.remove_service_key(service) {
        Ok(()) => Ok(KeySaved::Kept(backend.services()?)),
        Err(error) => Ok(KeySaved::Refused(error.message)),
    }
}

impl ServiceKeyState {
    /// Opens the sheet of `service`. The fields start empty: no call gives a saved key back.
    pub fn open(&mut self, service: &ServiceInfo) {
        self.sheet = Some(ServiceKeySheet {
            service: service.id.clone(),
            name: service.name.clone(),
            saved: service.developer_key == DeveloperKeyState::Saved,
            connected: service.connected,
            error: None,
            busy: false,
        });
    }

    pub fn close(&mut self) {
        self.sheet = None;
    }

    /// True if Save takes the two fields: the sheet is open, no reply waits, and neither
    /// field is blank.
    pub fn can_save(&self, key: &str, secret: &str) -> bool {
        self.sheet.as_ref().is_some_and(|sheet| !sheet.busy)
            && !key.trim().is_empty()
            && !secret.trim().is_empty()
    }

    /// The request of Save. The sheet then waits for the reply. The backend trims the
    /// fields.
    pub fn save_request(&mut self, key: &str, secret: &str) -> Option<SaveServiceKey> {
        if !self.can_save(key, secret) {
            return None;
        }
        let sheet = self.sheet.as_mut()?;
        sheet.busy = true;
        Some(SaveServiceKey {
            service: sheet.service.clone(),
            key: ServiceKey {
                key: key.to_owned(),
                secret: secret.to_owned(),
            },
        })
    }

    /// The service of Remove key: only a key that the user saved goes. The sheet then waits
    /// for the reply.
    pub fn remove_request(&mut self) -> Option<String> {
        let sheet = self.sheet.as_mut().filter(|s| s.saved && !s.busy)?;
        sheet.busy = true;
        Some(sheet.service.clone())
    }

    /// Applies the reply of a save or a removal. A kept change closes the sheet and gives
    /// the services to show; a refusal shows its message in the sheet.
    pub fn apply_key_saved(&mut self, reply: KeySaved) -> Option<Vec<ServiceInfo>> {
        match reply {
            KeySaved::Kept(services) => {
                self.sheet = None;
                Some(services)
            }
            KeySaved::Refused(message) => {
                if let Some(sheet) = self.sheet.as_mut() {
                    sheet.busy = false;
                    sheet.error = Some(message);
                }
                None
            }
        }
    }
}

#[cfg(test)]
#[path = "service_key_tests.rs"]
mod tests;
