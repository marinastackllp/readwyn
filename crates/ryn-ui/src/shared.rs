//! What the windows of the app share: the backend, the library that the library window
//! shows, and the changes that one window makes and the other windows show at once.
//!
//! The library window and the Settings window each hold their own view state and load
//! it from the backend. When one window changes something that the other shows, it
//! publishes a [`Change`] on the [`Hub`]. Each window subscribes to the hub and loads
//! again what the change touches. The backend stays the one source of the data.

use std::sync::Arc;

use gpui::{App, AppContext, Entity, EventEmitter, Global};
use ryn_api::{Appearance, Backend, Connection, DeviceInfo, LibraryId, ReaderSettings};
use ryn_view::reader::source::UndoHighlight;
use ryn_view::reader::unsaved::{NoteStore, UnsavedNotes};

#[derive(Debug, Clone, PartialEq)]
pub enum Change {
    Appearance(Appearance),
    /// A library was created, renamed, compacted, or imported.
    Libraries,
    /// The app shows the libraries of another server, or the state of the connection
    /// changed. The library window and the Settings window each load the connection on
    /// their own. A window that changes it (Connect, Pair, Disconnect…, a check that finds
    /// the other Mac away) publishes the new connection, and the other window shows it at
    /// once.
    Connection(Connection),
    Reader(ReaderSettings),
    /// The known e-readers: a rename or a forget. The library window loads again what the
    /// Sync screen and the device card show of the devices.
    Ereaders,
    /// The e-reader options, or the action when an e-reader connects. The library window
    /// loads only the options again: with the library on another computer, the full load
    /// of [`Change::Ereaders`] sends two copies of the device.
    EreaderOptions,
    /// The check for devices of the library window found another list of connected
    /// devices. "Connected" of Settings › E-readers follows it.
    Devices(Vec<DeviceInfo>),
    /// The settings of Readwyn server, its paired devices, or its requests.
    Server,
    /// The Undo of a deleted highlight ended after its reader closed: the library window shows
    /// the end. `error` says why it failed, if it did.
    HighlightUndone {
        undo: Box<UndoHighlight>,
        error: Option<String>,
    },
    CurrentLibrary(Option<LibraryId>),
    /// "Import from calibre…" in Settings › Libraries: the library window starts the
    /// import.
    ImportCalibre,
    /// "Open" on a row of Settings › Libraries: the library window shows this library and
    /// comes to the front (`SettingsLibraries.dc.html`).
    OpenLibrary(LibraryId),
    /// A reading service connected or disconnected, or its developer key changed, in the
    /// library window or in the Settings window. The library window loads the services of
    /// the Sync screen again, and Settings › Libraries loads its list again. So the two
    /// windows share the state of the services.
    Services,
    /// The settings of the 3D library: the look speed, the card of the controls, and the
    /// tier of each library.
    Library3d(ryn_api::Library3dSettings),
    /// The store of a typed note failed after its reader closed. The library window shows why;
    /// [`unsaved_notes`] keeps the text.
    NoteNotStored(String),
}

/// The hub of the changes. It also keeps the library that the library window shows, so
/// Settings › Libraries can mark it "open now".
#[derive(Default)]
pub struct Hub {
    pub current_library: Option<LibraryId>,
}

impl EventEmitter<Change> for Hub {}

struct HubHandle(Entity<Hub>);

impl Global for HubHandle {}

pub fn hub(cx: &mut App) -> Entity<Hub> {
    if let Some(handle) = cx.try_global::<HubHandle>() {
        return handle.0.clone();
    }
    let hub = cx.new(|_| Hub::default());
    cx.set_global(HubHandle(hub.clone()));
    hub
}

/// Tells every window about `change`. The window that made it gets it too; a window
/// ignores a change that it already shows.
pub fn publish(change: Change, cx: &mut App) {
    let hub = hub(cx);
    hub.update(cx, |hub, cx| {
        if let Change::CurrentLibrary(library) = &change {
            hub.current_library = library.clone();
        }
        cx.emit(change);
    });
}

struct TypedNotes(UnsavedNotes);

impl Global for TypedNotes {}

/// The typed notes that no library stored yet: one list for all the readers of the app, so
/// that a text outlives the reader that it was typed in.
pub fn unsaved_notes(cx: &mut App) -> UnsavedNotes {
    if let Some(notes) = cx.try_global::<TypedNotes>() {
        return notes.0.clone();
    }
    let notes = UnsavedNotes::default();
    cx.set_global(TypedNotes(notes.clone()));
    notes
}

/// The reader of `note` closed: if the store of the note failed, the library window says why.
pub(crate) fn publish_note_failure(note: &NoteStore, cx: &mut App) {
    if let Some(why) = note.failure() {
        publish(Change::NoteNotStored(why), cx);
    }
}

/// The backend of the app, for the windows that the app menu opens.
struct AppBackend(Arc<dyn Backend>);

impl Global for AppBackend {}

pub fn set_backend(backend: Arc<dyn Backend>, cx: &mut App) {
    if !cx.has_global::<AppBackend>() {
        cx.set_global(AppBackend(backend));
    }
}

pub fn backend(cx: &App) -> Option<Arc<dyn Backend>> {
    cx.try_global::<AppBackend>().map(|b| b.0.clone())
}

/// The seconds that the time zone of this computer adds to UTC now. On Linux and Windows,
/// the zone is the zone of the stats (`ryn_api::local_offset`).
pub fn local_offset() -> i64 {
    #[cfg(target_os = "macos")]
    {
        use core_foundation::date::CFDate;
        use core_foundation::timezone::CFTimeZone;
        CFTimeZone::system().seconds_from_gmt(CFDate::now()) as i64
    }
    #[cfg(not(target_os = "macos"))]
    {
        ryn_api::local_offset(ryn_api::Timestamp::now().millis().div_euclid(1000))
    }
}
