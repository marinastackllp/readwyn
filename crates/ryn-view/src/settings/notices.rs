use std::path::Path;
use std::sync::Arc;

use parking_lot::Mutex;
use ryn_api::{Connection, JobId, LibraryId, Script};

use super::state::{ConfirmCall, Editing};
use crate::failure::{Place, Step, Try};
use crate::state::Notices;
use crate::sync::DeviceIdentity;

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
    Restore(&'a str, DeviceIdentity),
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

impl Setting<'_> {
    /// For a caller that has no connection.
    pub fn of_this_computer(self) -> Try {
        debug_assert_eq!(self.place(&Connection::default()), Place::App);
        Step::of("settings", Place::App, self).into()
    }

    fn place(&self, connection: &Connection) -> Place {
        match self {
            Setting::LibraryOrder
            | Setting::NewLibrary(_)
            | Setting::Name(_)
            | Setting::Compact(_)
            | Setting::StopJob(_)
            | Setting::BeginConnect(_)
            | Setting::FinishConnect(_)
            | Setting::LevelAsked
            | Setting::ServiceKey(_) => Place::computer(connection),
            Setting::Confirmed(call) => match call {
                ConfirmCall::ForgetEreader(_)
                | ConfirmCall::DisconnectService(_)
                | ConfirmCall::RemoveOffline
                | ConfirmCall::DeleteLibrary(_) => Place::computer(connection),
                ConfirmCall::RemoveDevice(_)
                | ConfirmCall::RemoveReaderApp(_)
                | ConfirmCall::RemoveDictionary(_)
                | ConfirmCall::RemoveVoicePack(_)
                | ConfirmCall::RemoveMaterials
                | ConfirmCall::RemoveScriptFont(_)
                | ConfirmCall::ResetDamagedFile(_) => Place::App,
            },
            Setting::OnDeviceConnect
            | Setting::DictionaryOrder
            | Setting::Language
            | Setting::FontUse(_)
            | Setting::FontDownload(_)
            | Setting::FontStop(_)
            | Setting::FolderChooser
            | Setting::FolderAllowed(_)
            | Setting::FolderRemoved(_)
            | Setting::CommandLine
            | Setting::MaterialsStop
            | Setting::SpeakLanguage(_)
            | Setting::Voice(_)
            | Setting::PlaySample(_)
            | Setting::StopSample
            | Setting::VoicesDownload(_)
            | Setting::VoicesStop(_)
            | Setting::DictionaryDownload(_)
            | Setting::DictionaryStop(_)
            | Setting::BackupsFolder
            | Setting::Restore(..)
            | Setting::Server
            | Setting::ServerAddress
            | Setting::ServerPort
            | Setting::TrayIcon
            | Setting::GuestSees(_)
            | Setting::DeviceLevel(_)
            | Setting::PairRequest(_)
            | Setting::AccessRequest(_)
            | Setting::PairingCode
            | Setting::Connection
            | Setting::ConnectionCheck
            | Setting::Pairing
            | Setting::ServerForgotten(_)
            | Setting::ReaderApps
            | Setting::ReaderAppPort
            | Setting::ReaderAppNames
            | Setting::ReaderAppReading(_)
            | Setting::NewReaderApp(_) => Place::App,
        }
    }
}

/// What a caller tries, before it has its place.
pub trait Tried {
    fn at(self, connection: &Connection) -> Try;
}

impl Tried for Setting<'_> {
    fn at(self, connection: &Connection) -> Try {
        Step::of("settings", self.place(connection), self).into()
    }
}

/// It has its place.
impl Tried for Try {
    fn at(self, _: &Connection) -> Try {
        self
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
    pub fn begin(&self, tried: Try) -> OpenTry {
        OpenTry {
            tried: self.0.lock().begin_try(tried),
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
