//! The actions of Settings › Other devices › Reader apps: the catalogue, its port, and the
//! reader apps.

use ryn_api::{ApiResult, Backend, NewReaderApp, ReaderApps};

/// The sheet of "Add a reader app…".
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ReaderAppSheet {
    /// The name and "Show Currently reading".
    Add { currently_reading: bool },
    /// The address, the user name, and the password of the app that was added.
    Added(NewReaderApp),
}

/// What the part "Reader apps" shows and edits, without its fields.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct ReaderAppsState {
    pub apps: Option<ReaderApps>,
    pub sheet: Option<ReaderAppSheet>,
    /// The port that the port field shows, so a reload does not overwrite a typed port.
    pub port_shown: Option<u16>,
    /// The names that the field "Other names" shows, so a reload does not overwrite typed
    /// names.
    pub names_shown: Option<Vec<String>>,
}

/// The switch "Share with reader apps (OPDS)" and the note under it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SharingSwitch {
    /// True if the catalogue shares: the setting and Readwyn server are both on.
    pub on: bool,
    /// True if the switch takes a click: Readwyn server is on.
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

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AddReaderApp {
    pub name: String,
    pub currently_reading: bool,
}

pub fn load_reader_apps(backend: &dyn Backend) -> ApiResult<ReaderApps> {
    backend.reader_apps()
}

/// Turns the catalogue on or off.
pub fn set_reader_app_sharing(backend: &dyn Backend, on: bool) -> ApiResult<()> {
    backend.set_reader_app_sharing(on)
}

pub fn set_reader_app_port(backend: &dyn Backend, port: u16) -> ApiResult<()> {
    backend.set_reader_app_port(port)
}

/// Sets the other names of this Mac that the catalogue answers.
pub fn set_reader_app_names(backend: &dyn Backend, names: &[String]) -> ApiResult<()> {
    backend.set_reader_app_names(names)
}

/// The names of the text of the field "Other names": the parts between commas and spaces.
/// The server checks each name.
pub fn typed_names(text: &str) -> Vec<String> {
    text.split(|c: char| c == ',' || c.is_whitespace())
        .filter(|n| !n.is_empty())
        .map(str::to_owned)
        .collect()
}

/// Adds the reader app, with a new user name and password.
pub fn add_reader_app(backend: &dyn Backend, request: &AddReaderApp) -> ApiResult<NewReaderApp> {
    backend.add_reader_app(&request.name, request.currently_reading)
}

/// Sets if the reader app `id` lists the books that the user reads now.
pub fn set_reader_app_currently_reading(
    backend: &dyn Backend,
    id: &str,
    on: bool,
) -> ApiResult<()> {
    backend.set_reader_app_currently_reading(id, on)
}

impl ReaderAppsState {
    /// Shows what the backend gave. Returns the port that the port field must now show,
    /// if the port changed since the field last showed it: a reload leaves a typed port.
    pub fn apply_reader_apps(&mut self, apps: ReaderApps) -> Option<String> {
        let shown = (self.port_shown != Some(apps.port)).then(|| apps.port.to_string());
        self.port_shown = Some(apps.port);
        self.apps = Some(apps);
        shown
    }

    /// The text that the field "Other names" must now show, if the names changed since
    /// the field last showed them: a reload leaves typed names.
    pub fn names_text(&mut self) -> Option<String> {
        let names = &self.apps.as_ref()?.names;
        if self.names_shown.as_ref() == Some(names) {
            return None;
        }
        let text = names.join(", ");
        self.names_shown = Some(names.clone());
        Some(text)
    }

    /// Shows the sheet "Add a reader app".
    pub fn show_add(&mut self, currently_reading: bool) {
        self.sheet = Some(ReaderAppSheet::Add { currently_reading });
    }

    /// The request of the sheet "Add a reader app" for the name `typed`. `None` while
    /// that sheet does not show, or while the name is empty.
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

    /// True if Add of the sheet "Add a reader app" can add the name `typed`.
    pub fn can_add(&self, typed: &str) -> bool {
        self.add_request(typed).is_some()
    }

    /// Shows the sign-in of the reader app that was added.
    pub fn apply_added(&mut self, added: NewReaderApp) {
        self.sheet = Some(ReaderAppSheet::Added(added));
    }

    pub fn close_sheet(&mut self) {
        self.sheet = None;
    }
}

#[cfg(test)]
#[path = "reader_apps_tests.rs"]
mod tests;
