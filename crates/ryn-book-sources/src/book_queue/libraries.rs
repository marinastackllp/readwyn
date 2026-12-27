use std::path::Path;

use ryn_api::{ApiResult, LibraryId};
use ryn_parse::clean::clean_value;
use ryn_parse::cut::{CUT_MARK, cut_text};
use serde::{Deserialize, Serialize};

/// Where a library is. The window can show the libraries of another computer later.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct LibraryPlace {
    pub id: LibraryId,
    pub name: String,
    /// `None`: this computer.
    pub computer: Option<LibraryComputer>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct LibraryComputer {
    /// The ID of its Readwyn server.
    pub id: String,
    pub name: String,
}

/// Names of libraries and of computers, and the IDs of both.
pub(crate) const MAX_NAME_BYTES: usize = 2_000;

impl LibraryPlace {
    /// A library and a computer can have any name, and the file of the queue takes only clean ones.
    pub(crate) fn with_clean_names(mut self) -> LibraryPlace {
        let clean = |name: &str, id: &str| {
            let name = cut_text(name, MAX_NAME_BYTES - CUT_MARK.len_utf8());
            clean_value(&name).unwrap_or_else(|| id.to_owned())
        };
        self.name = clean(&self.name, &self.id.0);
        if let Some(computer) = &mut self.computer {
            computer.name = clean(&computer.name, &computer.id);
        }
        self
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LibraryFault {
    /// Nothing tells if the library got the book.
    OutOfReach,
    /// The disk of this computer is full.
    DiskFull,
    /// The computer of the library is almost out of space.
    LibraryDiskFull,
    NotAllowed,
    Gone,
    Refused,
}

/// The libraries of this computer and of the computer that the window shows. Each call but
/// [`QueueLibraries::in_reach`] can wait for the network.
pub trait QueueLibraries: Send + Sync {
    fn place(&self, library: &LibraryId) -> ApiResult<LibraryPlace>;

    /// Reads only what is in memory: the window asks for the queue again and again. `false`: the
    /// connection to the computer of the library is gone, or the window shows another computer.
    fn in_reach(&self, at: &LibraryPlace) -> bool;

    /// The library holds a file only once, so the queue can call it again after an add whose end it
    /// does not know: a library that has the file already is no fault.
    fn add_new_book(&self, at: &LibraryPlace, file: &Path) -> Result<(), LibraryFault>;
}
