use ryn_api::{ApiResult, Backend, ListenAddress, NewReaderApp, ReaderApps, ServerStatus};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ReaderAppSheet {
    Add { currently_reading: bool },
    Added(NewReaderApp),
}

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct ReaderAppsState {
    pub apps: Option<ReaderApps>,
    pub sheet: Option<ReaderAppSheet>,
    pub add_error: Option<String>,
    /// The port that the field shows, so that a reload does not overwrite a typed port.
    pub port_shown: Option<u16>,
    pub names_shown: Option<Vec<String>>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SharingSwitch {
    pub on: bool,
    pub enabled: bool,
    pub note: &'static str,
}

pub fn sharing_switch(apps: &ReaderApps) -> SharingSwitch {
    let server_on = apps.server_enabled;
    SharingSwitch {
        on: apps.sharing && server_on,
        enabled: server_on,
        note: if server_on {
            ryn_text::text!("settings-reader-apps-reader-apps-such-as-koreader")
        } else {
            ryn_text::text!("settings-reader-apps-turn-app-server-share-reader")
        },
    }
}

fn why_no_address(apps: &ReaderApps, paused: bool) -> String {
    let switch = sharing_switch(apps);
    if !switch.enabled {
        return switch.note.to_owned();
    }
    if !switch.on {
        return ryn_text::text!("settings-reader-apps-catalogue-off-turn-share-reader").to_owned();
    }
    if let Some(error) = &apps.listen_error {
        return error.clone();
    }
    // Only a pause takes the address of one chosen network away.
    if paused || apps.listen != ListenAddress::AllNetworks {
        ryn_text::text!("settings-reader-apps-no-address-paused").to_owned()
    } else {
        ryn_text::text!("settings-reader-apps-no-address-no-network").to_owned()
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AddReaderApp {
    pub name: String,
    pub currently_reading: bool,
}

pub fn load_reader_apps(backend: &dyn Backend) -> ApiResult<ReaderApps> {
    backend.reader_apps()
}

pub fn set_reader_app_sharing(backend: &dyn Backend, on: bool) -> ApiResult<()> {
    backend.set_reader_app_sharing(on)
}

pub fn set_reader_app_port(backend: &dyn Backend, port: u16) -> ApiResult<()> {
    backend.set_reader_app_port(port)
}

pub fn set_reader_app_names(backend: &dyn Backend, names: &[String]) -> ApiResult<()> {
    backend.set_reader_app_names(names)
}

pub fn typed_names(text: &str) -> Vec<String> {
    text.split(|c: char| c == ',' || c.is_whitespace())
        .filter(|n| !n.is_empty())
        .map(str::to_owned)
        .collect()
}

pub fn add_reader_app(backend: &dyn Backend, request: &AddReaderApp) -> ApiResult<NewReaderApp> {
    backend.add_reader_app(&request.name, request.currently_reading)
}

pub fn set_reader_app_currently_reading(
    backend: &dyn Backend,
    id: &str,
    on: bool,
) -> ApiResult<()> {
    backend.set_reader_app_currently_reading(id, on)
}

impl ReaderAppsState {
    pub fn apply_reader_apps(&mut self, apps: ReaderApps) -> Option<String> {
        let shown = (self.port_shown != Some(apps.port)).then(|| apps.port.to_string());
        self.port_shown = Some(apps.port);
        self.apps = Some(apps);
        shown
    }

    pub fn names_text(&mut self) -> Option<String> {
        let names = &self.apps.as_ref()?.names;
        if self.names_shown.as_ref() == Some(names) {
            return None;
        }
        let text = names.join(", ");
        self.names_shown = Some(names.clone());
        Some(text)
    }

    pub fn show_add(&mut self, currently_reading: bool) {
        self.sheet = Some(ReaderAppSheet::Add { currently_reading });
    }

    pub fn add_request(&self, typed: &str) -> Option<AddReaderApp> {
        let Some(ReaderAppSheet::Add { currently_reading }) = self.sheet else {
            return None;
        };
        let name = typed.trim().to_owned();
        if name.is_empty() {
            return None;
        }
        Some(AddReaderApp {
            name,
            currently_reading,
        })
    }

    pub fn can_add(&self, typed: &str) -> bool {
        self.add_request(typed).is_some()
    }

    pub fn apply_add_error(&mut self, message: String) -> Option<String> {
        if !matches!(self.sheet, Some(ReaderAppSheet::Add { .. })) {
            return Some(message);
        }
        self.add_error = Some(message);
        None
    }

    pub fn apply_added(&mut self, added: NewReaderApp) {
        self.add_error = None;
        self.sheet = Some(ReaderAppSheet::Added(added));
    }

    pub fn address_of(
        &self,
        added: &NewReaderApp,
        server: Option<&ServerStatus>,
    ) -> Result<String, String> {
        let apps = self.apps.as_ref();
        let now = || apps.and_then(|apps| apps.address().map(str::to_owned));
        let paused = server.is_some_and(|s| s.network_paused);
        added
            .address
            .clone()
            .or_else(now)
            .ok_or_else(|| why_no_address(&apps.cloned().unwrap_or_default(), paused))
    }

    pub fn close_sheet(&mut self) {
        self.add_error = None;
        self.sheet = None;
    }
}

#[cfg(test)]
#[path = "reader_apps_tests.rs"]
mod tests;
