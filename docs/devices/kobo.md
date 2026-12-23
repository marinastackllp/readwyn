# The Kobo database

This file records what Readwyn knows about the Kobo's database, `.kobo/KoboReader.sqlite`, and how Readwyn writes to it. An observation without another source comes from the owner's Kobo Libra Colour (product ID 390, firmware 4.45.23792, `DbVersion` 176).

`docs/security.md` gives the limits of each file that Readwyn reads from a Kobo.

The private notes `kobo-database.md`, `kobo-rows.md`, `kobo-import-and-files.md`, and `tolino.md` are the basis of the device rules of this file. The sections below give what Readwyn does.

## Supported database versions

The firmware records the version of its database in `DbVersion.version` and upgrades the database step by step. Readwyn reads and writes the databases of versions 126 to 222:

| Database version | Firmware |
|---|---|
| 126 | Kobo 3.19, the last firmware of the Kobo Mini |
| 129 to 176 | Kobo 4.0 to 4.46 |
| 188 to 220 | Tolino 5.0 to 5.18 (Kobo-made), and the Kobo build 5.18.270971 |
| 222 | Kobo 6.0 |

The owner chose this range. It starts at 126 because firmware 3.19 is the last firmware of the Kobo Mini, and every Kobo from the Touch (device ID 310) on can run 3.19 or a later firmware. It ends at 222 because 6.0 is the newest firmware whose database layout Readwyn knows. Before 3.19, the steps of the upgrade differ between builds, and the tests of Readwyn cover no such layout. A Kobo with an older firmware gets the reason "Update the Kobo".

Before each write to the database, Readwyn reads the version and the columns of each table that it reads or writes. Readwyn writes only if all of these are true:

- `DbVersion` has a number, the way the firmware reads it: the value of the first row as an integer.
- The number is from 126 to 222.
- Each table has the columns of that version, and no other column. SQLite compares column names without case, so the check does too.

The check allows the differences of three upgrade paths:

- Firmware 3.19 has its own step 126. A Kobo that ran it has none of the ten `content` columns and the two `user` columns of the step 126 of firmware 4.0 (for example `content.TimeSpentReading`), also after later upgrades. The check allows all twelve to be missing at versions 126 to 176, but not a part of them.
- Firmware 3.4.1 ran step 98 without `Bookmark.SyncTime`. The check allows that column to be missing at versions 99 to 176.
- Firmware 5.18 adds `content.CloudSyncStatus`, `content.KoboCloudVersion`, and `user.StackSubscription` with coded names. Step 222 of firmware 6.0 renames them. The check allows either name at versions 210 to 221.

If the check fails, Readwyn makes no backup and writes nothing. The user sees the reason in two places:

- The error of the write names the database version. For a version below 126, it also tells the user to update the Kobo. For a table with other columns, it names the table.
- The list "Not available on this Kobo" of the Sync screen gives the same reason for each feature that goes to the device: progress, reading values (status, rating, and time read), highlights and notes, My Words, and shelves. The card Readwyn → Device carries nothing and cannot open the review (the board `design/quire/SyncKoboUnknownDatabase.dc.html`). The review has no rows of these features. The apply checks the layout again before it changes the library or the device.

Device → Readwyn reads every layout, also an unknown one. A column that a layout lacks gives no value. It does not fail the read.

## Tolino 5.x

The Kobo-made Tolinos run the Kobo firmware 5.x and keep the same database and files as a Kobo. Readwyn finds them as a Kobo and uses the Kobo code for them.

- `ryn_kobo::drawing_product` gives the drawing of the device box. An ID without a drawing gets the generic drawing of the UI.
- The volume label of both brands is `eReader`, and the USB strings are the same. The UI names a Tolino by its model and calls its maker "Kobo".

## Highlight colours

The module doc of `crates/ryn-kobo/src/color.rs` gives the values of `Bookmark.Color`, the database versions that have the column, and what a Kobo without the column gives.

## The `Bookmark` row of a highlight

The device holds highlights, notes, dog-ears, and stylus markups in this table. Readwyn reads highlights and notes only (`KoboDevice::read_annotations` in `crates/ryn-kobo/src/lib.rs`). `kind_without_type` (`crates/ryn-kobo/src/lib.rs`) gives the kind of a row without a `Type`, and `ryn_kobo::device_flag` gives how a hidden row reads. The module doc of `crates/ryn-kobo/src/write.rs` gives the values of the rows that Readwyn writes, and the module doc of `crates/ryn-kobo/src/position.rs` gives the positions in an EPUB that is not a KEPUB (`crates/ryn-formats/src/point.rs` gives the `point(...)` form). `crates/ryn-device/src/plan.rs` gives which highlight changes go to the device.

## KEPUB conversion

The Kobo places highlights in KEPUB books through `koboSpan` elements. On send, Readwyn converts an EPUB to a KEPUB. The doc comments of `crates/ryn-kobo/src/kepubify.rs` (the module, `convert`, and `convert_chapter`) give the spans, the rules of `docs/security.md`, "Files that the app writes from a book", that each entry goes through first, and the chapter that already has spans.

The device path is `Books/<first author> - <title>.kepub.epub`, or `.epub` for an unconverted file. A comic goes as a CBZ without a conversion (`docs/reading/comics.md`, "Kobo"). `ryn_device::files::sanitize_component` gives the limits of the name. If the default path is taken, the send takes the first free numbered path (`ryn_device::files::numbered_path`). The compare is the compare of the FAT volume of the device (`ryn_device::files::fat_form`; `find_file`, `stored_path`, and `FileFinder` give the lookups and the reason). The doc comments of `crates/ryn-device-sync/src/send_paths.rs` give when a path is taken (`SendPaths::taken`), when a file of the device is the file of the book (`Chosen::for_bytes`), and the other libraries that do not open (`DeviceSync::paths_of_other_libraries`). The comments of `plan_kobo` (`crates/ryn-device-sync/src/send_to_device.rs`) give when a recorded path stays, also on the SD card (`card:<path>`).

Readwyn adds no row of a book to the database on a send. The Kobo firmware adds the row when the Kobo leaves USB mode. A send changes the row of a book that the Kobo has added only for its details ("The details of a sent book").

## The details of a sent book

The Kobo takes the details of a book from the package document of the file when it adds the book, and does not read the file again later. "Edit details" changes the details of the library only (`docs/storage.md`), so the footer of the sheet says that the Kobo keeps the old details until the user sends the book again. A send gives the Kobo the details of the library. `device_book` (`crates/ryn-kobo/src/kepubify.rs`) gives the file, and `crates/ryn-kobo/src/send.rs` gives the rest: the module doc, `SentFiles` (one list of the device for a send), `SentFiles::send_book` (the steps that keep the row of a book that the Kobo has added), `row_of`, `values` (the columns), and `only_package_differs`. `ryn_device::files::found_device_file` finds the file of the book as the FAT volume does. A `content` table that takes no write ("Safe writes", rule 7) keeps the details out (`crates/ryn-kobo/src/write.rs`), and the Kobo then adds the book again as a new book.

- The same rules hold for a send through another Mac (`docs/engine/server.md`, "A Kobo or a Kindle on a Mac that is connected to another server"). The server runs the send on the copy of the device, so the copy holds the file of each book of the send in full: the send must read the file on the device to keep the row. The client and the copy find the file at the recorded path as the FAT volume does, also when the client or the server is a computer with Linux or Windows.
- The send does not change the cover. The Kobo shows the cover image of the file, and the file keeps the cover of the library file, not the cover of the library.

## Device identity: `.readwyn/device-id`

The module doc of `crates/ryn-device/src/identity.rs` and its items (`read_device_id`, `holds_unread_id`, `write_device_id_at`) give the file, its form, and when Readwyn reads and writes it. The device key in the log is `kobo:<uuid>` (`ryn_kobo::identity::device_key`, `docs/storage.md`).

- `check_id_file` (`crates/ryn-device-sync/src/device_sync.rs`) gives the refusal of a file that gives no ID, and `write_device_id_at` the refusal of a `.readwyn` that is not a real folder.
- The file never stops a write ("Safe writes", rule 4).

## Reading values

Readwyn → Device sets reading values in the `content` row of a book and in the `ratings` table. `write_book_values` (`crates/ryn-kobo/src/write.rs`) gives the columns and their forms, and `Place` and `KoboDevice::place_at` give the place where the Kobo opens the book. `KoboDevice::read_books` (`crates/ryn-kobo/src/lib.rs`) reads the values, and `ryn_kobo::parse_kobo_date` gives the date forms that read.

`BookPlanner::mark_newer` (`crates/ryn-device-sync/src/device_sync.rs`) gives the times that a sync preview compares to mark a row whose target is newer.

## Safe writes

The database is in WAL mode (header bytes 18 and 19 are 2). The Kobo must find a clean database when it leaves USB mode, so a write must leave no `-wal` or `-shm` file.

These rules apply to every write to the database: highlights, notes, reading values, words, collections, and the details of a sent book.

0. Write only to a layout that Readwyn knows ("Supported database versions"). The check comes before the backup.
1. Before each write, copy `KoboReader.sqlite` (and its `-wal` file, if it is not empty) to `kobo-backups/<time>.<device>/` in the app folder (`docs/storage.md`). `<device>` is the first 8 hexadecimal digits of the ID of the Kobo (`KoboDevice::backup_suffix`). A Kobo without an ID gets `kobo-backups/<time>/`. The copy is durable before the first write to the device: each file goes through a temporary file and a sync, and the new folders sync. `<time>` has the form `2026-10-03T20-19-47Z`. The device gets no extra files. If the database or the `-wal` file is larger than the limit of `docs/security.md`, or is not a regular file, refuse the write. After the copy and before the write, delete the older Kobo backups: `docs/storage.md`, "Readwyn server", tells which backups stay.
2. Write all changes in one `IMMEDIATE` transaction. Read the rows back and check them before the commit.
3. Checkpoint the WAL, then check the rows again through a new connection. If that check fails, put the backup back ("The restore of a backup").
4. Write nothing while the device has book files that are not in its database: the Kobo is still adding books. The message names the first five files and counts them all (`kobo-still-adding-files`, `core-sync-kobo-adding-files`), so the user can find a file that the Kobo never adds. The contents of the device tell this before a review: the Sync screen then counts the sent books apart ("1 sent, added after you eject"), and the card Readwyn → Device asks for the eject before a review. A file counts only if the Kobo imports it (the module doc of `crates/ryn-kobo/src/scan.rs`), because a file that the Kobo never imports would stop every write. Readwyn counts only the book types that every firmware from 3.19 to 6.0 imports.
   - Readwyn does not read the user setting `ExcludeSyncFolders` of `.kobo/Kobo/Kobo eReader.conf`. A book file in such a folder stops the writes until the user moves it.
   - Exception: the update of the row of a sent book does not count a file that the same send wrote ("The details of a sent book").
5. Write only over USB. Readwyn reaches the database only through the mounted volume, and the Kobo does not use its database while it is in USB mode.
6. Before the backup, check the pages of the database with `PRAGMA quick_check`. If the check finds damage, refuse the write (`kobo-damaged-write`): a first row that is not `ok`, or the error of a damaged database or of a file that is no database (`SQLITE_CORRUPT`, `SQLITE_NOTADB`). Any other error of the check is not damage: a disk error gives the fault of the Kobo (`docs/storage.md`, "Faults of the computer"), and a check that runs past its time limit gives `kobo-database-unreadable`.
7. Leave out the changes of each table that is not a plain table with the columns of the write, or that carries a trigger. The review names each part that the sync leaves out (`docs/security.md`, "A connected Kobo or Kindle"). The database of `~/kobo/kobo.img` (firmware 4.45.23792) has one trigger, `kobo_plus_asset_cleanup` on `KoboPlusAssetGroup`, and no view. The tables that the sync writes carry no trigger, so this rule leaves out no write on that device.

`docs/security.md`, "A connected Kobo or Kindle", gives the checks before SQLite opens the database and the time limits of the statements.

### The restore of a backup

A write puts the backup back if the check after the commit fails, or if the rename of the file of a sent book fails ("The details of a sent book"). The restore is a write of its own, and a stop at any step leaves a whole database (`KoboDevice::restore`):

1. A backup with a `-wal` file is folded into one database file first: a copy of both in a temporary folder of the Mac, and a checkpoint there. So the changes of the Kobo in its `-wal` file come back too.
2. The database file of the backup goes to a temporary file beside the device database (`ryn_device::files::temp_file_of`).
3. The changes in the `-wal` or `-journal` file of the device database go into that database, its `-wal`, `-shm`, and `-journal` files go, and the folder syncs. SQLite would put the pages of these files over the database of the backup at the next open. A database that is too damaged to take the changes only loses the files. Any other error fails the restore, and the device database stays.
4. The temporary file syncs, one rename puts it in the place of the device database, and the folder syncs (`ryn_device::files::commit`). A stop before the rename keeps the database of the write. A stop after it keeps the database of the backup.

If a step fails, the temporary file goes, and the error of the step is the error of the write. A test stops or fails the guarded write, the restore, and the send of a book at each step, and checks that the database holds the state before the write or after it (`crates/ryn-kobo/src/write_stops_tests.rs`).

`readwyn-cli device restore` puts a Kobo backup back with the same steps (`KoboDevice::restore_backup`, `crates/ryn-kobo/src/write_restore_backup_tests.rs`). The core checks that the backup is of this Kobo (`DeviceSync::restore_device_backup_at`). Then:

1. The files of the backup go to a temporary folder of the Mac first, and fold there. So the prune of the next step cannot remove the files that the restore reads.
2. If the database of the backup does not pass `PRAGMA quick_check` or has no table `content`, the restore writes nothing (`kobo-damaged-backup`).
3. The database of the Kobo goes to a new backup (step 1 of "Safe writes"). A restore of that backup undoes the restore. The database of the Kobo needs no check: a restore can replace a damaged database.
4. The steps 2 to 4 of the list above put the database of the backup in place.

The restore puts back the whole database: each change on the Kobo after the backup goes too, for example a new highlight. The new backup keeps these changes.

## Reading the database

A read of the device database writes nothing to the Kobo: no checkpoint of the WAL, no rollback of a journal, no removal of a file, and no new file (`KoboDevice::open_for_reading`).

- A database without changes in a `-wal` or `-journal` file opens read-only and immutable (the URI parameters `mode=ro` and `immutable=1`). SQLite then makes no `-wal` or `-shm` file and takes no lock. This is the state after an eject, and after each guarded write. A plain read-only connection is not enough: it makes `-wal` and `-shm` files beside a database in WAL mode, and leaves them when it closes.
- A database with changes in its `-wal` file (a Kobo that left USB mode without a clean close) or in its `-journal` file is copied with these files to a temporary folder of the Mac, with the limits of the backup (`MAX_BACKUP_FILE`). The connection reads the copy, and SQLite folds the changes into the copy only. So the read sees the changes, and the files of the Kobo stay as they are until a guarded write, whose backup holds them.
- The Kobo does not use its database in USB mode (rule 5), so the file does not change under an immutable connection. Readwyn opens a connection for reading, reads, and drops it at once.
- The macOS system `sqlite3` keeps WAL files, so Readwyn uses its bundled SQLite.

## My Words: the `WordList` table

The module doc of `crates/ryn-kobo/src/words.rs` gives the table, its columns, the database versions that have it, and the write. `dict_suffix` gives the `DictSuffix` that Readwyn writes.

## Collections: the `Shelf` and `ShelfContent` tables

A library shelf is a Kobo collection of the same name (`docs/features.md` row 7). The module doc of `crates/ryn-kobo/src/collections.rs` gives the tables, the flags, the collections of the device, and the rows that Readwyn writes. `add_to_collection` (`crates/ryn-kobo/src/write.rs`) gives the values of a new collection and the `Id` of a new collection whose name another collection has.

## Removing a book from the device

"Remove from device" (`docs/features.md` row 7) deletes the book file only. `KoboDevice::remove_book` (`crates/ryn-kobo/src/facts.rs`) gives what goes, what stays, and what the removal refuses. So the rule of the files beside a book of the Kindle (`docs/devices/kindle.md`, "The files beside a book") does not apply.

After the file goes, the library removes the record of its path. If the file is gone already (a removal that stopped before the record), the removal deletes nothing and removes the record. A folder of the path that does not read is no file that is gone: the removal stops with the message of the fault, and the record stays (`docs/storage.md`, "Messages").

## Writes in progress and eject

`ryn_device::facts::WriteGuard` gives the writes during which the app marks a device as written to, and the wait of the eject.

Then `system_eject` (`crates/ryn-device-sync/src/eject.rs`) gives the deadlines of the eject and the tries of a busy device, and `DeviceSync::eject` (`crates/ryn-device-sync/src/devices.rs`) runs it without a lock.

The comment of the plan in `send_to_device_of`, `SendTurn`, and `still_to_record` (`crates/ryn-device-sync/src/send_to_device.rs`) give the library lock of "Send to device", the one send at a time to one device, and the records after the writes.

`KoboDevice::space` and `KoboDevice::book_count` give the free space, the size, and the number of books of the device.

## A sync that stops

A sync, a send, or a removal can stop in the middle: the Kobo is unplugged, its disk becomes read-only, or the process stops. These rules keep the promises of `docs/storage.md`, "Faults of the computer".

- The device ID goes to the Kobo first. If the Kobo has no ID, a sync or a send writes `.readwyn/device-id` before the library registers the device (`DeviceRegistered`), and before any other write ("Device identity: `.readwyn/device-id`"). The apply of a sync writes the ID of its plan before its first append. If the process stops after the write of the ID, the next sync or send reads the ID and registers the device.
- The apply of a sync reads the ID again before it writes. An ID file that the disk cannot read stops the sync with the fault of the Kobo. If the ID of the plan is gone, the Kobo left: the sync stops with `fault-device-gone`. If the Kobo has another ID, the sync stops with `core-sync-other-device`.
- Each write to the database keeps a backup in `kobo-backups/` first, and writes its changes in one checked transaction ("Safe writes"). So a write that stops leaves the database as it was before the sync, or as it is after it.
- The plan reads `metadata.calibre` with a check. If the disk cannot read it, the sync stops with the message of the fault. The records of the sync go to the library in one append (`docs/storage.md`).
- The plan reads each book file for the capture of a highlight with a check: the KEPUB on the Kobo and the EPUB of the library. If the disk cannot read the KEPUB, the sync stops with the fault of the Kobo. If the disk of the Mac cannot read the EPUB of the library, the sync stops with the fault of the Mac. So a highlight never comes to the library without its anchor, or with the anchor of another file. A book file that is missing or that does not parse gives no capture.
- The plan reads the package version of the KEPUB on the Kobo and of each EPUB of the library with a check. The version picks the EPUB of the library through which the positions map ("Versions of a book on the device"). If the disk cannot read the KEPUB, the sync stops with the fault of the Kobo. If the disk of the Mac cannot read an EPUB of the library, the sync stops with the fault of the Mac. So a read that failed never makes the plan take another file of the library, with another content hash in the anchor of a highlight.
- A backup in `kobo-backups/` is a file of the Mac. An error of the backup folder, of a copy in it, or of the sync of `kobo-backups/` and the app folder gives the fault of the Mac, never a fault of the Kobo: `fault-read-only`, `fault-no-access`, `fault-folder-gone`, `fault-file-gone`, or `fault-disk-full`. If the error does not tell the fault, a probe of the folder of the file finds it. A read error of the database of the Kobo during the copy stays a fault of the Kobo.
- The new backup comes before the removal of the old backups. A stop between the two leaves the old backups and the new backup, each whole: one backup more than before the sync. The next write to the Kobo removes the backups past the limit.
- The registration of a Kobo (`DeviceRegistered`) reads `.kobo/version` with a check. If the disk cannot read the file, the sync or the send stops with the message of the fault: the record never keeps "no model" for a read that failed. A missing or malformed file is no model.
- After the removal of old backups, the folder `kobo-backups/` is synced, so a power loss does not bring a removed backup back. If the sync fails, the sync of the Kobo stops before its first write to the Kobo.
- A sync appends the records of the library before it writes to the Kobo. The next sync builds its plan again from the library and the Kobo, so it finds each change that did not reach the Kobo.
- A send writes each book to a temporary name beside it and renames it into place. The temporary name holds the ID of the process that writes. So the Kobo never holds a part of a book under its real name. The file is synced before the rename, and the folder after it, before the library records the path. If a write fails, the temporary file goes. A temporary file that a stop or a power loss leaves on the Kobo goes at the next write to its folder or at the next start of the app. The file of a process that runs stays.
- A send that stops keeps the books that arrived, each whole, as an import does. Each book is an item of its own: the record of its device path (`DevicePathSet`) follows its copy. If the copy of one book fails, the send skips the book with the message of the fault and goes on with the next book.
- A removal that stopped finishes. "Remove from device" deletes the file and syncs its folder, then removes the record of its path. If the file is gone already, the removal removes the record ("Removing a book from the device").
- If the Kobo leaves during a write (a disk error, or a file or a folder that is missing), the user reads `fault-device-gone`. If its disk becomes read-only, the user reads `fault-device-read-only`. If its disk is full, the user reads `fault-disk-full` (`docs/storage.md`, "Messages"). If the error does not tell the fault, a probe of the mount finds it (`docs/storage.md`, "The probe of a fault").

## Device files from calibre

`crates/ryn-device/src/calibre.rs` gives the two files that calibre writes and Readwyn reads (`LIST_FILE`, `DRIVE_INFO_FILE`, `read_calibre_list`), and the order of the matching (`match_books`). The importer keeps each book's calibre `uuid` in the extra field `calibre:uuid` (`ryn_importer::CALIBRE_UUID`), so books that calibre sent to the device match library books.

If two device files match one library book (the EPUB of a send with "Convert EPUB to KEPUB when sending" off and the KEPUB of a later send with it on), the sync takes the file at the device path that the log recorded, else the file with the latest `DateLastRead`. The sync reads and writes only that file, and records only its path.

`ryn_device::files::FileFinder` gives how the list of the books on the device, the plan of a sync, and the copy of the device for another computer find the file of each book.

## Versions of a book on the device

A KEPUB on the device is made from an EPUB 2 (its package says `version="2.0"`) or from an EPUB 3 (`version="3.0"`). A book of the library can have both: the EPUB 2 original and the converted EPUB 3 of its file group (`docs/storage.md`).

- A sync reads the `version` of the package of each book on the device. `library_file` (`crates/ryn-device-sync/src/device_sync.rs`) gives the file of the library through which the positions map: the file of the same major version (case 1), else the reading EPUB.
- If the sync uses the reading EPUB and a chapter of the device's book has no chapter of the same path, it matches the chapter with the same text. If no chapter has the same text, it matches the chapter that shares the most text with it at its start and at its end. The offsets then carry over only through that shared text, as `docs/features.md` row 10 states.
- "Send to device" sends the reading EPUB with the details of the library in its package document, as a KEPUB if the option is on ("The details of a sent book"). A book that is already on the device stays valid through case 1.

## Compatibility with each firmware

Each rule of the Kobo code that depends on the firmware holds for the supported database versions 126 to 222. The module doc of `crates/ryn-kobo/src/layout.rs` gives the first and the last database version of each table and column, and the tests of each layout. The doc comment of the item of each rule gives the versions that decide it: the module docs of `crates/ryn-kobo/src/words.rs`, `crates/ryn-kobo/src/collections.rs`, and `crates/ryn-kobo/src/color.rs`, `Columns` and `write_book_values` in `crates/ryn-kobo/src/write.rs`, and `read_version` in `crates/ryn-kobo/src/lib.rs`.

## The Android Tolinos

The Tolinos before the Kobo-made models run Android, with the Tolino firmware 1.x to 16.x (the private note `tolino.md`). The device keeps the reading state (books, progress, highlights, notes, bookmarks, collections, and saved words) in a database inside the device, not on the storage that a computer sees. So Readwyn does only what the storage allows: it sends books, removes books, and reads the highlights and notes of the file `notes.txt`. Nothing else goes either way. The Sync screen lists each part that the device lacks under "Not available on this Tolino", with the reason (the board `design/quire/SyncAndroidTolino.dc.html`).

The code of the device is in `crates/ryn-device/src/android_tolino.rs` (the storage) and `crates/ryn-device/src/android_tolino_notes.rs` (`notes.txt`). `crates/ryn-device-sync/src/tolino.rs` gives the books, the highlights, and the parts that the device lacks, and `crates/ryn-device-sync/src/tolino_send.rs` gives the send. The core calls the device as `Ereader::Tolino` (`crates/ryn-device-sync/src/ereader.rs`).

### How Readwyn finds an Android Tolino

The module doc of `crates/ryn-device/src/android_tolino.rs`, `is_android_tolino`, and `parse_device_xml` give the signs of an Android Tolino and its firmware version.

- A device without `device.xml` has no known firmware. The storage does not name the model, so the device shows as "Tolino", and "Model" is under "Not available on this Tolino".
- `detect_in` (`crates/ryn-device-sync/src/ereader.rs`) gives the device of a folder that has the signs of a Kindle and of an Android Tolino.
- The line A4 (Android 8.1) shows its storage over MTP only. Readwyn finds it over USB by its identity `0x4173:0x8000` and keeps a mirror of its files in the app folder (`crates/ryn-mtp`; `docs/devices/kindle.md`, "Kindles that connect over MTP"). The rules of this section apply to the mirror, and each change goes back to the device after the call. The sync screen says "Connected over USB (MTP)". The storage does not name the model. Android 8.1 uses the model name as the MTP device name: no device confirmed this. So over MTP the model comes from the MTP device name, and "Not available on this Tolino" has no row "Model" (`DeviceSync::mtp_facts`, `crates/ryn-device-sync/src/mtp.rs`).
- `tolino` in `crates/ryn-mtp/src/select.rs` gives the files that the mirror of a Tolino holds. A send of a book whose file the mirror holds as a head or a stand-in writes the book again: the mirror cannot compare its bytes. The check is `an_android_tolino_over_mtp_takes_books_and_gives_the_highlights_of_notes_txt` (`crates/ryn-core/tests/checks/mtp.rs`).

### Device identity

An Android Tolino gets `.readwyn/device-id` at its first send or sync, as every e-reader ("Device identity: `.readwyn/device-id`"). Its key in the log is `tolino:<uuid>` (`ryn_device::android_tolino::device_key`). `AndroidTolino::device_id` gives why the file is never a book of the device.

### Sending a book

"Send to device" writes one file of each book into the folder `Books/`. The module doc of `crates/ryn-device-sync/src/tolino_send.rs` and `DeviceSync::send_to_tolino` give the file of each book and the books that the send skips.

`ryn_device::android_tolino::device_path` gives the path of a sent book, and `AndroidTolino::write_book_with` the write. As for a Kobo ("KEPUB conversion"), the send takes the first free numbered path if the default path is taken. A file that no library records, with the bytes that the send writes, is the file of the book: the send writes nothing there and records the path. A file with the same bytes at the recorded path gives "already on the device".

`DeviceSync::send_to_tolino` and the comment of its recorded path give when a recorded path stays: the device keeps the reading state of a book by its path, and a moved or renamed file loses it.

### Shelves as folders

`AndroidTolino::takes_shelves` gives the firmware that puts a book of a subfolder of `Books/` into a collection, and `ryn_device::android_tolino::shelf_folder` gives the folder of a shelf. So a send of a book of a library shelf writes it into `Books/<shelf>/`. `shelf_of` and the module doc of `crates/ryn-device-sync/src/tolino_send.rs` give the shelf of a book, the device that does not tell its firmware, and why the folders go one way.

### Removing a book

`AndroidTolino::remove_book` gives the removal. A file that is gone already deletes nothing, and the library removes the record.

### Highlights and notes from `notes.txt`

Device → Readwyn reads `notes.txt`, and Readwyn never writes it. The module doc of `crates/ryn-device/src/android_tolino_notes.rs` and its items (`parse`, `entry`, `NoteEntry`, `entry_id`, `annotations`) give the file, the rules of the parser, the merge of the entries of one highlight, the ID, and the kinds. The words of each language are in one table: the module doc of `crates/ryn-device/src/android_tolino_notes_words.rs` and `LANGUAGES`. The tests of each row are in `crates/ryn-device/src/android_tolino_notes_languages_tests.rs`. `ryn_device::titles::by_title` gives the book of an entry, as for an entry of `My Clippings.txt` of a Kindle (`docs/devices/kindle.md`, "Highlights from My Clippings.txt"). `AndroidTolino::notes_checked` gives the read of the file and its faults.

`DeviceState::read_tolino` (`crates/ryn-device-sync/src/device_sync.rs`) gives the count of the unknown entries in the review. `tolino_capture` gives the place of a highlight, and the comment of `adds_only` in `BookPlanner::plan` gives why the sync only adds. The Notebook keeps a highlight without a place with the reason.

### What an Android Tolino lacks

`unavailable` (`crates/ryn-device-sync/src/tolino.rs`) gives the parts under "Not available on this Tolino" and their order. So the card Readwyn → Device carries no change. It says: "Send and remove books on their book pages: EPUB, PDF, and TXT go into the folder Books, and a book of a shelf into a folder of the shelf. Nothing else goes to this Tolino. The list below tells why." The Sync screen shows no options for the device: neither option acts on it. "Eject device" works: the Tolino of the mass-storage lines adds the books that it got only after the computer lets go of it.

## Support by firmware

The support list of the Kobo and the Kobo-made Tolinos. readwyn.com shows the same states (`site/data/e-readers.toml`, held by `the_site_shows_the_support_that_the_docs_give`). The states:

- **Supported**: the check named in the row passes. The check runs on test data that Readwyn made for each database version of the line (`crates/ryn-fixtures/src/kobo_layouts.rs`), or on a copy of the owner's image.
- **Unconfirmed**: Readwyn does it, but only a device of that firmware can confirm it ("What only a device can confirm").
- **Not supported**: Readwyn does not do it for that firmware, and the Sync screen gives the reason.

The firmware lines:

| Line | Firmware | Database versions |
|---|---|---|
| Before 3.19 | Kobo 1.x to 3.18 | below 126 |
| Kobo 3.19 to 6.0 | Kobo 3.19, 4.0 to 4.46, the build 5.18.270971, and 6.0 | 126 to 222 ("Supported database versions") |
| Tolino 5.x | Tolino 5.0 to 5.18 (the Tolino Vision Color, the Tolino Shine 5, and the Tolino Shine Color) | 188 to 220 |
| After 6.0 | A firmware that Readwyn does not know | above 222, or a layout that Readwyn does not know |
| Android Tolino | Tolino 1.x to 16.x | none on the storage ("The Android Tolinos"): a separate table below |

| Feature | Before 3.19 | Kobo 3.19 to 6.0, Tolino 5.x | After 6.0 | Check |
|---|---|---|---|---|
| Find the device, its model, its firmware, and its drawing | Supported | Supported | Supported | `crates/ryn-kobo/src/lib_tests.rs`: `detects_only_folders_with_a_kobo_database`, `the_version_file_gives_the_model_and_the_firmware`; `a_tolino_has_its_model_name_and_the_drawing_of_its_kobo` |
| The layout check before a write, with the reason | Supported: no write, "Update the Kobo" | Supported | Supported: no write, with the reason | `crates/ryn-kobo/tests/checks/layout_every_database_version.rs`: `a_database_older_than_firmware_3_19_is_not_written`, `a_database_newer_than_firmware_6_0_is_not_written`, `a_column_more_or_less_than_the_layout_stops_the_write`; `crates/ryn-core/tests/checks/kobo.rs`: `a_kobo_with_an_unknown_database_takes_nothing_and_names_the_reason` |
| Send books (EPUB, or KEPUB) | Supported | Supported | Supported | `copies_plain_epubs_with_unicode_names`, `sending_converts_an_epub_to_kepub_if_the_option_is_on`; `only_the_files_that_the_device_imports_count_as_books_to_add` |
| Remove a book from the device | Supported | Supported | Supported | `crates/ryn-core/tests/checks/devices.rs`: `the_book_file_on_the_device_can_be_removed` |
| Progress, status, rating, and time read, Kobo → Readwyn | Unconfirmed: the tests cover no layout before 126 | Supported. Time read: not on a Kobo that ran firmware 3.19 | Unconfirmed | `every_read_and_write_works_at_every_database_layout`; `device_values_reach_the_library_even_if_older` |
| Progress, status, rating, and time read, Readwyn → Kobo | Not supported | Supported. Time read: not on a Kobo that ran firmware 3.19 | Not supported | `every_read_and_write_works_at_every_database_layout`; `crates/ryn-kobo/src/write_tests.rs`: `reading_values_go_to_the_content_and_ratings_tables` |
| Highlights and notes, Kobo → Readwyn | Unconfirmed | Supported | Unconfirmed | `every_read_and_write_works_at_every_database_layout`; `a_row_without_a_type_gets_its_kind_by_the_rule_of_the_device`; `highlights_and_notes_follow_the_kobo` |
| Highlights and notes, Readwyn → Kobo | Not supported | Supported. Where the device shows them on the page: unconfirmed | Not supported | `every_read_and_write_works_at_every_database_layout`; `highlights_are_written_on_a_firmware_without_type_and_color`; `highlights_and_notes_follow_the_kobo` |
| Highlight colours, both ways | Not supported | Supported from database 175 (firmware 4.39) | Not supported | `the_sync_stores_the_colour_of_each_kobo_highlight`, `a_colour_that_the_mac_changed_goes_to_the_device`, `a_kobo_without_highlight_colours_changes_no_colour_in_the_library` |
| My Words, both ways | Not supported | Supported from database 133 (firmware 4.3.8842) | Not supported | `every_read_and_write_works_at_every_database_layout`; `crates/ryn-kobo/src/words.rs` (all tests); `crates/ryn-core/tests/checks/kobo_image.rs`: `my_words_sync_with_the_kobo_image` |
| Shelves as collections, both ways | Not supported | Supported. `Wishlist` and `ReadingList` stay in Readwyn. | Not supported | `crates/ryn-core/tests/checks/devices.rs`: `shelves_go_to_kobo_collections_and_come_back`; `a_new_collection_has_the_values_of_the_devices_own_collections`; `a_shelf_with_the_name_of_a_kobo_system_collection_stays_in_readwyn`; `a_book_stays_on_a_shelf_with_the_name_of_a_system_collection` |
| Eject after the writes | Supported | Supported | Supported | `crates/ryn-core/tests/checks/devices.rs`: `eject_waits_for_a_write_and_ejects` |

The support list of the Android Tolinos ("The Android Tolinos"). readwyn.com shows the same states (`site/data/e-readers.toml`, held by `the_site_shows_the_support_that_the_docs_give`). Firmware 1.2.x writes no `notes.txt`, and only firmware 1.8.2 and later makes a collection of a folder. Readwyn reads the form of `notes.txt` of each language of each firmware from 1.6.0 to 16.2.2 (`LANGUAGES` of `crates/ryn-device/src/android_tolino_notes_words.rs`); for line A4 it takes the form of line A3. The checks are in `crates/ryn-core/tests/checks/android_tolino.rs`, unless the row names another file.

| Feature | Firmware 1.2 | Firmware 1.6.0 to 1.8.1 | Firmware 1.8.2 to 16.2.2 | Check |
|---|---|---|---|---|
| Find the device and its firmware | Supported | Supported | Supported | `crates/ryn-device/src/android_tolino_tests.rs`: `a_device_description_of_class_tolino_makes_an_android_tolino_with_its_firmware`; `an_android_tolino_is_an_e_reader_with_its_own_key` |
| Send books (EPUB, or PDF) into `Books/` | Supported | Supported | Supported | `a_book_goes_into_books_and_a_second_send_writes_nothing`; `crates/ryn-device/src/android_tolino_tests.rs`: `a_book_goes_into_books_through_a_temporary_name_and_the_same_bytes_write_nothing` |
| Remove a book from the device | Supported | Supported | Supported | `a_removal_deletes_the_book_file`; `crates/ryn-device/src/android_tolino_tests.rs`: `a_removal_deletes_the_book_file` |
| A book of a shelf into the folder of the shelf | Not supported | Not supported | Supported | `a_book_of_a_shelf_goes_into_the_folder_of_the_shelf`; `crates/ryn-device/src/android_tolino_tests.rs`: `the_firmware_tells_if_a_folder_of_books_makes_a_collection` |
| Highlights and notes, Tolino → Readwyn (`notes.txt`) | Not supported | Supported | Supported | `highlights_and_notes_come_from_notes_txt_once`; `an_entry_of_an_unknown_form_stays_out_and_the_review_counts_it`; `a_highlight_whose_text_is_in_the_book_twice_comes_without_a_place`; `crates/ryn-device/src/android_tolino_notes_languages_tests.rs`: `each_language_gives_the_kind_the_pages_the_note_the_name_and_the_date` |
| Progress, both ways | Not supported | Not supported | Not supported | `an_android_tolino_is_an_e_reader_with_its_own_key` |
| Reading status, rating, and time read, both ways | Not supported | Not supported | Not supported | `an_android_tolino_is_an_e_reader_with_its_own_key` |
| Highlights and notes, Readwyn → Tolino | Not supported | Not supported | Not supported | `an_android_tolino_is_an_e_reader_with_its_own_key` |
| Highlight colours | Not supported | Not supported | Not supported | `an_android_tolino_is_an_e_reader_with_its_own_key` |
| Highlight deletions, Tolino → Readwyn | Not supported | Not supported | Not supported | `highlights_and_notes_come_from_notes_txt_once` |
| My Words, both ways | Not supported | Not supported | Not supported | `an_android_tolino_is_an_e_reader_with_its_own_key` |
| Collections, Tolino → Readwyn | Not supported | Not supported | Not supported | `an_android_tolino_is_an_e_reader_with_its_own_key` |
| Eject after the writes | Supported | Supported | Supported | `an_android_tolino_is_an_e_reader_with_its_own_key` |

A Tolino that does not tell its firmware takes a book of a shelf into `Books/`, as firmware 1.6.0 to 1.8.1 does ("Shelves as folders").

## What only a device can confirm

Only a device of the firmware can confirm these items, so the support list marks them "unconfirmed". Readwyn has no Kobo of each firmware, and the owner decided to buy no device for the checks.

- Whether the device shows a `Bookmark` row with an empty `Type` on 4.29 and later, and where it shows a highlight that Readwyn wrote on the page.
- Whether the device hides a row with another `UserID`.
- The form of `ratings.DateModified`, and the date forms of the collections.
- The first and the last field of `.kobo/version` for each firmware other than 4.38.23852.
- What the Kobo cloud sync does with the rows that Readwyn writes.
- How the device renders a book that Readwyn sent, and the time of the import.
