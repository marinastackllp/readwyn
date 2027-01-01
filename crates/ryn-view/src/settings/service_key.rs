use ryn_api::{ApiResult, Backend, Connection, DeveloperKeyState, ServiceInfo, ServiceKey};

use super::notices::OpenTry;
use crate::failure::not_done;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ServiceKeySheet {
    pub number: u64,
    pub service: String,
    pub name: String,
    pub saved: bool,
    pub connected: bool,
    pub error: Option<String>,
    pub busy: bool,
}

impl ServiceKeySheet {
    pub fn title(&self) -> String {
        ryn_text::text!("settings-service-key-title", service = self.name.as_str())
    }

    pub fn intro(&self) -> String {
        ryn_text::text!("settings-service-key-intro", service = self.name.as_str())
    }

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

    pub fn disconnect_note(&self) -> Option<String> {
        self.connected.then(|| {
            ryn_text::text!(
                "settings-service-key-disconnects",
                service = self.name.as_str()
            )
        })
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct ServiceKeyState {
    pub sheet: Option<ServiceKeySheet>,
    opened: u64,
    refusals_shown: u64,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SaveServiceKey {
    pub sheet: u64,
    pub service: String,
    pub key: ServiceKey,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RemoveServiceKey {
    pub sheet: u64,
    pub service: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct KeyReply {
    pub sheet: u64,
    pub saved: KeySaved,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum KeySaved {
    Kept,
    Refused(String),
}

impl KeySaved {
    pub fn refusal(self) -> Option<String> {
        match self {
            KeySaved::Kept => None,
            KeySaved::Refused(message) => Some(message),
        }
    }
}

pub fn save_service_key(backend: &dyn Backend, request: &SaveServiceKey) -> KeyReply {
    KeyReply {
        sheet: request.sheet,
        saved: key_saved(
            backend
                .set_service_key(&request.service, &request.key)
                .map_err(not_done(|reason| {
                    ryn_text::text!("settings-service-key-not-saved", reason = reason)
                })),
        ),
    }
}

pub fn remove_service_key(backend: &dyn Backend, request: &RemoveServiceKey) -> KeyReply {
    KeyReply {
        sheet: request.sheet,
        saved: key_saved(
            backend
                .remove_service_key(&request.service)
                .map_err(not_done(|reason| {
                    ryn_text::text!("settings-service-key-not-removed", reason = reason)
                })),
        ),
    }
}

fn key_saved(changed: ApiResult<()>) -> KeySaved {
    match changed {
        Ok(()) => KeySaved::Kept,
        Err(error) => KeySaved::Refused(error.message),
    }
}

impl ServiceKeyState {
    /// Another number means that the sheet shows a new refusal.
    pub fn refusals_shown(&self) -> u64 {
        self.refusals_shown
    }

    pub fn open(&mut self, service: &ServiceInfo) {
        self.opened += 1;
        self.sheet = Some(ServiceKeySheet {
            number: self.opened,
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

    pub fn can_save(&self, key: &str, secret: &str) -> bool {
        self.sheet.as_ref().is_some_and(|sheet| !sheet.busy)
            && !key.trim().is_empty()
            && !secret.trim().is_empty()
    }

    pub fn save_request(&mut self, key: &str, secret: &str) -> Option<SaveServiceKey> {
        if !self.can_save(key, secret) {
            return None;
        }
        let sheet = self.sheet.as_mut()?;
        sheet.busy = true;
        Some(SaveServiceKey {
            sheet: sheet.number,
            service: sheet.service.clone(),
            key: ServiceKey {
                key: key.to_owned(),
                secret: secret.to_owned(),
            },
        })
    }

    pub fn remove_request(&mut self) -> Option<RemoveServiceKey> {
        let sheet = self.sheet.as_mut().filter(|s| s.saved && !s.busy)?;
        sheet.busy = true;
        Some(RemoveServiceKey {
            sheet: sheet.number,
            service: sheet.service.clone(),
        })
    }

    /// The sheet shows its own refusal. Without that sheet, the message of Settings shows it.
    pub fn apply_key_saved(&mut self, reply: KeyReply, tried: &OpenTry) -> bool {
        let sheet = self.sheet.as_mut().filter(|s| s.number == reply.sheet);
        match reply.saved {
            KeySaved::Kept => {
                if sheet.is_some() {
                    self.sheet = None;
                }
                tried.saved();
                true
            }
            KeySaved::Refused(message) => {
                match sheet {
                    Some(sheet) => {
                        sheet.busy = false;
                        sheet.error = Some(message);
                        self.refusals_shown += 1;
                    }
                    None => tried.refused(&message),
                }
                false
            }
        }
    }
}

#[cfg(test)]
#[path = "service_key_tests.rs"]
mod tests;
