use ryn_api::{ApiResult, Backend, Connection, DeveloperKeyState, ServiceInfo, ServiceKey};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ServiceKeySheet {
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
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SaveServiceKey {
    pub service: String,
    pub key: ServiceKey,
}

#[derive(Debug, Clone, PartialEq)]
pub enum KeySaved {
    Kept(Vec<ServiceInfo>),
    Refused(String),
}

pub fn save_service_key(backend: &dyn Backend, request: &SaveServiceKey) -> ApiResult<KeySaved> {
    match backend.set_service_key(&request.service, &request.key) {
        Ok(()) => Ok(KeySaved::Kept(backend.services()?)),
        Err(error) => Ok(KeySaved::Refused(error.message)),
    }
}

pub fn remove_service_key(backend: &dyn Backend, service: &str) -> ApiResult<KeySaved> {
    match backend.remove_service_key(service) {
        Ok(()) => Ok(KeySaved::Kept(backend.services()?)),
        Err(error) => Ok(KeySaved::Refused(error.message)),
    }
}

impl ServiceKeyState {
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
            service: sheet.service.clone(),
            key: ServiceKey {
                key: key.to_owned(),
                secret: secret.to_owned(),
            },
        })
    }

    pub fn remove_request(&mut self) -> Option<String> {
        let sheet = self.sheet.as_mut().filter(|s| s.saved && !s.busy)?;
        sheet.busy = true;
        Some(sheet.service.clone())
    }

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
