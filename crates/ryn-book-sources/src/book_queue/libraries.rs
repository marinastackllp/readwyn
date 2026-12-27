use std::path::Path;

use ryn_api::{ApiResult, LibraryId};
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

/// The libraries of this computer and of the computer that the window shows. Each call can wait
/// for the network.
pub trait QueueLibraries: Send + Sync {
    fn place(&self, library: &LibraryId) -> ApiResult<LibraryPlace>;

    /// The library holds a file only once, so the queue can call it again after an add whose end it
    /// does not know: a library that has the file already is no fault.
    fn add_new_book(&self, at: &LibraryPlace, file: &Path) -> Result<(), LibraryFault>;
}
