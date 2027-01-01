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
    AppliedSync, EjectNotice, ServiceRow, applied_message, device_card_line, device_card_spoken,
    device_menu_sync_line, eject_notice, maker_of, service_row,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DeviceOption {
    Kepub,
    KindlePersonalDocuments,
    KeepFinished,
    Merge,
}

#[derive(Debug, Clone, PartialEq)]
pub struct SyncLoadRequest {
    pub library: Option<LibraryId>,
    pub mount: Option<PathBuf>,
    pub key: Option<String>,
    pub seq: u64,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DeviceContentsRequest {
    pub library: LibraryId,
    pub seq: u64,
}

#[derive(Debug, Clone)]
pub struct SyncLoaded {
    pub counts: Option<(PathBuf, Result<SyncCounts, String>)>,
    pub options: Option<DeviceOptions>,
    pub recent: Vec<SyncRecord>,
    pub known: Vec<KnownDevice>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct EreadersChanged {
    pub load: SyncLoadRequest,
    pub contents: Option<DeviceContentsRequest>,
}

/// `None`: the backend could not read it, so the Sync screen keeps what it shows.
#[derive(Debug, Clone, Default)]
pub struct EreadersReloaded {
    pub known: Option<Vec<KnownDevice>>,
    pub contents: Option<DeviceContents>,
    pub counts: Option<(PathBuf, Result<SyncCounts, String>)>,
    pub options: Option<DeviceOptions>,
    pub recent: Option<Vec<SyncRecord>>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct DevicesApplied {
    pub alert_closed: bool,
    pub changed: bool,
    pub connected: bool,
}

#[derive(Debug, Clone, PartialEq)]
pub struct SyncPreviewRequest {
    pub library: LibraryId,
    pub device: PathBuf,
    pub direction: SyncDirection,
    pub options: Option<DeviceOptions>,
    pub key: Option<String>,
    pub review: Option<(bool, bool)>,
    pub device_seq: u64,
    pub seq: u64,
}

impl SyncPreviewRequest {
    pub fn options_over(&self, device: DeviceOptions) -> DeviceOptions {
        let mut options = device;
        if let Some((keep_finished, merge)) = self.review {
            options.skip_finished_when_reopened = keep_finished;
            options.merge = merge;
        }
        options
    }
}

#[derive(Debug, Clone)]
pub struct SyncPreviewReply {
    pub preview: SyncPreview,
    pub rows: Vec<BookRow>,
    pub options: DeviceOptions,
}

#[derive(Debug, Clone, PartialEq)]
pub struct ApplySyncRequest {
    pub library: LibraryId,
    pub preview: u64,
    pub choices: SyncChoices,
}

#[derive(Debug, Clone, PartialEq)]
pub struct AppliedSummary {
    pub direction: SyncDirection,
    pub changes: usize,
    pub unticked: usize,
    pub placed_highlights: u32,
    pub name: String,
    pub device: Option<PathBuf>,
    pub forward: Vec<String>,
    pub device_seq: u64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SyncApplied {
    pub refresh: bool,
    pub load_device_contents: bool,
    pub load_words: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ServiceSynced {
    pub refresh: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ConnectFinished {
    pub reload_libraries: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DeviceOptionsApplied {
    pub load_sync: bool,
}

#[derive(Debug, Clone, PartialEq)]
pub enum ServiceRequest {
    Sync { library: LibraryId, service: String },
    FinishConnect { service: String },
    BeginConnect { service: String },
    AddKey,
}

/// A device keeps its key at another path, and another device can come to its path.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DeviceIdentity {
    Key(String),
    /// A device that the app did not sync yet has no key.
    Mount(PathBuf),
}

impl DeviceIdentity {
    pub fn of(key: Option<&str>, mount: &Path) -> Self {
        match key {
            Some(key) => Self::Key(key.to_owned()),
            None => Self::Mount(mount.to_owned()),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EjectRequest {
    pub mount: PathBuf,
    pub name: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DeviceRename {
    pub key: String,
    pub name: String,
    pub old_name: String,
    pub old_custom_name: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DeviceOptionsRequest {
    pub key: Option<String>,
    pub options: DeviceOptions,
}

#[derive(Debug, Clone, Default)]
pub struct SyncState {
    pub services: Vec<ServiceInfo>,
    /// They can belong to another device than the one that shows: read them through
    /// [`SyncState::shown_options`].
    pub device_options: DeviceOptions,
    /// `Some(None)`: the defaults of Settings › E-readers. `None`: not loaded yet.
    pub options_of: Option<Option<String>>,
    /// Without a choice whose store is open. The counts that show are for these. `None`: the counts
    /// can be for older options.
    pub(crate) stored_options: Option<DeviceOptions>,
    pub devices: Vec<DeviceInfo>,
    pub device_contents: Option<DeviceContents>,
    pub contents_unread: bool,
    pub dialog: Option<SyncDialog>,
    pub(crate) reviews_asked: Asks,
    pub service_review: Option<super::ServiceReview>,
    pub(crate) service_previews_asked: Asks,
    pub only_on_device: bool,
    pub(crate) device_filter_ended: bool,
    pub connecting: Option<String>,
    pub counts: Option<(PathBuf, SyncCounts)>,
    pub(crate) count_failed: Option<(PathBuf, String)>,
    /// The counts skip the highlights whose place a sync finds, so these are from the last review.
    pub(crate) placed_highlights: Option<(PathBuf, u32)>,
    pub last: Option<AppliedSync>,
    pub recent: Vec<SyncRecord>,
    pub known: Vec<KnownDevice>,
    pub eject_alert: bool,
    pub(crate) ejecting: Option<PathBuf>,
    pub(crate) disconnect_alert: Option<(String, String)>,
    pub show_device_extras: bool,
    pub renaming: Option<String>,
    /// The keys that got a new name here. A late load can show an old name of them again.
    pub(crate) renamed: BTreeSet<String>,
    pub eject_offer: Option<String>,
    pub(crate) loads_asked: Asks,
    pub(crate) contents_asked: Asks,
    pub(crate) device_seq: u64,
}

impl SyncState {
    pub fn device_seq(&self) -> u64 {
        self.device_seq
    }

    pub fn counts_of(&self, mount: &Path) -> Option<SyncCounts> {
        self.counts
            .as_ref()
            .filter(|(m, _)| m == mount)
            .map(|(_, counts)| *counts)
    }

    pub fn count_failed_of(&self, mount: &Path) -> Option<&str> {
        self.count_failed
            .as_ref()
            .filter(|(m, _)| m == mount)
            .map(|(_, reason)| reason.as_str())
    }

    pub fn placed_highlights_of(&self, mount: &Path) -> u32 {
        self.placed_highlights
            .as_ref()
            .filter(|(m, _)| m == mount)
            .map_or(0, |(_, count)| *count)
    }

    /// Until the next load, the counts are from before the apply, and its card would show them as
    /// new changes.
    fn count_applied(&mut self, device: &Path, direction: SyncDirection, unticked: usize) {
        if direction == SyncDirection::FromDevice {
            self.placed_highlights = None;
        }
        let Some((_, counts)) = self.counts.as_mut().filter(|(mount, _)| mount == device) else {
            return;
        };
        let count = match direction {
            SyncDirection::FromDevice => &mut counts.from_device,
            SyncDirection::ToDevice => &mut counts.to_device,
        };
        count.changes = u32::try_from(unticked).unwrap_or(u32::MAX);
        count.books = count.books.min(count.changes);
    }

    /// `last` stays: it names its library, and shows again when its library does.
    pub(crate) fn clear_library(&mut self) {
        self.counts = None;
        self.count_failed = None;
        self.placed_highlights = None;
        self.recent.clear();
        self.device_contents = None;
        self.only_on_device = false;
        self.loads_asked.end_all();
        self.contents_asked.end_all();
        self.reviews_asked.end_all();
    }

    pub fn close_review(&mut self) -> Option<SyncDialog> {
        let dialog = self.dialog.take()?;
        self.reviews_asked.end_all();
        Some(dialog)
    }

    pub fn device(&self) -> Option<&DeviceInfo> {
        self.devices.first()
    }

    pub fn apply_options_of(&mut self, key: Option<&str>, options: DeviceOptions) -> bool {
        if self.shown_key() != key {
            return false;
        }
        self.device_options = options;
        self.stored_options = Some(options);
        self.options_of = Some(key.map(str::to_owned));
        true
    }

    /// At once, before its store ends: the next choice starts from it.
    pub fn show_choice(&mut self, chosen: &DeviceOptionsRequest) {
        if self.shown_key() == chosen.key.as_deref() && self.shown_options().is_some() {
            self.device_options = chosen.options;
        }
    }

    pub fn options_missed_a_choice(&mut self) {
        self.stored_options = None;
    }

    fn shown_key(&self) -> Option<&str> {
        self.device().and_then(|d| d.key.as_deref())
    }

    pub fn shown_options(&self) -> Option<DeviceOptions> {
        let loaded = self.options_of.as_ref()?;
        (loaded.as_deref() == self.shown_key()).then_some(self.device_options)
    }

    fn ejectable(&self) -> Option<&DeviceInfo> {
        self.device()
    }

    pub fn rename_target(&self) -> Option<&KnownDevice> {
        self.known_of(self.device()?)
    }

    pub fn renames(&self) -> bool {
        self.renaming.is_some()
            && self.renaming.as_deref() == self.rename_target().map(|k| k.key.as_str())
    }

    pub fn start_rename(&mut self) -> Option<String> {
        let (key, name) = self
            .rename_target()
            .map(|k| (k.key.clone(), k.name.clone()))?;
        self.renaming = Some(key);
        Some(name)
    }

    pub fn cancel_rename(&mut self) {
        self.renaming = None;
    }

    pub fn rename_request(&mut self, name: &str) -> Option<DeviceRename> {
        let key = self.renaming.take()?;
        let name = name.trim();
        let known = self.known.iter_mut().find(|k| k.key == key)?;
        if name.is_empty() || (known.name == name && !self.renamed.contains(&key)) {
            return None;
        }
        self.renamed.insert(key.clone());
        let name = name.to_owned();
        Some(DeviceRename {
            key,
            old_name: std::mem::replace(&mut known.name, name.clone()),
            old_custom_name: known.custom_name.replace(name.clone()),
            name,
        })
    }

    pub fn registered(&self) -> Option<&RegisteredDevice> {
        let device = self.device()?;
        self.device_contents
            .as_ref()
            .and_then(|c| c.registered.as_ref())
            .filter(|r| is_record_of(device, &r.key))
    }

    pub fn known_of(&self, device: &DeviceInfo) -> Option<&KnownDevice> {
        self.known.iter().find(|k| is_record_of(device, &k.key))
    }

    fn mark_connected(&mut self) {
        mark_connected(&mut self.known, &self.devices);
    }

    pub fn ask_disconnect(&mut self, service: &ServiceInfo) {
        self.disconnect_alert = Some((service.id.clone(), service.name.clone()));
    }

    pub fn disconnect_alert_text(&self) -> Option<(String, String, &'static str)> {
        let (_, name) = self.disconnect_alert.as_ref()?;
        Some(crate::settings::state::disconnect_service_alert(name))
    }

    pub fn cancel_disconnect(&mut self) {
        self.disconnect_alert = None;
    }

    pub fn confirm_disconnect(&mut self) -> Option<String> {
        self.disconnect_alert.take().map(|(id, _)| id)
    }

    pub fn service_row(
        &self,
        service: &ServiceInfo,
        now: Timestamp,
        offset_at: fn(i64) -> i64,
    ) -> ServiceRow {
        let connecting = self.connecting.as_deref() == Some(service.id.as_str());
        service_row(service, connecting, now, offset_at)
    }

    pub fn dialog_maker(&self) -> String {
        let mount = self.dialog.as_ref().and_then(|d| d.device.as_ref());
        self.devices
            .iter()
            .find(|d| Some(&d.mount_point) == mount)
            .map_or_else(|| ryn_text::text!("sync-device").to_owned(), maker_of)
    }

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

    /// Turns only the tabs: draw one frame, then call [`Self::finish_turn`] for the lines. If the
    /// focus moves to the tab in the same tree update as 245 new lines, Orca names the tab 3.6
    /// seconds late.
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

    /// Without this turn before the read, Orca says only "Reading the device…" and not the tab.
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

    fn end_read_of(&mut self, failed: &SyncPreviewRequest) {
        if !self.reviews_asked.is_latest(failed.seq) {
            return;
        }
        let Some(dialog) = self.dialog.as_mut() else {
            return;
        };
        if dialog.reads_tab() && dialog.turning == Some(failed.direction) {
            dialog.turning = None;
        }
        if dialog.preview.direction == failed.direction {
            dialog.reads_again = false;
        } else if let Some(kept) = dialog.kept.as_mut() {
            kept.reads_again = false;
        }
    }

    pub fn finish_turn(&mut self) -> bool {
        let Some(direction) = self.dialog.as_ref().and_then(SyncDialog::turning_to_kept) else {
            return false;
        };
        if let Some(dialog) = self.dialog.as_mut() {
            dialog.turning = None;
        }
        self.show_kept_direction(direction)
    }

    pub fn keep_finished_preview_request(
        &mut self,
        library: Option<LibraryId>,
    ) -> Option<SyncPreviewRequest> {
        let dialog = self.dialog.as_ref().filter(|d| !d.reads_again)?;
        let device = dialog.device.clone()?;
        let review = (!dialog.keep_finished, dialog.merge);
        let request = self.preview_of(library, device, dialog.preview.direction, Some(review))?;
        if let Some(dialog) = self.dialog.as_mut() {
            dialog.reads_again = true;
        }
        Some(request)
    }

    /// If the books of the same device left the screen until the next load, a screen reader would
    /// lose the focus on "Show" to the window.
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
            self.count_failed = None;
            self.placed_highlights = None;
            self.last = None;
            self.dialog = None;
            self.loads_asked.end_all();
            self.contents_asked.end_all();
            self.drop_device_contents();
            self.show_device_extras = false;
        }
        self.devices = devices;
        self.mark_connected();
        true
    }

    fn drop_device_contents(&mut self) {
        self.device_contents = None;
        self.device_filter_ended |= std::mem::take(&mut self.only_on_device);
    }

    pub fn waiting_for_eject(&self) -> u32 {
        self.device_contents.as_ref().map_or(0, |c| c.not_yet_added)
    }

    pub fn shares_no_book(&self) -> bool {
        self.device().is_some_and(DeviceInfo::readable)
            && !self.contents_unread
            && self
                .device_contents
                .as_ref()
                .is_some_and(|c| c.in_library.is_empty())
    }

    pub fn card_line(&self, device: &DeviceInfo) -> String {
        let counts = self.counts_of(&device.mount_point);
        let not_in_library = self.not_in_library();
        let nothing_to_do = counts.is_some_and(|c| c.total() == 0) && not_in_library == 0;
        if device.readable()
            && nothing_to_do
            && (self.waiting_for_eject() > 0
                || self.shares_no_book()
                || self.placed_highlights_of(&device.mount_point) > 0)
        {
            return ryn_text::text!("sync-rules-connected").to_owned();
        }
        device_card_line(device.needs_access, counts, not_in_library)
    }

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

    pub fn menu_sync_line(&self) -> String {
        let mount = self.device().map(|d| &d.mount_point);
        let counts = mount.and_then(|m| self.counts_of(m));
        let finds_places = mount.is_some_and(|m| self.placed_highlights_of(m) > 0);
        let agrees = !self.shares_no_book() && !finds_places;
        device_menu_sync_line(counts.filter(|c| c.total() > 0 || agrees))
    }

    fn not_in_library(&self) -> usize {
        self.device_contents
            .as_ref()
            .map_or(0, |c| c.not_in_library.len())
    }

    pub fn device_adding_books(&self) -> bool {
        self.device_contents
            .as_ref()
            .is_some_and(DeviceContents::adding_books)
    }

    pub fn device_books_to_add(&self) -> u32 {
        self.device_contents
            .as_ref()
            .map_or(0, DeviceContents::books_to_add)
    }

    pub fn review_waits(&self) -> Option<EjectNotice> {
        let dialog = self.dialog.as_ref()?;
        let shown = self.device().map(|d| &d.mount_point);
        let waits = dialog.preview.direction == SyncDirection::ToDevice
            && dialog.change_count() > 0
            && dialog.device.as_ref() == shown
            && self.device_adding_books();
        waits.then(|| eject_notice(self.device_books_to_add(), &self.dialog_maker()))
    }

    pub fn can_apply_review(&self) -> bool {
        self.review_waits().is_none() && self.dialog.as_ref().is_some_and(SyncDialog::can_apply)
    }

    pub fn on_device(&self, book: BookId) -> bool {
        self.device_contents
            .as_ref()
            .is_some_and(|c| c.in_library.binary_search(&book).is_ok())
    }

    pub fn apply_detected_devices(
        &mut self,
        found: Vec<DeviceInfo>,
        first: bool,
    ) -> DevicesApplied {
        let new = found
            .iter()
            .any(|d| !self.devices.iter().any(|o| o.mount_point == d.mount_point));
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

    pub fn device_contents_request(
        &mut self,
        library: Option<LibraryId>,
    ) -> Option<DeviceContentsRequest> {
        let seq = self.contents_asked.ask();
        let readable = self.device().is_some_and(|d| d.readable());
        match library {
            Some(library) if readable => Some(DeviceContentsRequest { library, seq }),
            _ => {
                self.drop_device_contents();
                None
            }
        }
    }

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

    pub fn shows_contents_error(&self, asked: &DeviceContentsRequest, error: &ApiError) -> bool {
        error.kind != ErrorKind::NotConnected
            && self.device().is_some()
            && self.contents_asked.is_latest(asked.seq)
    }

    pub fn load_request(&mut self, library: Option<LibraryId>) -> SyncLoadRequest {
        self.count_failed = None;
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

    pub fn is_last_load(&self, asked: &SyncLoadRequest) -> bool {
        self.loads_asked.is_latest(asked.seq)
    }

    fn apply_parts(&mut self, asked: &SyncLoadRequest, loaded: EreadersReloaded) {
        if !self.is_last_load(asked) {
            return;
        }
        if let Some((mount, counts)) = loaded.counts
            && self.device().is_some_and(|d| d.mount_point == mount)
        {
            match counts {
                Ok(counts) => self.counts = Some((mount, counts)),
                Err(reason) => {
                    self.counts = None;
                    self.count_failed = Some((mount, reason));
                }
            }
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

    pub fn apply_preview(&mut self, reply: SyncPreviewReply, device: PathBuf) {
        if reply.preview.direction == SyncDirection::FromDevice {
            self.placed_highlights = Some((device.clone(), reply.preview.placed_highlights));
        }
        let mut dialog = SyncDialog::new(reply.preview).with_options(reply.options);
        if let Some(mut open) = self
            .dialog
            .take()
            .filter(|open| open.device.as_ref() == Some(&device))
        {
            if open.preview.direction == dialog.preview.direction {
                dialog.keep_choices_of(&open);
                dialog.kept = open.kept.take();
                dialog.turning = open.turning;
            } else {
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

    pub fn apply_sync_request(
        &mut self,
        library: Option<LibraryId>,
    ) -> Option<(ApplySyncRequest, AppliedSummary)> {
        let waits = |d: &SyncDialog| d.reads_again || d.tab_direction() != d.preview.direction;
        if self.dialog.as_ref().is_some_and(waits) || self.review_waits().is_some() {
            return None;
        }
        let (Some(library), Some(dialog)) = (library, self.close_review()) else {
            return None;
        };
        let changes = dialog.selected_count();
        let summary = AppliedSummary {
            direction: dialog.preview.direction,
            changes,
            unticked: dialog.change_count() - changes,
            placed_highlights: dialog.preview.placed_highlights,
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

    pub fn apply_services(&mut self, services: Vec<ServiceInfo>) {
        end_finished_start(&mut self.connecting, &services);
        self.services = services;
    }

    pub fn apply_service_key_changed(&mut self, service: &str) {
        end_start_of(&mut self.connecting, service);
    }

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

    pub fn open_goodreads_import(&mut self, library: LibraryId, library_name: String) {
        let seq = self.service_previews_asked.ask();
        self.service_review = Some(super::ServiceReview::new_import(library, library_name, seq));
    }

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
            seq: review.seq,
        })
    }

    pub fn close_service_review(&mut self) -> bool {
        if self.service_review.as_ref().is_some_and(|r| r.is_syncing()) {
            return false;
        }
        self.service_review.take().is_some()
    }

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
            seq: review.seq,
        })
    }

    fn syncing_review(&mut self, seq: u64) -> Option<&mut super::ServiceReview> {
        self.service_review
            .as_mut()
            .filter(|r| r.seq == seq && r.is_syncing())
    }

    pub fn start_eject(&mut self) -> bool {
        let writing = self.ejectable().is_some_and(|d| d.writing);
        if writing {
            self.eject_alert = true;
        }
        writing
    }

    pub fn identity_at(&self, mount: &Path) -> DeviceIdentity {
        let device = self.devices.iter().find(|d| d.mount_point == mount);
        DeviceIdentity::of(device.and_then(|d| d.key.as_deref()), mount)
    }

    pub fn eject_request(&self) -> Option<EjectRequest> {
        let device = self.ejectable()?;
        Some(EjectRequest {
            mount: device.mount_point.clone(),
            name: crate::sync::device_name(device, self.registered(), self.known_of(device)),
        })
    }

    pub fn ejects(&self) -> bool {
        self.ejecting.is_some()
            && self.ejecting.as_ref() == self.ejectable().map(|d| &d.mount_point)
    }

    pub(crate) fn busy_line<'a>(&self, busy: &'a str) -> &'a str {
        let waits = |d: &DeviceInfo| d.writing && self.ejecting.as_ref() == Some(&d.mount_point);
        if busy == ryn_text::text!("sync-screen-ejecting-the-device")
            && self.devices.iter().any(waits)
        {
            return ryn_text::text!("sync-screen-ejecting-after-the-write");
        }
        busy
    }

    pub fn begin_eject(&mut self) -> Option<EjectRequest> {
        if self.ejects() {
            return None;
        }
        let request = self.eject_request()?;
        self.ejecting = Some(request.mount.clone());
        Some(request)
    }

    pub fn end_eject(&mut self, mount: &Path) {
        if self.ejecting.as_deref() == Some(mount) {
            self.ejecting = None;
        }
    }

    pub fn options_note(&self) -> Option<&'static str> {
        if self.device()?.key.is_some() {
            return None;
        }
        Some(ryn_text::text!("sync-screen-options-before-first-sync"))
    }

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
    /// This filter turned "Group series" off (`list_query`), so the groups need a new list.
    pub fn device_filter_ended(&mut self) -> bool {
        std::mem::take(&mut self.sync.device_filter_ended) && self.appearance.group_series
    }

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
                    self.notices.failure(error, |reason| {
                        ryn_text::text!("import-device-not-loaded", reason = reason)
                    });
                }
            }
        }
    }

    pub fn sync_library_name(&self) -> String {
        self.library.current_library().map_or_else(
            || ryn_text::text!("sync-this-library").to_owned(),
            |l| l.name.clone(),
        )
    }

    /// The tabs stay where the user turned them during the read: "Apply" is under the pointer, and
    /// must not change its direction.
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

    pub fn apply_sync_preview_reply(
        &mut self,
        asked: &SyncPreviewRequest,
        reply: ryn_api::ApiResult<SyncPreviewReply>,
    ) {
        match reply {
            Ok(reply) => self.apply_sync_preview(asked, reply),
            Err(error) => {
                self.sync.end_read_of(asked);
                self.notices.failure(error, |reason| {
                    ryn_text::text!("sync-changes-not-loaded", reason = reason)
                });
            }
        }
    }

    pub fn applied_sync(&self, mount: &Path) -> Option<&AppliedSync> {
        self.sync
            .last
            .as_ref()
            .filter(|s| s.device == mount && self.library.current.as_ref() == Some(&s.library))
    }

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
            summary.placed_highlights,
            &summary.name,
            report.backup.is_some().then_some(kind),
            report.notice.as_deref(),
        ));
        if let Some(device) = summary.device
            && summary.device_seq == self.sync.device_seq
        {
            self.sync
                .count_applied(&device, summary.direction, summary.unticked);
            self.sync.last = Some(AppliedSync {
                library: library.clone(),
                device,
                direction: summary.direction,
                changes: summary.changes,
                unticked: summary.unticked,
                placed_highlights: summary.placed_highlights,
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

    pub fn apply_goodreads_import(&mut self, seq: u64, report: ServiceSyncReport) -> ServiceSynced {
        if let Some(review) = self.sync.syncing_review(seq) {
            review.phase = super::service_review::ServicePhase::Done(review.summary(&report));
        } else {
            self.notices.info(ryn_text::text!(
                "import-goodreads-state-imported",
                count = report.pulled.len()
            ));
        }
        ServiceSynced { refresh: true }
    }

    pub fn apply_service_sync_failed(&mut self, seq: u64, message: String) {
        if let Some(review) = self.sync.syncing_review(seq) {
            review.phase = super::service_review::ServicePhase::Reviewing;
        }
        self.notices.error(message);
    }

    pub fn apply_service_sync(&mut self, seq: u64, report: ServiceSyncReport) -> ServiceSynced {
        if let Some(review) = self.sync.syncing_review(seq) {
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

    pub fn apply_connect_failed(&mut self, service: &str, error: ApiError) {
        end_refused_start(&mut self.sync.connecting, service, &error);
        self.notices.failure(error, |reason| {
            ryn_text::text!("sync-service-not-connected", reason = reason)
        });
    }

    pub fn apply_connect_begun(&mut self, service: String) {
        self.sync.connecting = Some(service);
        self.notices.info(ryn_text::text!(
            "sync-state-allow-access-browser-then-click"
        ));
    }

    pub fn apply_rename_failed(&mut self, asked: &DeviceRename, error: ApiError) {
        let known = self.sync.known.iter_mut().find(|k| k.key == asked.key);
        if let Some(known) = known.filter(|k| k.name == asked.name) {
            known.name = asked.old_name.clone();
            known.custom_name = asked.old_custom_name.clone();
        }
        self.notices.error(error.message);
    }

    pub fn apply_service_disconnected(&mut self, services: Vec<ServiceInfo>) {
        self.sync.services = services;
        self.notices
            .info(ryn_text::text!("sync-state-disconnected"));
    }

    pub fn shows_sync_on_connect(&self, action: OnDeviceConnect) -> bool {
        action == OnDeviceConnect::ShowSync && self.screen != Screen::Sync
    }

    pub fn offer_eject(&mut self, copied: bool) -> bool {
        self.sync.eject_offer = if copied && self.sync.ejectable().is_some() {
            self.notices.message.clone()
        } else {
            None
        };
        self.sync.eject_offer.is_some()
    }

    pub fn eject_offered(&self) -> bool {
        !self.notices.is_error
            && self.sync.eject_offer.is_some()
            && self.sync.eject_offer == self.notices.message
            && self.sync.ejectable().is_some()
    }

    pub fn apply_ejected(&mut self, name: &str, devices: Vec<DeviceInfo>) -> bool {
        self.notices
            .info(ryn_text::text!("sync-state-ejected", name = name));
        self.sync.set_devices(devices)
    }
}

/// The backend gives `NotConnected` if the service refused the access, and `Invalid` if the start of
/// the connection is gone. After each other error, the same start can still finish.
pub(crate) fn end_refused_start(connecting: &mut Option<String>, service: &str, error: &ApiError) {
    if matches!(error.kind, ErrorKind::NotConnected | ErrorKind::Invalid) {
        end_start_of(connecting, service);
    }
}

pub(crate) fn end_finished_start(connecting: &mut Option<String>, services: &[ServiceInfo]) {
    for service in services.iter().filter(|s| s.connected) {
        end_start_of(connecting, &service.id);
    }
}

pub(crate) fn end_start_of(connecting: &mut Option<String>, service: &str) {
    if connecting.as_deref() == Some(service) {
        *connecting = None;
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ReviewLine {
    Book(BookId),
    Change(u32),
}

/// The mount point alone does not tell: every Kindle mounts at `/Volumes/Kindle` and every Kobo at
/// `/Volumes/KOBOeReader`. A device gets its ID at its first sync or send, so an ID that comes is
/// the same device. An ID that goes is another device: a factory reset makes a new one.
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

fn is_record_of(device: &DeviceInfo, key: &str) -> bool {
    device.key.as_deref() == Some(key)
}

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
    pub cursor: usize,
    pub came_from: Option<usize>,
    /// Without it, each arrow key on the tabs reads the device again, and a screen reader says
    /// "Reading the device" before the name of the tab. The backend keeps the last preview of each
    /// direction, so "Apply" of a kept review applies.
    pub kept: Option<Box<SyncDialog>>,
    pub turning: Option<SyncDirection>,
    /// The backend drops this preview when the read ends, so "Apply" of it would fail.
    pub reads_again: bool,
}

fn equal_rows(preview: &SyncPreview) -> HashMap<(BookId, &SyncItem), Vec<u32>> {
    let mut equal: HashMap<_, Vec<u32>> = HashMap::new();
    for row in &preview.rows {
        equal.entry((row.book, &row.item)).or_default().push(row.id);
    }
    equal
}

impl SyncDialog {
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
            reads_again: false,
        }
    }

    pub fn can_apply(&self) -> bool {
        !self.waits_for_read() && (self.selected_count() > 0 || self.preview.placed_highlights > 0)
    }

    pub fn waits_for_read(&self) -> bool {
        self.reads_again || self.reads_tab()
    }

    pub fn tab_direction(&self) -> SyncDirection {
        self.turning.unwrap_or(self.preview.direction)
    }

    pub fn kept_of(&self, direction: SyncDirection) -> bool {
        self.kept
            .as_ref()
            .is_some_and(|k| k.preview.direction == direction && k.device == self.device)
    }

    pub fn turning_to_kept(&self) -> Option<SyncDirection> {
        self.turning.filter(|direction| self.kept_of(*direction))
    }

    pub fn reads_tab(&self) -> bool {
        self.turning
            .is_some_and(|direction| !self.kept_of(direction))
    }

    pub fn with_options(mut self, options: DeviceOptions) -> SyncDialog {
        self.merge = options.merge;
        self.keep_finished = options.skip_finished_when_reopened;
        self
    }

    /// The user can change the merge option while the device is read, and the new preview has the
    /// old one: "Apply" would delete highlights that the user chose to keep.
    /// The backend numbers the rows of each preview anew, so the IDs do not match. If the counts of
    /// equal rows differ, nothing says which row is which: all are unticked if one was.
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

    pub fn cursor_line(&self) -> Option<usize> {
        let count = self.lines().len();
        (count > 0).then(|| self.cursor.min(count - 1))
    }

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

    /// A change says its book only when the cursor comes from outside the book. Otherwise a screen
    /// reader says the title with each change.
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
#[path = "state_apply_during_read_tests.rs"]
mod apply_during_read_tests;
#[cfg(test)]
#[path = "state_card_hints_tests.rs"]
mod card_hints_tests;
#[cfg(test)]
#[path = "state_count_failed_tests.rs"]
mod count_failed_tests;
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
#[path = "state_new_changes_after_apply_tests.rs"]
mod new_changes_after_apply_tests;
#[cfg(test)]
#[path = "state_options_before_load_tests.rs"]
mod options_before_load_tests;
#[cfg(test)]
#[path = "state_placed_highlights_tests.rs"]
mod placed_highlights_tests;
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
