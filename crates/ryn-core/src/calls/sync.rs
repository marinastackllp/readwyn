//! The area trait `SyncCalls` of [`ryn_api::Backend`] for [`Core`].

use crate::*;

impl SyncCalls for Core {
    fn detect_device(&self) -> ApiResult<Option<DeviceInfo>> {
        Ok(self.detect_devices()?.into_iter().next())
    }

    fn send_to_device(&self, library: &LibraryId, books: &[BookId]) -> ApiResult<SendReport> {
        self.send_to_mounted_device(library, books, self.device_sync().first_ereader()?.mount())
    }

    fn send_to_mounted_device(
        &self,
        library: &LibraryId,
        books: &[BookId],
        device: &std::path::Path,
    ) -> ApiResult<SendReport> {
        self.send_to_device_at(library, books, device, &self.options_of_mount(device)?)
    }

    /// The connected e-readers, by mount point.
    fn detect_devices(&self) -> ApiResult<Vec<DeviceInfo>> {
        // The MTP devices that connected or left since the last check (`crate::mtp`).
        self.device_sync().mtp_detect();
        let mut devices: Vec<DeviceInfo> = self
            .device_sync()
            .ereaders()
            .into_iter()
            .map(|d| self.device_sync().device_info(d))
            .collect();
        devices.extend(self.device_sync().mtp_blocked());
        Ok(devices)
    }

    fn preview_device_sync(
        &self,
        library: &LibraryId,
        device: &std::path::Path,
        direction: SyncDirection,
    ) -> ApiResult<SyncPreview> {
        self.device_sync().preview_sync(library, device, direction)
    }

    fn apply_device_sync(
        &self,
        library: &LibraryId,
        preview: u64,
        choices: &SyncChoices,
    ) -> ApiResult<SyncReport> {
        let mount = self.device_sync_fields.pending_mount(preview);
        let report = self.device_sync().apply_sync(library, preview, choices);
        match mount {
            Some(mount) => self.device_sync().on_device(&mount, report),
            None => report,
        }
    }

    fn device_books(&self, library: &LibraryId) -> ApiResult<DeviceContents> {
        self.mounted_device_books(library, self.device_sync().first_ereader()?.mount())
    }

    fn mounted_device_books(&self, library: &LibraryId, at: &Path) -> ApiResult<DeviceContents> {
        self.device_sync().device_books_at(library, at)
    }

    fn device_book_matches(
        &self,
        library: &LibraryId,
        device: &str,
        books: &[ryn_api::DeviceBookFacts],
    ) -> ApiResult<Vec<bool>> {
        self.device_sync().book_matches(library, device, books)
    }

    fn device_import_books(
        &self,
        library: &LibraryId,
        device: &std::path::Path,
    ) -> ApiResult<ryn_api::DeviceImportBooks> {
        self.device_sync().import_books(device, &|key, books| {
            self.device_book_matches(library, key, books)
        })
    }

    fn device_import_looks(
        &self,
        device: &std::path::Path,
        keys: &[String],
    ) -> ApiResult<Vec<ryn_api::DeviceImportLook>> {
        self.device_sync().import_looks_with_covers(device, keys)
    }

    fn import_device_books(
        &self,
        library: &LibraryId,
        device: &std::path::Path,
        keys: &[String],
    ) -> ApiResult<ryn_api::DeviceImportReport> {
        self.device_sync()
            .import_as_job(library, device, keys, &|files| {
                self.add_books(library, files)
            })
    }

    fn device_options(&self) -> ApiResult<DeviceOptions> {
        Ok(config::Settings::read(&self.paths)?.device)
    }

    fn set_device_options(&self, options: DeviceOptions) -> ApiResult<()> {
        config::Settings::update_set(&self.paths, &["/device".to_owned()], |settings| {
            settings.device = options;
            Ok(())
        })
    }

    fn sync_counts(
        &self,
        library: &LibraryId,
        device: &std::path::Path,
    ) -> ApiResult<ryn_api::SyncCounts> {
        let options = self.options_of_mount(device)?;
        self.sync_counts_with(library, device, &options)
    }

    fn preview_device_sync_with(
        &self,
        library: &LibraryId,
        device: &std::path::Path,
        direction: SyncDirection,
        options: &DeviceOptions,
    ) -> ApiResult<SyncPreview> {
        self.preview_sync_with(library, device, direction, options)
    }

    fn eject_device(&self, device: &std::path::Path) -> ApiResult<()> {
        self.device_sync().eject(device)
    }

    fn recent_syncs(&self, library: &LibraryId, limit: u32) -> ApiResult<Vec<ryn_api::SyncRecord>> {
        self.device_sync().recent_syncs_of(library, limit)
    }

    fn known_devices(&self) -> ApiResult<Vec<ryn_api::KnownDevice>> {
        let mut known = self.device_sync().known_devices_of_libraries()?;
        self.mark_connected(&mut known);
        Ok(known)
    }

    fn rename_device(&self, key: &str, name: Option<&str>) -> ApiResult<()> {
        self.device_sync().rename_device_in_libraries(key, name)
    }

    fn forget_device(&self, key: &str) -> ApiResult<()> {
        self.device_sync().forget_device_in_libraries(key)?;
        self.forget_device_options(key)
    }

    fn device_options_for(&self, key: &str) -> ApiResult<DeviceOptions> {
        self.device_sync().options_for(key)
    }

    fn set_device_options_for(&self, key: &str, options: DeviceOptions) -> ApiResult<()> {
        self.device_sync().set_options_for(key, options)
    }

    fn on_device_connect(&self) -> ApiResult<ryn_api::OnDeviceConnect> {
        self.device_sync().connect_action()
    }

    fn set_on_device_connect(&self, action: ryn_api::OnDeviceConnect) -> ApiResult<()> {
        self.device_sync().set_connect_action(action)
    }

    fn device_files(
        &self,
        library: &LibraryId,
        book: BookId,
    ) -> ApiResult<Vec<ryn_api::DeviceFile>> {
        let paths = self.book_device_paths(library, book)?;
        Ok(self.device_files_of(&paths))
    }

    fn remove_from_device(
        &self,
        library: &LibraryId,
        book: BookId,
        device: &std::path::Path,
    ) -> ApiResult<()> {
        self.remove_from_device_at(library, book, device)
    }

    fn device_backups_folder(&self) -> ApiResult<PathBuf> {
        self.device_sync().backups_folder()
    }

    fn device_backups(&self) -> ApiResult<Vec<ryn_api::DeviceBackup>> {
        self.device_sync().device_backups_of()
    }

    fn restore_device_backup(
        &self,
        device: &std::path::Path,
        backup: &str,
    ) -> ApiResult<ryn_api::RestoreReport> {
        self.device_sync().restore_device_backup_at(device, backup)
    }

    fn services(&self) -> ApiResult<Vec<ServiceInfo>> {
        sync::services(self)
    }

    fn begin_connect(&self, service: &str) -> ApiResult<AuthStart> {
        sync::begin_connect(self, service)
    }

    fn finish_connect(&self, service: &str) -> ApiResult<()> {
        sync::finish_connect(self, service)
    }

    fn disconnect_service(&self, service: &str) -> ApiResult<()> {
        sync::disconnect_service(self, service)
    }

    fn set_service_key(&self, service: &str, key: &ServiceKey) -> ApiResult<()> {
        sync::set_service_key(self, service, key)
    }

    fn remove_service_key(&self, service: &str) -> ApiResult<()> {
        sync::remove_service_key(self, service)
    }

    fn preview_service_sync(
        &self,
        library: &LibraryId,
        service: &str,
    ) -> ApiResult<ServiceSyncPreview> {
        sync::preview_service_sync(self, library, service)
    }

    fn sync_service(
        &self,
        library: &LibraryId,
        service: &str,
        changes: &[ServiceChange],
    ) -> ApiResult<ServiceSyncReport> {
        sync::sync_service(self, library, service, changes)
    }

    fn preview_goodreads_import(
        &self,
        library: &LibraryId,
        export: &str,
    ) -> ApiResult<ryn_api::GoodreadsImportPreview> {
        sync::preview_goodreads_import(self, library, export)
    }

    fn import_goodreads(
        &self,
        library: &LibraryId,
        export: &str,
        changes: &[ServiceChange],
    ) -> ApiResult<ServiceSyncReport> {
        sync::import_goodreads(self, library, export, changes)
    }

    fn send_service_progress(
        &self,
        library: &LibraryId,
        service: &str,
        book: BookId,
    ) -> ApiResult<ServiceProgressSent> {
        sync::send_service_progress(self, library, service, book)
    }
}
