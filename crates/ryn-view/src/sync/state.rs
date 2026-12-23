//! The state of the Sync screen and of the review sheet.

use std::collections::{BTreeSet, HashMap};
use std::path::{Path, PathBuf};

use ryn_api::{
    ApiError, BookId, BookRow, DeviceContents, DeviceInfo, DeviceOptions, ErrorKind,
    KindleContentType, KnownDevice, LibraryId, OnDeviceConnect, RegisteredDevice, ServiceInfo,
    ServiceSyncReport, SyncAction, SyncChoices, SyncCounts, SyncDirection, SyncItem, SyncPreview,
    SyncRecord, SyncReport, SyncRow, Timestamp,
};

use crate::asks::Asks;
use crate::state::{Screen, ViewState};
use crate::sync::{
    AppliedSync, ServiceRow, applied_message, device_card_line, device_card_spoken,
    device_menu_sync_line, maker_of, service_row,
};

/// An option of the device that the Sync screen turns on or off.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DeviceOption {
    Kepub,
    /// "Send books as personal documents" of a Kindle: `PDOC` when on, `EBOK` when off.
    KindlePersonalDocuments,
    KeepFinished,
    Merge,
}

/// What `actions::load_sync` needs. `seq` numbers the load: the reply of an earlier load
/// is stale.
#[derive(Debug, Clone, PartialEq)]
pub struct SyncLoadRequest {
    pub library: Option<LibraryId>,
    /// The mount point of the first device, if the app has access to it.
    pub mount: Option<PathBuf>,
    pub key: Option<String>,
    pub seq: u64,
}

/// What `actions::load_device_contents` needs. `seq` numbers the load: the reply of an
/// earlier load is stale, because the contents name the books of its library.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DeviceContentsRequest {
    pub library: LibraryId,
    pub seq: u64,
}

/// What `actions::load_sync` gives. A value that the backend could not give is empty.
#[derive(Debug, Clone)]
pub struct SyncLoaded {
    pub counts: Option<(PathBuf, SyncCounts)>,
    pub options: Option<DeviceOptions>,
    pub recent: Vec<SyncRecord>,
    pub known: Vec<KnownDevice>,
}

/// The loads of the library window after another window changed the e-readers
/// ([`ViewState::ereaders_changed_request`]): the load of the Sync screen, and the load of
/// the contents of the device, if a device can answer.
#[derive(Debug, Clone, PartialEq)]
pub struct EreadersChanged {
    pub load: SyncLoadRequest,
    pub contents: Option<DeviceContentsRequest>,
}

/// What `server::actions::load_ereaders_changed` gives. Each part is `None` if the backend
/// could not read it (`contents` also if the request asked for none): the Sync screen keeps
/// what it shows of that part.
#[derive(Debug, Clone, Default)]
pub struct EreadersReloaded {
    /// The server's records of the devices: their names.
    pub known: Option<Vec<KnownDevice>>,
    /// The contents of the device, with the library's record of it.
    pub contents: Option<DeviceContents>,
    pub counts: Option<(PathBuf, SyncCounts)>,
    pub options: Option<DeviceOptions>,
    pub recent: Option<Vec<SyncRecord>>,
}

/// What a check for devices changed. The front end does the follow-ups in this order.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct DevicesApplied {
    /// The alert on unplug closed: the window draws again.
    pub alert_closed: bool,
    /// The list of devices changed: the front end loads what is on the device.
    pub changed: bool,
    /// A device came in after the first check: the setting "When an e-reader connects"
    /// decides.
    pub connected: bool,
}

/// What `actions::preview_sync_with` needs.
#[derive(Debug, Clone, PartialEq)]
pub struct SyncPreviewRequest {
    pub library: LibraryId,
    pub device: PathBuf,
    pub direction: SyncDirection,
    /// The options of the device, if the Sync screen has loaded them. `None`:
    /// `actions::preview_sync_with` reads the options of `key` first.
    pub options: Option<DeviceOptions>,
    /// The key of the device ([`DeviceInfo::key`]).
    pub key: Option<String>,
    /// "Keep finished books" and the merge option of the open review. They replace the
    /// options of the device.
    pub review: Option<(bool, bool)>,
    /// The number of the device of the Sync screen when the preview was asked for
    /// ([`SyncState::device_seq`]).
    pub device_seq: u64,
    /// The number of the review that the preview is for. A click on the Sync screen asks
    /// for a new review, and the previews that the open review asks for carry its number.
    /// If the review closes, the number is stale.
    pub seq: u64,
}

impl SyncPreviewRequest {
    /// The options of the preview: `device`, the options of the device, with the options
    /// of the review over them.
    pub fn options_over(&self, device: DeviceOptions) -> DeviceOptions {
        let mut options = device;
        if let Some((keep_finished, merge)) = self.review {
            options.skip_finished_when_reopened = keep_finished;
            options.merge = merge;
        }
        options
    }
}

/// What `actions::preview_sync_with` gives.
#[derive(Debug, Clone)]
pub struct SyncPreviewReply {
    pub preview: SyncPreview,
    pub rows: Vec<BookRow>,
    /// The options of the preview.
    pub options: DeviceOptions,
}

/// What `actions::apply_sync` needs.
#[derive(Debug, Clone, PartialEq)]
pub struct ApplySyncRequest {
    pub library: LibraryId,
    pub preview: u64,
    pub choices: SyncChoices,
}

/// What the review knew about the sync when the user applied it: the toast and the
/// direction cards need it after the reply.
#[derive(Debug, Clone, PartialEq)]
pub struct AppliedSummary {
    pub direction: SyncDirection,
    pub changes: usize,
    pub unticked: usize,
    pub name: String,
    pub device: Option<PathBuf>,
    pub forward: Vec<String>,
    /// The number of the device of the review ([`SyncState::device_seq`]).
    pub device_seq: u64,
}

/// What the front end does after [`ViewState::apply_sync`], in the order of the fields.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SyncApplied {
    pub refresh: bool,
    /// The other direction counts its changes again.
    pub load_device_contents: bool,
    /// My Words shows: a sync can bring words, so the words and the counts of their books
    /// load again (otherwise "All books" says 0 words after a sync,
    /// `docs/ui/accessibility.md`, "The robots").
    pub load_words: bool,
}

/// What the front end does after [`ViewState::apply_service_sync`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ServiceSynced {
    /// The service sent and received books: the list shows again.
    pub refresh: bool,
}

/// What the front end does after [`ViewState::apply_connect_finished`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ConnectFinished {
    pub reload_libraries: bool,
}

/// What the front end does after [`SyncState::apply_device_options`], and after
/// [`ViewState::apply_ereader_options`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DeviceOptionsApplied {
    /// The options change what each direction counts: the front end runs
    /// `actions::load_sync` again.
    pub load_sync: bool,
}

/// What the button of a reading service does now.
#[derive(Debug, Clone, PartialEq)]
pub enum ServiceRequest {
    /// The service is connected: sync it with the library.
    Sync { library: LibraryId, service: String },
    /// The user allowed access in the browser: end the connection.
    FinishConnect { service: String },
    /// The service is not connected: start the connection.
    BeginConnect { service: String },
    /// The service needs a developer key and has none: Settings › Reading services takes one
    /// (`SyncServiceNoKey.dc.html`).
    AddKey,
}

/// What `actions::eject_now` needs. `name` goes into the toast.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EjectRequest {
    pub mount: PathBuf,
    pub name: String,
}

/// What `actions::rename_device` needs: the key of the known device and its new name.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DeviceRename {
    pub key: String,
    pub name: String,
}

/// What `actions::toggle_device_option` needs.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DeviceOptionsRequest {
    pub key: Option<String>,
    pub options: DeviceOptions,
}

#[derive(Debug, Clone, Default)]
pub struct SyncState {
    pub services: Vec<ServiceInfo>,
    /// The options of the device of `options_of`. The Sync screen shows them only through
    /// [`SyncState::shown_options`].
    pub device_options: DeviceOptions,
    /// The key of the device that `device_options` belong to: `Some(None)` for the
    /// defaults of Settings › E-readers (a device without a key, or no device), `None`
    /// before the first load.
    pub options_of: Option<Option<String>>,
    pub devices: Vec<DeviceInfo>,
    pub device_contents: Option<DeviceContents>,
    /// True if the last read of the contents failed: `device_contents` can then be older
    /// than the device.
    pub contents_unread: bool,
    pub dialog: Option<SyncDialog>,
    /// The reviews of a sync with a device ([`SyncPreviewRequest::seq`]).
    pub(crate) reviews_asked: Asks,
    /// The review of a sync with a reading service (`SyncServiceReview.dc.html`).
    pub service_review: Option<super::ServiceReview>,
    /// The previews of a sync with a reading service
    /// ([`super::ServicePreviewRequest::seq`]).
    pub(crate) service_previews_asked: Asks,
    pub only_on_device: bool,
    pub connecting: Option<String>,
    /// The change counts of both sync directions with the first device, by its mount
    /// point.
    pub counts: Option<(PathBuf, SyncCounts)>,
    pub last: Option<AppliedSync>,
    pub recent: Vec<SyncRecord>,
    pub known: Vec<KnownDevice>,
    pub eject_alert: bool,
    /// The reading service of the open alert of "Disconnect…": its ID and its name
    /// ([`SyncState::ask_disconnect`]).
    pub(crate) disconnect_alert: Option<(String, String)>,
    pub show_device_extras: bool,
    /// The key of the device whose name the Sync screen edits (`SyncRename.dc.html`).
    pub renaming: Option<String>,
    /// The text of the toast that offers "Eject device" after a send
    /// (`BookSentEject.dc.html`). The offer shows while the toast shows this text
    /// ([`ViewState::eject_offered`]).
    pub eject_offer: Option<String>,
    /// The loads of the Sync screen ([`SyncLoadRequest::seq`]).
    pub(crate) loads_asked: Asks,
    /// The loads of the contents of the device
    /// ([`DeviceContentsRequest::seq`]).
    pub(crate) contents_asked: Asks,
    /// The number of the device of the Sync screen ([`SyncState::device_seq`]).
    pub(crate) device_seq: u64,
}

impl SyncState {
    /// The number of the device of the Sync screen. It changes when the device goes, or
    /// when another device takes its place ([`SyncState::set_devices`]). A preview or an
    /// apply that names another number is of another device.
    pub fn device_seq(&self) -> u64 {
        self.device_seq
    }

    pub fn counts_of(&self, mount: &Path) -> Option<SyncCounts> {
        self.counts
            .as_ref()
            .filter(|(m, _)| m == mount)
            .map(|(_, counts)| *counts)
    }

    /// The current library changes. The change counts, the recent syncs, and the contents
    /// of the device are of the library before: they go, and the reply of each load that
    /// runs is stale. The last applied sync stays: it names its library, and shows again
    /// when its library does ([`ViewState::applied_sync`]).
    pub(crate) fn clear_library(&mut self) {
        self.counts = None;
        self.recent.clear();
        self.device_contents = None;
        self.loads_asked.end_all();
        self.contents_asked.end_all();
        self.reviews_asked.end_all();
    }

    /// Takes the open review from the screen: Cancel, Escape, "Apply", or a switch of the
    /// library. The reply of each preview that the review asked for is stale: it does not
    /// open the review again. `None` if no review is open.
    pub fn close_review(&mut self) -> Option<SyncDialog> {
        let dialog = self.dialog.take()?;
        self.reviews_asked.end_all();
        Some(dialog)
    }

    /// The device of the Sync screen, the send, and "Remove from device": the first
    /// connected device.
    pub fn device(&self) -> Option<&DeviceInfo> {
        self.devices.first()
    }

    /// Takes `options`, the options of the device of `key`, if the Sync screen shows that
    /// device. A device with a key has its own options; a device without a key (before its
    /// first sync), or no device, has the defaults of Settings › E-readers (`key` is
    /// `None`). Else the next click on an option would write the options of another device
    /// over the options of the device that shows. True if the options show.
    pub fn apply_options_of(&mut self, key: Option<&str>, options: DeviceOptions) -> bool {
        if self.shown_key() != key {
            return false;
        }
        self.device_options = options;
        self.options_of = Some(key.map(str::to_owned));
        true
    }

    /// The key of the device of the Sync screen. `None` for a device without a key, or no
    /// device.
    fn shown_key(&self) -> Option<&str> {
        self.device().and_then(|d| d.key.as_deref())
    }

    /// The options of the device of the Sync screen, once they have loaded. `None` while
    /// they load, for example just after the device connected: the options that the state
    /// holds then belong to another device (or are the defaults), so the switches stay off
    /// and take no click. Else a click would store them as the options of this device.
    pub fn shown_options(&self) -> Option<DeviceOptions> {
        let loaded = self.options_of.as_ref()?;
        (loaded.as_deref() == self.shown_key()).then_some(self.device_options)
    }

    /// The device of "Eject device": the device of the Sync screen.
    fn ejectable(&self) -> Option<&DeviceInfo> {
        self.device()
    }

    /// The record of the device of the Sync screen that "Rename…" renames: the known
    /// device of a device that Readwyn supports. A device without a record (it shows its
    /// model or its volume name) has no Rename (`Sync.dc.html`).
    pub fn rename_target(&self) -> Option<&KnownDevice> {
        self.known_of(self.device()?)
    }

    /// True while the Sync screen edits the name of its device.
    pub fn renames(&self) -> bool {
        self.renaming.is_some()
            && self.renaming.as_deref() == self.rename_target().map(|k| k.key.as_str())
    }

    /// "Rename…" of the Sync screen: the field of the name opens. Returns the name to put in
    /// the field, `None` if the device has no record.
    pub fn start_rename(&mut self) -> Option<String> {
        let (key, name) = self
            .rename_target()
            .map(|k| (k.key.clone(), k.name.clone()))?;
        self.renaming = Some(key);
        Some(name)
    }

    /// Cancel or Escape in the field of the name: the old name stays.
    pub fn cancel_rename(&mut self) {
        self.renaming = None;
    }

    /// Save or Return in the field of the name: the field closes, and the new `name` shows
    /// at once in "Your devices", in the device box, and in the sidebar card, before the
    /// list of the known devices loads again. `None` if nothing is to save: a name of
    /// spaces, the same name, or no edit. It is the same rename as in Settings › E-readers.
    pub fn rename_request(&mut self, name: &str) -> Option<DeviceRename> {
        let key = self.renaming.take()?;
        let name = name.trim();
        let known = self.known.iter_mut().find(|k| k.key == key)?;
        if name.is_empty() || known.name == name {
            return None;
        }
        known.name = name.to_owned();
        known.custom_name = Some(name.to_owned());
        Some(DeviceRename {
            key,
            name: name.to_owned(),
        })
    }

    /// The library's record of the first device, after its first sync with the library
    /// (`is_record_of`).
    pub fn registered(&self) -> Option<&RegisteredDevice> {
        let device = self.device()?;
        self.device_contents
            .as_ref()
            .and_then(|c| c.registered.as_ref())
            .filter(|r| is_record_of(device, &r.key))
    }

    /// The server's record of `device`: the known device with the key of `device`
    /// (`is_record_of`). A device without a device ID has no record, so the record of the
    /// device before at the same mount point never names it.
    pub fn known_of(&self, device: &DeviceInfo) -> Option<&KnownDevice> {
        self.known.iter().find(|k| is_record_of(device, &k.key))
    }

    fn mark_connected(&mut self) {
        mark_connected(&mut self.known, &self.devices);
    }

    /// "Disconnect…" of `service` on the Sync screen: the alert asks first, as in Settings ›
    /// Libraries (`SyncDisconnectService.dc.html`).
    pub fn ask_disconnect(&mut self, service: &ServiceInfo) {
        self.disconnect_alert = Some((service.id.clone(), service.name.clone()));
    }

    /// The title, the text, and the action of the open alert of "Disconnect…".
    pub fn disconnect_alert_text(&self) -> Option<(String, String, &'static str)> {
        let (_, name) = self.disconnect_alert.as_ref()?;
        Some(crate::settings::state::disconnect_service_alert(name))
    }

    /// Cancel of the alert of "Disconnect…": the account stays connected.
    pub fn cancel_disconnect(&mut self) {
        self.disconnect_alert = None;
    }

    /// "Disconnect" of the alert: closes it, and gives the ID of the service to disconnect.
    pub fn confirm_disconnect(&mut self) -> Option<String> {
        self.disconnect_alert.take().map(|(id, _)| id)
    }

    pub fn service_row(&self, service: &ServiceInfo, now: Timestamp, offset: i64) -> ServiceRow {
        let connecting = self.connecting.as_deref() == Some(service.id.as_str());
        service_row(service, connecting, now, offset)
    }

    /// The maker of the device of the open review: "Kobo", "Kindle", or "device" if the
    /// device is not connected.
    pub fn dialog_maker(&self) -> String {
        let mount = self.dialog.as_ref().and_then(|d| d.device.as_ref());
        self.devices
            .iter()
            .find(|d| Some(&d.mount_point) == mount)
            .map_or_else(|| ryn_text::text!("sync-device").to_owned(), maker_of)
    }

    /// The preview of the tab `direction` of the open review. `None` if no review is open,
    /// if the review shows `direction` already, if the review has no device, or if there
    /// is no library.
    pub fn direction_preview_request(
        &self,
        library: Option<LibraryId>,
        direction: SyncDirection,
    ) -> Option<SyncPreviewRequest> {
        let dialog = self.dialog.as_ref()?;
        if dialog.preview.direction == direction {
            return None;
        }
        let device = dialog.device.clone()?;
        self.preview_of(library, device, direction, None)
    }

    /// Shows the kept review of `direction` ([`SyncDialog::kept`]), and keeps the review
    /// that showed. True if the open review kept one: the tab changes without a read of the
    /// device. False if no review is open, if it shows `direction` already, or if it kept
    /// no review of `direction`: then [`Self::direction_preview_request`] reads it.
    pub fn show_kept_direction(&mut self, direction: SyncDirection) -> bool {
        let Some(mut shown) = self.dialog.take() else {
            return false;
        };
        match shown.kept.take() {
            Some(mut kept)
                if shown.preview.direction != direction
                    && kept.preview.direction == direction
                    && kept.device == shown.device =>
            {
                shown.turning = None;
                kept.turning = None;
                kept.kept = Some(Box::new(shown));
                self.dialog = Some(*kept);
                true
            }
            other => {
                shown.kept = other;
                self.dialog = Some(shown);
                false
            }
        }
    }

    /// The first of the two steps of [`Self::show_kept_direction`]: the tabs of the open
    /// review turn to the kept review of `direction` ([`SyncDialog::tab_direction`]), and
    /// its lines stay until [`Self::finish_turn`]. A front end draws one frame with only
    /// the tabs changed, then finishes the turn. If the focus moves to the tab in the same
    /// update of the tree as 245 new lines, Orca names the tab only after the events of
    /// every line, 3.6 seconds after the arrow key (`docs/ui/accessibility.md`, "The robots").
    ///
    /// True if the tabs changed without a read of the device: the open review kept a
    /// review of `direction`, or the tabs turn back to the lines that show. False if no
    /// review is open, if the tabs show `direction` already, or if the review kept no
    /// review of `direction`: then [`Self::direction_preview_request`] reads it.
    pub fn turn_to_kept(&mut self, direction: SyncDirection) -> bool {
        let Some(dialog) = self.dialog.as_mut() else {
            return false;
        };
        if dialog.preview.direction == direction {
            return dialog.turning.take().is_some();
        }
        let kept = dialog.kept_of(direction);
        if kept {
            dialog.turning = Some(direction);
        }
        kept
    }

    /// The tabs of the open review turn to `direction`, which never showed, before the
    /// device is read for it ([`Self::direction_preview_request`]): its lines show when the
    /// reply comes ([`Self::apply_preview`]). Otherwise the first arrow key to the other
    /// tab reads the device with the tabs as they were, and Orca says only "Reading the
    /// device…" and not the tab (`docs/ui/accessibility.md`, "The robots"). True if the tabs
    /// turned. False if no review is open, if it shows `direction` already, or if it kept a
    /// review of `direction`: then [`Self::turn_to_kept`] turns to it.
    pub fn turn_before_read(&mut self, direction: SyncDirection) -> bool {
        let Some(dialog) = self.dialog.as_mut() else {
            return false;
        };
        if dialog.preview.direction == direction || dialog.kept_of(direction) {
            return false;
        }
        dialog.turning = Some(direction);
        true
    }

    /// The second step of a turn of the tabs ([`Self::turn_to_kept`]): the lines of the
    /// kept review show. True if they changed. A turn to a direction that waits for its
    /// read ([`Self::turn_before_read`]) stays: the reply shows its lines.
    pub fn finish_turn(&mut self) -> bool {
        let Some(direction) = self.dialog.as_ref().and_then(SyncDialog::turning_to_kept) else {
            return false;
        };
        if let Some(dialog) = self.dialog.as_mut() {
            dialog.turning = None;
        }
        self.show_kept_direction(direction)
    }

    /// The preview of the open review with "Keep finished books" turned over. The merge
    /// option of the review stays. `None` if no review is open, if the review has no
    /// device, or if there is no library.
    pub fn keep_finished_preview_request(
        &self,
        library: Option<LibraryId>,
    ) -> Option<SyncPreviewRequest> {
        let dialog = self.dialog.as_ref()?;
        let device = dialog.device.clone()?;
        let review = (!dialog.keep_finished, dialog.merge);
        self.preview_of(library, device, dialog.preview.direction, Some(review))
    }

    /// Takes the list of connected devices. True if it changed.
    ///
    /// If the device of the Sync screen goes, or another device takes its place (also at
    /// the same mount point: `same_device`), what belongs to the device before goes: the
    /// change counts, the last applied sync, the open review, and the contents. The reply
    /// of each load and preview that runs is stale, and so is the reply of an apply
    /// ([`SyncState::device_seq`]). Only a known device whose device is in the list shows
    /// as connected (`mark_connected`).
    ///
    /// The same device keeps its contents, its list of books that only it has, and the
    /// filter "Only books on" when only its details change (its free space, a write, its
    /// device ID): the next load of the contents replaces them. The check for devices every
    /// two seconds can find other details of the same device. If the books that only the
    /// device has left the Sync screen until the next load came back, a quarter of a second
    /// later, a screen reader would lose the focus on "Show" to the window, and the
    /// sections under it would change their nodes (`docs/ui/accessibility.md`, "The robots").
    pub fn set_devices(&mut self, devices: Vec<DeviceInfo>) -> bool {
        if self.devices == devices {
            return false;
        }
        let (old, new) = (self.devices.first(), devices.first());
        let same = match (old, new) {
            (Some(old), Some(new)) => same_device(old, new),
            (None, None) => true,
            _ => false,
        };
        if !same {
            self.device_seq += 1;
            self.counts = None;
            self.last = None;
            self.dialog = None;
            self.loads_asked.end_all();
            self.contents_asked.end_all();
            self.device_contents = None;
            self.only_on_device = false;
            self.show_device_extras = false;
        }
        self.devices = devices;
        self.mark_connected();
        true
    }

    /// The library books on the first device that the device adds only after the eject.
    pub fn waiting_for_eject(&self) -> u32 {
        self.device_contents.as_ref().map_or(0, |c| c.not_yet_added)
    }

    /// True if no book of the open library is on the first device, not even one that waits
    /// for the eject. False while that is not known: the device cannot be read, or the last
    /// read of its contents failed or did not end yet.
    pub fn shares_no_book(&self) -> bool {
        self.device().is_some_and(DeviceInfo::readable)
            && !self.contents_unread
            && self
                .device_contents
                .as_ref()
                .is_some_and(|c| c.in_library.is_empty())
    }

    /// The line of the device card of the sidebar for the first device, `device`
    /// ([`device_card_line`]). While books wait for the eject, or no book is on both sides,
    /// the card does not say "up to date".
    pub fn card_line(&self, device: &DeviceInfo) -> String {
        let counts = self.counts_of(&device.mount_point);
        let not_in_library = self.not_in_library();
        let nothing_to_do = counts.is_some_and(|c| c.total() == 0) && not_in_library == 0;
        if device.readable()
            && nothing_to_do
            && (self.waiting_for_eject() > 0 || self.shares_no_book())
        {
            return ryn_text::text!("sync-rules-connected").to_owned();
        }
        device_card_line(device.needs_access, counts, not_in_library)
    }

    /// The lines under the head of the device card (`LibraryDeviceHints.dc.html`): "Eject to
    /// add 1 book" until the eject, and "1 more e-reader is connected" while the card shows
    /// one of several.
    pub fn card_hints(&self) -> Vec<String> {
        let mut hints = Vec::new();
        if self.waiting_for_eject() > 0 {
            hints.push(ryn_text::text!(
                "sync-eject-to-add",
                count = self.waiting_for_eject()
            ));
        }
        if self.devices.len() > 1 {
            hints.push(ryn_text::text!(
                "sync-more-devices",
                count = self.devices.len() - 1
            ));
        }
        hints
    }

    /// The device card for a screen reader: its line with the changes of each direction
    /// ([`device_card_spoken`]), then its hints.
    pub fn card_spoken(&self, device: &DeviceInfo) -> String {
        let counts = self.counts_of(&device.mount_point);
        let line = if counts.is_some_and(|c| c.total() > 0) {
            device_card_spoken(
                device.needs_access,
                counts,
                self.not_in_library(),
                &maker_of(device),
            )
        } else {
            self.card_line(device)
        };
        self.card_hints().iter().fold(line, |line, hint| {
            ryn_text::text!(
                "sync-card-with-hint",
                line = line.as_str(),
                hint = hint.as_str()
            )
        })
    }

    /// The second line of "Sync" in the menu of the device card ([`device_menu_sync_line`]).
    /// It does not say "up to date" while no book is on both sides.
    pub fn menu_sync_line(&self) -> String {
        let counts = self.device().and_then(|d| self.counts_of(&d.mount_point));
        device_menu_sync_line(counts.filter(|c| c.total() > 0 || !self.shares_no_book()))
    }

    /// The books on the first device that the open library does not have.
    fn not_in_library(&self) -> usize {
        self.device_contents
            .as_ref()
            .map_or(0, |c| c.not_in_library.len())
    }

    /// True while the first device has book files that it has not added yet.
    pub fn device_adding_books(&self) -> bool {
        self.device_contents
            .as_ref()
            .is_some_and(DeviceContents::adding_books)
    }

    pub fn on_device(&self, book: BookId) -> bool {
        self.device_contents
            .as_ref()
            .is_some_and(|c| c.in_library.binary_search(&book).is_ok())
    }

    /// Takes the result of a check for devices. `first` is true for the first check after
    /// the start of the window.
    pub fn apply_detected_devices(
        &mut self,
        found: Vec<DeviceInfo>,
        first: bool,
    ) -> DevicesApplied {
        // A device that was not there at the last check.
        let new = found
            .iter()
            .any(|d| !self.devices.iter().any(|o| o.mount_point == d.mount_point));
        // The alert on unplug shows only while Readwyn writes.
        let alert_closed = self.eject_alert && !found.first().is_some_and(|d| d.writing);
        if alert_closed {
            self.eject_alert = false;
        }
        let changed = self.set_devices(found);
        DevicesApplied {
            alert_closed,
            changed,
            connected: changed && new && !first,
        }
    }

    /// A new load of the contents of the device, against `library`. Every earlier load is
    /// stale. If no device can answer, the contents of the last device go, and the result
    /// is `None`.
    pub fn device_contents_request(
        &mut self,
        library: Option<LibraryId>,
    ) -> Option<DeviceContentsRequest> {
        let seq = self.contents_asked.ask();
        let readable = self.device().is_some_and(|d| d.readable());
        match library {
            Some(library) if readable => Some(DeviceContentsRequest { library, seq }),
            _ => {
                self.device_contents = None;
                None
            }
        }
    }

    /// Takes the contents of the device that `asked` loaded. The contents stay out if the
    /// device went, or if a later load was asked: after a switch of the library, the
    /// contents of the load before name the books of the library before.
    pub fn apply_device_contents(
        &mut self,
        asked: &DeviceContentsRequest,
        contents: DeviceContents,
    ) {
        if self.contents_asked.is_latest(asked.seq) && self.device().is_some() {
            self.device_contents = Some(contents);
            self.contents_unread = false;
        }
    }

    /// Whether the error of the load `asked` of the device contents shows as a toast. It
    /// does not if the device left: an eject or an unplug during the load is no fault, and
    /// the sidebar shows that the device went. It does not either if a later load was asked.
    pub fn shows_contents_error(&self, asked: &DeviceContentsRequest, error: &ApiError) -> bool {
        error.kind != ErrorKind::NotConnected
            && self.device().is_some()
            && self.contents_asked.is_latest(asked.seq)
    }

    /// A new load of the Sync screen. Every earlier load is stale.
    pub fn load_request(&mut self, library: Option<LibraryId>) -> SyncLoadRequest {
        SyncLoadRequest {
            library,
            mount: self
                .device()
                .filter(|d| d.readable())
                .map(|d| d.mount_point.clone()),
            key: self.device().and_then(|d| d.key.clone()),
            seq: self.loads_asked.ask(),
        }
    }

    /// Takes the reply of the load `asked`. The reply of an earlier load changes nothing:
    /// its options can be older than a click on an option since, and its recent syncs can
    /// be of the library before a switch.
    pub fn apply_load(&mut self, asked: &SyncLoadRequest, loaded: SyncLoaded) {
        self.apply_parts(
            asked,
            EreadersReloaded {
                known: Some(loaded.known),
                contents: None,
                counts: loaded.counts,
                options: loaded.options,
                recent: Some(loaded.recent),
            },
        );
    }

    /// Takes the reply of the loads `asked` after another window changed the e-readers
    /// ([`ViewState::ereaders_changed_request`]). A part that the backend could not read
    /// keeps what shows. The reply of a load that a later load made stale changes nothing.
    pub fn apply_ereaders_reloaded(
        &mut self,
        asked: &EreadersChanged,
        mut reply: EreadersReloaded,
    ) {
        let contents = reply.contents.take();
        self.apply_parts(&asked.load, reply);
        if let (Some(asked), Some(contents)) = (&asked.contents, contents) {
            self.apply_device_contents(asked, contents);
        }
    }

    /// Takes the parts of the reply of the load `asked` that loaded (`loaded.contents`
    /// aside).
    fn apply_parts(&mut self, asked: &SyncLoadRequest, loaded: EreadersReloaded) {
        if !self.loads_asked.is_latest(asked.seq) {
            return;
        }
        // The counts of a device that is gone stay out.
        if let Some((mount, counts)) = loaded.counts
            && self.device().is_some_and(|d| d.mount_point == mount)
        {
            self.counts = Some((mount, counts));
        }
        if let Some(options) = loaded.options {
            self.apply_options_of(asked.key.as_deref(), options);
        }
        if let Some(recent) = loaded.recent {
            self.recent = recent;
        }
        if let Some(known) = loaded.known {
            self.known = known;
        }
        self.mark_connected();
    }

    /// The request of the preview that opens a review, from the Sync screen. The reply of
    /// each request before it is stale: the last review that the user asked for opens.
    /// `Self::preview_of` gives the parts of the request.
    pub fn preview_request(
        &mut self,
        library: Option<LibraryId>,
        device: PathBuf,
        direction: SyncDirection,
        review: Option<(bool, bool)>,
    ) -> Option<SyncPreviewRequest> {
        self.reviews_asked.ask();
        self.preview_of(library, device, direction, review)
    }

    /// The request of a preview for the review of the last number
    /// ([`SyncPreviewRequest::seq`]). `review` is "Keep finished books" and the merge
    /// option of the open review. `None` takes the options of the device.
    /// `None` for a device that Readwyn does not support.
    ///
    /// The request takes the options that the Sync screen shows only if they are the
    /// loaded options of the device at `device`. Else (they still load, or `device` is
    /// another device) `actions::preview_sync_with` reads the options of its key.
    fn preview_of(
        &self,
        library: Option<LibraryId>,
        device: PathBuf,
        direction: SyncDirection,
        review: Option<(bool, bool)>,
    ) -> Option<SyncPreviewRequest> {
        let library = library?;
        let at = self.devices.iter().find(|d| d.mount_point == device);
        let shown = self.device().is_some_and(|d| d.mount_point == device);
        Some(SyncPreviewRequest {
            library,
            direction,
            options: self.shown_options().filter(|_| shown),
            key: at.and_then(|d| d.key.clone()),
            review,
            device,
            device_seq: self.device_seq,
            seq: self.reviews_asked.last(),
        })
    }

    /// Opens the review sheet. A new preview of a review of the same device and the same
    /// direction, the open one or the one that it kept (for example after "Keep finished
    /// books"), keeps the ticks and the merge option as the user left them
    /// ([`SyncDialog::keep_choices_of`]). The review of the other direction of the same
    /// device stays kept ([`SyncDialog::kept`]), and a preview of the other direction keeps
    /// the open review.
    pub fn apply_preview(&mut self, reply: SyncPreviewReply, device: PathBuf) {
        let mut dialog = SyncDialog::new(reply.preview).with_options(reply.options);
        if let Some(mut open) = self
            .dialog
            .take()
            .filter(|open| open.device.as_ref() == Some(&device))
        {
            if open.preview.direction == dialog.preview.direction {
                dialog.keep_choices_of(&open);
                dialog.kept = open.kept.take();
                // The tabs can wait for the read of the other direction.
                dialog.turning = open.turning;
            } else {
                // The user can turn the tabs while the device is read.
                if let Some(earlier) = open.kept.take() {
                    dialog.keep_choices_of(&earlier);
                }
                open.turning = None;
                dialog.kept = Some(Box::new(open));
            }
        }
        dialog.device = Some(device);
        dialog.covers = reply
            .rows
            .into_iter()
            .filter_map(|r| r.thumb_path.map(|c| (r.id, c)))
            .collect();
        self.dialog = Some(dialog);
    }

    /// Takes the review sheet from the screen, and builds the request of the apply. If
    /// there is no library, the sheet closes and the result is `None`.
    pub fn apply_sync_request(
        &mut self,
        library: Option<LibraryId>,
    ) -> Option<(ApplySyncRequest, AppliedSummary)> {
        let (Some(library), Some(dialog)) = (library, self.close_review()) else {
            return None;
        };
        let changes = dialog.selected_count();
        let summary = AppliedSummary {
            direction: dialog.preview.direction,
            changes,
            unticked: dialog.change_count() - changes,
            name: dialog.preview.device_name.clone(),
            device: dialog.device.clone(),
            forward: dialog.forward_books(),
            device_seq: self.device_seq,
        };
        let request = ApplySyncRequest {
            library,
            preview: dialog.preview.id,
            choices: dialog.choices(),
        };
        Some((request, summary))
    }

    /// What the button of `service` does now. A connected service needs a library: without
    /// one the result is `None`.
    pub fn service_request(
        &self,
        service: String,
        library: Option<LibraryId>,
    ) -> Option<ServiceRequest> {
        let connected = self.services.iter().any(|s| s.id == service && s.connected);
        let needs_key = self
            .services
            .iter()
            .any(|s| s.id == service && !s.connected && s.developer_key.is_missing());
        if needs_key {
            Some(ServiceRequest::AddKey)
        } else if connected {
            Some(ServiceRequest::Sync {
                library: library?,
                service,
            })
        } else if self.connecting.as_deref() == Some(service.as_str()) {
            Some(ServiceRequest::FinishConnect { service })
        } else {
            Some(ServiceRequest::BeginConnect { service })
        }
    }

    /// The services after another window changed them (Settings › Reading services connected or
    /// disconnected an account, or saved a developer key). A connection that waits for the
    /// browser ends when its service is connected.
    pub fn apply_services(&mut self, services: Vec<ServiceInfo>) {
        if let Some(waiting) = &self.connecting
            && services.iter().any(|s| &s.id == waiting && s.connected)
        {
            self.connecting = None;
        }
        self.services = services;
    }

    /// Opens the review of a sync of `library` with `service`. The sheet shows "Reading
    /// your shelves…" until the preview of the request comes
    /// ([`crate::state::ViewState::apply_service_preview`]).
    pub fn open_service_review(
        &mut self,
        library: LibraryId,
        service: String,
    ) -> super::ServicePreviewRequest {
        let seq = self.service_previews_asked.ask();
        let name = self
            .services
            .iter()
            .find(|s| s.id == service)
            .map_or_else(|| service.clone(), |s| s.name.clone());
        self.service_review = Some(super::ServiceReview::new(
            library.clone(),
            service.clone(),
            name,
            seq,
        ));
        super::ServicePreviewRequest {
            library,
            service,
            seq,
        }
    }

    /// "Import from Goodreads…" of the menu of "Add books": the sheet of the import into
    /// `library` (named `library_name`) shows how to get the export, and "Choose file…"
    /// (`ImportGoodreads.dc.html`).
    pub fn open_goodreads_import(&mut self, library: LibraryId, library_name: String) {
        let seq = self.service_previews_asked.ask();
        self.service_review = Some(super::ServiceReview::new_import(library, library_name, seq));
    }

    /// The file chooser gave `path`: the sheet reads it, and the request asks for the plan
    /// of the export ([`crate::state::ViewState::apply_goodreads_preview`]). `None` without
    /// a sheet of an import at its start.
    pub fn goodreads_preview_request(
        &mut self,
        path: std::path::PathBuf,
    ) -> Option<super::GoodreadsPreviewRequest> {
        let choosing = self.service_review.as_ref().is_some_and(|r| {
            r.is_import() && r.phase == super::service_review::ServicePhase::Choosing
        });
        if !choosing {
            return None;
        }
        let seq = self.service_previews_asked.ask();
        let review = self.service_review.as_mut()?;
        let name = path
            .file_name()
            .map(|n| n.to_string_lossy().into_owned())
            .unwrap_or_default();
        review.read_file(name, seq);
        Some(super::GoodreadsPreviewRequest {
            library: review.library.clone(),
            path,
            seq,
        })
    }

    /// "Import": the review stays, with "Importing…", and the request has the export and the
    /// ticked changes. `None` before the plan of the export, while the import runs, after
    /// it, and if no change is ticked.
    pub fn goodreads_import_request(&mut self) -> Option<super::GoodreadsImportRequest> {
        let review = self.service_review.as_mut()?;
        let export = review.export()?;
        if review.is_fetching()
            || review.phase != super::service_review::ServicePhase::Reviewing
            || review.ticked_counts().0 == 0
        {
            return None;
        }
        review.phase = super::service_review::ServicePhase::Syncing;
        Some(super::GoodreadsImportRequest {
            library: review.library.clone(),
            export,
            changes: review.ticked(),
        })
    }

    /// Cancel, Escape, or Done: the sheet closes, and a preview that comes later does not
    /// open it again. True if a sheet was open. While the sync runs, the sheet stays.
    pub fn close_service_review(&mut self) -> bool {
        if self.service_review.as_ref().is_some_and(|r| r.is_syncing()) {
            return false;
        }
        self.service_review.take().is_some()
    }

    /// "Sync": the sheet shows that the sync runs (`SyncServiceSyncing.dc.html`), and the
    /// request has the ticked changes. `None` while the sheet waits for the preview, while
    /// a sync runs, after it, and if no book is ticked.
    pub fn service_sync_request(&mut self) -> Option<super::ServiceSyncRequest> {
        let review = self.service_review.as_mut()?;
        if review.is_import()
            || review.is_fetching()
            || review.phase != super::service_review::ServicePhase::Reviewing
            || review.ticked_counts().0 == 0
        {
            return None;
        }
        review.phase = super::service_review::ServicePhase::Syncing;
        Some(super::ServiceSyncRequest {
            changes: review.ticked(),
            library: review.library.clone(),
            service: review.service.clone(),
        })
    }

    /// "Eject device". True if the alert asks first, because Readwyn writes to the device.
    pub fn start_eject(&mut self) -> bool {
        let writing = self.ejectable().is_some_and(|d| d.writing);
        if writing {
            self.eject_alert = true;
        }
        writing
    }

    /// The eject of the device of "Eject device", named as the device card names it
    /// (`crate::sync::device_name`).
    pub fn eject_request(&self) -> Option<EjectRequest> {
        let device = self.ejectable()?;
        Some(EjectRequest {
            mount: device.mount_point.clone(),
            name: crate::sync::device_name(device, self.registered(), self.known_of(device)),
        })
    }

    /// The line under "Options for this device" while the device of the Sync screen has no
    /// key (before its first sync or send): its switches then change the defaults of
    /// Settings › E-readers ([`SyncState::device_options_request`]). `None` without a
    /// device, and for a device with a key, which has options of its own.
    pub fn options_note(&self) -> Option<&'static str> {
        if self.device()?.key.is_some() {
            return None;
        }
        Some(ryn_text::text!("sync-screen-options-before-first-sync"))
    }

    /// The request that turns `option` on or off. A device without a key (before its first
    /// sync) changes the defaults of Settings › E-readers (`SyncState::options_note`). `None`
    /// while the options of the device of the Sync screen load ([`SyncState::shown_options`]).
    pub fn device_options_request(&self, option: DeviceOption) -> Option<DeviceOptionsRequest> {
        let mut options = self.shown_options()?;
        match option {
            DeviceOption::Kepub => options.convert_to_kepub = !options.convert_to_kepub,
            DeviceOption::KindlePersonalDocuments => {
                options.kindle_content_type = match options.kindle_content_type {
                    KindleContentType::Ebok => KindleContentType::Pdoc,
                    KindleContentType::Pdoc => KindleContentType::Ebok,
                }
            }
            DeviceOption::KeepFinished => {
                options.skip_finished_when_reopened = !options.skip_finished_when_reopened
            }
            DeviceOption::Merge => options.merge = !options.merge,
        }
        Some(DeviceOptionsRequest {
            key: self.shown_key().map(str::to_owned),
            options,
        })
    }

    /// Takes the options that `asked` stored. They show only while the Sync screen shows
    /// the device of `asked`.
    pub fn apply_device_options(
        &mut self,
        asked: &DeviceOptionsRequest,
        options: DeviceOptions,
    ) -> DeviceOptionsApplied {
        self.apply_options_of(asked.key.as_deref(), options);
        DeviceOptionsApplied { load_sync: true }
    }
}

impl ViewState {
    /// Takes the reply of the load `asked` of the device contents: the contents, or the
    /// toast of its error if [`SyncState::shows_contents_error`] says so. An eject during
    /// the load shows no error.
    pub fn apply_device_contents_reply(
        &mut self,
        asked: &DeviceContentsRequest,
        reply: ryn_api::ApiResult<DeviceContents>,
    ) {
        match reply {
            Ok(contents) => self.sync.apply_device_contents(asked, contents),
            Err(error) => {
                self.sync.contents_unread |= self.sync.contents_asked.is_latest(asked.seq);
                if self.sync.shows_contents_error(asked, &error) {
                    self.notices.error(error.message);
                }
            }
        }
    }

    /// The name of the open library in the sentences of the Sync screen: a sync covers
    /// only this library. "this library" if no library is open.
    pub fn sync_library_name(&self) -> String {
        self.library.current_library().map_or_else(
            || ryn_text::text!("sync-this-library").to_owned(),
            |l| l.name.clone(),
        )
    }

    /// Opens the review sheet of the preview that `asked` asked for
    /// ([`SyncState::apply_preview`]). A preview of the library before a switch opens
    /// nothing: its Apply would sync the current library. A preview of the device before
    /// a change of the device opens nothing either: it names the changes of that device,
    /// also if the device after mounts at the same path. A preview for a review that closed,
    /// or that the user asked for before another review, opens nothing
    /// ([`SyncPreviewRequest::seq`]).
    ///
    /// The tabs of an open review stay where the user turned them while the device was
    /// read: "Apply" is under the pointer, and it must not change its direction. A preview
    /// of the other direction becomes the kept review ([`SyncDialog::kept`]).
    pub fn apply_sync_preview(&mut self, asked: &SyncPreviewRequest, reply: SyncPreviewReply) {
        if self.library.current.as_ref() != Some(&asked.library)
            || asked.device_seq != self.sync.device_seq
            || !self.sync.reviews_asked.is_latest(asked.seq)
        {
            return;
        }
        let tab = self.sync.dialog.as_ref().map(SyncDialog::tab_direction);
        self.sync.apply_preview(reply, asked.device.clone());
        if let Some(tab) = tab {
            self.sync.show_kept_direction(tab);
        }
    }

    /// The last applied sync with the device at `mount`, if it is a sync of the current
    /// library. The sync of another library, for example of the library before a switch,
    /// says nothing about the changes of this one. The sync of another device that mounted
    /// at `mount` is gone ([`SyncState::set_devices`]).
    pub fn applied_sync(&self, mount: &Path) -> Option<&AppliedSync> {
        self.sync
            .last
            .as_ref()
            .filter(|s| s.device == mount && self.library.current.as_ref() == Some(&s.library))
    }

    /// The toast of the sync that `library` applied. The direction cards remember a sync
    /// of a known device, with its library: a reply that comes after a switch of the
    /// library marks the cards of its own library only. A reply that comes after a change
    /// of the device marks no card: the cards show another device.
    pub fn apply_sync(
        &mut self,
        library: &LibraryId,
        report: SyncReport,
        summary: AppliedSummary,
    ) -> SyncApplied {
        let kind = self
            .sync
            .devices
            .iter()
            .find(|d| Some(&d.mount_point) == summary.device.as_ref())
            .map_or(ryn_api::DeviceKind::Kobo, |d| d.kind);
        self.checked(applied_message(
            summary.direction,
            summary.changes,
            &summary.name,
            report.backup.is_some().then_some(kind),
            report.notice.as_deref(),
        ));
        if let Some(device) = summary.device
            && summary.device_seq == self.sync.device_seq
        {
            self.sync.last = Some(AppliedSync {
                library: library.clone(),
                device,
                direction: summary.direction,
                changes: summary.changes,
                unticked: summary.unticked,
                at: Timestamp::now(),
                forward: summary.forward,
            });
        }
        SyncApplied {
            refresh: true,
            load_device_contents: true,
            load_words: self.notebook.words.is_some(),
        }
    }

    /// The preview of the review came: the sheet shows the changes. An error closes the
    /// sheet and shows its message. A preview of a sheet that closed, or of an older
    /// request, changes nothing.
    pub fn apply_service_preview(&mut self, reply: super::ServicePreviewReply) {
        let Some(review) = self
            .sync
            .service_review
            .as_mut()
            .filter(|r| r.seq == reply.seq)
        else {
            return;
        };
        match reply.outcome {
            Ok((preview, rows)) => review.show(preview, rows),
            Err(message) => {
                self.sync.service_review = None;
                self.notices.error(message);
            }
        }
    }

    /// The plan of the chosen Goodreads export came: the sheet shows its changes. A file that
    /// does not import sends the sheet back to its start with the reason. A reply of a
    /// sheet that closed, or of an older file, changes nothing.
    pub fn apply_goodreads_preview(&mut self, reply: super::GoodreadsPreviewReply) {
        let Some(review) = self
            .sync
            .service_review
            .as_mut()
            .filter(|r| r.is_import() && r.seq == reply.seq)
        else {
            return;
        };
        match reply.outcome {
            Ok((export, preview, rows)) => review.show_import(export, preview, rows),
            Err(message) => review.refuse_file(message),
        }
    }

    /// The import ended. The sheet that waits for it shows its summary
    /// (`ImportGoodreadsDone.dc.html`). Without the sheet (a switch of the library closed
    /// it), a notice gives the count.
    pub fn apply_goodreads_import(&mut self, report: ServiceSyncReport) -> ServiceSynced {
        if let Some(review) = self
            .sync
            .service_review
            .as_mut()
            .filter(|r| r.is_import() && r.is_syncing())
        {
            review.phase = super::service_review::ServicePhase::Done(review.summary(&report));
        } else {
            self.notices.info(ryn_text::text!(
                "import-goodreads-state-imported",
                count = report.pulled.len()
            ));
        }
        ServiceSynced { refresh: true }
    }

    /// The whole sync failed (for example, the service refused the access). The sheet goes
    /// back to the review with its ticks, so the user can sync again, and the error shows.
    pub fn apply_service_sync_failed(&mut self, message: String) {
        if let Some(review) = self.sync.service_review.as_mut().filter(|r| r.is_syncing()) {
            review.phase = super::service_review::ServicePhase::Reviewing;
        }
        self.notices.error(message);
    }

    /// The sync ended. The sheet that waits for it shows its summary
    /// (`SyncServiceDone.dc.html`). Without the sheet (a switch of the library closed it), a
    /// notice gives the counts.
    pub fn apply_service_sync(&mut self, report: ServiceSyncReport) -> ServiceSynced {
        if let Some(review) = self.sync.service_review.as_mut().filter(|r| r.is_syncing()) {
            review.phase = super::service_review::ServicePhase::Done(review.summary(&report));
            return ServiceSynced { refresh: true };
        }
        let mut message = ryn_text::text!(
            "sync-state-sent-received",
            sent = report.pushed.len(),
            received = report.pulled.len()
        );
        let changed = report.changed_after_review();
        if changed > 0 {
            message.push(' ');
            message.push_str(&ryn_text::text!(
                "sync-state-changed-after-review",
                count = changed
            ));
        }
        if let Some(first) = report.errors.first() {
            message.push(' ');
            message.push_str(&ryn_text::text!(
                "sync-state-errors",
                count = report.errors.len(),
                first = first.as_str()
            ));
        }
        self.notices.info(message);
        ServiceSynced { refresh: true }
    }

    pub fn apply_connect_finished(&mut self) -> ConnectFinished {
        self.sync.connecting = None;
        self.notices.info(ryn_text::text!("sync-state-connected"));
        ConnectFinished {
            reload_libraries: true,
        }
    }

    pub fn apply_connect_begun(&mut self, service: String) {
        self.sync.connecting = Some(service);
        self.notices.info(ryn_text::text!(
            "sync-state-allow-access-browser-then-click"
        ));
    }

    pub fn apply_service_disconnected(&mut self, services: Vec<ServiceInfo>) {
        self.sync.services = services;
        self.notices
            .info(ryn_text::text!("sync-state-disconnected"));
    }

    /// True if the window goes to the Sync screen when an e-reader connects.
    pub fn shows_sync_on_connect(&self, action: OnDeviceConnect) -> bool {
        action == OnDeviceConnect::ShowSync && self.screen != Screen::Sync
    }

    /// After "Send to device": the toast offers "Eject device" if the send `copied` a book
    /// and a device can be ejected (`BookSentEject.dc.html`). True if it does.
    pub fn offer_eject(&mut self, copied: bool) -> bool {
        self.sync.eject_offer = if copied && self.sync.ejectable().is_some() {
            self.notices.message.clone()
        } else {
            None
        };
        self.sync.eject_offer.is_some()
    }

    /// True if the toast shows "Eject device": the toast still shows the text of the send
    /// that offered it.
    pub fn eject_offered(&self) -> bool {
        !self.notices.is_error
            && self.sync.eject_offer.is_some()
            && self.sync.eject_offer == self.notices.message
            && self.sync.ejectable().is_some()
    }

    /// The toast of an eject, and the new list of devices. True if the list changed.
    pub fn apply_ejected(&mut self, name: &str, devices: Vec<DeviceInfo>) -> bool {
        self.notices
            .info(ryn_text::text!("sync-state-ejected", name = name));
        self.sync.set_devices(devices)
    }
}

/// A line of the review: the head of a book, or one of its changes. The lines are one Tab
/// stop: the arrow keys move the cursor of the review from line to line, and Space ticks
/// the line under it (`docs/ui/accessibility.md`, "The robots").
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ReviewLine {
    Book(BookId),
    Change(u32),
}

/// True if `after`, of a later check for devices, is the device `before`. The mount point
/// alone does not tell: every Kindle mounts at `/Volumes/Kindle` and every Kobo at
/// `/Volumes/KOBOeReader`. The device ID (`.readwyn/device-id`) tells when both have one.
/// A device without one gets it at its first sync or send, so a device ID that comes
/// is the same device, and a device ID that goes is another device (a factory reset makes
/// a new device). The kind, the model, and the size of the storage do not change. The free
/// space, the book count, and whether Readwyn writes to it do.
fn same_device(before: &DeviceInfo, after: &DeviceInfo) -> bool {
    let id = match (&before.id, &after.id) {
        (Some(before), Some(after)) => before == after,
        (None, _) => true,
        (Some(_), None) => false,
    };
    id && before.mount_point == after.mount_point
        && before.kind == after.kind
        && before.model == after.model
        && before.capacity_bytes == after.capacity_bytes
}

/// True if the record of the device `key` (the server's known device, the library's
/// registered device) is the record of `device`. The device key (`kobo:<device ID>`)
/// tells, as in `same_device`. A device without a device ID (before its first sync or
/// send) has no record yet: the mount point, the kind, and the model never give it the
/// record of another device. Its first sync or send gives it its device ID and its record.
fn is_record_of(device: &DeviceInfo, key: &str) -> bool {
    device.key.as_deref() == Some(key)
}

/// Marks each record of `known` as connected at the mount point of the device of `devices`
/// with its key (`is_record_of`), and every other record as not connected. The Sync screen
/// and Settings › E-readers mark their known devices with the devices of the last check.
pub(crate) fn mark_connected(known: &mut [KnownDevice], devices: &[DeviceInfo]) {
    for record in known {
        record.connected = devices
            .iter()
            .find(|d| is_record_of(d, &record.key))
            .map(|d| d.mount_point.clone());
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct SyncDialog {
    pub preview: SyncPreview,
    pub device: Option<PathBuf>,
    pub covers: std::collections::HashMap<BookId, PathBuf>,
    pub merge: bool,
    pub keep_finished: bool,
    pub unchecked: BTreeSet<u32>,
    /// The line under the cursor of the review, from 0 in the order of [`Self::lines`].
    pub cursor: usize,
    /// The line that the last key of the lines moved the cursor from
    /// ([`Self::cursor_key`]). `None` after a click, and in a new review.
    pub came_from: Option<usize>,
    /// The review of the other direction of the same device, as the user left it. Its tab
    /// shows it again at once ([`SyncState::show_kept_direction`]): otherwise each arrow
    /// key on the tabs reads the device again, and a screen reader says "Reading the
    /// device" before the name of the tab (`docs/ui/accessibility.md`, "The robots"). The
    /// backend keeps the last preview of each direction, so "Apply" of a kept review
    /// applies.
    pub kept: Option<Box<SyncDialog>>,
    /// The direction that the tabs turned to while the lines still show this review: a
    /// kept review until [`SyncState::finish_turn`] ([`SyncState::turn_to_kept`]), or a
    /// direction that never showed until the reply of its read
    /// ([`SyncState::turn_before_read`]).
    pub turning: Option<SyncDirection>,
}

/// The IDs of the equal rows of `preview`: the rows of one book with one item, in the order
/// of the preview. A map, because a device book can have very many highlights
/// (`docs/security.md`, "A lookup in a list of the data uses a map or an index").
fn equal_rows(preview: &SyncPreview) -> HashMap<(BookId, &SyncItem), Vec<u32>> {
    let mut equal: HashMap<_, Vec<u32>> = HashMap::new();
    for row in &preview.rows {
        equal.entry((row.book, &row.item)).or_default().push(row.id);
    }
    equal
}

impl SyncDialog {
    /// The review of `preview`. A row whose target is newer, and progress that moves the
    /// device back, start unticked.
    pub fn new(preview: SyncPreview) -> SyncDialog {
        let unchecked = preview
            .rows
            .iter()
            .filter(|r| !r.ticked_by_default())
            .map(|r| r.id)
            .collect();
        SyncDialog {
            preview,
            device: None,
            covers: Default::default(),
            merge: true,
            keep_finished: false,
            unchecked,
            cursor: 0,
            came_from: None,
            kept: None,
            turning: None,
        }
    }

    /// The direction that the tabs show: the one that they turn to, else the direction of
    /// the lines.
    pub fn tab_direction(&self) -> SyncDirection {
        self.turning.unwrap_or(self.preview.direction)
    }

    /// True if this review kept a review of `direction` of the same device
    /// ([`Self::kept`]).
    pub fn kept_of(&self, direction: SyncDirection) -> bool {
        self.kept
            .as_ref()
            .is_some_and(|k| k.preview.direction == direction && k.device == self.device)
    }

    /// The direction that the tabs turned to, if this review kept its lines
    /// ([`SyncState::turn_to_kept`]): [`SyncState::finish_turn`] shows them. `None` while
    /// no turn runs, or while the turn waits for a read of the device
    /// ([`SyncState::turn_before_read`]).
    pub fn turning_to_kept(&self) -> Option<SyncDirection> {
        self.turning.filter(|direction| self.kept_of(*direction))
    }

    pub fn with_options(mut self, options: DeviceOptions) -> SyncDialog {
        self.merge = options.merge;
        self.keep_finished = options.skip_finished_when_reopened;
        self
    }

    /// Takes the merge option and the ticks of the rows of `open`, a review of an earlier
    /// preview of the same direction. The options of the new preview have the merge option
    /// from before the read of the device, and the user can change it during the read: then
    /// "Apply" would delete the highlights that the user chose to keep. The plan of the
    /// backend is the same with and without merge.
    ///
    /// The backend numbers the rows of each preview anew, and a new preview can leave rows
    /// out, so a row takes the tick of the row of `open` with the same book and the same
    /// item. A row that `open` does not have keeps its default.
    ///
    /// Two highlights of one book with the same words, note, and colour give two equal
    /// rows. Each preview has the highlights in the same order, so the first of the equal
    /// rows takes the tick of the first one of `open`, the second that of the second one,
    /// and so on. If the two reviews do not have the same number of them, nothing says
    /// which row is which: all of them are unticked if one of `open` was, so "Apply"
    /// deletes no highlight that the user chose to keep.
    pub fn keep_choices_of(&mut self, open: &SyncDialog) {
        self.merge = open.merge;
        let earlier = equal_rows(&open.preview);
        for (key, rows) in equal_rows(&self.preview) {
            let Some(earlier) = earlier.get(&key) else {
                continue;
            };
            if earlier.len() == rows.len() {
                for (row, before) in rows.into_iter().zip(earlier) {
                    if open.is_checked(*before) {
                        self.unchecked.remove(&row);
                    } else {
                        self.unchecked.insert(row);
                    }
                }
            } else if earlier.iter().any(|before| !open.is_checked(*before)) {
                self.unchecked.extend(rows);
            }
        }
    }

    pub fn group_kept(&self, book: BookId) -> usize {
        self.preview
            .rows
            .iter()
            .filter(|r| r.book == book && !self.checkable(r))
            .count()
    }

    pub fn notice(&self) -> Option<&ryn_api::SyncNotice> {
        self.preview.notice_while(self.merge)
    }

    /// True if the row is a change: a highlight that merging keeps is none.
    pub fn checkable(&self, row: &SyncRow) -> bool {
        row.action(self.merge) != SyncAction::Keep
    }

    pub fn is_checked(&self, row: u32) -> bool {
        !self.unchecked.contains(&row)
    }

    pub fn toggle_row(&mut self, row: u32) {
        if !self.unchecked.remove(&row) {
            self.unchecked.insert(row);
        }
    }

    pub fn toggle_merge(&mut self) {
        self.merge = !self.merge;
    }

    pub fn selected_count(&self) -> usize {
        self.preview
            .rows
            .iter()
            .filter(|r| self.checkable(r) && self.is_checked(r.id))
            .count()
    }

    pub fn forward_books(&self) -> Vec<String> {
        self.preview.forward_books(|row| self.is_checked(row))
    }

    pub fn choices(&self) -> SyncChoices {
        SyncChoices {
            merge: self.merge,
            unchecked: self.unchecked.iter().copied().collect(),
        }
    }

    pub fn group_check(&self, book: BookId) -> GroupCheck {
        match self.group_counts(book) {
            (0, _) => GroupCheck::Off,
            (on, all) if on == all => GroupCheck::On,
            _ => GroupCheck::Mixed,
        }
    }

    pub fn group_counts(&self, book: BookId) -> (usize, usize) {
        let rows: Vec<&SyncRow> = self
            .preview
            .rows
            .iter()
            .filter(|r| r.book == book && self.checkable(r))
            .collect();
        let on = rows.iter().filter(|r| self.is_checked(r.id)).count();
        (on, rows.len())
    }

    pub fn toggle_group(&mut self, book: BookId) {
        let all_on = self.group_check(book) == GroupCheck::On;
        for row in self.preview.rows.iter().filter(|r| r.book == book) {
            if all_on {
                self.unchecked.insert(row.id);
            } else {
                self.unchecked.remove(&row.id);
            }
        }
    }

    pub fn change_count(&self) -> usize {
        self.preview
            .rows
            .iter()
            .filter(|r| self.checkable(r))
            .count()
    }

    /// The rows of each book, with the title of the book, in the order of the first row of
    /// each book. A group holds one book: two books with the same title make two groups, so
    /// the checkbox and the count of a group act on exactly the rows under it.
    pub fn groups(&self) -> Vec<(&str, Vec<&SyncRow>)> {
        let mut index: std::collections::HashMap<BookId, usize> = Default::default();
        let mut groups: Vec<(&str, Vec<&SyncRow>)> = Vec::new();
        for row in &self.preview.rows {
            match index.get(&row.book) {
                Some(&at) => groups[at].1.push(row),
                None => {
                    index.insert(row.book, groups.len());
                    groups.push((&row.book_title, vec![row]));
                }
            }
        }
        groups
    }

    /// The lines of the review in the order of the arrow keys: the head of each book of
    /// [`Self::groups`], then each of its changes. A change that merging keeps is a line
    /// too: the reader hears what stays.
    pub fn lines(&self) -> Vec<ReviewLine> {
        let mut lines = Vec::new();
        for (_, rows) in self.groups() {
            if let Some(first) = rows.first() {
                lines.push(ReviewLine::Book(first.book));
            }
            lines.extend(rows.iter().map(|row| ReviewLine::Change(row.id)));
        }
        lines
    }

    /// The line under the cursor, from 0: the last line if the cursor is past it. `None`
    /// if the review has no line.
    pub fn cursor_line(&self) -> Option<usize> {
        let count = self.lines().len();
        (count > 0).then(|| self.cursor.min(count - 1))
    }

    /// Moves the cursor with a key of the lines: ↑ and ↓ one line, Home and End to the
    /// first and the last line, Page Down to the next book and Page Up to the head of the
    /// book of the cursor, else of the book before. A review of 245 changes then takes one
    /// press for each book, not one for each change (`docs/ui/accessibility.md`, "The
    /// robots"). True if `key` is a key of the lines, also at the first or the last line. A
    /// key that does not move the cursor keeps [`Self::came_from`], so ↓ on the last line
    /// does not make the line say its book again.
    pub fn cursor_key(&mut self, key: &str) -> bool {
        let Some(at) = self.cursor_line() else {
            return false;
        };
        let lines = self.lines();
        let last = lines.len() - 1;
        let is_book = |line: &ReviewLine| matches!(line, ReviewLine::Book(_));
        let to = match key {
            "up" => at.saturating_sub(1),
            "down" => (at + 1).min(last),
            "home" => 0,
            "end" => last,
            "pagedown" => lines
                .iter()
                .enumerate()
                .skip(at + 1)
                .find(|(_, line)| is_book(line))
                .map_or(last, |(index, _)| index),
            "pageup" => lines[..at].iter().rposition(is_book).unwrap_or(0),
            _ => return false,
        };
        if to != at {
            self.came_from = Some(at);
        }
        self.cursor = to;
        true
    }

    /// The book of `line`.
    fn book_of(&self, line: ReviewLine) -> Option<BookId> {
        match line {
            ReviewLine::Book(book) => Some(book),
            ReviewLine::Change(id) => self
                .preview
                .rows
                .iter()
                .find(|row| row.id == id)
                .map(|row| row.book),
        }
    }

    /// True if the cursor is on a change that a key of the lines moved it to from a line of
    /// the same book: the reader heard the book on the line before. A change says its book
    /// only when the cursor comes to it from outside its book. Otherwise each change says
    /// its title, also right after the head of its own book, and a book with one change is
    /// heard twice (`docs/ui/accessibility.md`, "The robots").
    pub fn cursor_within_its_book(&self) -> bool {
        let lines = self.lines();
        let (Some(at), Some(from)) = (self.cursor_line(), self.came_from) else {
            return false;
        };
        let (Some(&now), Some(&before)) = (lines.get(at), lines.get(from)) else {
            return false;
        };
        at != from
            && matches!(now, ReviewLine::Change(_))
            && self.book_of(now).is_some()
            && self.book_of(now) == self.book_of(before)
    }

    /// True if `line` has a checkbox: a book with a change, or a change.
    pub fn line_checkable(&self, line: ReviewLine) -> bool {
        match line {
            ReviewLine::Book(book) => self.group_counts(book).1 > 0,
            ReviewLine::Change(id) => self
                .preview
                .rows
                .iter()
                .any(|row| row.id == id && self.checkable(row)),
        }
    }

    /// Puts the cursor on line `index` and ticks or unticks it: a book ticks or unticks all
    /// its changes. A line without a checkbox only takes the cursor.
    pub fn press_line(&mut self, index: usize) {
        let Some(line) = self.lines().get(index).copied() else {
            return;
        };
        if self.cursor != index {
            self.came_from = None;
        }
        self.cursor = index;
        if !self.line_checkable(line) {
            return;
        }
        match line {
            ReviewLine::Book(book) => self.toggle_group(book),
            ReviewLine::Change(id) => self.toggle_row(id),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GroupCheck {
    Off,
    On,
    Mixed,
}

pub fn apply_label(count: usize) -> String {
    match count {
        0 => ryn_text::text!("sync-state-apply").to_owned(),
        n => ryn_text::text!("sync-state-apply-changes", count = n),
    }
}

#[cfg(test)]
#[path = "state_card_hints_tests.rs"]
mod card_hints_tests;
#[cfg(test)]
#[path = "state_equal_rows_tests.rs"]
mod equal_rows_tests;
#[cfg(test)]
#[path = "state_keep_merge_tests.rs"]
mod keep_merge_tests;
#[cfg(test)]
#[path = "state_keep_unticked_tests.rs"]
mod keep_unticked_tests;
#[cfg(test)]
#[path = "state_kept_direction_tests.rs"]
mod kept_direction_tests;
#[cfg(test)]
#[path = "state_late_preview_tests.rs"]
mod late_preview_tests;
#[cfg(test)]
#[path = "state_options_before_load_tests.rs"]
mod options_before_load_tests;
#[cfg(test)]
#[path = "state_rename_and_eject_tests.rs"]
mod rename_and_eject_tests;
#[cfg(test)]
#[path = "state_review_book_line_tests.rs"]
mod review_book_line_tests;
#[cfg(test)]
#[path = "state_review_cursor_tests.rs"]
mod review_cursor_tests;
#[cfg(test)]
#[path = "state_same_device_tests.rs"]
mod same_device_tests;
#[cfg(test)]
#[path = "state_same_title_tests.rs"]
mod same_title_tests;
#[cfg(test)]
#[path = "state_stale_replies_tests.rs"]
mod stale_replies_tests;
#[cfg(test)]
#[path = "state_tests.rs"]
mod tests;
#[cfg(test)]
#[path = "state_turn_before_read_tests.rs"]
mod turn_before_read_tests;
