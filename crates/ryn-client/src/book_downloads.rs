//! The libraries that the queue of the book downloads fills: those of this computer, and those of
//! the other computer that the window shows.

use std::path::Path;
use std::sync::{Arc, Weak};

use ryn_api::calls::*;
use ryn_api::fault::{Fault, is_file_fault};
use ryn_api::health::{AddAction, AddChoice};
use ryn_api::{
    AddReport, ApiError, ApiResult, Backend, BookQueueControl, ErrorKind, ErrorMark, LibraryId,
};
use ryn_book_sources::{LibraryComputer, LibraryFault, LibraryPlace, QueueLibraries};

use crate::client::Client;
use crate::wired::Wired;

impl Client {
    /// Only the app calls it, once after its start. `readwyn-cli` must not start a download.
    pub fn start_book_downloads_of_last_run(self: &Arc<Self>) -> ApiResult<()> {
        let app: Weak<Client> = Arc::downgrade(self);
        self.local().set_queue_libraries(app);
        self.control_book_queue(&BookQueueControl::AppStarted)
    }

    /// `None`: this computer. The window can show the libraries of another place now.
    fn wired_at(&self, at: &LibraryPlace) -> Result<Option<Arc<Wired>>, LibraryFault> {
        let Some(computer) = &at.computer else {
            return Ok(None);
        };
        self.restored().map_err(|_| LibraryFault::OutOfReach)?;
        match self.wired_of(&computer.id) {
            Some(wired) => Ok(Some(wired)),
            None => Err(LibraryFault::OutOfReach),
        }
    }

    fn library_fault(&self, at: &LibraryPlace, error: &ApiError) -> LibraryFault {
        if let Some(fault) = fault_of(error, at.computer.is_some()) {
            return fault;
        }
        let libraries = self
            .wired_at(at)
            .map(|wired| self.lib_at(wired, |b: &dyn Backend| b.libraries()));
        match libraries {
            Err(fault) => fault,
            Ok(Err(error)) => {
                fault_of(&error, at.computer.is_some()).unwrap_or(LibraryFault::OutOfReach)
            }
            Ok(Ok(libraries)) if libraries.iter().all(|library| library.id != at.id) => {
                LibraryFault::Gone
            }
            Ok(Ok(_)) => {
                log::warn!(
                    "a library did not take a downloaded book: {}",
                    error.message
                );
                LibraryFault::Refused
            }
        }
    }
}

/// `None`: only the list of the libraries tells the cause.
fn fault_of(error: &ApiError, other_computer: bool) -> Option<LibraryFault> {
    if error.mark == Some(ErrorMark::AlmostOutOfSpace) {
        return Some(LibraryFault::LibraryDiskFull);
    }
    match error.kind {
        ErrorKind::Network => Some(LibraryFault::OutOfReach),
        ErrorKind::Forbidden => Some(LibraryFault::NotAllowed),
        // The other computer removed this one from its devices.
        ErrorKind::NotConnected if other_computer => Some(LibraryFault::NotAllowed),
        _ if error.message == Fault::DiskFull.message() => Some(if other_computer {
            LibraryFault::LibraryDiskFull
        } else {
            LibraryFault::DiskFull
        }),
        // For example a library on a disk that left. The next try can work.
        _ if is_file_fault(&error.message) => Some(LibraryFault::OutOfReach),
        _ => None,
    }
}

impl QueueLibraries for Client {
    fn place(&self, library: &LibraryId) -> ApiResult<LibraryPlace> {
        self.restored()?;
        let wired = self.remote_wired();
        let computer = match &wired {
            None => None,
            Some(wired) => {
                let (id, name) = self
                    .computer_of(wired)
                    .ok_or_else(|| Fault::NetworkLost.error())?;
                Some(LibraryComputer { id, name })
            }
        };
        // The window can switch to another computer between two reads.
        let libraries = self.lib_at(wired, |b: &dyn Backend| b.libraries())?;
        let info = libraries.into_iter().find(|info| info.id == *library);
        let info = info.ok_or_else(|| {
            // Not UI text: an error for developers: the window has the ID from `libraries`.
            ApiError::not_found("no such library")
        })?;
        Ok(LibraryPlace {
            id: info.id,
            name: info.name,
            computer,
        })
    }

    fn in_reach(&self, at: &LibraryPlace) -> bool {
        let computer = at.computer.as_ref();
        computer.is_none_or(|computer| self.is_connected_to(&computer.id))
    }

    fn add_new_book(&self, at: &LibraryPlace, file: &Path) -> Result<(), LibraryFault> {
        let added = match self.wired_at(at)? {
            Some(wired) => {
                let added = wired.add_new_book(&at.id, file);
                self.note(&wired, &added);
                added
            }
            None => self.lib_at(None, |b| {
                let choice = AddChoice {
                    path: file.to_owned(),
                    action: AddAction::NewBook,
                };
                b.add_reviewed(&at.id, &[choice])
            }),
        };
        let refusal = match added {
            Ok(report) => match refusal(&report) {
                None => return Ok(()),
                Some(refusal) => refusal,
            },
            Err(error) => error,
        };
        Err(self.library_fault(at, &refusal))
    }
}

/// `None`: the library has the book. A duplicate is the same file from an add whose end the queue
/// did not see.
fn refusal(report: &AddReport) -> Option<ApiError> {
    if !report.added.is_empty() || !report.duplicates.is_empty() {
        return None;
    }
    let message = report.failed.first().map(|(_, message)| message.clone());
    Some(ApiError::other(message.unwrap_or_default()))
}

#[cfg(test)]
#[path = "book_downloads_tests.rs"]
mod tests;
