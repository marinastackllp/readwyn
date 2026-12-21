//! The app's side of Readwyn server.
//!
//! [`Client`] is the backend of the UI: the libraries of the server that the app shows
//! (the server of this Mac, or of another Mac that this Mac paired with), and the
//! settings, the dictionaries, the voices, and the devices of this Mac. `docs/engine/server.md`
//! gives the rules.
//!
//! # Faults of the computer
//!
//! These rules of the client keep the promises of `docs/storage.md`, "Faults of the
//! computer".
//!
//! - An offline file of the client goes through `Offline::write_json`.
//! - `Backend::pending_changes` reads the queue file (`Offline::read_pending`). No queue file
//!   is no change. A queue file that does not read (a disk error, no permission), or that is
//!   gone with the app folder, gives the message of the fault: the user never reads "nothing
//!   waits" for changes that the disk holds. A flush of the queue reads it the same way.
//! - If a fault of this computer stops a flush of the queue (a queue file that does not read
//!   or change), the message of the connection is the message of the fault (`flush_message`
//!   in `crates/ryn-client/src/client.rs`): Settings shows it under the address, and the
//!   changes still wait. A flush that works removes the message.
//! - A download into the file cache of another Mac, and an upload of a file of this Mac, give
//!   the message of a fault of the computer (`ryn_api::fault::io_error`), never the words of
//!   the system.
//! - A copy of an e-reader that left while this Mac read it fails with `fault-device-gone`:
//!   the server never syncs a copy without the files of the e-reader.
//! - The copy of an e-reader for the server of another Mac is a folder `<pid>-<uuid>` in
//!   `Device copies/` of the cache root (`DeviceCopy::make`). A new copy removes the copies
//!   of each process that no longer runs, and keeps the copy of a process that runs: a second
//!   copy of the app can sync through the other Mac at the same time. A copy that ends
//!   removes its own folder. A removal first renames the folder to
//!   `.removing-<pid>-<name>-<hex>`, with the ID of the process that removes it, then removes
//!   its files on a thread of its own (`ryn_server::removal::remove_later`). If a stop
//!   interrupts that thread, the renamed folder stays: a new copy removes each `.removing-`
//!   folder whose process no longer runs, and keeps the folder of a removal that runs.
//! - The copy makes the cache root again if it is gone (a cache), but never a folder above
//!   it. After that, it makes only the folders under the root of the copy. If the root goes
//!   away while this Mac copies (the cache folder went away), the copy fails with
//!   `fault-folder-gone`. Before the upload, the copy checks that it is whole: its root and
//!   each file that it copied are there. A copy without its database would make the server
//!   answer for an e-reader without its files.
//! - An error of a path of this Mac in a copy or a write-back (the copy in the cache, a
//!   backup, a staged file of the write-back) gives the fault of the Mac with the probe of its
//!   folder (`ryn_device::mac_fault`), never a fault of the e-reader. A read error of a staged
//!   file during the write to the e-reader is a fault of the Mac too.
//! - The server of another Mac keeps one copy of an e-reader and one preview for each Mac. A
//!   sync of a second copy of the app on this Mac replaces the copy and the preview of the
//!   first copy. If the server then answers `fault-device-gone` while the e-reader is still on
//!   this Mac (`ryn_device::files::device_fault`), a call of the e-reader gives
//!   `client-device-copy-gone`, and the apply of the sync gives `core-sync-out-of-date`. The
//!   apply of a preview that the server no longer keeps (`server-sync-not-previewed`) gives
//!   `core-sync-out-of-date` too. The user never reads "disconnected" for an e-reader that is
//!   still there.
//! - Before a write-back changes the Kobo database, or a file of a Kindle that is not a book
//!   file and whose hash the copy recorded (for example a sidecar, `My Clippings.txt`,
//!   `system/collections.json`, `system/vocabulary/vocab.db`, `metadata.calibre`, or a file of
//!   `.readwyn/`), it compares the file on the e-reader with that hash. In these cases the
//!   write-back writes nothing to the e-reader and gives `client-device-changed` (for example,
//!   after a write-back of a second copy of the app):
//!   - The file changed since this Mac copied it.
//!   - The write-back writes a file of a Kindle, and the file went away.
//!   - Another entry than a regular file (for example a folder) is at the path of the Kobo
//!     database or of a file of a Kindle.
//!
//!   The user opens the sync again, and the new sync reads the e-reader as it is now. A change
//!   whose path goes through a symbolic link on the e-reader (a Kobo or a Kindle) is never
//!   written. If a folder of the path is a link, the write-back writes nothing and gives
//!   `client-device-link`, also if the link was there when this Mac copied the e-reader. If
//!   the file itself is a link, the write-back leaves out that file, and the e-reader keeps
//!   the link. The database of a Kobo and its `-wal` file (if a change names the database or
//!   one of its journal files), and each sidecar of a Kindle or other file that the check of a
//!   Kindle reads, are the exception: a link there gives `client-device-link` before the first
//!   write. A link that comes while the write-back runs is left out in the same way. If the
//!   write-back removes a file of a Kindle that went away already, that is no conflict. If a
//!   file of a Kindle with a recorded hash does not read for another reason, the write-back
//!   stops with the fault of the e-reader before it writes. The backups of a Kindle start only
//!   after every file passed its check, so a refused write-back leaves no backup.
//! - A write-back of a copy of an e-reader writes each file through
//!   `ryn_device::files::write_through`, with a name of `temp_file_of`. The start of the app
//!   removes what a stopped write-back left (`sweep_device`).
//! - The backups of a write-back in `kobo-backups/` go through `fs_temp::replace` before the
//!   first write to the e-reader.
//! - The staging folder, the backups, and the folders of a file on the e-reader come from
//!   `fs_temp::make_folders`: a write-back never makes the app folder or the mount again.
//! - If the app folder is gone, the step fails with `fault-folder-gone`
//!   (`DeviceCopy::check_app_folder`). It fails before the server changes its library and
//!   before any write to the e-reader.
//! - If another process of this Mac holds the libraries (a second copy of the app, or the
//!   background server) and it stops while the app talks to it through the socket, a call
//!   loses its connection. A call of an e-reader (a preview, an apply, a send, a removal) and a
//!   call of the server of this Mac (its settings, the reader apps) then take the libraries
//!   back (`Client::recover_host`) and run once more (`Client::on_host`), as the other calls of
//!   the libraries do. A call runs once more only if it did not reach the process that stopped
//!   (`runs_again` in `crates/ryn-client/src/client.rs`). A call that went out and got no
//!   answer may have run there: it fails with `fault-network-lost`, and a second run would
//!   save its change twice. On this Mac such a call also goes to no offline queue and opens no
//!   offline copy of a book (`goes_to_queue`): the offline files serve only another Mac. The
//!   preview of a sync was in the process that stopped: an apply after it gives
//!   `core-sync-out-of-date`, and the user opens the sync again. A send through the socket
//!   names the mount of the e-reader to the server of this Mac.

#![cfg_attr(not(test), warn(clippy::unwrap_used))]

pub mod client;
pub mod conn;
pub mod device;
pub mod files;
pub mod offline;
pub mod start;
pub mod wired;

pub use client::{Agent, Client, Host, HostFinder, NoAgent};
pub use conn::{Endpoint, Identity, Link, Pool};
pub use start::{host_of_this_mac, running_server, stop_command_host};
pub use wired::Wired;
