//! The steps of a write to a Kobo where a test stops the write: the guarded write of the
//! device database ([`crate::write`]), the restore of its backup, and the send of a book
//! that the Kobo has added ([`crate::send`]).
//!
//! Outside the tests, [`reached`] does nothing. A test plans a fault at a step
//! ([`plan`]): the step either fails with an error, as a disk error does, or the process
//! stops there, as a power loss does (a panic that the test catches). The test then
//! checks that the device files hold the old state or the new state
//! (`docs/devices/kobo.md`, "A sync that stops"). A test can also change the device files
//! at a step ([`plan_change`]), as another program does.

/// A step of a write to a Kobo.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Step {
    /// The backup of the database is in `kobo-backups/`; nothing is written yet.
    BackedUp,
    /// The statements of the write ran in the transaction; the commit comes next.
    Written,
    /// The transaction is committed; the checkpoint of the WAL comes next.
    Committed,
    /// The WAL is in the database file; the check through a new connection comes next.
    CheckedOut,
    /// The check through a new connection. A failure here is a failed check after the
    /// commit: the backup goes back.
    CheckAfterCommit,
    /// The restore wrote the backup to its temporary file; the device database takes the
    /// changes of its WAL files next.
    RestoreCopied,
    /// The WAL files of the device database are gone; the rename of the backup comes next.
    RestoreFolded,
    /// The restore renamed the backup into place.
    RestoreRenamed,
    /// The send wrote the new book file to its temporary name.
    SendFileWritten,
    /// The send wrote the details of the book to its row, without a size.
    SendRowWritten,
    /// The send renamed the new book file into place; the size of the row comes next.
    SendRenamed,
}

#[cfg(not(test))]
#[inline(always)]
pub(crate) fn reached(_step: Step) -> Result<(), crate::KoboError> {
    Ok(())
}

#[cfg(test)]
pub(crate) use planned::{Fault, plan, plan_change, reached};

#[cfg(test)]
#[path = "stops_planned_tests.rs"]
mod planned;
