//! The calls of [`Server`]: the answer to a call of a session, and its route to the core.

use super::*;

impl Server {
    /// Gives `watch` each call of a Mac or of the app before the server answers it. Tests
    /// use it to count the calls that one action of a client makes.
    #[doc(hidden)]
    pub fn watch_calls(&self, watch: impl Fn(&Call) + Send + Sync + 'static) {
        *self.call_watch.lock() = Some(Box::new(watch));
    }

    /// The answer to `call` of `session`. A paired Mac names each file of this computer by
    /// its wire name, in its calls and in the replies: only the data folder of a library
    /// goes to an Admin Mac as it is.
    pub(super) fn answer(
        self: &Arc<Self>,
        session: &Session,
        call: Call,
        body: &mut dyn Read,
        len: u64,
    ) -> Answer {
        let Some(mac) = session.mac.as_deref() else {
            return self.answer_call(session, call, body, len);
        };
        // The level of the Mac decides if a library has its data folder (`answer_call`).
        let keeps_folders = matches!(
            call,
            Call::Libraries | Call::CreateLibrary { .. } | Call::RenameLibrary { .. }
        );
        let mut libraries = self.core.libraries().unwrap_or_default();
        let call = self.wire_names(mac, &libraries).call_from_wire(call);
        let (reply, file) = self.answer_call(session, call, body, len);
        // A library that the call made or deleted has its roots too.
        for library in self.core.libraries().unwrap_or_default() {
            if !libraries.iter().any(|known| known.id == library.id) {
                libraries.push(library);
            }
        }
        let names = self.wire_names(mac, &libraries);
        let reply = match reply {
            RawReply::Ok(value) if keeps_folders => RawReply::Ok(value),
            RawReply::Ok(value) => RawReply::Ok(names.value_to_wire(value)),
            RawReply::Err(error) => RawReply::Err(names.error_to_wire(error)),
        };
        (reply, file)
    }

    fn answer_call(
        self: &Arc<Self>,
        session: &Session,
        call: Call,
        body: &mut dyn Read,
        len: u64,
    ) -> Answer {
        if let Some(watch) = &*self.call_watch.lock() {
            watch(&call);
        }
        // Another Mac (a session with a Mac ID) keeps no connection while Readwyn server is
        // off; the app of this Mac does.
        let shared = session.mac.is_none() || self.config().enabled;
        if !self.holds_libraries() || !shared {
            return (
                RawReply::Err(ApiError::new(
                    ErrorKind::Network,
                    text!("server-stopped-sharing", name = self.name.as_str()),
                )),
                None,
            );
        }
        let Some(level) = self.level_of(session) else {
            return (RawReply::Err(self.removed()), None);
        };
        // The error goes to the paired Mac, which reads "this Mac" as itself: it names the
        // computer of the server.
        if session.mac.is_some() && call.local_only() {
            return (
                RawReply::Err(forbidden(text!(
                    "server-only-the-app",
                    name = self.name.as_str()
                ))),
                None,
            );
        }
        if level < call.level() {
            return (
                RawReply::Err(forbidden(text!(
                    "server-level-too-low",
                    level = level.to_string(),
                    name = self.name.as_str(),
                    needed = call.level().to_string()
                ))),
                None,
            );
        }
        let call = match &session.mac {
            Some(mac) => match self.answer_mac(mac, level, call, body, len) {
                ControlFlow::Break(answer) => return answer,
                ControlFlow::Continue(unchanged) => unchanged,
            },
            None => call,
        };
        // A request to show names files of this Mac: a paired Mac does not read it.
        if session.mac.is_some() && matches!(call, Call::ServerStatus) {
            let mut status = self.status();
            status.show = None;
            return ok(status);
        }
        // The data folder of a library is a path of the owner's Mac: only an Admin Mac
        // gets it.
        if matches!(call, Call::Libraries) && session.mac.is_some() && level < Level::Admin {
            let libraries = self.core.libraries().map(|libraries| {
                libraries
                    .into_iter()
                    .map(ryn_api::LibraryInfo::without_path)
                    .collect::<Vec<_>>()
            });
            return reply(libraries);
        }
        // A Guest Mac saves no reading data, and the 3D library shows it none
        // (`docs/information/server.md`, "What a level can see and do").
        if let Call::Library3dBooks { library } = &call
            && level < Level::Reading
        {
            let books = self.core.library_3d_books(library).map(|books| {
                books
                    .into_iter()
                    .map(ryn_api::Library3dBook::without_reading)
                    .collect::<Vec<_>>()
            });
            return reply(books);
        }
        if let Call::SeriesPage { library, series } = &call
            && level < Level::Reading
        {
            let page = self.core.series_page(library, series);
            return reply(page.map(ryn_api::SeriesPage::without_reading));
        }
        // The book screen of a Guest Mac shows no reading values: the server sends none.
        if let Call::Book { library, book } = &call
            && level < Level::Reading
        {
            return reply(
                self.core
                    .book(library, *book)
                    .map(ryn_api::BookDetail::without_reading),
            );
        }
        if let Call::ListBooks { library, query } = &call
            && level < Level::Reading
        {
            let rows = self.core.list_books(library, query).map(|mut rows| {
                for row in &mut rows {
                    row.last_read = None;
                    row.reviewed = false;
                    if let Some(group) = row.series_group.as_mut() {
                        group.read = None;
                        for row in &mut group.rows {
                            row.last_read = None;
                            row.reviewed = false;
                        }
                    }
                }
                rows
            });
            return reply(rows);
        }
        self.dispatch_with(call, body)
    }

    /// Answers the calls of paired Mac `mac` that depend on the Mac: its level, its
    /// uploads, the devices that it uploaded, and its reading sessions. Any other call
    /// comes back unchanged.
    fn answer_mac(
        self: &Arc<Self>,
        mac: &str,
        level: Level,
        call: Call,
        body: &mut dyn Read,
        len: u64,
    ) -> ControlFlow<Answer, Call> {
        let owner = ryn_core::reading_time::SessionOwner::Mac(mac.to_owned());
        // A device of a paired Mac is a copy that the Mac uploaded: never a device that is
        // connected to the server.
        let device = match &call {
            Call::SendToDevice { device, .. }
            | Call::PreviewDeviceSync { device, .. }
            | Call::DeviceBooks { device, .. }
            | Call::SyncCounts { device, .. }
            | Call::RemoveFromDevice { device, .. }
            | Call::DeviceChanges { device } => Some(device.as_path()),
            _ => None,
        };
        if let Some(device) = device
            && let Err(error) = self
                .check_device(mac, device)
                .and_then(|()| self.check_whole_upload(mac, device))
        {
            return ControlFlow::Break((RawReply::Err(error), None));
        }
        // The files of a book, a cover, or a calibre library of a paired Mac are files
        // that the Mac sent with `PutFile`: never another file of the server's Mac.
        let sent: Vec<Option<&Path>> = match &call {
            Call::AddBooks { files, .. } => files.iter().map(|f| Some(f.as_path())).collect(),
            Call::AddReviewed { choices, .. } => {
                choices.iter().map(|c| Some(c.path.as_path())).collect()
            }
            Call::CoverImage {
                source: CoverSource::File(path),
                ..
            }
            | Call::SpineImage {
                source: SpineSource::File(path),
                ..
            } => vec![Some(path.as_path())],
            Call::EditDetails { edit, .. } => match &edit.spine {
                Some(Some(SpineSource::File(path))) => vec![Some(path.as_path())],
                _ => Vec::new(),
            },
            Call::ImportCalibre { source }
            | Call::ScanCalibre { source }
            | Call::StartImport { source, .. } => vec![source.as_deref()],
            Call::DefaultCalibreLibrary => vec![None],
            _ => Vec::new(),
        };
        if let Err(error) = sent.into_iter().try_for_each(|path| {
            self.check_sent(mac, path)?;
            path.map_or(Ok(()), |path| self.check_whole_upload(mac, path))
        }) {
            return ControlFlow::Break((RawReply::Err(error), None));
        }
        // The upload folders that one call uses and then needs no more: the files of the
        // books to add, a cover, and a calibre library that the call imports at once.
        let used_once: Vec<PathBuf> = match &call {
            Call::AddBooks { files, .. } => files.iter().map(PathBuf::as_path).collect(),
            Call::AddReviewed { choices, .. } => choices.iter().map(|c| c.path.as_path()).collect(),
            Call::CoverImage {
                source: CoverSource::File(path),
                ..
            }
            | Call::SpineImage {
                source: SpineSource::File(path),
                ..
            } => vec![path.as_path()],
            Call::EditDetails { edit, .. } => match &edit.spine {
                Some(Some(SpineSource::File(path))) => vec![path.as_path()],
                _ => Vec::new(),
            },
            Call::ImportCalibre {
                source: Some(source),
            } => vec![source.as_path()],
            _ => Vec::new(),
        }
        .into_iter()
        .filter_map(|path| self.upload_folder_of(mac, path))
        .collect();
        if !used_once.is_empty() {
            let answer = self.dispatch_with(call, body);
            for folder in used_once {
                self.remove_upload(&folder);
            }
            return ControlFlow::Break(answer);
        }
        let copy = device.and_then(|device| self.upload_folder_of(mac, device));
        let writes = matches!(
            call,
            Call::SendToDevice { .. } | Call::RemoveFromDevice { .. }
        );
        if matches!(
            call,
            Call::SendToDevice { .. }
                | Call::RemoveFromDevice { .. }
                | Call::DeviceBooks { .. }
                | Call::SyncCounts { .. }
        ) {
            let answer = self.dispatch_with(call, body);
            let ok = matches!(answer.0, RawReply::Ok(_));
            self.device_call_ended(mac, copy, None, writes, ok);
            return ControlFlow::Break(answer);
        }
        ControlFlow::Break(match call {
            Call::GetFile { path } => self.get_file(&path, Some(mac)),
            Call::Standing => reply(self.standing(mac)),
            // A device that is connected to the server's Mac is no device of the paired Mac,
            // and its mount is a path of the server's Mac: the Mac that a device is connected
            // to marks it itself (`Call::KnownDevices`).
            Call::KnownDevices => reply(self.core.known_devices().map(|devices| {
                devices
                    .into_iter()
                    .map(|device| ryn_api::KnownDevice {
                        connected: None,
                        ..device
                    })
                    .collect::<Vec<_>>()
            })),
            Call::AskForLevel { level } => reply(self.ask_for_level(mac, level)),
            Call::PutFile {
                name,
                dir,
                modified,
                folder,
            } => {
                // An upload folder that the last connection of the Mac or a new pairing
                // removed is not made again: the files sent before are gone.
                if dir.as_deref().is_some_and(|dir| self.was_removed(mac, dir)) {
                    return ControlFlow::Break((
                        RawReply::Err(ApiError::invalid(interrupted_upload())),
                        None,
                    ));
                }
                let root = self.uploads_of(mac);
                let upload = dir.as_deref().map(|dir| root.join(dir));
                let new_folder = upload.as_ref().is_none_or(|upload| !upload.exists());
                if new_folder && !self.take_upload_folder(&root) {
                    return ControlFlow::Break((
                        RawReply::Err(ApiError::invalid(text!(
                            "server-too-many-uploads",
                            count = MAX_UPLOAD_FOLDERS
                        ))),
                        None,
                    ));
                }
                let put = self.reserve_space(len).and_then(|_space| {
                    self.put_upload(&root, &name, dir.as_deref(), (modified, folder), body)
                });
                // A refused upload that made no folder gives its place back.
                let made = match &put {
                    Ok(path) => self.upload_folder_of(mac, path).is_some(),
                    Err(_) => upload.as_ref().is_some_and(|upload| upload.exists()),
                };
                if new_folder && !made {
                    self.give_back_upload_folder(&root);
                }
                reply(put)
            }
            Call::StartImport { source, into, skip } => {
                // The import reads the folder while its job runs.
                let folder = source
                    .as_deref()
                    .and_then(|source| self.upload_folder_of(mac, source));
                if let Some(folder) = &folder {
                    self.importing.lock().insert(folder.clone());
                }
                let started = self.core.start_import(source, &into, &skip);
                if let Some(folder) = folder {
                    match &started {
                        Ok(job) => self.watch_import(job.id, folder),
                        Err(_) => {
                            self.importing.lock().remove(&folder);
                            self.remove_upload(&folder);
                        }
                    }
                }
                reply(started)
            }
            Call::PreviewDeviceSync {
                library,
                device,
                direction,
                options,
            } => {
                // A copy that does not read stops the call before the core reads it.
                let preview = self.note_device_copy(&device).and_then(|()| {
                    self.core
                        .preview_sync_with(&library, &device, direction, &options)
                });
                if let Ok(preview) = &preview {
                    // Only the latest preview of each direction of each Mac can be applied:
                    // the core keeps the latest preview of each direction.
                    let mut previews = self.device_previews.lock();
                    previews.retain(|_, (other, d)| !(other.as_str() == mac && *d == direction));
                    previews.insert(preview.id, (mac.to_owned(), direction));
                }
                // The apply and the write-back of the Mac read the copy later.
                self.device_call_ended(mac, copy, Some(direction), true, preview.is_ok());
                reply(preview)
            }
            Call::ApplyDeviceSync {
                library,
                preview,
                choices,
            } => {
                let own = self
                    .device_previews
                    .lock()
                    .get(&preview)
                    .filter(|(other, _)| other.as_str() == mac)
                    .map(|(_, direction)| *direction);
                let Some(direction) = own else {
                    return ControlFlow::Break((
                        RawReply::Err(forbidden(text!("server-sync-not-previewed"))),
                        None,
                    ));
                };
                let applied = self.core.apply_device_sync(&library, preview, &choices);
                if applied.is_ok() {
                    // The apply changed the device: the preview of the other direction is
                    // out of date.
                    self.device_previews
                        .lock()
                        .retain(|_, (other, _)| other.as_str() != mac);
                    self.forget_other_copies(mac, direction);
                }
                reply(applied)
            }
            Call::OpenReader {
                library,
                book,
                private,
            } => {
                let private = private || level.reads_privately();
                reply(self.core.open_reader_for(&owner, &library, book, private))
            }
            Call::OpenComic {
                library,
                book,
                private,
            } => {
                let private = private || level.reads_privately();
                reply(self.core.open_comic_for(&owner, &library, book, private))
            }
            Call::CloseReader { library, book } => {
                reply(self.core.close_reader_for(&owner, &library, book))
            }
            Call::SetReadingPosition {
                library,
                book,
                position,
            } => reply(
                self.core
                    .set_reading_position_for(&owner, &library, book, &position),
            ),
            Call::SendQueued { mark, change } => {
                reply(self.core.send_queued_for(&owner, &mark, &change))
            }
            call => return ControlFlow::Continue(call),
        })
    }

    /// Runs one call. The caller checked the level.
    pub fn dispatch(self: &Arc<Self>, call: Call, body: Vec<u8>) -> (Reply, Vec<u8>) {
        let (raw, out) = self.dispatch_with(call, &mut &body[..]);
        let reply = raw.into_reply();
        let Some(mut out) = out else {
            return (reply, Vec::new());
        };
        let mut bytes = Vec::new();
        match (&mut out.file).take(out.len).read_to_end(&mut bytes) {
            Ok(_) => (reply, bytes),
            Err(error) => (Reply::Err(ApiError::other(error.to_string())), Vec::new()),
        }
    }

    /// [`Server::dispatch`] with the body in a stream: `PutFile` reads it into its file.
    fn dispatch_with(self: &Arc<Self>, call: Call, body: &mut dyn Read) -> Answer {
        let core: &dyn Backend = self.core.as_ref();
        match call {
            Call::Ping => ok(()),
            Call::GetFile { path } => self.get_file(&path, None),
            Call::PutFile {
                name,
                dir,
                modified,
                folder,
            } => reply(self.put_upload(
                &self.uploads,
                &name,
                dir.as_deref(),
                (modified, folder),
                body,
            )),
            Call::Libraries => reply(core.libraries()),
            Call::DefaultCalibreLibrary => ok(core.default_calibre_library()),
            Call::ImportCalibre { source } => reply(core.import_calibre(source)),
            Call::ScanCalibre { source } => reply(core.scan_calibre(source)),
            Call::StartImport { source, into, skip } => {
                reply(core.start_import(source, &into, &skip))
            }
            Call::Jobs => reply(core.jobs()),
            Call::StopJob { job } => reply(core.stop_job(job)),
            Call::ListBooks { library, query } => reply(core.list_books(&library, &query)),
            Call::SeriesPage { library, series } => reply(core.series_page(&library, &series)),
            Call::PreviewSmartShelf { library, rules } => {
                reply(core.preview_smart_shelf(&library, &rules))
            }
            Call::Book { library, book } => reply(core.book(&library, book)),
            Call::Library3dBooks { library } => reply(core.library_3d_books(&library)),
            Call::AddBooks { library, files } => reply(core.add_books(&library, &files)),
            Call::AddProgress { library } => reply(core.add_progress(&library)),
            Call::BookFile { library, book } => reply(core.book_file(&library, book)),
            Call::SetStatus {
                library,
                book,
                status,
            } => reply(core.set_status(&library, book, status)),
            Call::RecordProgress {
                library,
                book,
                percent,
            } => reply(core.record_progress(&library, book, percent)),
            Call::ReadingTimeLeft {
                library,
                book,
                position,
            } => reply(core.reading_time_left(&library, book, &position)),
            Call::ReadingStats { query } => reply(core.reading_stats(&query)),
            Call::YearReview { query, year } => reply(core.year_review(&query, year)),
            Call::EditDetails {
                library,
                book,
                edit,
            } => reply(core.edit_details(&library, book, &edit)),
            Call::CoverImage {
                library,
                book,
                source,
            } => reply(core.cover_image(&library, book, &source)),
            Call::SpineImage {
                library,
                book,
                source,
            } => reply(core.spine_image(&library, book, &source)),
            Call::SetBooksStatus {
                library,
                books,
                status,
            } => reply(core.set_books_status(&library, &books, status)),
            Call::SendToDevice {
                library,
                books,
                device,
                options,
            } => reply(self.note_device_copy(&device).and_then(|()| {
                self.core
                    .send_to_device_at(&library, &books, &device, &options)
            })),
            Call::PreviewDeviceSync {
                library,
                device,
                direction,
                options,
            } => reply(self.note_device_copy(&device).and_then(|()| {
                self.core
                    .preview_sync_with(&library, &device, direction, &options)
            })),
            Call::ApplyDeviceSync {
                library,
                preview,
                choices,
            } => reply(core.apply_device_sync(&library, preview, &choices)),
            Call::DeviceBooks { library, device } => reply(
                self.note_device_copy(&device)
                    .and_then(|()| core.mounted_device_books(&library, &device)),
            ),
            Call::SyncCounts {
                library,
                device,
                options,
            } => reply(
                self.note_device_copy(&device)
                    .and_then(|()| self.core.sync_counts_with(&library, &device, &options)),
            ),
            Call::RemoveFromDevice {
                library,
                book,
                device,
            } => reply(
                self.note_device_copy(&device)
                    .and_then(|()| self.core.remove_from_device_at(&library, book, &device)),
            ),
            Call::KnownDevices => reply(core.known_devices()),
            Call::ForgetDevice { key } => reply(core.forget_device(&key)),
            Call::BookDevicePaths { library, book } => {
                reply(self.core.book_device_paths(&library, book))
            }
            Call::OpenReader {
                library,
                book,
                private,
            } => reply(if private {
                core.open_reader_privately(&library, book)
            } else {
                core.open_reader(&library, book)
            }),
            Call::ReaderBook { library, book } => reply(core.reader_book(&library, book)),
            Call::OpenComic {
                library,
                book,
                private,
            } => reply(if private {
                core.open_comic_privately(&library, book)
            } else {
                core.open_comic(&library, book)
            }),
            Call::ComicPage {
                library,
                book,
                index,
            } => reply(core.comic_page(&library, book, index)),
            Call::ReaderChapter {
                library,
                book,
                index,
            } => reply(core.reader_chapter(&library, book, index)),
            Call::CloseReader { library, book } => reply(core.close_reader(&library, book)),
            Call::SetReadingPosition {
                library,
                book,
                position,
            } => reply(core.set_reading_position(&library, book, &position)),
            Call::CreateHighlight {
                library,
                book,
                highlight,
            } => reply(core.create_highlight(&library, book, &highlight)),
            Call::UpdateHighlight {
                library,
                book,
                id,
                change,
            } => reply(core.update_highlight(&library, book, &id, &change)),
            Call::DeleteHighlight { library, book, id } => {
                reply(core.delete_highlight(&library, book, &id))
            }
            Call::RestoreHighlight {
                library,
                book,
                annotation,
            } => reply(core.restore_highlight(&library, book, &annotation)),
            Call::AddBookmark {
                library,
                book,
                position,
            } => reply(core.add_bookmark(&library, book, &position)),
            Call::RemoveBookmark { library, book, id } => {
                reply(core.remove_bookmark(&library, book, &id))
            }
            Call::SaveWord {
                term,
                library,
                book,
            } => reply(core.save_word(&term, &library, book)),
            Call::MyWords { book } => reply(core.my_words(book.as_ref())),
            Call::SendQueued { mark, change } => reply(core.send_queued(&mark, &change)),
            Call::SearchBook {
                library,
                book,
                query,
            } => reply(core.search_book(&library, book, &query)),
            Call::MatchContexts {
                library,
                book,
                matches,
            } => reply(core.match_contexts(&library, book, &matches)),
            Call::SpeechTag { book } => ok(self.core.book_speech_tag(&book)),
            Call::WordsSaved { terms } => reply(self.core.words_saved(&terms)),
            Call::DeviceChanges { device } => reply(self.device_changes(&device)),
            Call::ServerStatus => ok(self.status()),
            Call::ConnectedMacs => ok(self.connected_macs()),
            Call::AnswerRequest {
                id,
                at,
                allow,
                level,
            } => reply(self.answer_request_shown(&id, at, allow, level)),
            Call::AnswerAccessRequest {
                id,
                allow,
                level,
                at,
            } => reply(self.answer_access_request_shown(&id, allow, level, at)),
            // The app of this Mac: it has every level.
            Call::Standing => ok(Standing {
                level: Level::Admin,
                asked_for: None,
                denied: None,
            }),
            Call::AskForLevel { .. } => {
                reply::<()>(Err(ApiError::invalid(text!("server-app-has-every-level"))))
            }
            Call::StopServer => {
                if let Some(f) = self.on_stop.lock().as_ref() {
                    f();
                }
                ok(())
            }
            // Only the command host with this process ID stops: a call that reaches another
            // holder after the command host left changes nothing.
            Call::StopCommandHost { pid } => {
                if !self.command_host || pid != std::process::id() {
                    reply::<()>(Err(ApiError::invalid(text!("server-not-the-command-host"))))
                } else {
                    if let Some(f) = self.on_stop.lock().as_ref() {
                        f();
                    }
                    ok(())
                }
            }
            Call::ShowUrls { urls } => {
                match self.on_show.lock().as_ref() {
                    Some(f) => f(&urls),
                    None => self.request_show_all(&urls),
                }
                ok(())
            }
            Call::ResetDamagedFile { file } => reply(self.reset_damaged_file(file)),
            Call::ReaderApps => ok(self.reader_apps()),
            Call::FoundCovers { job } => reply(core.found_covers(job)),
            Call::LibraryHealth { library } => reply(core.library_health(&library)),
            Call::HealthFindings { library, check } => reply(core.health_findings(&library, check)),
            Call::AddReviewed { library, choices } => reply(core.add_reviewed(&library, &choices)),
            Call::FoundDetails { job } => reply(core.found_details(job)),
            plain @ plain_call!() => answer_plain(self, core, plain),
        }
    }
}
