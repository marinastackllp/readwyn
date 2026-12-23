# Features

This document describes what the app does. `docs/storage.md` defines how it stores data.

Each section is one feature, with a fixed number. Other documents refer to a feature by its number, for example "`docs/features.md`, row 7": a reference to row N names section N. The number 44 is not used.

The app is a personal ebook management suite in Rust. It uses calibre as a reference point only. After the one-time import (row 1), the app does not read or write calibre's `metadata.db`.

The app is in each language of `locales/` (row 47). Each text that the UI shows, and each text that it speaks to a screen reader, comes from the Fluent files of `locales/` (`docs/ui/text.md`). English is the source of every translation.

The app runs on these platforms:

- macOS: the Mac app comes from the Mac App Store. It runs on a Mac with Apple silicon and macOS 12 or later. `tools/make-app --store` builds for the architecture of the Mac that builds it, so it stops before the build on a Mac without Apple silicon (`aarch64-apple-darwin`). It sets `LSMinimumSystemVersion` to 12.0, because App Store Connect takes an app for Apple silicon only from macOS 12 (ITMS-90869). The other builds of `tools/make-app` run on macOS 11 or later (`macos/Info.plist`).
- Linux on x86_64 and arm64 (row 30, `docs/platforms/linux.md`).
- Windows 11 on x64 (row 46, `docs/platforms/windows.md`).

## 1. One-time calibre importer

The user copies a calibre library into Readwyn once. After the import, the app does not read or write the calibre library.

### Start

- `LibraryWindow::open_import` (`crates/ryn-ui/src/import/sheet.rs`) gives the places of "Import from calibre…", which opens the sheet "Import from calibre".
- The sheet scans the default calibre library location. "Choose…" selects another calibre library folder. `LibraryCalls::start_import` (`crates/ryn-api/src/calls.rs`) and `CalibreScan::seconds` (`crates/ryn-api/src/library.rs`) give a folder that is not a calibre library, and the estimate of the time.

### The sheet

- `ImportForm` (`crates/ryn-view/src/import/state.rs`) holds the rules of the sheet: the folder in the App Sandbox, "Import into", the name of a new library, the list of the books, the ticks, and when "Import" is off. `Import.dc.html`, `ImportIntoLibrary.dc.html`, and `ImportSandbox.dc.html` show it.

### Import into a library that has books

- `LibraryCalls::calibre_matches` (`crates/ryn-api/src/calls.rs`) gives the books that the library has, and the duplicates that the importer does not ask about (row 32). `ImportPlan` (`crates/ryn-add/src/import.rs`) gives the ticked books that the import takes. `ImportForm::lists_books` gives the import into a library without books.

### What comes over

- The importer keeps identifiers (`goodreads`, `isbn`, and others), covers, files, ratings, reviews, and all Kobo and Goodreads data. `CalibreLibrary` (`crates/ryn-importer/src/lib.rs`) and `ryn_api::time_fmt` give the rules of the author names, the reviews, the files of one format, and the published date.
- `Core::import_target` gives the book IDs of an import. In a library that had books, the Details tab names the calibre book ID of each book (`docs/storage.md`, "Deletion").

### The import job

- The import runs as a job in the background. The user can read, sync, and close the window while it runs. A quit of the app asks first (`crates/ryn-view/src/import/quit.rs`).
- `run_import` (`crates/ryn-add/src/import.rs`) gives the order of the books and their conversion to EPUB 3 (row 14). `Job` (`crates/ryn-api/src/jobs.rs`) gives the progress of the job. `ImportProgress.dc.html` shows the notice, the library switcher, and the status card.
- `LibraryCalls::stop_job` gives "Stop import".
- When the import ends, a notice says what came in and the problems (`import_done`, `crates/ryn-view/src/library/mod.rs`).
- `job_message` (`crates/ryn-view/src/library/mod.rs`) gives the toast of a failed import. `docs/storage.md`, "An import that did not end", gives what happens to an import that stops with the app.
- The comment in `Client::scan_calibre` (`crates/ryn-client/src/client.rs`) gives the import when the app shows the libraries of another Mac.

## 2. Reading model

Each book has one exclusive status, zero or more non-exclusive shelves, progress, start and finish dates, time read, rating, review, and a history of reads. The review has the flag "Contains spoilers".

### Reads and ratings

- The doc comments of `status_events`, `app_status_events`, `rating_events`, and `status_and_rating_events` (`crates/ryn-host/src/reading.rs`) give the reads that a status opens and closes, the progress of a new read, and the rating of each read.
- A rating is in quarter stars: ¼ to 5 stars. `ryn_api::rating` gives the scales of calibre, the devices, and Goodreads.
- The module doc of `crates/ryn-reading/src/reading_time.rs` gives the time read in the reader, and `docs/reading/time.md` the time left on the book screen.

### The book screen

- The book screen has the tabs Overview, Highlights, Review, Details, and Accessibility (`Book.dc.html`). Its parts and their rules are in `crates/ryn-ui/src/book/` (`screen.rs`, `loading.rs`, `review.rs`, `details.rs`) and `crates/ryn-view/src/book/mod.rs` (`stats`, `facts_line`, `ReviewDraft`).
- **Overview** shows the description, the shelves ("Add to shelf"), and the reading history.
- **Review** sets the rating in quarter stars, the review, and "Contains spoilers". "Share review…" opens the share sheet ("Share a review" below).
- **Details** starts with "Your reading": a progress field in percent with "Set", which moves the place without opening the book.
- **Accessibility** shows what the EPUB file of the publisher states about its accessibility, in plain words (`docs/ui/accessibility.md`, "The accessibility of a book").

### The status menu

- "Status: Reading" opens the status menu: each status, then "No status". "No status" takes the book out of every status tab and keeps its progress. The boards `BookStatus.dc.html`, `BookStatusFinished.dc.html`, `BookStatusReread.dc.html`, and `BookReread.dc.html` show the second lines of Read and Reading and the toast of a new read. `book_status_choices_after` (`crates/ryn-view/src/book/mod.rs`) and `ViewState::selection_status_choices` (`crates/ryn-view/src/many/state.rs`) decide them.

### Optimistic changes

A change of the rating, the status, a shelf, or the progress of a book shows at once, before the library stores it. A new highlight in the reader shows at once too (row 12). If the library refuses the change, the value goes back, and an error toast says why (`BookRatingRefused.dc.html`). `crates/ryn-view/src/book/pending.rs` gives the rules.

### The menu of the book

The "…" button of the book screen ("More actions", `BookMenu.dc.html`) opens the menu of the book, in groups: "Read privately" and "Listen"; "Status", "Add to shelf", "Your rating", "Set progress…", "Highlights", and "Share review…"; "Edit details…", "Fetch details", "Count words", "Split into books…", and "Create audiobook…"; "Send to device" (or "Send to device again"), "Remove from device", "Show in Finder", and "Open in …"; and "Remove from library…". `more_actions` (`crates/ryn-view/src/book/mod.rs`) gives the items and when each shows, `crates/ryn-ui/src/book/more_items.rs` and `crates/ryn-ui/src/book/submenus.rs` what each does, and `crates/ryn-view/src/book/sync_first.rs` the alerts of "Send to device again" and "Remove from device", whose default button syncs the book Device → Readwyn first.

The menu of a book over the library, a list, or Stats holds the same items (row 3, "The menu of a book").

### Share a review

The user shares the review of a book as an image, as the summary card of year in review (`BookReviewShare.dc.html`, `BookReviewShareWide.dc.html`).

- "Share review…" on the Review tab, or in the "…" menu of the book, opens the share sheet: the card, a Portrait / Wide switch, "Copy image", and "Save as image…". Nothing else leaves the computer.
- `crates/ryn-view/src/book/share.rs` gives what the card shows and the name of the file, and `crates/ryn-ui/src/book/review_image.rs` and `crate::card_image` (`crates/ryn-ui/src/card_image.rs`) give the sizes, the fit of the review, and the save.

## 3. Library view

The library shows the books of the current library in a grid or a list, with status tabs, filters, a search, and a sort (`docs/library/view.md`).

### Filters

- The status tabs filter by status (`status_tab_shows` and `status_tab_count`, `crates/ryn-view/src/library/state.rs`).
- The Filter menu filters by shelf, genre, tag, author, series, language, format ("Comics" and "Ebooks", row 26), and the books on the connected device (`docs/library/view.md`, "The Filter menu"). Its badge counts the filters that are on. Its counts count the whole library. `FilterMore` (`crates/ryn-ui/src/library/filter.rs`) gives the keys of its sections, and `ryn_api::Filter` (`crates/ryn-api/src/query.rs`) the match of more than one chosen value.
- The genre is the primary genre of the book (`docs/library/3d.md`, "Genres"). A top genre of Stats sets the same filter. A book without a stored genre can have a primary genre from its tags: the row "Genres" of the Details tab then names the genre from the tags (`BookDetailsGenreFromTags.dc.html`).

### Search

- `docs/library/view.md`, "The search", gives what the search matches.
- While the user types, the results show under the search field (`LibrarySearch.dc.html`; `crates/ryn-ui/src/library/search.rs`, `SEARCH_BOOKS` and `SEARCH_NAMES` of `crates/ryn-view/src/library/mod.rs`). Up and Down move in the results. Return opens a book, or makes an author or a series the filter and clears the search. Escape closes the results.

### Sort and series

- `docs/library/view.md` gives the sorts ("Sort by recent", "Sort by author"), "Group series", and "The page of a series". `SORT_KEYS` (`crates/ryn-view/src/library/state.rs`) gives the keys of the Sort menu and the sort of a new window.

### Covers and the status strip

- In the grid, a strip under each cover shows the reading status and the percent read (`Library.dc.html`, `LibraryStrips.dc.html`, `LibraryShapes.dc.html`). `ryn_api::CoverStrip` (`crates/ryn-api/src/book.rs`) and `cover_strip` and `shape_strip` (`crates/ryn-ui/src/library/grid.rs`) give the strip of each status. Every user sees the shape: "Shapes, not only colours" does not change the strip. A series tile has no strip and keeps the slot too.
- "Show progress under covers" (row 13): `Appearance::progress_under_covers` (`crates/ryn-api/src/appearance.rs`).
- `crates/ryn-ui/src/ui/cover.rs` gives the shape of a cover (`Cover`) and the title of a drawn cover (`cover_title_size`).

### The menu of a book

- A right click on a book of the grid, the list, or the page of a series, or ⌃Return, ⇧F10, and the Menu key on the book under the keyboard cursor, open the menu of the book over that screen (`LibraryBookMenu.dc.html`, `LibraryBookMenuKey.dc.html`, `LibraryListBookMenu.dc.html`, `StatsBookMenu.dc.html`). It has "Open", the main button of the page, and the items of the "…" menu of the page (row 2), with the same actions. The module docs of `crates/ryn-view/src/library/book_menu.rs` and `crates/ryn-ui/src/library/book_menu.rs` give the rules.
- The menu of the Menu key has the items without "Open" and the main item, with the title as its heading. No page of the book opens, and Escape gives the focus back to the book.
- While the book is the one selected book, ⌘E edits it and ⌥⌘R reads it privately.
- A screen reader hears a menu and its items.

## 4. Add books

"Add books" in the toolbar of the library opens the dialog to choose book files. Its small arrow opens a menu with "Choose files…" (the same dialog), "Import from calibre…" (row 1), and "Import from Goodreads…" (row 8, "Import from Goodreads"; `LibraryAddMenu.dc.html`).

### Formats and metadata

- `Format` (`crates/ryn-api/src/book.rs`) gives the formats that the app accepts (the comic archives: row 26), and the formats that get a converted EPUB 3 at import (row 14).
- The app reads the embedded metadata. It keeps Unicode (for example Tamil) in stored names. An author "Last, First" is stored as "First Last" (`crates/ryn-api/src/author_name.rs`).
- `title_from_file_name` (`crates/ryn-add/src/books.rs`) gives the title of a file without a title.
- A published date with a time and an offset gives the date that the calibre user entered, by the rule of the importer (row 1), in the time zone of this computer.

### Drop from Finder

- Book files dragged from Finder onto the window add the same way. While the files are over the window, an overlay names the books and the current library, or says that Readwyn cannot add the files (`crates/ryn-view/src/import/drop.rs`). Escape closes the overlay.
- After a drop, the window goes to the library (`ViewState::drop_add`, `ViewState::apply_reveal_dropped`). The library scrolls to the first new book and pulses every dropped book (also a book already in the library).

### Skips and duplicates

- `AddReport::duplicates`, `SkipReason::NoPages`, and `AddReport::review` (`crates/ryn-api/src/book_files.rs`) give a file that is already in the library, a comic archive without a page image, and a file that looks like a book of the library (`ImportDuplicates.dc.html`, `docs/library/health.md`, "The review of "Add books"").

### While the add runs

- While "Add books", a drop, or the review of "Add books" runs, the toast counts the files and shows a meter (`LibraryAddProgress.dc.html`). `crates/ryn-view/src/import/adding.rs` and `crates/ryn-ui/src/import/progress.rs` give the count, the meter, the step, and the poll. Two runs in one library at the same time count together.

### After the add

- After "Add books" or a drop, a toast with a check says what came in and how many files were skipped (`add_message`, `crates/ryn-view/src/import/mod.rs`). An applied sync also says what it applied in a toast with a check. Every toast that is not a running call has "Dismiss".
- The library then shows every book, sorted by date added, newest first. The search and the filters clear. A line that names this sort shows beside the Filter, Sort, and view controls, which stay. Each new book has an accent ring. This view holds while the toast shows and the user does not change the tab, the sort, the search, or a filter. The sort of the user comes back after this view (`Added`, `crates/ryn-view/src/library/mod.rs`).

## 5. Metadata fetch

The app fetches the cover, the description, the page count, and the genres of a book from Open Library, then Google Books ("Metadata sources"). The genres go in the field "genre". The fetch adds no tags.

- `fetch_into_edit` (`crates/ryn-ui/src/edit/sheet.rs`) gives "Fetch details" of the book screen (row 15).
- A fetch names the source of each value. A fetch that changes the book records its sources and its date. The Details tab shows the source and the date of the last fetch, and "Fetch again".
- The cover is the tallest cover of the sources, scaled down to the cap of `docs/storage.md`, "Covers". "Fetch details" proposes it only if the book has no cover, or if it is taller than the current cover and the user did not choose the current cover (an image file or a pasted image). A cover that the user chose in the open edit sheet and did not save yet counts as the current cover (`EditForm::apply_lookup`).

### Metadata sources

`crates/ryn-metadata/src/lib.rs` (the module doc and `fetch_each`), `open_library.rs`, and `google.rs` give the order of the sources, how each source finds a book, which fields it gives, its covers, its failures, and why no source reads the web pages of Goodreads.

- Every request names the app in the `User-Agent` header (`user_agent`).
- Open Library needs no key and allows 1 request per second without the `User-Agent` header and 3 with it. Do not use it for bulk downloads. "Find better covers" sends at most 1 request per second to Open Library (`Paced`).
- Google Books: the module doc of `crates/ryn-metadata/src/google.rs` (the key `google_books_api_key`).
- The work ID of Open Library is stored as `openlibrary_work` (`docs/library/health.md`, "Match strengths").
- The genres are only subjects that the genre table of Readwyn knows (`crates/ryn-library3d/src/genre-terms.txt`, `docs/library/3d.md`, "Genres").
- Readwyn stores the cover once as a blob and never draws a cover from a URL. A cover error of Google Books does not settle a finding of Clean up (row 32).

Errors:

- The doc comments of `crates/ryn-details/src/fetch_errors.rs` give the words of a failed fetch (`locales/en/core.ftl`), also for a book of "Fetch missing details" or "Find better covers".
- `fetch_each` and the comment in `OpenLibrarySource::fetch` (`crates/ryn-metadata/src/open_library.rs`) give a fault of the network (`docs/storage.md`, "Faults of the network"), a work that fails, and a source that fails. `status_error`, `download_cover`, and `parse_json` (`crates/ryn-metadata/src/lib.rs`) give the answers of a portal.

## 6. Word count

The app counts the words of a book locally. It estimates the page count from the word count.

- The comment in `count_words` (`crates/ryn-core/src/calls/detail.rs`) gives the page count that a count ("Count words", "Count again", `Backend::count_words`) sets. The message of the count gives the estimate.

## 7. Kobo and Kindle sync

Readwyn detects each connected e-reader, a Kobo, a Kindle, or an Android Tolino, and syncs it with the current library in two directions: Device → Readwyn and Readwyn → Device. Connecting a device reads only. Readwyn writes to a device only when the user applies a reviewed sync, sends a book, or removes a book. The sync with an e-reader is experimental in the public beta: the Sync screen, the review sheet, the alerts of "Send to device again" and "Remove from device", and the help of `readwyn-cli device sync` have the tag "Experimental". `docs/devices/kobo.md` and `docs/devices/kindle.md` give the files, the database, the writes, and what each firmware supports.

The view state of the Sync screen and of the review is in `crates/ryn-view/src/sync/` (`mod.rs`: the words of the screen; `state.rs`: `SyncState` and `SyncDialog`), and its drawing in `crates/ryn-ui/src/sync/` (`screen.rs`, `review.rs`). Their doc comments give the rules of the screen.

### Supported devices

- An Android Tolino keeps its reading state inside the device, and Readwyn only sends and removes books and brings its highlights and notes (`docs/devices/kobo.md`, "The Android Tolinos"). Its card Readwyn → Device says that a send puts the books on the device and that nothing else goes. The screen shows no device options for it.
- Readwyn finds a Kindle that connects only over MTP (the Kindles of 2024 and later) over USB, and syncs it through a mirror of its files in the app folder (`docs/devices/kindle.md`, "Kindles that connect over MTP"). An Android Tolino of line A4 connects over MTP too: Readwyn finds it the same way and syncs it as an Android Tolino over USB mass storage. A device that is busy, that another program holds, or that this user cannot open shows the steps that free it and "Try again" (`blocked_message`).
- `docs/devices/kobo.md` and `docs/devices/kindle.md` ("Support by firmware") and the page `/e-readers/` of readwyn.com give what works with each firmware.

### A Kindle

A Kindle syncs as a Kobo does, with what it keeps in the files that Readwyn can reach over USB (`docs/devices/kindle.md`).

- Settings › E-readers has "Send Kindle books as": "Books" (the default) or "Personal documents" (`docs/devices/kindle.md`, "Sending books"). A change of the setting changes no book on the Kindle: the next send of a book writes it again with the new content type, at the same path.
- The Sync screen names only what the Kindle carries, and "Not available on this Kindle" lists each feature that it lacks, with the reason (`docs/devices/kindle.md`, "What the Sync screen shows"). A Kindle that connects over MTP shows "Connected over USB (MTP)". "Eject" closes the MTP session.

### Access and identity

- In the Mac App Store build, the first time a device connects, the Sync screen asks the user to give Readwyn access to the device (`SyncAccess.dc.html`; `docs/engine/server.md`, "The App Sandbox").

### Send and remove

- The module doc of `crates/ryn-device-sync/src/device_sync.rs` gives the books that a sync never adds to the device or deletes.
- After "Send to device", a toast says that the device adds the book after the eject, and has "Eject device", which takes the focus (`BookSentEject.dc.html`; `crates/ryn-view/src/sync/state.rs`, `SyncState::offer_eject`). Return ejects. "Dismiss" or Escape closes the toast. Both give the focus back where it was.
- A Kobo adds a sent book to its database only after the eject. Until then, `device_well` counts it apart.
- "Remove from device" is the only action that deletes a book from a device. The book, and the highlights and reading data that the library has, stay in the library. The alert says what the device loses, and offers the sync Device → Readwyn first (row 2, "The menu of the book") (`docs/devices/kobo.md`, "Removing a book from the device"; `docs/devices/kindle.md`, "Removing a book from the device").
- The Details tab of the book screen shows the file on a connected device ("On the device": the format, the device, and the date sent), with "Remove from device" (`crates/ryn-ui/src/book/more_items.rs`, `remove_from_device_item`; `crates/ryn-view/src/book/mod.rs`, `more_actions`).

### The Sync screen

- The Sync screen shows the device box, "Choose what to sync" with the cards "Device → Readwyn" and "Readwyn → Device", the books on the device that are not in the library, "Options for this device", "Reading services", and "Recent syncs" (`Sync.dc.html`, `SyncNoDevice.dc.html`, `SyncRename.dc.html`). `direction_cards` and `device_well` (`crates/ryn-view/src/sync/mod.rs`) give the rules of the cards and of the device box. If no book is on both sides, the cards say so, and "Open library" leads to the covers that send a book (`SyncNoneShared.dc.html`; `SyncState::shares_no_book`). A sync covers only the open library (row 9). Readwyn never syncs a device with a reading service.
- "Eject device" waits for a write in progress to end (`docs/devices/kobo.md`, "Writes in progress and eject"). During a write, an alert says that Readwyn is still writing, with "Wait" (closes the alert) and "Stop and eject" (ejects after the write). The alert closes when the write ends. `system_eject` and `DeviceSync::eject` (`crates/ryn-device-sync/src/eject.rs`, `devices.rs`) give an eject program that does not end.
- The app keeps the newest 20 backups of each Kindle, of each Kobo, and of each Tolino over MTP (`ryn_device::backups::KEEP_BACKUPS`; `docs/storage.md`). `readwyn-cli device backups` lists the backups, and `readwyn-cli device restore` puts a backup back on that e-reader: the files of a Kindle or Tolino backup, or the database of a Kobo backup (`docs/storage.md`, "kobo-backups/"). Settings › E-readers has the same restore.

### The device card in the sidebar

- While a device is connected, the sidebar shows the device card (`LibraryOnDevice.dc.html`, `LibraryDeviceMenu.dc.html`, `LibraryDeviceHints.dc.html`): the name, a status, the eject button, the "…" menu, and "Review changes" or "Open Sync" (`card_line` and `card_hints` of `crates/ryn-view/src/sync/state.rs`, `device_card_button` of `crates/ryn-ui/src/window/sidebar.rs`). From a send to the eject, it says "Eject to add 1 book". With more e-readers, it says "1 more e-reader is connected". After the eject, the focus goes to "Sync" of the sidebar. Return, Space, and Down on "…", and the Menu key or Shift+F10 on "Review changes", open the menu.

### Books on the device in the library

While a supported device is connected and its contents have loaded, the library marks the books on it, and a book that is not on the device has a send button under the pointer or the keyboard focus (`crates/ryn-ui/src/library/grid.rs`, `device_badge`, `send_over_cover`; `LibraryOnDevice.dc.html`, `LibraryListOnDevice.dc.html`). A series has no mark and no button. The mark, the switch "Only books on …" of the Filter panel, the eject button, and the message after the eject name the device as the Sync screen does: the name of "Rename…", else the model, else the volume name.

### What a sync carries

A sync has a source and a target, and one of them is always Readwyn. A normal session is Device → Readwyn, then Readwyn → Device. A sync covers the library books that are on the device and in the device database. The module doc of `crates/ryn-device/src/plan.rs`, `ReadState`, and `stars` give how the target takes the values of the source. A rating of the device that is the rounded rating of the library is no change, so the quarter stays.

- `device_reading` (`crates/ryn-device-sync/src/device_sync.rs`) gives the reading values of a book that was never opened on the device.
- `BookPlanner::plan_shelves` (`crates/ryn-device-sync/src/device_sync.rs`) gives the shelves of a sync, and a Kobo collection `Wishlist` or `ReadingList`, which stays out under "Left out" (`docs/devices/kobo.md`, "Collections: the `Shelf` and `ShelfContent` tables"; `docs/devices/kindle.md`, "Collections").
- Highlights and notes follow row 10. My Words follow `docs/reading/my-words.md`, "3. Kobo sync". Writes to a Kobo follow `docs/devices/kobo.md`, "Safe writes".

### The review

Before a sync changes anything, the review sheet shows every change (`SyncReview.dc.html`, `SyncReviewTo.dc.html`). Readwyn applies only the ticked rows. `SyncDialog` (`crates/ryn-view/src/sync/state.rs`) and `crates/ryn-ui/src/sync/review.rs` give the tabs, the groups, the ticks, and the message after the sync.

- `progress_label`, `rating_label`, `progress_labels`, and `time_labels` (`crates/ryn-device-sync/src/device_sync.rs`) give the values of a row, and `row_hint` (`crates/ryn-view/src/sync/mod.rs`) the date of a row whose target is newer.
- A progress or time-read row of Readwyn → Device that moves the device back says so, names Device → Readwyn as the way to keep the device value, and is unticked.
- `LeftOutKind` (`crates/ryn-api/src/devices.rs`) gives what "Left out" lists.

### Options of a device

- Each device has its own options: "Convert EPUB to KEPUB when sending" (a Kobo only), "Send books as personal documents" (a Kindle only), "Keep finished books", and "Merge highlights, notes and words" (the default of the review). A device without its own options takes the defaults of Settings › E-readers ("Sending books", "Send Kindle books as", "Syncing"). The options are settings of this Mac (`docs/storage.md`, "Reading devices"). `device_option_rows` (`crates/ryn-view/src/sync/mod.rs`) and `SyncState::options_note` (`crates/ryn-view/src/sync/state.rs`) give the rows and the hints.

### Settings › E-readers

- The tab lists every device that synced with a library, with "Rename…" and "Forget…" (`crates/ryn-ui/src/settings/ereaders.rs`, the module doc; `load_ereaders_changed` of `crates/ryn-view/src/server/actions.rs`).
- The doc comments of `forget_device` of `DeviceCalls` (`crates/ryn-api/src/calls.rs`), `DeviceSync::forget_device_in_libraries`, and `DeviceSync::forget_device_options` (`crates/ryn-device-sync/src/devices.rs`) give what Forget removes and what stays.
- "Backups" lists the backups of this computer, one list for each e-reader, with "Restore…" (`crates/ryn-view/src/settings/backups.rs`).

### Words and drawings

- The labels of the UI say "device", not "Kobo", because other devices can follow. A sentence about the connected device names its maker from the model ("from the Kobo into the library", "The Kobo is ahead").
- The drawings of the devices are original front views made from the size and the screen size of each model (`docs/ui/design-assets.md`, "The device drawings").
- With the library on another computer, each count and each read of the device sends a copy of the device (`docs/engine/server.md`, "A Kobo or a Kindle on a Mac that is connected to another server").

## 8. Reading-service sync

The app syncs the status, the shelves, the rating, the review with its spoiler flag, and the date read with a reading service. Goodreads is the first service. `docs/library/sync-services.md` gives the rules: the developer key, the review, the work of a book, the base, the changes that tick together, the progress, and the pace of the requests.

- The Sync screen lists each reading service in "Reading services", under the devices, with the date of its last sync and its button. Before the account is connected, its button connects it. Each sync is a row of "Recent syncs" with the number of books that it changed (`Sync.dc.html`).
- Settings › Reading services lists the services too, with "Connect…", the developer key, and "Disconnect…" (`crates/ryn-ui/src/settings/reading_services.rs`, `SettingsReadingServices.dc.html`). "Disconnect…" asks first (`SyncDisconnectService.dc.html`): the books and their reading data stay, and the token of the service leaves the secret store.
- `service_state` (`crates/ryn-sync-services/src/sync.rs`) gives the days that a service keeps for the date started and the date read.
- `review_date_event` gives the date of the last change of the review on the service that the library keeps. The Review tab says when the next sync sends the review, and the date of the last change of the review on the service.
- Only an exclusive Goodreads shelf sets the status (`ryn_sync::goodreads::shelf_state`).

### Sync services

- A sync service is an interface (a Rust trait), and each reading service implements it (`crates/ryn-sync/src/lib.rs`, `SyncService`). Hardcover, then StoryGraph, are plans.
- The comment on a stale book in `sync_service` (`crates/ryn-sync-services/src/calls.rs`) gives a book that changes in the library while the sync runs, and `sync::sync_error` gives the words of an error of a reading service.

### Goodreads

- The developer key of the Goodreads Sync plugin belongs to its author, Grant Drake (kiwidude68), who asked others not to reuse it. Do not use that key. Do not commit a key.
- The API does not return some book fields, for example the publication year and the page count.

### Import from Goodreads

"Import from Goodreads…", the third item of the menu of the arrow of "Add books" (`LibraryAddMenu.dc.html`), imports the library export of Goodreads into the open library (`docs/library/sync-services.md`, "The library export"). The sheet gives the steps to get the export, and the user sees and ticks each change first (`crates/ryn-ui/src/sync/goodreads_import.rs`; `ImportGoodreads.dc.html`, `ImportGoodreadsNotExport.dc.html`, `ImportGoodreadsReview.dc.html`, `ImportGoodreadsNothing.dc.html`, `ImportGoodreadsDone.dc.html`). The import needs the Admin level, the level of a sync with a service.

### Secrets

The app keeps secrets, for example the tokens of a reading service, in the secret store of the system, never in a library data folder (`docs/storage.md`, "Keychain items").

## 9. Multiple libraries

The user can create more than one library. One server holds all the libraries of its owner (row 20). Each library has its own data folder. The app shows nothing about the owner.

- `Core::ensure_a_library` (`crates/ryn-core/src/libraries.rs`) gives the first library of the server.
- If the current library has no books, and no search, filter, or import is on, the library shows the page "Welcome to Readwyn" with the ways to fill it (`crates/ryn-ui/src/library/welcome.rs`, `Welcome.dc.html`). Book files dropped on the page add as row 4 says.
- The library switcher lists each library with its number of books, and its menu has "Manage libraries…" and "Create library…", which open Settings › Libraries (`LibrarySwitcher.dc.html`, `SettingsLibrariesCreate.dc.html`).
- A library without a book: `LibraryStats::had_books` (`crates/ryn-api/src/library.rs`).

### Settings › Libraries

Settings › Libraries shows each library with its figures, "Open", the grip that moves it, "Rename…", "Free space", "Show in Finder", and "Delete…" (`crates/ryn-ui/src/settings/libraries.rs`, `SettingsLibraries.dc.html`, `SettingsLibrariesDelete.dc.html`). The window and its tabs are in `crates/ryn-ui/src/settings/mod.rs`.

- The order belongs to the server: the library switcher, Settings › Libraries, the 3D library rows, and every device follow it, and the window opens the first library at its start.
- "Rename…" gives a new name. The data folder stays. A name has a character other than a space, and no two names differ only in case. The server refuses such a name, also from `ryn-check`, another device, or an import.
- "Delete library" deletes the library on every device (`docs/storage.md`, "Deletion of a library"). A window that showed the deleted library shows the first library.
- "Free space" runs compaction in the background (`docs/storage.md`, "Deletion"). A stopped compaction changes nothing. One library runs one job at a time: an import or a compaction.
- A library whose entry of the list of the libraries does not read does not open. Its message shows under the list (`SettingsLibrariesUnread.dc.html`). The other libraries open, and the list keeps the entry (`docs/storage.md`, "Files of the app folder").
- On another computer, Reading services and Libraries show only at the Admin level: the key and the account live on the computer that holds the libraries.

### A switch of the library

- A switch of the library, or the removal of the current library in another window, closes each sheet and alert of a book or of the library before. A run of "Find better covers" or "Fetch missing details" keeps what it found, and its review opens again from its library.
- A sync is between a device and a library. The Sync screen shows an applied sync only in its own library. A switch drops what the Sync screen showed of the library before, and a late reply for that library shows nothing.

## 10. Kobo highlights and notes

Readwyn syncs the highlights and notes (a note is a highlight with a note) of a book between the library and a Kobo or a Kindle. The Highlights tab of the book screen, the tab Highlights of the reader, and the Notebook show them. `docs/devices/kobo.md` gives the `Bookmark` rows, the positions, the colours, and the safe writes, and `docs/devices/kindle.md` gives the Kindle files.

### Kobo sync

Kobo sync reads highlights and notes from the device `Bookmark` table. Dog-ears and stylus drawings are not read. A highlight goes in the direction of the sync. The module doc of `crates/ryn-device/src/plan.rs` gives the rules for each highlight: add, update, a new date, and the highlights that only the target has. Device → Readwyn does not take the device's date: the Kobo changes the date only with the note or the colour (`docs/devices/kobo.md`, "The `Bookmark` row of a highlight").

The option "Merge highlights, notes and words" is at the top of the review sheet, on by default. The merge option of the device (row 7) sets it when the review opens. The option also applies to the terms of My Words (row 17) and to shelves (row 7). Merge keeps the highlights that are only on the target, and the sync deletes nothing. Replace makes the target's highlights and notes of each synced book exactly the source's, and the preview lists each deletion. If the device did not read its highlights (the note `core-sync-highlights-left-out`), Device → Readwyn deletes no highlight of the library, also with replace (`ryn_device::plan::Side::unread_highlights`). The later modification time is a hint in the preview only: the direction decides. There are no conflicts.

The module doc of `crates/ryn-device-sync/src/device_sync.rs` gives the books that a sync plans, and the highlights of a book that left the device.

### Readwyn → Device

Readwyn → Device writes library highlights to the `Bookmark` table in rows of the same form as the Kobo's own (`crates/ryn-kobo/src/position.rs`, the module doc). A highlight that has no place in the book on the device is not written: the preview names it and the reason. Progress to a KEPUB also moves the place where the Kobo opens the book (`docs/devices/kobo.md`, "Reading values"). Each write follows `docs/devices/kobo.md`, "Safe writes".

### Colours

The sync converts the `Color` column with one mapping table (`docs/devices/kobo.md`, "Highlight colours"). The log stores the app colour. A highlight stored before colours existed has no colour in the log, and Device → Readwyn lists the device colour as an update of it.

### Kindle

A Kindle gives its highlights and notes Device → Readwyn only, without a colour: a new one comes in as yellow, and the library keeps a colour that the user set. The highlights of a KFX book come from `My Clippings.txt`, found by their text in the library's EPUB, and a highlight that the user extends or shortens on the Kindle keeps its place (`docs/devices/kindle.md`, "Highlights from My Clippings.txt"; `ryn_device::plan::Highlight::text`).

### Anchor, context, footnotes, and page

Device → Readwyn also stores, for each highlight, its anchor, its context, its footnotes, and its page, in the log, so they stay after the device is disconnected. `crates/ryn-kobo/src/kepub.rs` (the module doc and `capture`) gives how the sync finds the highlight, carries it to the EPUB, and where the context, footnotes, and page come from.

- The sync finds the highlight in the book's KEPUB on the device, at the `koboSpan` position and offsets of the `Bookmark` row. The text at that position must equal the highlight text exactly, else the highlight gets none of these.
- The anchor is the position of the highlight in the library's EPUB, in the canonical text of the chapter, which is the same for an EPUB and for its KEPUB. If the two chapters differ, the offsets carry over only through the text that both share at their start or at their end. The EPUB's text at the anchor must equal the highlight text, or the highlight has no anchor. `docs/storage.md`, "Highlight anchors", gives the fields and the placement rules.
- `Annotation::is_unplaced` (`crates/ryn-api/src/notebook.rs`) gives an unplaced highlight. A sync Device → Readwyn captures again each stored highlight of the device whose capture has no location, and writes its new context, anchor, and location, if the sync does not change that highlight otherwise (the comments of `BookPlanner::plan` and `captured_events`, `crates/ryn-device-sync/src/device_sync.rs`).
- The context is the paragraph before, the paragraph of the highlight, and the paragraph after, with the footnotes that it cites (`NotebookContext.dc.html`).
- The page is the printed page from the page list of the book, else an estimate from the page count, else a percentage (`crates/ryn-formats/src/booktext.rs`; `crates/ryn-view/src/book/highlights.rs`, `ReaderLayoutPages`).
- The comment on the captures in `BookPlanner::plan` and the doc comment of `StoredCapture` (`crates/ryn-device-sync/src/device_sync.rs`) give the highlights that a sync captures, and the apply of a capture.

### The Notebook and the Highlights tab

The Highlights tab of the book screen and the Notebook show the highlights in reading order, grouped by chapter, each with its page (`Notebook.dc.html`, `BookHighlights.dc.html`). The Notebook has the views "Highlights" and "My Words" (row 17), a search, the books with highlights at the left, and the highlights of one book at the right. Both have colour chips, "Copy all", and "Export". `crates/ryn-ui/src/notebook/screen.rs`, `crates/ryn-ui/src/book/highlights.rs`, `crates/ryn-view/src/book/highlights.rs`, and `crates/ryn-view/src/notebook/state.rs` give the parts.

A highlight that has no anchor, no page, and no context is not in this copy of the book (another edition). It shows last, under "Not found in this copy", without "Show context" and "Show in book". "Copy all" and "Export" also put it last.

### Actions on a highlight

Under the pointer, a highlight shows "Copy", "Add note" (or "Edit note"), the colour, "Show context", "Show in book", and Delete (`BookHighlightsColour.dc.html`, `NotebookEdit.dc.html`, `NotebookContext.dc.html`).

- "Add note" and a click on a note open the note editor in place. Return saves, Shift+Return starts a new line, an empty note removes the note, and "Cancel" keeps the note as it was (`crates/ryn-ui/src/book/actions.rs`, `carry_items`, `cancel_annotation_edit`).
- A delete shows a toast with "Undo", which stores the highlight again with its ID (`crates/ryn-view/src/book/state.rs`, `UndoDelete`).
- A note, a colour, or a delete that the user makes in the reader shows in the Notebook when the reader closes.

### Search and export

"Search highlights and notes" finds the highlights and notes of the library whose text or note holds the query, by the matching rules of row 19 (`crates/ryn-view/src/notebook/state.rs`, `HighlightSearch`). "Export" saves the highlights and notes of the book as a Markdown or a plain-text file: the title and the authors, each chapter title, and each highlight with its page and its note (`crates/ryn-ui/src/notebook/export.rs`, `BookHighlightsExport.dc.html`, `NotebookExported.dc.html`).

### The tab Highlights of the reader

The contents panel of the reader has the tab Highlights for a book of a library, also in private reading. `docs/reading/reader.md`, "The contents panel", gives the rows, the keys, "Export", "Open in Notebook", and the empty tab.

## 11. Reader

The reader shows a book with an EPUB: an EPUB 3 original, or the converted EPUB 3 of row 14. The reader is the app's own renderer in GPUI, not an HTML engine. It shows the book in one of two views: Pages, or Scroll, where the whole book is one continuous column. `docs/reading/reader.md` gives the rules: the render tree, the styles of a book, the Text panel, the pages and the turn buttons, the page counts, links and footnotes, the view Scroll, full screen, and the contents panel.

### Open a book

- The book screen has "Read" for a book with an EPUB, "Continue reading" once the book is started, and "Read again" for a book at 100 %. "Read again" opens the book at its start (`BookStatusFinished.dc.html`).
- A book without an EPUB has "Open", which opens the file in its default app. The "…" menu names that app (`crates/ryn-ui/src/book/default_app.rs`; on Linux, `docs/platforms/linux.md`, "The default app of a file").
- A book with several originals opens the reading file of the original that joined the book first (`docs/storage.md`, "File groups").

### The text

- The book screen gives the reader the first language of the book. A book in English breaks a long word between its syllables with a hyphen. Japanese and Chinese break between their characters, and Korean at its spaces (`crates/ryn-view/src/reader/layout.rs`, `hyphenates`, `hyphenate_word`; `docs/reading/reader.md`, "Japanese, Chinese, and Korean").

### The pages

- The spread is one sheet of paper on the reader ground, with a soft fold at the spine. A wide window shows two pages side by side.
- The page-turn animation is slide, cover, fade, curl (the default), flip, or none (`crates/ryn-view/src/reader/turn.rs`, `crates/ryn-view/src/reader/curl.rs`).
- Each page has a running head and its page number in the book (`crates/ryn-view/src/reader/folio.rs`).
- The reader lays out the rest of the book in the background between frames, so the page numbers show within about a second (`docs/reading/reader.md`, "The page counts").

### The top bar and the footer

- The top bar has the back button with the book title, the chapter path in the middle, and Contents, Find, Text, the bookmark button (row 33), and "Full screen" (`docs/reading/reader.md`, "Full screen"). A narrow window drops the labels, then the chapter path (`crates/ryn-ui/src/reader/bars.rs`, `LABELS_WIDTH`, `TITLE_WIDTH`).
- The footer has the progress track, with a tick at each top-level entry of the table of contents, the page, the percent, and the pages left in the chapter (`ReaderModel::pages_left`, `crates/ryn-view/src/reader/footer.rs`; `ReaderCounting.dc.html`, `ReaderListening.dc.html`).

### The Text panel

The Text panel, under Text in the top bar, sets the size, the page colour, the style, and under "Customize" the font, the spacing, and the layout (`crates/ryn-ui/src/reader/text.rs`; `docs/reading/reader.md`, "The two levels", "Styles", "Fonts", and "Added fonts"). The settings apply to every book on this Mac, and the app remembers them across a restart.

### The view Scroll

In the view Scroll, the book is one sheet with one column of text, with the chapter titles in the flow. The top bar and the footer stay. Selection, highlights, notes, the lookup, links, footnotes, find, Contents, "Show in book", private reading, and images work as in the view Pages (`docs/reading/reader.md`, "The view Scroll").

### The contents panel

The contents panel docks at the left under the top bar (`ReaderContents.dc.html`, `crates/ryn-ui/src/reader/contents.rs`). The tab Contents lists the table of contents as a tree, with the page of each entry and the reading place, and finds a chapter by its title. After a jump from a tab, the footer offers the way back (`ReaderBackAfterJump.dc.html`; `docs/reading/reader.md`, "The contents panel").

### Place and progress

- `ReadingPosition` (`crates/ryn-api/src/reader.rs`) gives the reading position that the log stores. The comments in `reader_book` (`crates/ryn-reading/src/reader.rs`) and the doc comment of `open_place` (`crates/ryn-api/src/reading_place.rs`) give where the reader opens the book: there again, or at a later progress from a device sync or from "Set" in the Details tab, with a toast that names the device (`docs/reading/reader.md`, "The pages and the turn buttons").
- Reading in the reader records progress and the last-read date. `ReaderModel::percent` (`crates/ryn-view/src/reader/place.rs`) gives the progress in whole percent and the last spread, and the comments in `set_reading_position_at` (`crates/ryn-reading/src/reading_time.rs`) give the start of the book, which is not progress.
- A book with no status, "To read", or "Next up" becomes "Currently reading" when the reader records progress, also at 0 %.
- The module doc of `crates/ryn-reading/src/reading_time.rs` gives the time read in the reader, which private reading does not record.

## 12. Highlights on the Mac

The user selects text in the reader and highlights it in one of four colours, with an optional note. The highlight shows in the reader in its colour, in the Highlights tab, and in the Notebook. `crates/ryn-view/src/reader/highlights.rs` and `crates/ryn-view/src/reader/selection.rs` hold the rules, and `crates/ryn-ui/src/reader/popover.rs` and `crates/ryn-ui/src/reader/notes.rs` draw them (`ReaderSelect.dc.html`, `Reader.dc.html`, `ReaderNotePopover.dc.html`, `ReaderNote.dc.html`, `ReaderMenu.dc.html`).

### The selection

- When the mouse button is released, the selection popover opens above the selection: the four colour dots, "Add note", Look up, Copy, and Find in the book. Look up shows only for a selection of one to four words in one paragraph and opens the lookup popover of row 16.
- A colour highlights the selection in that colour, which becomes the current colour. "Add note" highlights the selection in the current colour and opens the note editor of the new highlight.
- The new highlight paints at once, before the library stores it (row 2, "Optimistic changes"). If the library refuses it, the highlight goes, and the toast of the reader says that the highlight was not saved, with the reason (`ReaderModel::begin_highlight`, `ReaderModel::roll_back_highlight`; `ReaderError.dc.html`).
- Copy and ⌘C put the selected text on the clipboard, with a blank line between paragraphs. Find in the book opens the find bar of row 19 on the selected text.
- Copy, Find, Escape, and a press outside end the selection without a highlight. That click does nothing else, but a drag selects.

### The context menu

A right-click (or a Control-click) on text opens a menu at the pointer: "Look up" items (row 16), then the actions of the selection or of the highlight under the pointer (`crates/ryn-view/src/reader/selection.rs`, the lines of the right-click menu). A right-click on white space, a margin, or an image does nothing. On a word outside a selection and a highlight, the word becomes the selection.

### The highlight popover

A click on a highlight opens the highlight popover (`Reader.dc.html`, `ReaderNotePopover.dc.html`). It offers the four colours (yellow, pink, blue, green), "Add note" or "Edit note", Copy, and a trash button. After each delete, the toast has "Undo", as in the Notebook (`ReaderHighlightDeleted.dc.html`). A colour recolours the highlight and becomes the current colour. A change of the colour or of the note stores only that field. Escape or a press outside closes the popover and keeps the highlight. The popover also closes when a panel opens or its highlight leaves the page (`ReaderView::close_lost_bar`): a typed note is then stored.

### The note editor

"Add note" opens the note editor (`ReaderNote.dc.html`). "Save note" or Return stores the note. Shift+Return starts a new line. Cancel goes back to the popover. If "Add note" of a selection made the highlight, Cancel of its first note deletes the highlight.

### What the log stores

The module doc of `crates/ryn-reading/src/highlights.rs` and the comments of `make_highlight` there give what the log stores of a highlight made in the reader: the source "mac", a new UUID, the shown text, the colour, the note, the anchor (`docs/storage.md`, "Highlight anchors"), and the title of its chapter (`ReaderDoc::chapter_title`). The context, the footnotes, and the page come from the same rules as for Kobo highlights (row 10).

### The note mark

A highlight with a note has a note mark on the page, after the last word of the highlight, on the page where the highlight ends (`crates/ryn-ui/src/reader/paint.rs`, the note marks; `crates/ryn-view/src/reader/layout.rs`, `note_ends`). Adding or removing a note lays the chapter out again and keeps the reading place.

## 13. Appearance

The app follows the design system Quire. Settings › Appearance sets the scheme and the accent colour. The change applies at once, and the app stores it.

### Settings › Appearance

- The scheme ("Match the Mac" is `Scheme::System`) and the accent colour: `Scheme` and `Accent` (`crates/ryn-api/src/appearance.rs`).
- Settings › Appearance also sets "Show progress under covers", "Show counts in the sidebar", and "Show covers larger" (`crates/ryn-ui/src/settings/appearance.rs`).

### Fonts

- The fonts of the UI and of the books, their license, and the display cuts: the module doc of `crates/ryn-ui/src/fonts.rs`.

### The sidebar and the Settings window

- The sidebar holds the library switcher, the places, the status card, and Settings (`crates/ryn-ui/src/window/sidebar.rs`).
- Settings is its own window, with the tabs of row 9 (`crates/ryn-ui/src/settings/mod.rs`, the module doc; `crates/ryn-ui/src/settings/window_size.rs`). A change in Settings shows in the library window at once.
- Settings › Reading sets the font, the size, the line spacing, the margins, and the page colour of the reader (with a preview), the pages (`ReaderSettings::always_one_page`, `crates/ryn-api/src/reader_settings.rs`), the page-turn animation, and the turn with a click on the side of the page. An open book shows a change at once.

### About Readwyn and the app icon

- About Readwyn (the app menu) is a small window with the app icon of the current accent, the version with the year and month of the build ("Version 0.1.0 (2026.10)"), "readwyn.com", and "Acknowledgements" (`About.dc.html`).
- The app icon follows the accent (`crates/ryn-ui/src/app_icon.rs`, the module doc). Finder, Launchpad, and Spotlight show the Cobalt icon of the bundle. The Mac App Store build has no Dock tile plug-in, so its Dock shows the Cobalt icon while the app is closed.

### Linux

On Linux (`docs/platforms/linux.md`, "Words"), the scheme is "Match the system", and the note under the accent colours does not name the Dock. Linux has no app menu and no menu bar, so the foot of Settings › Appearance has "About Readwyn", "Readwyn help", "Readwyn introduction", and "Keyboard shortcuts". About Readwyn says "companion for Linux".

## 14. Conversion to EPUB 3

Readwyn converts each book in an older format to EPUB 3 at import: PalmDOC, MOBI 1 to 6, AZW3 (KF8), combo files (MOBI 6 and KF8 in one file), OEB 1.x packages, EPUB 2, and PDF. The original file stays unchanged. The book's file group is the original file and the converted EPUB 3 (`docs/storage.md`, "File groups"). `docs/conversion/ebook.md` defines the conversions, the guarantees, and the checks, `docs/conversion/pdf.md` the conversion of a PDF, and `crates/ryn-convert` implements them.

- An EPUB 2 and an OEB package keep every file path, so a highlight anchor of one file of the group is valid in the other.
- A file that does not convert: `Event::ConversionFailed` (`crates/ryn-store/src/event.rs`) and `docs/conversion/ebook.md`, "4.2 Corrupt files".
- "Send to device" sends the converted EPUB 3.

## 15. Edit details

The user changes the stored details of a book by hand in the edit details sheet (`EditDetails.dc.html`). "Edit details" on the book screen, or "Edit details…" (Cmd+E) in its "…" menu, opens the sheet over the book (Admin level). Nothing changes until "Save".

### The sheet

- The sheet belongs to the library of the book. Save goes to that library, and a switch of the library closes the sheet. A late reply fills only the sheet of its own book in its own library (`EditForm::library`, `EditBook` of `crates/ryn-view/src/edit/mod.rs`).
- The common fields always show: title, authors, series and number, genres, tags, and description. "More details" shows the other fields: publisher and published date, language and pages, voice (row 18), the section in the 3D library, the spine, and the identifiers (`EditForm::more_open`, `in_more`; `EditDetailsMore.dc.html`). The sheet does not show the `uuid` identifier, which matches books on a device.
- An empty value has one name on the book screen and in the sheet: "Not set". A book without identifiers says "No identifiers".

### Changes and save

- A changed field shows what it was, with "Undo" (`EditDetails.dc.html`; `EditForm::undo_spoken`, `EditForm::undo_description`). The footer and the primary button count the changes. "Save" writes one record for each changed field and no record for an unchanged one.
- The sheet stays open until the save works, and it takes no input while the save runs (`crates/ryn-ui/src/edit/sheet_save.rs`). If the save fails, the sheet keeps what the user typed. The sheet of many books does the same.
- If the book is on the connected device, the footer adds that the device keeps the old details until the user sends the book again. A send after the edit gives the new details to a Kobo (`docs/devices/kobo.md`, "The details of a sent book") and to a Kindle (`docs/devices/kindle.md`, "Sending books").
- The keys of the sheet, and the alert of a close with changed fields: the comments of `crates/ryn-ui/src/edit/sheet.rs` (`render_discard`).

### Fields

- Authors: typing opens a menu of the matching authors of the library (`crates/ryn-view/src/edit/authors.rs`).
- Title: the sheet keeps the title exactly as typed, in any script.
- Published date: `parse_pubdate` (`crates/ryn-api/src/details.rs`).
- Pages: a page count from the word count shows as an estimate ("~880", `ryn_formats::estimate_pages`). A typed page count replaces the estimate.
- Language: `BookEdit::language` (`crates/ryn-api/src/details.rs`).

### Cover and spine

- "Change cover" offers an image file (Cmd+O), a pasted image (Cmd+V), the cover in the book file, a fetched cover from Open Library or Google Books, and "Remove cover". "Fetch a cover" always shows the fetched cover, also a smaller one, and the user decides (`EditForm::cover_sizes`; `CoversFetch.dc.html`, `CoversFetchSmaller.dc.html`).
- A save of a new cover records its origin (`docs/storage.md`, "Covers"). `checked_image` (`crates/ryn-covers/src/chosen.rs`) gives the bytes of a chosen cover.
- "Spine" shows the spine image of the book in the 3D library and where it comes from, and "Change spine" changes it (`crates/ryn-ui/src/edit/sheet_spine.rs`, `EditForm::set_spine`; `EditDetailsSpine.dc.html`; `docs/library/3d.md`, "Real covers and spines"). `docs/storage.md`, "The spine image of a book", gives the records and the formats.

### Fetch details

"Fetch details" and "Fetch a cover" search with the title and the authors that the sheet shows, also before Save (`EditForm::fetch_query`, `EditDetailsFetchNote.dc.html`). "Fetch details" fills the fields from the metadata sources ("Metadata sources"), stores nothing, and never adds tags. A second fetch replaces the first, and a value that the user typed stays (`EditForm::apply_lookup`). Each fetched field and a fetched cover name their source, and a save that keeps a fetched value records the fetch (`EditDetailsFetched.dc.html`).

### Section in the 3D library

The field shows "Automatic" with the genre that the rules of `docs/library/3d.md`, "Genres", give from the stored genres and tags, or the genre that the user chose. A genre sets the choice of the owner, and "Automatic" clears it (`EditForm::section_menu`, `EditDetailsSection.dc.html`).

### The Details tab

The Details tab of the book screen shows the files, the word count with "Count again", the source and date of the last fetch, where the book came from, and its section in the 3D library with "Change…" at the Admin level (`crates/ryn-ui/src/book/details.rs`, `ryn_api::facts`, `BookDetails.dc.html`). Readwyn keeps its own copy of each file, and "Show in Finder" shows that copy in the data folder of the library.

### Remove from library

The "…" menu of the book screen ends with "Remove from library…" (Admin level). Its alert says what goes with the book (its files, its highlights, and the review) and what stays (the copy on a device), that the toast after the removal offers Undo for a few seconds and that the removal is final after that, and that its data leaves the disk when the user compacts the library. "Cancel" and Escape keep the book.

"Remove book" removes the book with a delay (`LibraryRemoveUndo.dc.html`). The same rule applies to "Remove…" of the selection bar (row 24). The books leave the screen at once, a held toast offers "Undo", and the removal goes to the backend when the toast ends (`docs/ui/components.md`, "The toast stack"). The pending removal lives only in the view state of the window (`crates/ryn-view/src/library/removing.rs`), so the protocol and the storage do not change.

## 16. Dictionary lookup

The user looks up a word of the book in the reader. The dictionaries are the macOS Dictionary and Open English WordNet, which the app downloads for offline use. `docs/reading/dictionaries.md` gives the dictionaries, their order, the forms that a lookup tries, and the download.

### Open the lookup

- A press and hold on a word opens the lookup popover while the mouse button is still down (`crates/ryn-ui/src/reader/mod.rs`, `HOLD` and `DRAG_DISTANCE`; `crates/ryn-ui/src/reader/pointer.rs`, the module doc). A movement with the button down turns the press into a drag that selects. A hold on a margin, on white space, or on an image does nothing.
- The selection popover of a selection of one to four words has "Look up" too, and the right-click menu starts with one "Look up" item for each reading (row 12).
- Only one popover or menu is open at a time: the selection popover, the highlight popover, the lookup, or the right-click menu. Escape or a click outside closes the popover. That click does nothing else, but a drag selects.

### The popover

The lookup finds the longest term at the position (`docs/reading/dictionaries.md`, "4. Open English WordNet: the index"). `crates/ryn-view/src/reader/lookup.rs` gives the data of the popover, and `crates/ryn-ui/src/reader/lookup.rs` draws it (`ReaderLookup.dc.html`): the readings, the parts of an entry, the picker of the dictionaries, and the credit of Open English WordNet (CC BY 4.0).

### Settings › Reading › Look up

The list shows the dictionaries in the order of the lookup, "First one that has the word", with the state and the download of each (`crates/ryn-ui/src/settings/reading.rs`, `SettingsWordNet.dc.html`). The user sets the order with a drag of a row. A new dictionary source joins the list and needs no change to the lookup. After an error, "Try again" says "Trying again…" and goes on from the bytes that this Mac kept. While Open English WordNet is ready, its credit and the link "WordNet License" show under the list.

### Linux

`docs/reading/dictionaries.md`, "No dictionary ready", gives the lookup on Linux.

## 17. My Words

The user saves a looked-up term to My Words and finds it again later. My Words belongs to the app, not to one library (`docs/storage.md`, "My Words"). `docs/reading/my-words.md` gives the storage, the Kobo sync, and the boards.

### The save button

- The foot of the lookup popover has the button "Save to My Words". If My Words has the term, in any case and from any book, the button reads "In My Words", and a click removes the term (`crates/ryn-ui/src/reader/lookup.rs`, the save button of My Words; `crates/ryn-view/src/reader/lookup.rs`, the reply of the save button; `ReaderLookup.dc.html`, `LinuxLookupNoEntry.dc.html`).

### The My Words view of the Notebook

The view lists every term, newest first, grouped by headword, with "All books" and the books with terms at the left, "Copy all", and "Search my words" by the matching rules of row 19 (`crates/ryn-ui/src/notebook/words.rs`, `NotebookWords.dc.html`, `LinuxNotebookWords.dc.html`, `NotebookWordsEmpty.dc.html`; `crates/ryn-view/src/notebook/state.rs`).

- A term that no dictionary has an entry for is a group of its own, and says so. While no dictionary is ready, each term says that no dictionary is ready and where to download one.
- "Remove" of a group removes every term of the group.
- With no terms, the view says how to look up and save a word and that the words of a Kobo or a Kindle come in with a sync, with "Go to Sync". Without Sync in the sidebar, it shows the first sentence only, and no button.

### E-readers

`docs/reading/my-words.md` gives the words of a Kindle (Device → Readwyn only) and, in "3. Kobo sync", the rules of a Kobo.

## 18. Dictionary speech

The user hears how a looked-up term sounds. The speech uses the system speech: AVSpeechSynthesizer on the Mac, and speech-dispatcher on Linux. Both speak with no network. The Linux packages do not bundle speech-dispatcher, and the app package recommends it (`docs/platforms/linux.md`, "The platform services").

### The speak button

- In the lookup popover, a speak button follows the pronunciation (`ReaderLookup.dc.html`). A click speaks the term of the current tab as the page has it ("forlornness", "gave up"). The line beside the button names the voice while it speaks (`crates/ryn-view/src/reader/lookup.rs`, the speech of the popover).
- An open word group of the My Words view has the same button after its pronunciation. A click speaks the headword and does not close the group (`crates/ryn-ui/src/notebook/words.rs`; `NotebookState::begin_word_speech`).
- A second click while it speaks stops the speech. A new speech stops the one that goes on. A step away from the term (Escape, a click outside, a new lookup, another tab, or in the My Words view another view, book, or screen) stops the speech.

### The voice of a book

The speech uses the voice of the book: its language, and for English its variety (UK, US, Australia, Canada, New Zealand, India). `ryn_api::voice::BookVoice` gives the voice that speaks.

- If the book's language has a downloaded voice (row 37), the term speaks in the voice of the book that listening uses (`docs/reading/listening.md`, "6. Which voice speaks").
- The voice of a region speaks the region, also if the system default voice speaks another region of the language. If macOS has no voice of exactly that region (macOS answers "en-CA" with a US voice), the system default voice speaks.
- Edit details has a Voice field (row 15, `EditDetailsVoice.dc.html`): the voice reads the book aloud and speaks looked-up words. A chosen voice wins over the automatic one. "Automatic" returns to the detected voice. A change of language sets the voice back to Automatic (`EditForm::set_language`).

### The English variety

Readwyn detects the variety of a book in English when the book is added, from the book file and its text. The module doc of `crates/ryn-speech/src/variety.rs` gives the seven steps; the first step that decides gives the variety. If no step decides, the system default voice of the language speaks.

- `voice_event` (`crates/ryn-host/src/voice.rs`) and `Core::ensure_voice` (`crates/ryn-core/src/speech.rs`) give a book in another language than English, and a book that has no detection yet.
- A change of the book's language detects the variety again. Detection rules with a higher version detect every book again (`ryn_speech::variety::RULES`).

## 19. Find in the book

The user finds text in the open book (`ReaderFind.dc.html`). `docs/reading/search.md` gives the rules and the goal of 100 ms, and its section "3. Behavior" gives the find bar, the result list, the keys, and the way back. `docs/engine/performance.md`, "Results", gives the measurements.

## 20. Readwyn server

The server holds the libraries. The app shows the libraries of one server: by default the server of this Mac, with no setup and no prompt. The UI calls another Mac a "device". `docs/engine/server.md` gives the rules, and `docs/engine/server.md`, "Product rules", gives the words of the UI.

### Settings › Other devices

- The tab has four groups: "Readwyn server", "Show libraries from" (This Mac, or Another device by address, with Disconnect…), "Paired devices", and "Reader apps" (`SettingsMacs.dc.html`). `crates/ryn-ui/src/settings/devices.rs` draws it, and `ServerParts` and `SettingsState::server_parts` of `crates/ryn-view/src/settings/devices.rs` decide which parts of "Readwyn server" show.
- The menu "Network" has the network and the address. The default is This Mac only. Any other address shows a warning that names the network (`listen_choices`).
- "Paired devices" lists the requests to pair (with the pairing number, `docs/engine/server.md`, "Ask to pair") and the access requests with Deny and Allow, each device with its level, "Connected" or the time of the last connection, and Remove…, and "Pair a device…".
- If the settings of the server (`server.json`) or its stored key do not parse, the group shows the message with "Reset…" (`ServerParts`; `SettingsMacsDamaged.dc.html`, `SettingsMacsKeyDamaged.dc.html`). The reset of the settings gives the defaults: the server is off, and the paired devices and the reader apps stay. The reset of the key makes a new key: each paired device must forget this Mac and pair again. Each reset keeps the old file or key under a new name (`docs/storage.md`, "A reset of a file that does not parse").
- "Remove…", "Disconnect…", "Remove all…", and "Reset…" ask first.
- The state line counts the connected devices and the requests to pair that wait, and a request that waits puts a dot on the tab Other devices. The menu bar icon shows the status, the requests that wait, and "Pair a device…".

### Pairing

Another device pairs with a 6-digit code or asks to pair (`docs/engine/server.md`, "Pairing"; `crates/ryn-view/src/settings/devices.rs`, the pairing code). The boards are `PairCode.dc.html`, `PairCodeLocked.dc.html`, `PairEnter.dc.html`, and `PairWaiting.dc.html`.

- "Pair a device…" opens a sheet with the address to type, the 6-digit code, and the level that the device gets ("Access"). After too many wrong codes, every open code closes (`docs/engine/server.md`, "Wrong codes and requests").
- "Another device" shows the address field and Connect. `docs/engine/server.md`, "Pairing", gives the messages under the address.
- Until the app shows the libraries of another device, also after a failed Connect and while this Mac pairs, the tab keeps the parts of the server of this Mac.

### Another device

- While the app shows another device, the tab shows that device with its state, its address, and "Disconnect…", "Your access", the books kept offline (row 22), and the state of the setting Readwyn server (`SettingsRemoteServerOn.dc.html`).
- The menu of the library switcher names the device, shows whether it is connected and the level of this Mac, counts the books and the books available offline of each library, and has "Use the libraries on this Mac" with the count of those libraries and the connection to the device.
- If an upload to the other device would leave too little of its disk free, the other device refuses it, and the toast says so (`docs/engine/server.md`, "Limits"; `LibraryRemoteNoSpace.dc.html`).

### Levels

Each paired device has a level: Guest, Read (the default), or Admin (`docs/engine/server.md`, "Levels"). The UI hides the controls that the level does not allow. A device at the Guest or Read level shows "Your access" with the request for the next level (`docs/engine/server.md`, "Access requests").

### The status card

The status card at the foot of the sidebar stacks the requests to pair and the access requests, an import that runs, the changes for the other device, and the connected Kobo (`crates/ryn-view/src/library/card.rs`, `LibraryStatusStack.dc.html`).

On Linux, some texts differ (`docs/platforms/linux.md`, "Words").

## 21. Private reading

"Read privately" (⌥⌘R) in the "…" menu of the book screen opens the book in private reading. Private reading saves nothing: no progress, no dates, no time read, no status change, and no reading-service sync.

- The reader makes, changes, and deletes no highlight, no note, no bookmark, and no word of My Words. A bookmark that exists still shows (`docs/reading/reader.md`, "Private reading"; `crates/ryn-view/src/reader/selection.rs`, the lines of a right-click menu in private reading). Lookup, speech, Copy, and find in the book work.
- The top bar shows the pill "Private reading · nothing is saved", and the footer names the saved place in place of the time left (`ReaderPrivate.dc.html`, `ReaderPrivateBookmarks.dc.html`; `crates/ryn-view/src/reader/footer.rs`).
- `ReaderModel::close_request` (`crates/ryn-view/src/reader/place.rs`) gives the position when the book closes.
- On a Guest Mac, the primary button of the book screen is "Read privately", the screen has no status, no "Edit details", and no "…" menu, and each book opens in private reading.

## 22. Available offline

When the app shows the libraries of another Mac, the "…" menu of the book screen has "Available offline". While it is on, the item has a check and the size of the copy, and the app keeps a copy of the book on this Mac (`docs/engine/server.md`, "When the server cannot be reached", gives the rules and the queue of the changes).

- If the other Mac cannot be reached, the library says so with "Try again", shows the kept books with a download mark, and dims the other books, with "All" and "Available offline" in place of the status tabs (`LibraryOffline.dc.html`). The open book stays open.
- The status card in the sidebar says what waits to be sent, and counts the changes from offline that it sends when the other Mac is back.
- If the other Mac refuses a change from offline for good (the book or the highlight is gone, the level of this Mac does not allow the change, or the change is not valid), the change leaves the queue. The library and the book screen load the books of the refused changes again from the other Mac, and one error toast names them (`LibraryOfflineRefused.dc.html`). Any other error keeps the change in the queue for the next try.
- Settings › Other devices › "Offline books" shows the count and the size of the kept books, with "Remove all…".

## 23. 3D library

The user walks through the books of the current library in a realistic library and takes a book out. The 3D library is on macOS and on Linux (`docs/platforms/linux.md`, "The 3D library"). `docs/library/3d.md` gives the rules: the tiers, the scene, the controls and the keys, the search, the shelf walk, a visit and the way back, the panel of a book, the download of the materials, and Settings › 3D library.

- "Enter the 3D library" is the third button of the view segment of the library screen and an item of the View menu (⇧⌘L). It is off while the current library has no books (`crates/ryn-ui/src/library3d/window.rs`; `Library3dOff.dc.html`).
- The first time, a card shows the controls (`crates/ryn-view/src/library3d/state.rs`, the cards).
- The markers show a change of status or progress at once. A book added, removed, or changed shows at the next entry.

## 24. Many books at once

The user selects many books in the library grid or the library list and changes them in one step (`crates/ryn-view/src/many/`, `crates/ryn-ui/src/many/sheet.rs`).

### The selection

- A click opens a book and clears the selection. Cmd+click adds a book to the selection or takes it out. Shift+click selects the books from the last selected book to the clicked book, in the order of the list. Cmd+A selects every book that shows after the filters and the search.
- A selected tile or row shows the selection colour `sel` and a check (`LibrarySelect.dc.html`, `LibrarySelectList.dc.html`).
- The module doc of `crates/ryn-view/src/library/book_menu.rs` and `ViewState::book_menu_of` give a right click on a book that is selected or not (row 3).
- A switch to another library, or to the libraries of another Mac, clears the selection and closes the sheet and the alert: book IDs belong to one library.

### The selection bar

- While two or more books are selected, the selection bar floats over the foot of the library (`LibrarySelect.dc.html`): the count, "Edit details…", "Add to shelf", "Status", "Find better covers…", "…" ("Merge into one book…", row 31, and "Fetch missing details…"), "Remove…", and "Clear". After "Merge with other books…" of a book (row 31), the bar shows with that one book and a hint (`ViewState::selection_shows_merge_hint`).
- "Status" and "Add to shelf" open their menus over the bar (`crates/ryn-view/src/many/state.rs`, `StatusChoice`, `SelectionShelf`, `ShelfCheck`). "No status" takes the books out of every status tab, and the progress stays.
- "Remove…" asks first, as "Remove from library…" of one book does (row 15), and removes the books with a delay, as "Remove book" does (row 15, "Remove from library"; `LibrarySelectRemove.dc.html`, `crates/ryn-view/src/many/mod.rs`, `remove_alert`).
- Send to device for many books is not in this form.

### Edit details of many books

"Edit details…" (or Cmd+E) opens the edit details sheet of row 15 in its form for many books (`EditDetailsMany.dc.html`, `EditDetailsManySeries.dc.html`, `ManyForm` of `crates/ryn-view/src/many/mod.rs`). It works as the sheet for one book, with these differences:

- `ManyField` (`crates/ryn-view/src/many/mod.rs`) gives the fields and their values.
- Authors, genres, and tags have the modes "Replace with", "Add", and "Remove" (`ryn_api::many::NamesChange`). "Number in order" numbers the books in the current sort of the library (`ryn_api::many::BooksEdit`).
- A save writes, for each book, the records of the sheet for one book, all in one write (`docs/storage.md`, "Changes to many books"). If one book fails, no book changes, and the toast shows the error. A new language also detects the automatic voice of each book again.

### Fetch missing details

"Fetch missing details…" in "…" (`LibrarySelectFetch.dc.html`) runs "Fetch missing details" of Clean up on the selected books (`docs/library/health.md`, "Bulk fetches"). Each book gets only the fields that count and that it has no value in. Nothing changes until the user saves the review.

### Find better covers

"Find better covers…" (`CoversSelection.dc.html`) looks for a taller cover for each selected book. The user starts it. It never runs on its own. It runs as a job, one book at a time, at the pace of the metadata sources ("Metadata sources"), and asks no source about a book whose cover the user chose. The library stays usable, and no cover changes until the user replaces the ticked covers in the review. The notice of a finished run stays until its close button. A stopped run keeps what it found (`crates/ryn-ui/src/covers/sheet.rs`, `crates/ryn-view/src/covers/mod.rs`, `FindCovers`; `crates/ryn-api/src/calls.rs`, `DetailCalls::apply_found_covers`; `crates/ryn-api/src/covers.rs`, `CoverKept`; `CoversFindBetterRunning.dc.html`, `CoversFindBetterDone.dc.html`, `CoversFindBetter.dc.html`).

- `DetailCalls::start_find_covers` (`crates/ryn-api/src/calls.rs`) gives the findings of Small cover that a run settles (row 32, `docs/library/health.md`, "Small cover").
- The head of Small cover starts the same run on every book of its findings ("Find better covers…", row 32). Its notice and its review show over the panel.

## 25. Reader apps (OPDS)

Reader apps on a phone, a tablet, or an e-reader (for example KOReader, Thorium, Moon+ Reader, Panels, or Chunky) browse the libraries and download books over the home network, from a read-only OPDS catalogue of the server. Settings › Other devices › Reader apps turns it on and gives each reader app its password (`docs/engine/server.md`, "Reader apps").

## 26. Comics

The user keeps comics, manga, and graphic novels in the same libraries as the ebooks (`docs/reading/comics.md`).

- The library shows a comic as a book. The book screen shows the exact page count, the row "Reading" with the reading direction in place of the word count, and no Highlights tab.
- "Read" opens the page reader: one page or two pages side by side, "Fit page" and "Fit width", zoom, and a manga from right to left. The page reader has no find, no dictionary lookup, and no highlights.

## 27. Reading stats

The sidebar has "Stats" after Notebook. Stats shows the reading of a range (`docs/reading/stats.md`). `docs/reading/stats.md`, "Figures", gives what each figure counts.

- Under the toolbar: previous and next, "Today" when the range does not hold today, the title of the range and its line, and a note that the time comes from the Readwyn reader.

## 28. Year in review

Once a year, the user sees a short story of their year in books. `docs/reading/stats.md`, "Year in review", gives the season of the card and of the row in the sidebar, the cards and the framing cards, the time of the story, the play, the pause, the music, the keys, the summary and its grid, and the saved image.

## 29. Updates on Linux

Readwyn hosts no apt or dnf repository. On Linux, the app checks readwyn.com for a new version at most once a day, and a card in the sidebar names the new version of the app, or of a connected Linux server, with "Download" and "Later" (`docs/platforms/linux.md`, "Updates"; `LinuxLibrary.dc.html`). The card shows one notice at a time: the app first, then the server after "Later". The user installs the new package over the old one, and the libraries and the settings stay. The macOS app makes no check.

## 30. Readwyn on Linux

The desktop app runs on Linux on x86_64 and arm64 with every feature of the Mac. The headless server `ryn-server` runs on a machine without a display (`docs/engine/server.md`, "The headless server"). `docs/platforms/linux.md` gives the rules, the packages (deb and rpm), the window controls, the words, the shortcuts, and the other differences from the Mac. The background server starts at login, and the system tray shows its icon. Listening uses only the voices of Readwyn (`docs/reading/listening.md`, "1. Voices and engines").

## 31. EPUB merge and split

The user joins books into one book and cuts one book into books (`docs/conversion/epub-merge-split.md`). Merge and split need Admin. A comic does not merge or split.

- The merge sheet sets the order of the books, the cover, the title, the authors, the series, "Start each book with its cover", and "Remove the merged books". The new book has one EPUB 3 as its original, with a contents entry for each book.
- "Split into books…" in the "…" menu of the book screen (`EpubSplitMenu.dc.html`) opens the split sheet (`EpubSplit.dc.html`). The sheet shows the contents as a tree with a checkbox before each entry. A checked entry starts a new book, which runs to the next checked entry.
- Escape and Cancel close a sheet. Nothing changes until the user presses its button.

## 32. Clean up

The sidebar has "Clean up" after Stats, with the number of duplicate groups and findings. The panel finds duplicate books and problems in the details and the files, and offers a fix for each (`docs/library/health.md`). Seeing the panel needs the level Read. A change needs Admin.

- Duplicates (`HealthDuplicates.dc.html`) lists the groups of books that match, strongest first, with the reason, and shows the books side by side. "Not duplicates" stops these books from matching each other, with Undo. "Combine copies…" (`HealthMerge.dc.html`) keeps one book and moves to it what the other books have (`docs/library/health.md`, "Merge").
- Checks (`HealthChecks.dc.html`) lists twelve checks in four groups: Details, Series, Names, and Files (`docs/library/health.md`, "Checks"). Each finding has "Ignore for this book" and the fix of its check. A fix shows each change with a checkbox before "Save".
- "Fetch missing details…" and "Find better covers…" (row 24) run in the background and change nothing until the user reviews what they found (`docs/library/health.md`, "Bulk fetches").

## 33. Bookmarks

The user marks a page and finds it again (`ReaderBookmarks.dc.html`). `docs/reading/reader.md`, "Bookmarks", gives the place, the ribbon, the list, private reading, and the bookmarks of the comic reader.

- Bookmarks belong to the library. A paired Mac at the Read level sets and removes them, and a change made while the other Mac is away waits in the queue (row 22). A book that is removed takes its bookmarks with it.

## 34. Smart shelves

A smart shelf fills itself from rules: a book joins and leaves by itself (`docs/library/view.md`, "Smart shelves"; `LibrarySmartShelf.dc.html`).

- "New smart shelf" in the Shelf section of the Filter menu opens a sheet: a name, "Books that match all or any of these rules", the rules, and a panel with the number of books that match and up to six covers. The number and the covers follow each change.
- `SmartRule` (`crates/ryn-api/src/smart.rs`) gives a rule: a field of `SmartField`, a condition of `SmartCondition` (the dates are relative, for example "in the last 30 days"), and a value.
- A smart shelf shows in the Shelf section with its mark. It filters and combines with the other filters as a shelf does.
- The pencil of a shelf opens "Edit smart shelf", or "Edit shelf" for a shelf by hand (`docs/library/view.md`, "The shelves by hand"; `LibraryShelfEdit.dc.html`, `LibraryShelfDelete.dc.html`). "Delete shelf…" keeps the books.

## 35. A book file from the desktop

Readwyn is a viewer of its book formats on macOS and on Linux. A double click on a book file in Finder or in the file manager opens it (`docs/reading/reader.md`, "A book file from the desktop"; `ReaderOpenedFile.dc.html`, `ReaderOpenedFileLibraries.dc.html`, `ReaderOpenedOtherLibrary.dc.html`).

## 36. Quick Look

On macOS, Space on a book file in Finder shows its cover, its title, its author, the rows Format, Length, Language, and Publisher, and its first lines (`docs/reading/reader.md`, "Quick Look"; `FinderQuickLook.dc.html`, `FinderQuickLookComic.dc.html`, `FinderQuickLookNoCover.dc.html`).

## 37. Listening

Readwyn reads a book aloud with a voice that runs on this computer, with no network. It also creates an audiobook of a whole book. Listening and audiobooks run on this computer, also for a book of another Mac's library: the chapters come from that Mac. `docs/reading/listening.md` gives the rules: the voices and their download, the languages, Settings › Reading › Listen and the voice picker, the voice of a book, the player bar in the reader, the audio and its cache, and Create audiobook. `docs/reading/reader.md`, "Read-along audio", gives the narration of a book with media overlays.

## 38. The menu bar

On macOS, each command that has a shortcut is in a menu, with its shortcut. The menu bar is native, so VoiceOver and the keyboard (Control-F2) reach it. `crates/ryn-ui/src/menus.rs` makes the menus (Readwyn, File, Edit, View, Book, Go, Window, and Help), and `crates/ryn-ui/src/lib_tests.rs` checks the rule. Help › Readwyn Help opens the user manual (`https://readwyn.com/help/`) in the browser.

### Linux and Windows

`docs/ui/accessibility.md`, "The keyboard", and `docs/platforms/linux.md`, "Keyboard shortcuts", give the keys without a menu bar.

## 39. The keyboard

The user reaches every control with the keyboard alone. `docs/ui/accessibility.md`, "The keyboard", gives the rules in full: Tab and Shift-Tab, Return and Space, the focus ring, Escape, and the actions that show while the focus is in their row.

### Text fields

- Return submits a field: it does the primary action of its sheet, dialog, or popover. In a multi-line field, Shift+Return starts a new line. In the description of Edit details, Return starts a new line and Cmd+Return saves.
- Every editable text field takes the macOS editing keys: Option with an arrow or Backspace acts on words, Command with an arrow or Backspace acts on lines, and Shift selects (`crates/ryn-ui/src/input.rs`, the module doc and the bindings; `text_fields_take_the_macos_editing_keys` in `crates/ryn-ui/src/input_tests.rs`). At the start or the end of a line, a delete to the start or the end of the line deletes the line break.

## 40. Screen readers

VoiceOver on macOS and Orca on Linux read each control with its role, its name, and its state, for example "Read, button" or "Middlemarch, by George Eliot, Reading, 34 %". They read the page of a book by line, word, and character. `docs/ui/accessibility.md`, "Screen readers", gives the rules: the page of a book, the structure of a page, continuous reading, the live regions, the rotor of VoiceOver, and the other assistive technology.

## 41. Accessibility choices

Settings › Accessibility (`SettingsAccessibility.dc.html`) has "Larger text", "Easy-to-read books", "Stronger contrast", "Shapes, not only colours", "Less motion", and "Sound cues in the 3D library". A choice that matches a setting of the system starts at that setting. `docs/ui/accessibility.md`, "The choices" and "Larger text", gives each choice, its start value, and the keys of View › Larger Text. The reader keeps a text size that the user set (`docs/reading/reader.md`, "The text size").

## 42. The first run

At the first run, Readwyn shows two steps before the library. The user can use both steps with the mouse, with the keyboard alone, and with a screen reader. `docs/ui/accessibility.md`, "The first run", gives the keys. The module docs of `crates/ryn-ui/src/intro/mod.rs`, `crates/ryn-ui/src/intro/pictures.rs`, and `crates/ryn-view/src/intro/mod.rs` give the buttons, the keys, and the end of each step.

### Step 1: the choices

- The sheet "Make Readwyn easy for you" (`FirstRunAccessibility.dc.html`) holds the size of Larger text, four switches (Easy-to-read books, Stronger contrast, Less motion, and Shapes, not only colours), "Skip introduction", and "Next".
- Larger text starts at Off. Each switch starts at its system setting, with the note of Settings › Accessibility that names that setting, so that the user sees why it is on. Each choice applies at once.

### Step 2: the introduction

- "Next" starts the introduction (`Introduction.dc.html`, `IntroductionSlides.dc.html`): six slides of one picture of the app and one sentence. The board gives the topic, the sentence, and the picture of each slide: find a book, the page of a book, read, go back, the e-reader, and start.
- The last button, "Skip", and Escape on a slide end the introduction. The library shows with its welcome page, and the first run does not show again.

### Help and the introduction later

- Help › Readwyn Help: `MANUAL` (`crates/ryn-ui/src/help.rs`).
- Help › Readwyn Introduction shows the slides again. On Linux and Windows, the button "Readwyn introduction" at the foot of Settings › Appearance shows them in the library window (`LinuxSettings.dc.html`, `WindowsSettings.dc.html`).

## 43. Crash reports

If a panic closed the app or the background server, the next start of the library window shows a card in the sidebar, which says that Readwyn closed unexpectedly and saved a report, with "Show report" and "Dismiss" (`crates/ryn-ui/src/crash/mod.rs`, `LibraryClosedUnexpectedly.dc.html`). The card does not show again for that report or for an earlier report. The module doc of `crates/ryn-platform/src/crash.rs` and `report_text` give the report and the rule of a panic that closes the app.

### A start that fails

If the app cannot start, an alert of the system says why, and the app ends (`StartFailed.dc.html`, `crates/ryn-app/src/start_failure.rs`). Examples: the libraries do not open, or the system gives the app no window. The background server shows no alert: it writes the reason to `server.log` and ends (`docs/engine/server.md`, "The background server").

## 45. Maths

The reader draws each formula of a book (MathML) with the reader font, as `design/quire/ReaderMaths.dc.html` shows. `docs/engine/maths.md` gives the rules.

- The drawing covers fractions, scripts, square roots and roots with an index, sums and integrals with their limits, matrices and tables with fences that grow, and the spaces of the operators.
- A formula in a line sits on the baseline of its line, and the line grows to hold it. A display formula is centred on lines of its own. A formula wider than the page scales down to fit.
- With VoiceOver, the user moves inside a display formula: its numerator, its denominator, its radicand, its scripts, and the rows and the cells of a matrix.

## 46. Readwyn on Windows

The desktop app runs on Windows 11 (22H2 and later) on x64 with every feature of the Mac. Windows 11 on arm64 runs it through its emulation. `docs/platforms/windows.md` gives the rules.

- The caption buttons and the top bar: the module doc of `crates/ryn-ui/src/chrome.rs`.
- The background server starts at login through the startup task of the package. Its icon is in the notification area. A request to pair is a notification with Allow and Deny.
- The texts say "this computer", and the shortcuts use Ctrl (Back is Alt+←). Open English WordNet is the only dictionary. The speak button of a looked-up word uses the downloaded voice of the book if there is one, else the voices of Windows. Narrator and NVDA read the UI.

## 47. Languages

The app is in each language of `locales/`. `docs/ui/text.md`, "The language of the app", gives the rule of the choice and the processes. `crates/ryn-view/src/languages/mod.rs` holds the choice, the fonts of the scripts, and the offers, and `crates/ryn-ui/src/settings/language.rs` draws Settings › Language.

### The language of the app

- The app opens in the first preferred language of the system that it has, else in English (`ryn_text::decide`).
- Settings › Language has the choice "Language": the language of the system, then each language in its own name and script, English first (`SettingsLanguage.dc.html`). A change applies at the next start, with "Restart now" (`SettingsLanguageRestart.dc.html`).
- Readwyn declares its languages to macOS, Windows, and Linux, so the parts that the system draws follow the language of Readwyn (`docs/ui/text.md`, "The declarations to the systems"). On Linux, the open and save dialogs belong to the desktop and stay in its language (`docs/platforms/linux.md`).

### Fonts for languages

- "Fonts for languages" in Settings › Language has one row for each script, with its download, the choice between the Readwyn font and the system font, and "Remove" (`SettingsLanguageFonts.dc.html`, `FontRow`). A change of the font applies at once.
- If the language of the system needs a font that the computer does not have, the app opens in English, never in boxes. The library shows one offer at its top, in that language, with "Download" and "Not now" (`Offer`, `OfferStep`; `LibraryLanguageOffer*.dc.html`, `WelcomeLanguageOffer.dc.html`). "Not now" hides the offer for good. Settings keeps the way to download.
- A language without a font in the choice (`LinuxSettingsLanguage*.dc.html`), and "Remove" of the font that the language of the app needs (`SettingsLanguageRemove.dc.html`): `LanguageRow`, `ask_remove`, and `RemoveQuestion` (`crates/ryn-view/src/languages/mod.rs`), and `choose` (`crates/ryn-view/src/languages/actions.rs`: the choice starts the download).
- What a screen reader speaks of a download: `spoken` (`crates/ryn-view/src/languages/mod.rs`).

## 48. The command-line program

Readwyn comes with the command-line program `readwyn-cli`. A person or an agent that runs commands (for example an AI coding assistant) uses Readwyn with it, without the window. `docs/engine/cli.md` gives the rules and every command, and `readwyn-cli help` prints them.

- Each system has the program in its own place, and on a Mac, Settings › Libraries › Command line puts it on the `PATH` (`docs/engine/cli.md`, "The program" and "On the PATH of a Mac").
- In the App Sandbox, the program reads book files in the Downloads folder and the folders that the user adds in Settings › Libraries › Command line (`docs/engine/cli.md`, "In the App Sandbox").
- If `access.json` does not parse: `docs/storage.md`, "A reset of a file that does not parse", and `FolderAccess::reset` (`crates/ryn-platform/src/access.rs`).
- The commands cover what the app does with the libraries, the books, the reading data, the highlights, the e-readers, the reading services, Clean up, the dictionaries, the audiobooks, the offline books, and another computer. A command that prints the text of a book records no reading time and does not move the reading position (`docs/engine/cli.md`, "The text of a book").
- If the app runs, the commands go through it, and the window shows each change at once. If the app is closed, the first command starts the command host (`docs/engine/cli.md`, "Which process holds the libraries" and "The command host").
- Each command prints JSON (`docs/engine/cli.md`, "The output"). A command that removes or deletes needs `--yes`.
- `completions bash|zsh|fish|powershell` prints a script that completes the commands with Tab (`docs/engine/cli.md`, "Shell completion"). The user adds one line to the configuration of the shell.
- The manual page "Use Readwyn from the command line or with an AI agent" tells how to start.