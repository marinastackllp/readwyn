# Kindle support

This file records what Readwyn knows about the files of a Kindle. It also tells how Readwyn reads and writes them. Readwyn does with a Kindle what it does with a Kobo (`docs/devices/kobo.md`, `docs/features.md` rows 7, 10, and 17), if the Kindle keeps the data in a file that Readwyn can reach over USB. If a Kindle cannot support a feature, the UI shows the feature as not available, with the reason. In this file, the review is the screen before a sync, which shows the sync preview.

The owner's Kindle image is `~/kindle/kindle.img`. It is a raw copy of the whole disk: an MBR with one FAT32 volume named `Kindle`, 1.46 GB. The image is read-only. The checks use a clone of it in the test VM (`tools/readwyn-vm kindle ~/kindle/kindle.img`). No check uses the physical Kindle.

`docs/security.md` gives the limits of each file that Readwyn reads from a Kindle.

## Two generations of files

A Kindle has no database. It keeps the reading state of each book in a file beside the book. Readwyn tells two generations apart by their files:

| Generation | Firmware | Files |
|---|---|---|
| Classic | 1 to 4 (Kindle 1, Kindle 2, Kindle DX, Kindle Keyboard, Kindle 4) | `<book>.mbp` beside each book |
| Modern | 5 and later (Touch, Paperwhite, Voyage, Oasis, Scribe, Colorsoft, the basic Kindle from 2014) | KRDS files in `<book>.sdr/`, and `system/vocabulary/vocab.db` |


`ryn_kindle::generation` gives the signs of each generation and the generation of a Kindle that has opened no book yet.

The owner's image is a classic Kindle:

- Its user's guide is the "Kindle User's Guide, 2nd Ed."
- Its books are MOBI 7 (`format="mobi7"` in `system/userannotlog`).
- Each opened book has an `.mbp` file.
- It has no `system/version.txt`.

## Detection, model, and firmware

`ryn_kindle::is_kindle` gives when a mounted volume is a Kindle. A Kindle that connects only over MTP shows no volume: Readwyn finds it over USB and reads a mirror of its files as a volume ("Kindles that connect over MTP").

The facts of a Kindle:

- `KindleDevice::unavailable` (`crates/ryn-kindle/src/lib.rs`) gives why the model of a Kindle over USB mass storage is not available. Over MTP, the model is the MTP device name.
- The drawing shows the generation. A classic Kindle gets a keyboard model of the size of a Kindle 2. Every other Kindle gets a 6.8-inch slab.
- `KindleDevice::firmware` and `KindleDevice::book_count` (`crates/ryn-kindle/src/lib.rs`) give the firmware and the number of books.

## Device identity

A Kindle gets the identity of a Kobo (`docs/devices/kobo.md`, "Device identity: `.readwyn/device-id`"). `ryn_kindle::device_key` gives the device key in the log.

The mount point does not identify a Kindle: every Kindle has the volume label `Kindle`, so two Kindles mount at the same path. The Sync screen tells two devices apart by the device ID, the kind, the model, and the size of the storage. A device that gets its first device ID stays the same device. The records of a device (its name, "syncing since", and "Connected" in "Your devices" and Settings › E-readers) belong to its device key. A device without a device ID has no record until its first sync or send: it never takes the record of another device at the same mount point.

## Sending books

"Send to device" converts the reading EPUB of the book to MOBI 6 (`docs/conversion/ebook.md`) and writes it into `documents/`. `ryn_kindle::device_path` (`crates/ryn-kindle/src/lib.rs`) gives the path, and the doc comments of `crates/ryn-device-sync/src/send_paths.rs` give when a path is taken and when a file of the Kindle is the file of the book, as on a Kobo (`docs/devices/kobo.md`, "KEPUB conversion"). `DeviceSync::send_to_kindle`, `mobi_of`, and `content_type_for` (`crates/ryn-device-sync/src/kindle_send.rs`) give the books that the send skips, the recorded path that stays, the details of the MOBI header, and the content type of the setting "Send Kindle books as".

- `ryn_device::files::sanitize_component` gives the rules of the name, as on a Kobo.
- Every Kindle reads MOBI 6. KF8 does not open on the first Kindle, the Kindle 2, and the Kindle DX, and the Kindle Keyboard (the Kindle 3) and the Kindle 4 (firmware 4.1.0 or later) read it only after a software update (MobileRead wiki, "KF8": https://wiki.mobileread.com/wiki/KF8). No firmware indexes EPUB.
- `KindleDevice::write_book_with` (`crates/ryn-kindle/src/lib.rs`) gives the write, and how it finds the file at the path as the FAT volume does.
- Over MTP ("Kindles that connect over MTP"), the doc comments of `write` and `recover` in `crates/ryn-mtp/src/replace.rs` give the write-back of each file and the end of a write that stopped. `crates/ryn-mtp/src/replace_tests.rs` stops a write at each step, in each order, and checks that the file at the path is the old file or the new file, whole, after the next list.
  - The mirror holds only the head of a book, so a send over MTP always writes the book again, also with the same bytes.
- The MOBI 6 book has one part for each document of the EPUB, with `<mbp:pagebreak/>` between two parts, and the same canonical text in each part. So the positions of a highlight that the Kindle makes in it carry over to the library EPUB exactly.
- The option "Convert EPUB to KEPUB when sending" does not show for a Kindle.
- Each Kindle has the option "Send books as personal documents" under "Options for this device", as a Kobo has the KEPUB option (`docs/features.md`, "Options of a device").

## Positions

The module doc of `crates/ryn-kindle/src/capture.rs`, `KindleText::locate`, and `capture` give the positions of a Kindle, the match of a section with a chapter of the library EPUB, and the capture of a highlight. A book that Readwyn sent matches exactly ("Sending books").

- A Kindle gives no chapter title. `AnchorPlace` and `DeviceSync::anchor_places` (`crates/ryn-device-sync/src/device_sync.rs`) give the chapter title, the chapter index, and the progress that a highlight gets at its anchor.

## The `.mbp` file (classic Kindles)

`docs/clean-room/kindle-mbp.md` describes the file. The module doc of `crates/ryn-kindle/src/mbp.rs`, `read`, and `set_last_read` give what Readwyn reads and writes, and why it writes no annotation. `ryn_kindle::annotation_id` gives the ID of a highlight, and `KindleDevice::write_progress` and `KindleDevice::progress_target` (`crates/ryn-kindle/src/write.rs`) give the write of the progress and the reasons of a book that takes no progress.

## The KRDS files (Kindle firmware 5 and later)

`docs/clean-room/kindle-krds.md` and the private note `kindle-annotation-files.md` describe the files. Readwyn reads them and never writes them. The module doc of `crates/ryn-kindle/src/krds.rs`, `byte_offset`, `annotations`, and `files_of_the_book` give the files of each format, the positions, the annotations, and why nothing goes to the Kindle.

## Highlights from My Clippings.txt

Every Kindle adds each highlight, note, and bookmark to `documents/My Clippings.txt`, with the title and the author of its book and the highlighted text. The module doc of `crates/ryn-kindle/src/clippings.rs` gives the books that Readwyn reads it for, the languages, and what Readwyn does not read.

The doc comments of `parse`, `clipping`, `added`, and their helpers in `crates/ryn-kindle/src/clippings.rs` give the lines, the kind, the page and the location, and the time of a clipping, and `crates/ryn-kindle/src/clippings_words.rs` holds the words of each language.

The book of a clipping: `KindleDevice::clippings` (`crates/ryn-kindle/src/lib.rs`) and `ryn_device::titles::by_title` give the book whose title the clipping names, and `KindleDevice::list_books` the title and the author of a book from its clippings.

Repeats, notes, and deletions: the doc comment of `annotations` gives the later highlight that replaces an earlier one, the note of a highlight, the end of the text at the mark of the clipping limit or of a protected item, and the ID.

The place: `LOCATION_PREFIX` (`crates/ryn-kindle/src/clippings.rs`) gives the position, and `ryn_kindle::capture::capture_by_text` finds each highlight by its text in the library's EPUB. A sync compares the words of a highlight from `My Clippings.txt` with the words of the library highlight of the same ID, whitespace ignored (`crates/ryn-device/src/plan.rs`). Other words are a change of the highlight: Device → Readwyn stores the new words with a new capture in the library's EPUB.

## My Words (Kindle firmware 5 and later)

The Vocabulary Builder keeps its words in `system/vocabulary/vocab.db`, an SQLite database. The module doc of `crates/ryn-kindle/src/vocab.rs` gives the tables, the match of a book, the firmware without words, the profiles, and why Readwyn writes no word. Device → Readwyn brings the words as it does for a Kobo.

## Collections

A classic Kindle of firmware 2.5 to 4 keeps its collections in `system/collections.json`. Readwyn reads and writes the file. The owner's image has no collections file. The module doc of `crates/ryn-kindle/src/collections.rs` gives the file, the versions, the rules of both directions, and the sources. `book_item`, `item_in`, `language`, `edit`, and `CollectionEdits` give the ID of a book, the language of a new collection, and the changes of the file. Readwyn → Device is experimental: no running classic Kindle checked it ("How the collections stay").

- The write follows "Guarded writes". Readwyn does not write a file that is not a JSON object of collections.
- `ryn_kindle::generation` gives why shelves do not go to a Kindle that has opened no book.
- The review of Readwyn → Device lists each collection change.
- Above the changes, a notice with the tag "Experimental" tells the user to restart the Kindle, as "How the collections stay" gives. After the sync, the message ends with the same request.
- The boards are `SyncKindleCollections` and `SyncKindleCollectionsDone`.

### How the collections stay

The module doc of `crates/ryn-kindle/src/collections.rs` gives the allowed sources, their facts, and the answer: the Kindle reads the file at a restart from the Settings menu, so the review tells the user to restart the Kindle from the Settings menu after the sync.

## Reading values

`ProgressChange` (`crates/ryn-kindle/src/write.rs`) gives the values that a Kindle keeps and the position that Readwyn writes, and `KindleDevice::list_books` (`crates/ryn-kindle/src/lib.rs`) the progress that Readwyn reads. The colour of a highlight: `color` in `crates/ryn-kindle/src/krds.rs`.

## What the Sync screen shows

The Sync screen lists each feature that the connected device lacks, with its reason, under "Not available on this Kindle", after the direction cards (the board `SyncKindle` on the canvas page "sync").

The direction cards name each kind of change that the device carries in that direction, and nothing that it lacks. A card without changes keeps this text and says "Up to date".

The support list of the Kindle, near the end of this file, gives each feature for each firmware, and `KindleDevice::unavailable` and `KindleDevice::unavailable_over_mtp` (`crates/ryn-kindle/src/lib.rs`) give the reasons of the features that a Kindle lacks.

## Guarded writes

Readwyn writes the reading state and the collections file in three steps:

1. Before a write, each file goes to `kobo-backups/<time>-kindle.<device>/<path on the device>` in the app folder on the Mac. `<device>` is the first 8 hexadecimal digits of the ID of the Kindle; a Kindle without an ID has no `.<device>`. The folder holds the backups of every e-reader (`docs/storage.md`). The device gets no extra files. A file that the device does not have yet (a new `system/collections.json`) has no backup. A write of progress deletes the older backups of this Kindle: `docs/storage.md`, "Readwyn server", tells which backups stay. `readwyn-cli device restore` puts the files of a backup back (`docs/storage.md`).
2. The new file goes to a temporary name beside the old one, and a rename puts it in place. The temporary file is a new file, also for a new collections file and for the old file that goes back: a file or a symbolic link at its name goes first (`docs/security.md`, "Rules for every boundary").
3. Readwyn reads the file back. An `.mbp` file must give the new position. The collections file must have each book in its new collections and out of the collections that it left. If the check fails, the old file goes back. A new collections file goes away.

The device counts as written to during the write. Eject waits for the write to end, as for a Kobo (`docs/devices/kobo.md`, "Writes in progress and eject").

## The files beside a book

A Kindle keeps the reading state of a book in files beside the book file, in the folder of the book file. One rule tells which book owns each of these files. The reads of the reading state, the write of progress, the check of the generation, and "Remove from device" all use it.

- `ryn_device::files::FatFolders::all_beside` gives the rule, with the rules of the volume, and `FatFolders::beside` gives the entry that a read or a write takes.
- `Form`, `SIDECAR_EXTENSIONS`, `kinds_of`, `is_book_for`, and `beside_checked` of `crates/ryn-kindle/src/lib.rs` give the names, the extensions, and the kinds of book of each file.
- `files_of_the_book` and `own_format_files` of `crates/ryn-kindle/src/krds.rs` give the KRDS files of a shared `.sdr` folder.
- `KindleDevice::remove_book` (`crates/ryn-kindle/src/lib.rs`) gives what a removal deletes and keeps, and `KindleDevice::write_book_with` that a send writes only the book file.

The tests of `crates/ryn-device/src/files_beside_a_book_tests.rs` and `crates/ryn-kindle/src/lib_files_beside_a_book_of_each_kind_tests.rs` give examples of the rule in each Unicode form, letter case, and kind of book.

## Removing a book from the device

"Remove from device" deletes the book file and the files beside it that the book owns alone ("The files beside a book"). `KindleDevice::remove_book` and `KindleDevice::remove_book_noted` (`crates/ryn-kindle/src/lib.rs`) give the files that go and stay, the order, the journal, and the faults that stop the removal.

After the files go, the library removes the record of the path. If the book file is gone already (a removal that stopped before the record), the removal deletes nothing and removes the record.

`docs/security.md`, "A connected Kobo or Kindle", gives the rule for the path. `KindleDevice::device_file_of` (`crates/ryn-kindle/src/lib.rs`) refuses a `card:` key.

## A sync that stops

A sync, a send, or a removal can stop in the middle: the Kindle is unplugged, its disk becomes read-only, or the process stops. These rules keep the promises of `docs/storage.md`, "Faults of the computer". They are the rules of a Kobo (`docs/devices/kobo.md`, "A sync that stops"), with these differences.

- The device ID goes to the Kindle first, before the library registers the device and before any other write ("Device identity").
- A sync to a Kindle writes several files: the `.mbp` file of each book whose position changes, and `system/collections.json`. The sync writes them as one step. If the sync stops in the middle, every file of the Kindle is as before the sync, or every file is as after it. A journal beside the backups in `kobo-backups/<time>-kindle/` names the Kindle (its ID in `.readwyn/device-id`) and the files. At the start of the app and at the start of each sync of that Kindle, Readwyn finds each journal whose process no longer runs and finishes or undoes the write. A file with content that the sync did not write stays as it is: the Kindle or the user changed it after the sync. A book whose `.mbp` file already holds the position gets no write and no backup.
- The journal is on the Mac beside the backups, not on the Kindle. Only the Mac that keeps the backups can put the old files back, and the Kindle gets no extra file.
- The plan of a sync reads each file of the Kindle with a check. If the disk cannot read a file, the sync stops with the message of the fault. A folder that does not read is such a fault too: the checked read of the state of a book never takes it as a folder without the `.mbp` file or the `.sdr` folder, so a sync never takes the highlights of the book as removed (`docs/storage.md`, "Messages"). A missing file, or a file that is not a book, is no data. If the file of the highlights of a book is there but damaged or too large (`BookState::unread_highlights` of `crates/ryn-kindle/src/lib.rs`), Kindle → Readwyn leaves out the highlights of that book, deletes none of them from the library, and names the book under "Left out".
- The apply of a sync opens the library EPUB of each book whose highlights it places in a chapter, before its first write. A fault of the computer at that open (a disk error, a folder of the library that is gone) stops the sync with the message of the fault: a sync never saves a highlight without its chapter because the disk failed. A book without an EPUB, or whose EPUB is gone or damaged, gives its highlights no chapter.
- A send writes each book to a temporary file and renames it into place ("Sending books"). A folder of the path that does not read stops the send with the message of the fault: the check whether the path is free and the lookup of the file of the book never take it as a folder without the file, so the send never writes a second copy of the book or over a file that it cannot see. A send that stops keeps the books that arrived, each whole. The send appends the records of the device paths in one append after the last book. If the process stops before that append, a book that arrived has no record. The next send of the book gives it the same default path, writes nothing if the same bytes are there, and records the path.
- "Remove from device" deletes the book file first, then the files beside it, before the library removes the record of the path. A journal on the Mac names the files ("Removing a book from the device"). At the start of the app and before each removal from that Kindle, Readwyn finds each journal of a stopped removal of that Kindle. If the book file is gone, the files beside it and the empty folders of the book go. If the book file is there, the removal did not begin: only the journal goes. So the Kindle never keeps the `.mbp` file of a book that is gone, and never loses the `.mbp` file of a book that stays. A removal that stopped before the record of the path finishes at the next removal.
- A write that fails gives its fault (`KindleError::fault`). A probe of the mount finds an unclear fault (`docs/storage.md`, "The probe of a fault").

## Device files from calibre

calibre's `metadata.calibre` and `driveinfo.calibre` on a Kindle have the form of those on a Kobo (`docs/devices/kobo.md`, "Device files from calibre"). The owner's image has both: `metadata.calibre` gives the Tamil titles and calibre's `uuid` of the four books. A path in calibre's list is relative to the volume (`documents/...`).

## A Kindle on a Mac that is connected to another server

The Kindle works with the Mac that it is connected to, as a Kobo does (`docs/engine/server.md`). The module doc of `crates/ryn-client/src/device.rs` gives the files of the copy, and `check_and_back_up_kindle` the check and the backup before the write-back.

## Kindles that connect over MTP

These Kindles show their storage over MTP (Media Transfer Protocol), not as a USB volume (the private note `kindle-files-and-connection.md`). Readwyn finds them over USB and syncs them through a mirror of their files. The code is in `crates/ryn-mtp` (`docs/architecture.md`).

| Model | Firmware with MTP |
|---|---|
| Kindle Scribe (2022) | 5.16.3 to 5.20.2.0.1. Its firmware 5.16.1 to 5.16.2.0.1 uses USB mass storage. |
| Kindle (2024) | Every known version, 5.16.21 to 5.20.2.0.1 |
| Kindle Paperwhite (2024) | Every version, 5.17.1.0.2 to 5.20.2.0.1 |
| Kindle Scribe (2024) | Every version, 5.17.3 to 5.20.2.0.1 |
| Kindle Colorsoft | Every version, 5.18.1 to 5.20.2.0.1 |
| Kindle Scribe (3rd generation), Kindle Scribe Colorsoft | Every version, 5.19.2 to 5.20.2.0.1 |
| The models of 2026: Kindle, Paperwhite, Paperwhite Signature, Colorsoft, Colorsoft Signature | 5.20.2.0.1 |

What an MTP Kindle shows:

- `ryn_mtp::KINDLE` gives the USB identity.
- The device hides `system/` in 5.16.3, 5.16.3.1, and from 5.17.1 on (5.16.6 to 5.16.21 are not known), so `system/version.txt` and `system/vocabulary/vocab.db` cannot be read. The list of hidden folders changes with the version.
- The device refuses a transfer into a hidden folder or outside the user storage. From 5.19.2, it refuses the extensions `.aa` and `.aax`.
- `documents/`, the `.sdr` folders, and `documents/My Clippings.txt` stay visible.

### Finding the device

- `ryn_mtp::IDENTITIES` gives the devices that Readwyn opens, and `crates/ryn-mtp/src/usb.rs` the library for MTP.
- The check for new devices runs with the check for volumes (`Backend::detect_devices`, `crates/ryn-mtp/src/devices.rs`).
- Only the process of the app opens the devices (`DeviceSync::use_usb_for_mtp`, `crates/ryn-device-sync/src/mtp.rs`).
- `crates/ryn-mtp/src/worker.rs` and `ryn_mtp::Limits` give the thread and the time limit of each call.

### The mirror

The sync of a volume reads and writes the files of a folder. An MTP device shows no folder. So Readwyn keeps a mirror of each connected device in the app folder. The core finds the folder `Kindle` as it finds a volume, so every rule of this file applies to the mirror. The module doc of `crates/ryn-mtp/src/mirror.rs` gives the folder, the manifest, the refresh, and the write-back, and `kindle`, `entries`, and `annotated_books` of `crates/ryn-mtp/src/select.rs` give the files that the mirror holds.

- `DeviceSync::mtp_refresh` and `DeviceSync::mtp_write_back` (`crates/ryn-device-sync/src/mtp.rs`) give the calls that refresh the mirror first and write it back after (`Mirror::refresh`). The module doc of `crates/ryn-mtp/src/mirror.rs` gives the check of each file before its write, the backup under `kobo-backups/<time>-kindle/` with the name of a backup of a sync over USB, and the heads, the texts, and the stand-ins that never go back.

### Faults

`MtpError` (`crates/ryn-mtp/src/fault.rs`) gives each fault, the programs that can hold the device, and the message. A device that is busy shows "The Kindle is busy" and "Try again" on the Sync screen, and "Try again" finds the devices again.

### What the Sync screen shows for an MTP Kindle

- The name is "Kindle", with the drawing of a modern Kindle and "Connected over USB (MTP)" (`DeviceConnection::Mtp`). `mtp_kindle` (`crates/ryn-device-sync/src/mtp.rs`) gives the firmware of a Kindle that connects over MTP.
- The model is the MTP device name, if the device gives one. So "Model" is not in "Not available on this Kindle".
- `DeviceSync::mtp_facts` (`crates/ryn-device-sync/src/mtp.rs`) gives the free space and the capacity.
- The identity is the random UUID of `.readwyn/device-id` ("Device identity"). Readwyn never reads the serial number. No device confirmed that a Kindle keeps a folder that a computer created ("What only a device can confirm").
- `KindleDevice::unavailable_over_mtp` (`crates/ryn-kindle/src/lib.rs`) gives the parts that a Kindle that hides `system/` lacks, with the reason.
- Progress Readwyn → Kindle and collections stay not available, as for firmware 5 over USB.
- `DeviceSync::mtp_eject` gives "Eject" of an MTP device.
- A device that is busy, held by another program, or not open to the user gets its own panel with "Try again" (`design/quire/SyncMtpBusy.dc.html`, `design/quire/SyncMtpHeld.dc.html`). Its card in the sidebar says "Connected · busy", "Connected · in use", or "Connected · no permission", without "Review changes". "Eject device" stays: it ends the session, also of a busy device, and Readwyn lets the device go.

### A Mac connected to another server

The client reads the mirror as it reads a volume ("A Kindle on a Mac that is connected to another server"). Before it makes the copy (`DeviceCopy`), it refreshes the mirror. After it writes the changes of the server to the mirror, it writes the mirror back to the device. A file that changed on the device stops the write-back, with the reason.

### The test devices

- `ryn-make-fixtures --mtp-device <band> <folder>` writes a test device to `<folder>`, with only what the band shows (`crates/ryn-fixtures/src/mtp.rs`). The doc comments of `Band` give the bands and what each band shows.
- `ryn_mtp::testing::VirtualBus` serves each test device through the virtual device of `mtp-rs` (the module doc of `crates/ryn-mtp/src/testing.rs`).
- The checks are in `crates/ryn-core/tests/checks/mtp.rs` and `crates/ryn-mtp/src/mirror_tests.rs`. Layer 2 is the real USB path: the app in the Linux desktop VM against a USB gadget with the identity of an MTP Kindle or of an Android Tolino of line A4 (`docs/platforms/vm-linux.md`, "The MTP gadget"). On Windows, the same steps run with the gadget over USB/IP and the Windows Portable Devices stack (`docs/platforms/windows.md`, "E-readers over MTP").

## Support by firmware

The support list of the Kindle. readwyn.com shows the same states (`site/data/e-readers.toml`, held by `the_site_shows_the_support_that_the_docs_give`). The states:

- **Supported**: the check named in the row passes. The check runs on test data that Readwyn made (`crates/ryn-fixtures`), on real files of that firmware, or on a copy of the owner's image.
- **Unconfirmed**: Readwyn does it, but only a device of that firmware can confirm it ("What only a device can confirm").
- **Not supported**: Readwyn does not do it for that firmware, and the Sync screen gives the reason.

The firmware lines:

| Line | Firmware | Models |
|---|---|---|
| Classic | 1.x to 4.x | Kindle (1st generation), Kindle 2, Kindle DX, Kindle Keyboard, Kindle 4 and 5 |
| Firmware 5 over USB | 5.0 to 5.19.2.0.1 | Every model from the Kindle Touch to the Paperwhite 5 and the Kindle 11 (2022), and the Kindle Scribe (2022) up to 5.16.2.0.1 |
| MTP | 5.16.3 to 5.20.2.0.1 | The models of "Kindles that connect over MTP" |

| Feature | Classic | Firmware 5 over USB | MTP | Check |
|---|---|---|---|---|
| Find the Kindle, its drawing, the books on it | Supported | Supported | Supported | `crates/ryn-kindle/src/lib_tests.rs`: `a_kindle_is_found_by_its_folders_and_a_kobo_is_not`, `the_books_are_the_files_that_the_kindle_indexes_as_books`; `crates/ryn-core/tests/checks/kindle_image.rs` (the owner's image, a classic Kindle); `crates/ryn-core/tests/checks/mtp.rs`: `an_mtp_kindle_of_each_band_is_found_with_what_it_lacks` (each band) |
| The firmware version | Not supported: the Kindle keeps it in no file of its storage | Supported from 5.3.0 | Unconfirmed on 5.16.6 to 5.16.21, if the device shows `system/`. Not supported on the other builds: `system/` is hidden. | `a_kindle_of_firmware_5_is_modern_and_tells_its_firmware`; `an_mtp_kindle_of_each_band_is_found_with_what_it_lacks`; `crates/ryn-mtp/src/mirror_tests.rs`: `a_band_that_shows_system_gives_its_version` |
| Send books (MOBI 6) | Supported | Supported | Supported | `crates/ryn-core/tests/checks/kindle.rs`: `a_sent_book_is_mobi_and_its_kindle_highlights_anchor_exactly`; `kindle_image.rs`; `crates/ryn-core/tests/checks/mtp.rs`: `a_book_goes_to_an_mtp_kindle_of_each_band_and_leaves_it_with_its_files` (each band) |
| Remove a book from the Kindle | Supported | Supported | Supported | `books_not_in_the_library_are_listed_and_a_book_leaves_with_its_files`; `a_book_goes_to_an_mtp_kindle_of_each_band_and_leaves_it_with_its_files`; `crates/ryn-mtp/src/mirror_tests.rs`: `a_removed_book_goes_with_its_sdr_folder_contents_first` |
| Progress, Kindle → Readwyn | Supported (MOBI books) | Supported (MOBI and KF8 books) | Supported (KRDS files) | `device_to_readwyn_brings_progress_and_annotations_and_registers_the_kindle`; `crates/ryn-kindle/tests/real_krds.rs` (files of firmware 5.17.1); `kindle_image.rs`; `crates/ryn-core/tests/checks/mtp.rs`: `device_to_readwyn_brings_the_progress_and_the_highlight_of_each_band_and_writes_the_id` (each band) |
| Progress, Readwyn → Kindle | Supported, for a book that the Kindle opened | Not supported: the Kindle keeps it in `cc.db`, which USB does not show | Not supported | `readwyn_to_device_writes_progress_and_shelves_after_a_backup`; `kindle_image.rs` |
| Highlights and notes, Kindle → Readwyn | Supported | Supported (KRDS files; `My Clippings.txt` for KFX books) | Supported (KRDS files; `My Clippings.txt` for KFX books) | `device_to_readwyn_brings_progress_and_annotations_and_registers_the_kindle`, `highlights_of_a_kfx_book_come_from_my_clippings`; `real_krds.rs`; `crates/ryn-kindle/tests/real_clippings.rs`; `device_to_readwyn_brings_the_progress_and_the_highlight_of_each_band_and_writes_the_id` (each band) |
| `My Clippings.txt` in every language of the firmware | Supported | Supported | Supported: the file is visible over MTP, and the same parser reads it | `crates/ryn-kindle/src/clippings_languages_tests.rs` (all tests) |
| Highlights and notes, Readwyn → Kindle | Not supported | Not supported | Not supported | — |
| Highlight colours, Kindle → Readwyn | Not supported: no colours | Supported from 5.18.1 for yellow, pink, blue, and green. The Kindles with a colour screen connect over MTP. | Supported from 5.18.1 | `crates/ryn-kindle/src/krds_colours_tests.rs` (all tests); `a_colour_of_kindle_firmware_5_18_comes_in_and_a_highlight_without_one_keeps_its_colour`; `device_to_readwyn_brings_the_progress_and_the_highlight_of_each_band_and_writes_the_id` (the band 5.20) |
| My Words, Kindle → Readwyn | Not supported: no Vocabulary Builder | Supported from 5.4.2 | Unconfirmed on 5.16.6 to 5.16.21, if the device shows `system/`. Not supported on the other builds: `vocab.db` is in `system/`. | `crates/ryn-kindle/src/vocab_tests.rs`; `crates/ryn-kindle/tests/real_vocab.rs`; `an_mtp_kindle_of_each_band_is_found_with_what_it_lacks` (the reason on the bands that hide `system/`) |
| Status, rating, time read | Not supported | Not supported | Not supported | — |
| Shelves as collections, Kindle → Readwyn | Supported from 2.5 | Not supported: collections are in `cc.db` | Not supported | `crates/ryn-kindle/src/collections_tests.rs`: `collections_name_books_by_path_hash_or_asin` |
| Shelves as collections, Readwyn → Kindle | Unconfirmed from 2.5 (experimental, after a restart of the Kindle) | Not supported | Not supported | `shelves_go_to_kindle_collections_with_the_ids_of_the_kindle`; `kindle_image.rs`: `shelves_go_to_a_copy_of_the_kindle_image` |
| Eject after the writes | Supported | Supported | Supported: "Eject" closes the MTP session | `eject_waits_and_ejects_a_kindle`; `kindle_image.rs`; `crates/ryn-core/tests/checks/mtp.rs`: `eject_ends_the_session_and_the_kindle_comes_back_when_it_connects_again` |

## What only a device can confirm

Only a device of the firmware can confirm these items, so the support list marks them "unconfirmed" or keeps the feature out. Readwyn has no Kindle of firmware 5 to check them, and the owner decided to buy no device for the checks.

- Collections on a classic Kindle: whether the Kindle keeps a `system/collections.json` that a computer wrote until its restart, and the letter case of the SHA-1 of a path.
- Firmware 1.x to 4.x: the full list of book extensions, and the products of the USB connection.
- Firmware 4.1.x in another language: the name of the clippings file. Readwyn reads only `My Clippings.txt`.
- Firmware 5: whether the device accepts a KRDS file that another program wrote. So progress, highlights, and notes do not go to the Kindle.
- Firmware 5: whether the device shows a row of `vocab.db` that another program wrote. So words do not go to the Kindle.
- Firmware 5.20.x: the stored values of the highlight colours (the Kindle Scribe Colorsoft).
- The models with MTP: whether a model can also offer USB mass storage.
- MTP 5.16.6 to 5.16.21: whether the device shows `system/`. The test device of the band 5.16.6 shows it, so the support list marks the firmware version and My Words "unconfirmed" on these builds.
- MTP 5.20.1 and later: whether the reading state is in `system/.book_state/`, which the device hides, and not in the `.sdr` folders. If it is, progress Kindle → Readwyn over MTP needs another source on these builds.
- MTP: whether the device keeps a folder that a computer created at the root of the storage (`.readwyn/`), and whether it indexes a book that a computer sent over MTP at once.
- MTP: whether the responder offers a rename. Readwyn writes in a safe order with and without a rename ("Sending books").
- MTP: the time zone of the modification times that the responder gives. Readwyn takes them as UTC. A wrong zone shifts the times that the sync reads from the files of the mirror, for example the time of a KRDS file if `lpr` has no time. The write-back check compares a fresh listing of the device with the times that the device gave before, so the zone does not change the check.
- MTP: the letter case of names. The storage is ext4, so two names can differ only in letter case. The mirror keeps one of them ("Kindles that connect over MTP").
- Every firmware: the cover that the device shows for a sent book. Readwyn expects the cover image in the file for both content types, because Readwyn writes no ASIN ("Sending books"). Readwyn does not know which image the device uses if the file has no cover image.
- MTP: whether the device asks the user to allow the file transfer before it shows its storage.
- Every firmware: how the Kindle shows a book that Readwyn sent, and where it shows a highlight on the page.

The checks of `crates/ryn-core/tests/checks/kindle_image.rs` run on a copy of the files of the owner's image:

- The eject step of `every_feature_with_the_kindle_image` needs a mounted volume. On a folder of copied files, for example in a container without udisks, the eject fails. The test VM (`tools/readwyn-vm kindle`) checks the eject.
- The two tests change the files that they get. `every_feature_with_the_kindle_image` writes `system/collections.json`, and `shelves_go_to_a_copy_of_the_kindle_image` checks that the files have none. Give each test its own copy: on one copy, the second test fails.

