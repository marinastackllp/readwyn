use std::path::Path;
use std::sync::Arc;

use parking_lot::Mutex;
use ryn_api::{JobId, LibraryId, Script};

use super::state::{ConfirmCall, Editing};
use crate::failure::{Step, Try};
use crate::state::Notices;

/// What a step of Settings changes. A new try ends only the failure of the same one.
#[derive(Debug)]
pub enum Setting<'a> {
    OnDeviceConnect,
    LibraryOrder,
    DictionaryOrder,
    Language,
    FontUse(Script),
    FontDownload(Script),
    FontStop(Script),
    /// Another new library does not save the refused one.
    NewLibrary(&'a str),
    Name(&'a Editing),
    Confirmed(&'a ConfirmCall),
    FolderChooser,
    FolderAllowed(&'a Path),
    FolderRemoved(&'a Path),
    CommandLine,
    Compact(&'a LibraryId),
    StopJob(JobId),
    MaterialsStop,
    BeginConnect(&'a str),
    FinishConnect(&'a str),
    SpeakLanguage(&'a str),
    Voice(&'a str),
    PlaySample(&'a str),
    StopSample,
    VoicesDownload(&'a str),
    VoicesStop(&'a str),
    DictionaryDownload(&'a str),
    DictionaryStop(&'a str),
    BackupsFolder,
    Restore(&'a str),
    Server,
    ServerAddress,
    ServerPort,
    TrayIcon,
    GuestSees(&'a str),
    DeviceLevel(&'a str),
    PairRequest(&'a str),
    AccessRequest(&'a str),
    PairingCode,
    Connection,
    ConnectionCheck,
    Pairing,
    LevelAsked,
    ServerForgotten(&'a str),
    ReaderApps,
    ReaderAppPort,
    ReaderAppNames,
    ReaderAppReading(&'a str),
    NewReaderApp(&'a str),
    ServiceKey(&'a str),
}

impl From<Setting<'_>> for Try {
    fn from(setting: Setting) -> Self {
        Step::of("settings", setting).into()
    }
}

/// The failures of Settings. Each Settings window gets the same ones: a close of the window ends no
/// failure.
#[derive(Debug, Clone, Default)]
pub struct SettingsNotices(Arc<Mutex<Notices>>);

/// A try whose end the notices still wait for, also after a close of Settings.
#[derive(Debug, Clone)]
pub struct OpenTry {
    tried: Try,
    notices: SettingsNotices,
}

impl OpenTry {
    pub fn saved(&self) {
        self.notices.0.lock().saved(&self.tried);
    }

    pub fn refused(&self, error: &str) {
        self.notices.0.lock().refused(&self.tried, error);
    }

    /// A newer try holds the choice of this one, or another window shows its refusal.
    pub fn replaced(&self) {
        self.notices.0.lock().replaced(&self.tried);
    }
}

impl SettingsNotices {
    pub fn begin(&self, tried: impl Into<Try>) -> OpenTry {
        OpenTry {
            tried: self.0.lock().begin_try(tried.into()),
            notices: self.clone(),
        }
    }

    pub fn dismiss(&self) {
        let mut notices = self.0.lock();
        notices.message = None;
        notices.show_covered();
    }

    pub fn message(&self) -> Option<String> {
        self.0.lock().message.clone()
    }

    /// Another number means that the message came again, also with the same words.
    pub fn given(&self) -> u64 {
        self.0.lock().given
    }
}

#[cfg(test)]
#[path = "notices_tests.rs"]
mod tests;
