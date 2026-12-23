# Storage

## Requirements

- Kopia backups of a library data folder must be incremental. A change must touch few, small regions of files.
- Reads, searches, and sorts must be fast.

- The paths in this document are the paths of macOS. The app folder is `~/Library/Application Support/readwyn`. The cache root is `~/Library/Caches/readwyn`.
- On Linux and Windows, `docs/platforms/linux.md` and `docs/platforms/windows.md`, "The platform services", give the app folder and the cache root. The files in them are the same.
- The secrets of the headless server on Linux (`secrets.json`) and of Windows (`secrets\`) are files of the app folder: `Paths::secrets_file` and `Paths::secrets_folder` (`crates/ryn-host/src/config.rs`), and `FileSecrets`, `DpapiSecrets`, and `secret_file_name` (`crates/ryn-secrets/src/secrets.rs`).
- `services/<service id>.json` in the cache root keeps the copy of the shelves of the account of a reading service for the next read (`docs/library/sync-services.md`, "The read of the shelves"). It holds the reading data of each book on a shelf of the account, its reviews too. Without the file, the next read reads the whole list.
- On Linux, `update-check.json` in the cache root and `update_later` of `settings.json` belong to the check for a new version (`CheckFile` and `dismiss`, `crates/ryn-platform/src/updates.rs`).

## Design: append-only log and SQLite cache

The log is the source of truth. SQLite is a derived cache.

Each library uses this layout:

```
<library data>/                  # backed up by Kopia
  library.json                   # the library ID and the format; written when the app creates the library, and again when an import into a new library ends ("An import that did not end")
  log/<segment>.jsonl
  blobs/<sha256>.<ext>           # book files, covers, and spine images, for example <sha256>.epub
<cache root>/<library id>/
  index.db                       # SQLite cache, not backed up
  covers/320x480/<hash>.jpg      # cover thumbnails of the grid, not backed up (.png for a cover with transparency)
  covers/320x480.index           # the known grid thumbnails, not backed up
  covers/580x870/<hash>.jpg      # cover thumbnails of the book screen, not backed up (.png for a cover with transparency)
  reader/<content hash>/         # the images that the reader took out of a book file, not backed up
  comics/<hash>.json             # the page list of a comic archive, not backed up
  comics/<hash>.cbz              # the reading copy of a CB7 or CBT, not backed up
  comics/pages/<hash>/<n>.<ext>  # the pages of the open comics, not backed up
  page-starts/<book id>.json     # the pages of the last complete layout of the reader, not backed up
```

The format of the first release is 1 (`ryn_host::library_file::LIBRARY_FORMAT`). A library whose `library.json` has a higher format does not open: a newer version of the app made it, and this version does not know its records. Each call of the library fails with `core-library-newer` ("A newer version of Readwyn made this library."), and no file of the library changes (`libraries::check_library_format`). A `library.json` without a format that reads is no refusal. A `library.json` that does not read gives the message of its fault.

The comment in `Cache::open` (`crates/ryn-store/src/cache.rs`) gives the checkpoint of the write-ahead log `index.db-wal` after a process that stopped without a close.

The library grid, the lists, and the book screen draw a cover thumbnail, not the cover blob. The module doc of `crates/ryn-covers/src/covers.rs`, `GRID`, `BOOK`, `thumbnail_size` (with `MAX_THUMB_FACTOR`, `docs/security.md`), and `checked_thumbnail` give the boxes, the size and the file name of a thumbnail, and the folders that can be deleted. `BookRow::thumb_path` gives the screens that make a missing thumbnail, and the cover that is its own thumbnail. `index_file` gives `covers/320x480.index`.

### Log

- Each change is one record, for example "book added", "title set", "progress recorded", or "finished reading".
- Each line of a segment is one record: `{"rec":{"seq":7,"ts":1700000000000,"v":1,"by":"<owner id>","event":{...}},"sum":"1a2b3c4d"}`.
- Each record has a sequence number (`seq`), a timestamp (`ts`), and a checksum (`sum`). The checksum is the CRC-32 of the exact bytes of `rec`.
- Each record has the field `by`: the owner ID of the server that wrote it (`owner_id`, `crates/ryn-core/src/config.rs`). A record without `by` does not read. Compaction keeps `by`.
- The writer creates one new segment at the first append after a launch. A launch without a change writes no file. The app appends to that segment only.
- The writer also starts a new segment for a compaction that deletes removed books, after a failed append whose bytes stay ("Write order"), and if another log took the place of the log (`Store::catch_up_if_behind`).
- After the app quits, the segment does not change. Only compaction rewrites a closed segment (see "Deletion").
- The log of a library has one writer: the server of the Mac that holds the library (`docs/engine/server.md`). A paired Mac never writes the files. So the log has no folder for each device: all segments are in `log/`.
- `seq` increases by one for each record of the library, across segments. The order of the log is the order of `seq`. The cache applies the records in this order, and a rebuild applies them in this order. If two records have the same `seq`, the first in the order of the segments applies, and the cache skips the other.
- `ts` is the time of the change. It gives the dates: the reading-time dates, `word_count_at`, and the dates of the UI. It never decides the order of records. So a record with a `ts` in the future changes no order, and a Mac whose clock is behind writes a change with an older `ts` and a higher `seq`, and the change wins.
- A library that moves to another Mac continues with the next `seq`.
- The segments are in the order of their numbers. The name of a segment is its number with at least 6 digits, for example `000012.jsonl`. The writer names a new segment after the highest number of any `.jsonl` entry of `log/`.
- Each record has the record format version `v`. The format of the first release is version 1. This document describes version 1.
- The type of a record (`type`) and the names of its fields are in snake_case. The value of an enum in a record is in kebab-case, for example `currently-reading`, `book-file`, and `to-device` (see "Names in the files"). A rating is in quarter stars ("Ratings"). A time is in milliseconds since 1970 (UTC), and a duration in seconds.
- After the release, the app must read every version that a release wrote. A new version keeps the shape of version 1 and converts it when it reads the record (`crates/ryn-store/src/event.rs`). The log is never rewritten for a new version. A record of a version above `CURRENT_VERSION` does not read.
- A record of a type that the app does not know does not read. A record without a required field does not read. A record with a value that the app does not know does not read. A field is required unless this document says that a record can be without it.
- A record that does not read, in a complete line with a good checksum, is a record of a newer build. The reader keeps it and skips it, at any place in its segment (`Segment::unread`, `crates/ryn-store/src/log.rs`):
  - The state of the library ignores it: the cache does not apply it.
  - It holds its `seq`. The next record of this app takes a number above it. Of the records of one segment with the same `seq`, the reader keeps only the first, also if the first does not read.
  - It stays in the log. Compaction keeps its line byte for byte ("Deletion"), so a newer build reads it again.
  - Its `more` counts in the check of its append. If its `more` says that records of its append come after it and they are missing, the append is not complete: the reader drops the line and the records of its append ("Write order").
- A line that is incomplete or fails its checksum is damage. As the last line of its segment, it is a partial write, and the reader discards it. Before the last line, the library does not open.
- A record of a type that the app knows keeps the fields that a newer build added: the reader ignores them, and compaction keeps the bytes of the line.
- The app writes a record for a frequent value, for example reading progress, only if the value changed.
- The log (`crates/ryn-store/src/log.rs`) and the store (`crates/ryn-store/src/store.rs`) read only regular segment files in `log/`. They skip symbolic links, named pipes, device files, and folders. A folder `log` that is a symbolic link is an error for the library.
- Two names of one file (hard links) are one segment: the list keeps the first name in write order. The writer still names a new segment after every name.
- The reader skips a UTF-8 byte order mark at the start of a segment. It leaves out a line over `MAX_RECORD_BYTES` (`docs/security.md`, "Local storage"), and the writer refuses an append with such a line. Of the records of one segment with the same `seq`, it keeps only the first: the cache applies only that one.
- A list or a map of a record nested deeper than `MAX_EVENT_DEPTH` reads as `null` (`crates/ryn-store/src/event.rs`).

### Reading devices

The log also records the reading devices that sync with the library, for example a Kobo. The doc comments of the device records of `ryn_store::Event` (`DevicePathSet`, `DeviceRegistered`, `DeviceRenamed`, `DeviceForgotten`, `SyncApplied`, and the field `source` of `AnnotationSet`) give their fields and the tables of the cache.

- Each reading device has a device key. The key of a Kobo is `kobo:<uuid>`. The key of a Kindle is `kindle:<uuid>`. The key of an Android Tolino is `tolino:<uuid>`. The UUID is the content of the file `.readwyn/device-id` on the device (`docs/devices/kobo.md` and `docs/devices/kindle.md`).
- A library writes `device_registered` once for each device key, at the first sync or send with the device.
- The settings of this Mac: `Settings` (`crates/ryn-host/src/config.rs`) gives the options of each device and the time of the last sync of each reading service, `ryn_api::Library3dSettings`, `ryn_api::ReaderSettings`, and `ryn_api::Appearance` give the 3D library, the reader, and the options of the library, and `Settings::year_review_closed_by_library` gives the cards of year in review.
- The app reads `config.json`, `settings.json`, and the registry of the libraries also with a byte order mark of UTF-8 at the start, as Notepad and PowerShell 5.1 can save them on Windows (`ryn_parse::bytes::without_utf8_bom`). It writes them without one.
- The fonts that the user adds to the reader belong to each Mac: `fonts/` in the app folder. The module doc of `crates/ryn-assets/src/reader_fonts.rs` gives its files and their checks, and `ReaderFont::Added` the number of the family in `settings.json`.
- Reading stats store nothing else. The core counts them from the records of this section and of "Book details and reading time", and keeps the counted facts in memory while the library does not change.

### Progress and the last-read date

`Event::ProgressRecorded` (`crates/ryn-store/src/event.rs`) gives the order of the progress records and the field `source`. A merge of Clean up keeps the source of the progress that it keeps.

### File groups

A book in an older format (PalmDOC, MOBI, AZW3, a combo file, an OEB package, or EPUB 2) or in PDF has a file group of two files: the original file and the converted EPUB 3 (`docs/features.md` row 14). The doc comments of `Event::ConversionAdded`, `Event::ConversionFailed`, `Event::ConversionNotNeeded`, and `Event::FormatRemoved` (`crates/ryn-store/src/event.rs`), of `ryn_api::conversion`, and of `put_conversion` (`crates/ryn-store/src/cache.rs`) give the records, their codes, and the record that the cache keeps for each original.

- The converted EPUB 3 is a blob like every book file. It is not a format of the book: `formats` lists the originals. `FileInfo.converted_from` names the content hash of the original. `BookRow.readable` is true for a book with an EPUB 3 original, a converted EPUB 3, or a comic archive.
- A book can have several originals, for example an EPUB 3 and a MOBI that "Add to that book" added later. The reading file of an original is its converted EPUB 3, else the original itself if it is an EPUB. The reader opens, and "Send to device" sends, the reading file of the original that joined the book first (`added_at` of `formats`; of two originals of one time, the first in the order of the format names). A format that joins a book gets an `added_at` after the `added_at` of each format that is there already, also if the clock of the computer went back: the time of a record never decides the order of the records ("Log"). So a later format never moves the reader to another file: the reading place, the bookmarks, and the highlights belong to the chapters of the file that the book reads. `BookDetail::reading_epub` (`crates/ryn-api/src/book.rs`) and `Cache::reading_epubs` (`crates/ryn-store/src/cache.rs`) apply this rule. A merge that gives the kept book the reading place of another book puts the original of that place first (`books_merged`, `reads`; "Clean up").
- A file whose bytes equal a converted EPUB 3 is a duplicate of its book.
- The conversion is deterministic: the same original gives the same converted EPUB 3 and the same content hash.

### Comics

A comic archive (CBZ, CB7, or CBT) is a book file like every other (`docs/reading/comics.md`). The doc comments of `ryn_formats::comic::metadata`, `ryn_api::comic::DIRECTION_KEY`, `Event::ReadingPositionSet`, and `Event::ReadingTimeRecorded` (`crates/ryn-store/src/event.rs`) give its extra fields, its reading position, and its pages read.

- The record `format_added` holds the format `cbz`, `cb7`, or `cbt`. A comic has no file group: it does not convert, and it has no `conversion_*` record.
- The import writes the page count of the archive as `page_count_set`: an exact count, not an estimate from a word count. A comic has no `word_count_set`.

The cache of a library keeps three kinds of comic files in `<cache root>/<library id>/comics/`. None of them is in the log. The folder can be deleted at any time.

- `<hash>.json`: the page list of the archive with the blob hash `<hash>`: the name and the size of each page, the double-page spreads, and the reading direction, with a format version. The core writes it when the comic is added or imported from calibre. The core writes it again if it is missing or of another version.
- `<hash>.cbz`: the reading copy of a CB7 or a CBT. It is a ZIP with stored entries that holds each page with its name and its bytes, in reading order, and `ComicInfo.xml`. The page reader and "Send to device" read it. The core makes it when the comic is added or imported from calibre. The core makes it again if it is missing. A CBZ needs no copy.
- `pages/<hash>/<n>.<ext>`: the image of page `n` that a reader asked for. Each open comic has its own folder. The core keeps at most 4 comics open. When a fifth comic opens, the folder of the comic that was used longest ago goes. At the first open of a comic in a library after the app starts, the core removes the folders of earlier runs in that library.

When a comic is removed (Remove, or Remove of many books), its three kinds of files go with it.

### The pages of the reader

`<cache root>/<library id>/page-starts/<book id>.json` holds the `PageStarts` of the last complete layout of the reader of the book that a computer sent: this computer, or a paired Mac at the level Read (`docs/engine/server.md`, "Levels") (`ryn_api::PageStarts`, `crates/ryn-reading/src/page_starts.rs`): the length of each chapter, and the offset where each page of each counted chapter starts. The Highlights tab of the book gives the page of a highlight from it in a later session (`crates/ryn-ui-layout/tests/robots_highlight_page_last.rs`). The file is not in the log and is not backed up.

- The page of the book writes the file (`ReaderCalls::set_reader_page_starts`) when it shows after the reader counted every chapter of the book in this session. A private reading writes no file. A session that quits from the reader without the page of the book keeps nothing.
- A file larger than 4 MB (`MAX_FILE_BYTES` of `crates/ryn-reading/src/page_starts.rs`), a file that is not a regular file, a file that does not read, and starts that do not fit `PageStarts::is_valid` (`MAX_PAGE_STARTS`, `docs/security.md`) read as no pages. The Highlights tab then gives the estimate.
- The folder can be deleted at any time. It goes with the cache folder of the library. A removed book leaves its file until then.

### The voice of a book

The speech of a looked-up term and the listening of a book use the voice of the book (`docs/features.md` rows 18 and 37, `docs/reading/listening.md`). The doc comments of `Event::VoiceDetected` and `Event::VoiceChosen` (`crates/ryn-store/src/event.rs`) give the records.

- The app writes `voice_detected` when a book is added. For a book without the record, the app writes it the first time the book speaks or opens Edit details. A change of the language of the book writes it again. Rules with a higher version detect the book again.

### The section in the 3D library

The user can choose the genre of a book in the 3D library in Edit details (`docs/library/3d.md`, "Genres"). `Event::SectionChosen` (`crates/ryn-store/src/event.rs`) gives the record, and `Cache::set_cover_colors` (`crates/ryn-store/src/cache.rs`) gives the spine colour of each cover.

- The automatic genre is not stored. The app applies the rules of `docs/library/3d.md` each time it reads the book.

### Covers

The cover of a book is a blob (`docs/features.md`, rows 5, 15, and 24). `Event::CoverSet` (`crates/ryn-store/src/event.rs`) gives the record and the origins of a cover. `ryn_metadata::cap_cover` gives the cap of a fetched cover, and `ryn_parse::markup::MAX_DESCRIPTION_BYTES` the limit of a fetched description. A fetched description is stored as HTML.

- A fetch never replaces a cover that the user chose. A fetch replaces another cover only with a taller one.
- A cover from an image file, a paste, or the book file keeps its size.
- "Find better covers" and "Fetch missing details" of Clean up keep each cover that they found in `<cache root>/found-covers/<sha256>.<ext>`, not in the library, until the user applies the review. The name is the hash of the content, so a client of another Mac keeps a copy by path. The folder is not backed up. A review reads its files: if a file is deleted, the review fails, and the book keeps its cover.
- A book file from the desktop that no library has stays in `<cache root>/opened-files/<pid>-<id>/` while the reader shows it. `<pid>` is the ID of the process that opened the file, so two copies of the app never share a folder: each copy counts its files from 1. The folder holds the copy under the name of the file, the converted `reading.epub`, `images/`, and for a comic the reading copy and `pages/` (`docs/reading/reader.md`, "A book file from the desktop"). No library holds a record, a blob, or a cover of it. The module doc of `crates/ryn-reading/src/open_file.rs` gives the writes of the folder, its removal when the reader closes, and the removals at the start. `opened-files/` can be deleted at any time while no reader shows such a file.

### The spine image of a book

The 3D library shows a spine image on a book if the book has one (`docs/library/3d.md`, "Real covers and spines"). The spine image is a blob, as a cover is. `Event::SpineSet` (`crates/ryn-store/src/event.rs`) gives the record, the columns of the cache, and the blob; `apply_spine` (`crates/ryn-store/src/cache.rs`) gives which spine replaces which; `ryn_formats::read_spine` gives the spine image of a book file and its limit.

- "Add books", the review of "Add books", and the calibre import write a `spine_set` record with the origin `book-file` for each new book whose EPUB file has a spine image. "Use the spine in the book file" of Edit details writes one too. The app does not scan the books that are already in a library.
- The doc of `checked_image` (`crates/ryn-covers/src/chosen.rs`) gives what a chosen spine image keeps: `checked_spine` (`crates/ryn-spines/src/spines.rs`) takes it. The spine image of a book file follows the same rule.
- "Use the spine in the book file" over a chosen spine appends a record without a spine and then the `book-file` record, in one append.
- The 3D library takes the ratio of a printed spine (`Library3dBook::spine_ratio`) and the first language of the book from the cache, without an image read.
- Edit details shows the spine blob itself (`BookDetail::spine`). `file_has_spine` (`crates/ryn-spines/src/spines.rs`) gives `BookDetail::file_spine`.

The module doc of `crates/ryn-spines/src/spines.rs` gives the images for the renderer (`Backend::library_3d_spines`): a printed image from a stored spine, else a ground from the cover, the name of its file, and the limit of one call. The core keeps them in a cache of this Mac:

```
<cache root>/
  spines/64x512/<hash>.jpg       # a printed spine image, not backed up
  spines/64x512/<hash>.png       # a spine made from the cover, not backed up
```

- The folder can be deleted at any time. The next call makes the images again.

### Book details and reading time

The book screen shows where the details of a book come from, the review on a reading service, the rating of each read, and the time read (`docs/features.md` rows 2, 5, 8, and 15). `apply_event` (`crates/ryn-store/src/cache.rs`) gives the dates of a record, and `Event::ReadSet` (`crates/ryn-store/src/event.rs`) gives the rating of a read.

### Ratings

The library keeps a rating in quarter stars, 1 to 20. The module doc of `ryn_api::rating` gives the scale and the conversions at the boundaries. `Event::RatingSet` (`crates/ryn-store/src/event.rs`) gives the form of a rating in a record, and `SmartRule::number` (`crates/ryn-api/src/smart.rs`) the rating of a rule of a smart shelf.

- The doc comments of the records of a reading service and of a fetch give their fields and their tables in the cache: `review_spoilers_set`, `service_review_updated`, `service_synced`, `service_base_set` (`docs/library/sync-services.md`, "The base"), `service_progress_sent` (`docs/library/sync-services.md`, "Progress"), `metadata_fetched`, and `reading_time_recorded` (`docs/reading/time.md`).
- The languages of a book are ISO 639-2/T codes (`ryn_api::language_code::three_letter`, whose doc comment gives the codes and the callers).
- The origin of a book is not a record. A book with the extra field `calibre:uuid` came from the calibre importer. Its calibre book ID is the extra field `calibre:id` if the book has it, else its book ID. Only an import into a library that had books writes `calibre:id`: there each book gets a new ID.
- The calibre importer keeps a custom column without a native field as an extra field: the comments of `CalibreLibrary::book_events_as` and `column_values` (`crates/ryn-importer/src/lib.rs`).

### Clean up

Clean up keeps five records and the facts that it reads from the files (`docs/library/health.md`). The doc comments of `Event::NotDuplicates`, `Event::NotDuplicatesUndone`, `Event::BooksMerged`, `Event::FindingIgnored`, and `Event::TallerCoverNotFound` (`crates/ryn-store/src/event.rs`) give the records, what compaction does with them, and their tables in the cache. The doc comments of `set_text_prints`, `set_file_checks`, and `set_cover_sizes` (`crates/ryn-store/src/cache/health.rs`) give the three tables of the facts of the files.

- The app writes the facts of the files when a file comes in, and `Backend::check_library_files` writes the missing ones.
- `Settings::health_fields` (`crates/ryn-host/src/config.rs`) gives the fields that "Missing details" counts.
- "Add books" hashes a file before it stores it. A file that waits for the review, or that is in the library already, leaves no blob.

### Blobs

The module doc of `crates/ryn-store/src/blob.rs` gives the names and the writes of the blobs, and `Store::append` refuses a record that names a blob that is not stored.

- Metadata is stored in the log only. The app does not write metadata into book files.

### SQLite cache

The module doc of `crates/ryn-store/src/cache.rs` gives what the cache records of the log. `Cache::open` and `Store::open` give the checkpoint of the write-ahead log, the rebuild of a missing, damaged, or other cache, and the catch-up of a fresh cache. `MAX_SECONDS`, `MAX_SAMPLE_AMOUNT`, and `MAX_BOOK_ID` (`crates/ryn-store/src/cache.rs`) give the caps of the values of a record, `search_fold` (`crates/ryn-store/src/cache.rs`) the search text, and the module doc of `crates/ryn-store/src/cache/shown.rs` the names of a record under the clean text rule (`docs/security.md`, "Clean text").

- The start of the app removes the cache folder of each library that `libraries.json` does not name, also by an entry that does not read (`config::sweep_orphan_caches`): a folder of the cache root whose name is a library ID. Such a cache is junk, for example of a library that a start made while the app folder was away.

### Optimistic changes

The app shows a change of the rating, the status, a shelf, the progress, or a new highlight before the backend stores it (`docs/features.md`, row 2, "Optimistic changes"). The pending value lives only in the view state of `ryn-view` (`crates/ryn-view/src/book/pending.rs`, and the pending highlight of `ReaderMarks` in `crates/ryn-view/src/reader/model.rs`).

- No log record, cache row, offline queue line, or kept detail holds a pending value. The backend writes only what it stored, as for a change that the app does not show early. So the cache stays equal to a rebuild from the log.
- A refused change writes nothing. The view takes back the value that the backend stored last.
- `Offline::flush` (`crates/ryn-client/src/offline.rs`) gives a change that the server of another Mac refuses for good.

### The first read of a library

The first switch to a library in a process reads its cache for the first time. It has the 100 ms target of `docs/engine/performance-targets.md` for the test library of 10,000 books.

- The module doc of `crates/ryn-store/src/cache.rs`, "The first read of a library", gives the rules of the cache for this read: the read ahead and the memory map of `index.db`, the passes of `fill_lists`, the checkpoints of the write-ahead log, the covering and partial indexes, and the list in parts.
- The primary genre of each book (`book_genres` of `crates/ryn-stats/src/lib.rs`) reads `Cache::genre_rows`: the chosen section, the genres, and the tags of each book. It does not read `Cache::library_3d_rows`, whose other columns the genre does not need and whose read takes many times longer.
- The open of a store lists no folder of the blobs, the comics, or the covers. The core removes the temporary files in them on a thread of its own (`BlobStore::sweep`, `comics::sweep`, and `covers::sweep`, from `Core::open_store`). Reason: at 10,000 books, these lists take more than the whole target of the first switch to the library. If the thread does not start, the files stay until the next open. They are no fault.
- The doc comment of `Paths::cache_root` (`crates/ryn-host/src/config.rs`) gives the place of the cache of each library and a read error of a mapped page.
- The doc comments of `KnownThumbs`, `KnownThumbs::load`, `PARALLEL_LOOKUPS`, and `known_paths` (`crates/ryn-covers/src/covers.rs`) give the index of the thumbnails of the grid and the lookups of a long list. The sweeps run at a low priority (`ryn_tts::narrator::background_priority`): the user does not wait for them.

### The kept rows of the library list

The core keeps the rows of all books of the last listed library, so that a new sort, filter, or search reads only the IDs of its books. The module doc of `crates/ryn-library-list/src/kept_rows.rs` gives the rules: which list keeps its rows, which change names its books, and which change drops the kept rows.

### Changes to many books

The module doc of `crates/ryn-core/src/many.rs`, and `BookCalls::edit_books` (`crates/ryn-api/src/calls.rs`), give the records of a change to many books (`Backend::edit_books`, `set_books_status`, `set_books_shelf`, `remove_books`, `apply_found_details`). `HealthCalls::merge_books` gives the records of a merge or a split of EPUB books.

### Write order

1. Write the blob, if there is one.
2. Take the write lock of SQLite (`BEGIN IMMEDIATE`, `Cache::begin_write`).
3. Append the record and flush it to disk.
4. Apply the record to SQLite in that write, and commit it.

If step 2 fails, the step fails, and the log and the cache are as before. This is the case if another connection locks the cache ("database is locked", `fault-file-in-use`), or if a file of the cache does not open for a write.

At startup, the app applies all records that SQLite has not applied. At startup, the app discards a partial last record and leaves the file unchanged.

One step is one append, and an append is all or nothing. Each record of an append of more than one record has the field `more`: the number of records of the same append after it. The last record of an append has no `more`. If the last records of an append are missing (a write that stopped in the middle), the reader drops all the records of that append, and the next launch uses their sequence numbers again. A reader without this rule ignores `more` and reads each record by itself.

If step 3 fails, the app removes the bytes that the failed append wrote. The segment then ends with a complete record, and the next append uses the same sequence numbers.

If the app cannot remove those bytes:

- The error says that the change may have been saved.
- If all the records of the failed append are in the log, they count. If some are missing, the reader drops the others (`more`, above).
- The next append goes to a new segment, with sequence numbers after those of the failed append.
- The app applies the records of the failed append from the log at once.

If step 4 fails, the records are in the log, and the cache did not take them. The app removes their bytes from the log again (`SegmentWriter::undo_last_append`), so that the step that fails changes nothing. The next append uses the same sequence numbers. If the app cannot remove those bytes, the rules above for a failed append whose bytes stay apply: the records count, the error says that the change may have been saved, and the app applies them from the log at once.

If step 4 fails, or if an apply from the log fails, the next append first applies from the log every record that the cache has not applied. If that fails, the step fails before step 2. A commit of SQLite can fail after it reached the file: the cache then holds a length of a segment above the length of the file, and this catch-up rebuilds the cache.

If the cache applied a higher sequence number than the newest segment holds (a log restored under a newer cache, or an older segment with a higher number), the app rebuilds the cache when it opens the library. The next record takes a number above the highest of the log.

If the log changed under the cache in another way, the app rebuilds the cache too. This is the case if a record after the applied length of a segment has a number that the cache applied, or if a segment is shorter than its applied length. A log that is replaced while the library is open rebuilds the cache before the next change (`Store::catch_up_if_behind`).

A rebuild replaces the cache in one transaction (`Cache::replace`). If it fails, the cache stays as it was, and the next append, new book ID, or compaction rebuilds it first.

So the cache always equals what a rebuild from the log gives.

A step that writes a blob and then fails, or finds under the library lock that another call changed the state first, leaves the blob. No record names it. Compaction does not delete it, because compaction deletes only the blobs of removed books.

### Deletion

True deletion requires rewriting old segments. This is a compaction step. The user starts it from the UI. It is not automatic.

- A book ID is at most `MAX_BOOK_ID` (`crates/ryn-store/src/cache.rs`; its comment gives the reason). `Store::append` refuses a record with a larger book ID. The cache skips a record of the log with a larger book ID. So a record with a huge book ID (for example `i64::MAX`, written into a synced library folder) cannot move the highest book ID to the end of the range: the next book ID stays free. Only a book ID of exactly `MAX_BOOK_ID` ends the IDs of the library. `Store::next_book_id` then gives an error, because the next ID would take the place of another book, and the app refuses the new book.
- Compaction deletes the records of the removed books and the blobs that only removed books use. It keeps the `books_merged` record of a removed book if a chain of merges leads from it to a book that stays (`Event::BooksMerged`). It keeps the order of `seq`: it deletes records and moves none.
- Compaction copies the bytes of each record that it keeps from the segment file (`log::rewrite`). It does not encode the record again, so a record keeps the fields that a newer build added. It changes a line only if records of the append of the line go: the line then gets the count of the records of its append that stay after it (`more`) and a new checksum. Without this change, the reader would take the append as unfinished and drop it.
- Compaction keeps each record that the app cannot read (a record of a newer build), also if the record names a removed book. The app does not know what the fields of such a record mean: a field `book` can name a book of another log, as in `word_saved`. A delete of a record that the app cannot read would break the rule "data that the app cannot read is not empty data". So a record of a removed book can stay in the log until a build that reads the record compacts the library.
- Compaction keeps each blob whose hash a record that the app cannot read holds. Such a record can name the blob for a book that stays.
- If the record with the highest `seq` of the log is a record of a removed book, compaction keeps it as a `book_removed` record without the data of the book. So the next record never reuses its number.
- The size that compaction frees (`LibraryStats::reclaimable_bytes`) is the size of these blobs: the files, the converted EPUB 3s, the covers, and the spine images of the removed books that no other book uses. The figure and compaction use one rule: a blob counts if a record of a removed book names it, also a record that a later record replaced (an earlier cover), and no record of a book that stays names it. A blob that only an earlier record of a book that stays names is kept. The cache keeps the blobs that the records of each book name in the table `book_blobs` (`Cache::blobs_of_removed_books`). Compaction reads the same blobs from the records of the log.
- If a removed book has the highest book ID of the library, compaction keeps its `book_removed` record and deletes the other records of the book. So the log keeps the highest book ID. A new book never takes the ID of a removed book. A library whose books were all removed and compacted is not a library that never had a book (`LibraryStats::had_books`): a calibre import gives its books new IDs. The cache keeps the book IDs of the `book_removed` records in the table `removed_ids`.
- A calibre import into a new library or a library that never had a book keeps the book IDs of calibre. An import into a library that had books gives each book its calibre book ID plus the highest book ID of the library at the start of the import (`Store::highest_book_id`), and keeps that number in the job, so an import that another process continues gives the same IDs. The import adds one book at a time, and "Add books" can run in the same library meanwhile. At its start, the import keeps the book IDs up to the highest ID of its books (`Store::reserve_book_ids`). Until the store closes, `Store::next_book_id` gives a higher ID, so an imported book never takes the ID of a book that the user added during the import.
- Compaction writes each rewritten segment to a temporary file in its folder first (`.tmp-*`, which the log never reads). The commit point is the durable commit file `log/compaction.commit`, which compaction writes before the first rename ("Faults of the computer", "Compaction").
- A stop before the commit point deletes the temporary files, and the library stays as it was. After the commit point, compaction finishes: it renames the files, rebuilds the cache, and deletes the blobs. The core records the time of the compaction, and then the commit file goes. If the process stops after the commit point, the next open of the library finishes the compaction. If the rebuild or a delete of a blob fails, the next open or the next compaction finishes the compaction.
- Compaction deletes a blob of the commit file only if no record of a book that is not removed names it (`Cache::blob_of_a_book_that_stays`), and no record that the app cannot read holds its hash (`Store::delete_purged_blobs`). The check runs after the rebuild of the cache, at each delete: also at an open that finishes a compaction again. The name of a blob is the hash of its bytes, so a book that the user added after the compaction can name a blob of the commit file again.
- Compaction holds the library lock while it runs.
- If the folder `blobs` is a symbolic link, `BlobStore::delete` refuses to delete through it. Compaction checks this before it changes anything, because after its commit point it must finish. So no blob is deleted through the link.
- `libraries.json` in the app folder keeps the time of the last compaction of each library (`compacted`). It is not in a library data folder.

The app does not write files that did not change.

### Deletion of a library

"Delete library" of Settings › Libraries deletes a library for good (`LibraryCalls::delete_library`, `docs/features.md` row 9). It is not a compaction: nothing of the library stays.

- The server refuses to delete its last library and a library that runs a job (`ErrorKind::Invalid`). So the server keeps at least one library, and no import or compaction writes into a deleted folder.
- The entry of the library leaves `libraries.json` first, with its time of compaction (`compacted`). Then the core closes the store of the library and the documents of the library that the reader or the page reader of a comic keeps open, and deletes the data folder, the cache folder `<cache root>/<library id>`, and the baked light of the 3D library `<cache root>/3D light/<library id>`.
- The core deletes the data folder only if its `library.json` names the deleted library. `libraries.json` can name any folder: a folder that names another library, or that has no `library.json`, stays as it is.
- If a folder cannot be deleted, the library stays out of the list, and the call gives an error that names the folder.
- The terms of My Words from books of the library stay without a book ("My Words").
- The order of the libraries is the order of `libraries` in `libraries.json`. `LibraryCalls::set_library_order` changes it. The version of the list of libraries (`LibraryCalls::version`) covers the order, so another device shows the new order at its next check.

### Locks

The core (`crates/ryn-core`) keeps its shared state behind locks. `ryn-store` has no lock in memory: its only lock is the write lock of SQLite (`BEGIN IMMEDIATE`, "Write order"), which a step takes only while it holds the library lock.

The locks, in the order in which a call can take them. A call that holds a lock takes only a lock that comes later in this list. It never waits for a lock that comes earlier.

1. `device_sync_turn` (a sync preview or a sync apply), `queue_marks` (the sends of queued changes of other Macs, one at a time), and the send turn of a device (`SendTurn` in `crates/ryn-device-sync/src/send_to_device.rs`: one "Send to device" at a time writes to one device).
2. The lock of a reading session (`reading_time::Sessions`).
3. The slots of the open documents: `reader`, then `recent`.
4. `stores`: the map of the slots of the libraries.
5. The slot of one library (`LibrarySlot`). The open of a store holds it while the log replays.
6. The library lock: the store of one library (`StoreLock`, through `Core::with_store`).
7. The lock of one open book document (`doc`).
8. `registry` (the list of libraries), then `jobs`.
9. The caches of the core (`known_facts`, `known_genres`, `known_labels`, `known_facets`, `known_health`, `conversion_checked`, `chapter_words`).

Rules:

- A call holds `stores` only to find, add, or take the slot of a library. It never holds `stores` while it takes the slot of a library or the library lock. So the open of one library does not stop the calls of another library. A caller of the same library waits on the slot, and gets the same store.
- A close (`Core::close_all`, `Core::release_libraries`, "Delete library") takes each slot out of `stores` first. Then it closes the slot: it waits for an open that runs, and then for the call that holds the store. A store that an open made after the close began never goes into a slot, and its call gets the error of the libraries that move (`ryn_host::store::libraries_closed`).
- No lock of the whole app is held across a slow call: the network, a child program, the parse of a book, or the read or write of a large file. These locks are `stores`, `reader`, `recent`, the lock of a reading session, `listening.active`, `unread_keys`, and the narration of the last book (`listening.narration`). A call copies what it needs out of the lock, drops the lock, does the slow call, then takes the lock again and checks that the state did not change. If another call won, the call keeps the result of that call. Example: the open of a book in the reader (`Core::doc`) reads the detail and parses the book without the locks of `reader` and `recent`, then fills a slot only if no other call filled it and the library did not close.
- The library lock covers the writes of its library: the append ("Write order"), and compaction. A step decodes an image, writes a large blob, converts a book, or copies a book to an e-reader before it takes the library lock or after it drops it. It then appends its records in one step under the lock, and checks again what another call can have changed. Examples: "Add books", "Send to device", the cover of Edit details, "Find better covers", merge and split, and the conversion of a book.
- Some locks cover a slow step on purpose, because the step must not run twice at once:
  - `registry` covers the write of `libraries.json` (and the folder of a new library), so two calls never choose the same name or lose a change of the list. Each call of a library takes `registry` briefly to read the list.
  - `pending_auth` covers the end of the connection of a reading service (a call over the network).
  - `queue_marks` covers the send of one queued change.
  - `device_sync_turn` covers a whole sync preview or apply, so a preview never reads an e-reader while an apply writes it.
  - The download locks (`*.download.lock`, "Faults of the computer") and the locks of one check for updates and of one download of an accent icon.
- The plan of a sync of an e-reader (the preview and the counts, `DeviceSync::plan_sync` in `crates/ryn-device-sync/src/device_sync.rs`) reads the library under the library lock in one short step, reads the e-reader and parses the books without the lock, and then compares the version of the store under the lock again. Its doc comment gives the steps and the most builds. So no plan from an earlier state of the library reaches the apply.
- The library lock is a `std` lock. A panic under it poisons it, and the next calls of that library get an error (`lock_store`). The other locks of the core are `parking_lot` locks.
- The test builds of `ryn-core` and the area crates turn on the feature `deadlock` of `ryn-test-rules`. The module doc of `tools/test-rules/src/deadlock.rs` gives the check for a cycle of locks. The check sees only the `parking_lot` locks, not the library lock.

## My Words

My Words holds the terms that the user saved from a lookup (`docs/features.md` row 17). It belongs to the app, not to one library. It uses the design of this document: an append-only log and a SQLite cache.

```
~/Library/Application Support/readwyn/
  Libraries/                       # the libraries
  My Words/                        # backed up by Kopia
    log/<segment>.jsonl
<cache root>/
  My Words/index.db                # SQLite cache, not backed up
```

- The log has the rules of "Log": one folder `log/`, segments as "Log" gives them, and records with a sequence number, a timestamp, and a checksum, in the order of `seq`. My Words has no blobs.
- The doc comments of `Event::WordSaved`, `Event::WordRemoved` (`crates/ryn-store/src/event.rs`), and `ryn_api::word_key` give the records, the key of a term, a second save, and the table of the cache.
- If the user deletes a book or a library, its terms stay without a book. The app does not write a record for this. When the app shows a term, it looks for the book, and a missing book or library shows no book.
- A save can name a book that is gone: another Mac queued it while the server could not be reached (`docs/engine/server.md`, "When the server cannot be reached"). If a merge of Clean up removed the book, the term goes to the kept book. If the book or its library was deleted, the term is saved without a book, as above. The save is never refused for its book (`save_term` of `crates/ryn-words/src/words.rs`).
- The app stores no definitions. When the app shows a term, it looks the definition up again.

## Dictionaries

The dictionaries that the app downloads, and the order of the dictionaries, belong to this Mac (`docs/reading/dictionaries.md`). They are not in a library data folder, and the server of another Mac never sees them.

```
~/Library/Application Support/readwyn/
  settings.json                    # dictionary_order: the order of the lookup, by name
  Dictionaries/                    # not backed up: the app downloads it again
    WordNet.download.lock          # the lock of a download: one download at a time on this computer
    WordNet/
      wordnet.db                   # the index of Open English WordNet (SQLite)
      WNDB_License.txt             # the WordNet License, which goes with each copy of the index
      .wordnet.db.<pid>-<n>.tmp    # the index while the app builds it (one file for each process)
      download.part                # the download until it is complete
      download.part.url            # the address of the download
```

- The module doc of `crates/ryn-dict/src/wordnet/index.rs` and the doc comment of `FORMAT` give the index: its format version, and why it is in `Application Support`.
- `docs/reading/dictionaries.md` ("3. Open English WordNet: the download" and "4. Open English WordNet: the index") gives the life of `download.part`, of `download.part.url`, and of the index.
- The doc comments of `Settings::dictionary_order` and `Dictionaries::in_order` give the order of the user in `settings.json`.

## Voices

The voices that the app downloads, the audio of listening, and the audiobooks belong to this computer (`docs/reading/listening.md`). They are not in a library data folder, and the server of another Mac never sees them.

```
~/Library/Application Support/readwyn/
  settings.json                    # speak_voices, speak_languages, listen_speed
  Voices/                          # not backed up: the app downloads it again
    speeds.json                    # the measured real-time factor of each engine on this computer, by engine (kokoro, piper, pocket)
    <pack>/                        # one folder for each pack: natural, standard-cori
      ready                        # the marker: the stamp of the pack (`Pack::stamp`)
      <file>                       # the files of the pack (model.onnx, voices/af_heart.bin)
      espeak-ng-data/              # the data of espeak-ng for the languages of the pack (Kokoro, Piper)
      <file>.part                  # a file until its download and its check are complete
    <pack>.download.lock           # the lock of a download of the pack: one download at a time
  Audiobooks/
    <library id>/<book id>/
      <key>.opus                   # one Ogg Opus file for each sentence
      audiobook.json               # the manifest, written last: voice, revision
      progress.json                # the voice and the percent of a run that did not end; removed when the audiobook is complete
~/Library/Caches/readwyn/
  Listening/<first two hex digits>/<key>.opus   # the audio cache, at most 500 MB
```

- On Linux and Windows, the same folders are under the app folder and the cache root of `docs/platforms/linux.md` and `docs/platforms/windows.md`.
- A fresh install has no `Voices` folder: the app ships with no voice and no model.
- `ready` marks a complete pack: the doc comment of `READY` (`crates/ryn-listening/src/listening.rs`).
- The data of a pack is not a log. It is derived from the download, like a cache. It is in `Application Support` because macOS can delete `Caches` and a pack is large.
- `ryn_tts::text::audio_key` gives the key of a sentence, and the module doc of `crates/ryn-tts/src/cache.rs` the limit of the cache. An audiobook is never trimmed: "Remove…" deletes its folder.
- The doc comments of `Settings::speak_voices`, `Settings::speak_languages`, and `Settings::listen_speed` (`crates/ryn-host/src/config.rs`) give the keys of `settings.json`.
- The doc comments of `SPEEDS`, `speeds`, and `store_speed` (`crates/ryn-listening/src/listening.rs`) give `speeds.json`.
- The voice of a book is library data: the record `voice_chosen` ("The voice of a book").

## Readwyn server

The server and the client keep these files (`docs/engine/server.md`). None of them is in a library data folder.

```
~/Library/Application Support/readwyn/
  owner-id                         # the owner ID, made once
  device-id                        # the ID of this Mac: the ID of its server, made once. A file that does not read stays, and the start fails.
  server.json                      # Readwyn server: on or off (enabled), listening address (listen), port, menu bar icon (menu_bar_icon); the OPDS catalogue: on or off (opds), its port (opds_port), its other names of this Mac (opds_names); the marks of the shared networks (shared_networks, at most 32)
  server.log                       # the background server: a line at each start with its build, then its errors (standard error); over 1 MiB it moves to server.log.1
  macs.json                        # the paired Macs (ID, name, level, public key of type ed25519+mldsa65, time of pairing, last connection); the removed Macs
  reader-apps.json                 # the reader apps of the OPDS catalogue: ID, name, user name, time of adding, salt and hash of the password, last connection, "Currently reading"
  server.lock                      # flock: the process that holds the libraries
  jobs-to-continue.json            # the jobs that a process stopped when it gave up the libraries (the app or the background server), for the process
                                   # that takes them next: kind, library, ID, progress, and what each needs to start again
  server.sock                      # the Unix socket of the server, mode 0600
  Queue marks/<name>               # the marks of the last queued changes that the server applied for one Mac, one on each line:
                                   # <name> is 32 hex of the SHA-256 of the Mac ID, or this-mac
  connection.json                  # the connected server of the app: this Mac or an address; its ID, name, and level; the address of a request to pair that waits
  Offline/<server_id>/             # another server: the last lists, the kept books, the queue
    libraries.json
    <library id>/rows.json, details/
    <library id>/books/<book>/book.epub, detail.json, position.json, for-reader
    <library id>/books/<book>/images-<16 hex>/   # the images of one EPUB, named from its content hashes
    queue.jsonl                    # the changes that wait for the server, each with a unique ID (its mark); a page turn and a progress hold the time of the change (`at`)
    sent                           # the ID of the last change that the flush sent
    ids.json                       # the map from a local highlight ID to the ID on the server
  kobo-backups/                    # the backups of every reading device before a write: a Kobo database
                                   # (<time>/), the files of a Kindle (<time>-kindle.<device>/<path>)
  device-write-back/<uuid>/        # the changed files of one write-back to a Kobo or a Kindle from another server, while it runs
  MTP devices/<place>/             # the mirror of an e-reader that connects over MTP; <place> is its place on the USB bus, 16 hex
    Kindle/ or tolino/             # the files of the device that the sync reads; the core finds this folder as a volume
    manifest.json                  # for each file: its size and time on the device, whole, head, or stand-in, and its SHA-256
  access.json                      # App Sandbox: the bookmarks of the folders that the user selected, and of the folders of the command-line program
<cache root>/
  Remote/<server_id>/files/        # the files fetched from another server, by path hash
  Server/uploads/                  # the files that other Macs sent to this server
    macs/<16 hex>/                 # the uploads of one paired Mac
    trash/                         # the uploads that the server deletes
  Device copies/                   # the copy of a Kobo or a Kindle for a sync through another server
```

- The doc comment of `ryn_server::socket_path` gives the place of a socket whose path in the app folder is too long.
- In the App Sandbox, `~/Library/...` is in the container of the app: `~/Library/Containers/com.readwyn.Readwyn/Data/Library/...`.
- The module docs of `crates/ryn-server/src/macs.rs` and `crates/ryn-server/src/opds/apps.rs`, and the doc comment of `MacRecord::public_key`, give what `macs.json` and `reader-apps.json` hold: no secret and no password.
- `Offline/`, `Remote/`, `Server/uploads/`, and `Device copies/` can be deleted when the app does not run. The changes in `queue.jsonl` are then lost.
- `jobs-to-continue.json` exists only between a switch of Readwyn server and the start of the process that takes the libraries: that process reads it, removes it, and starts each job again where it stopped (`docs/engine/server.md`, "Which process holds the libraries"). The process that takes the libraries (`Core::hold_libraries`) does not undo an import that waits in the file, also if the process of the hand-over ended.
  - The doc comment of `Core::continue_handed_jobs` gives the rules of a file that does not read, does not parse, does not go, or is lost.
- `Queue marks/` holds one small file for each Mac that sent a queued change: the marks of the last 512 queued changes that the server applied, one on each line (`docs/engine/server.md`, "When the server cannot be reached"). The server appends a mark after each queued change that it applied, without a sync, and writes the file again with the last 512 marks when it holds 1,024. A last line without a line end (an append that a stop cut) reads as a mark, and the next mark writes the file again. If it is lost, a queued change whose answer was lost too goes again and applies again.
- `MTP devices/` holds the mirror of each e-reader that connects over MTP (`docs/devices/kindle.md`, "Kindles that connect over MTP"). The module doc of `crates/ryn-mtp/src/mirror.rs` gives the name of a mirror, its manifest, and its refresh; `Core::use_usb_for_mtp` gives the one process that writes it. The folder can be deleted when the app does not run: the next connection downloads the files again.
- The doc comments of `staging_root` and `Staging` (`crates/ryn-client/src/device.rs`) give `device-write-back/`.
- The doc comments of `crates/ryn-device/src/backups.rs` give `kobo-backups/`: the number of kept backups of each e-reader (`KEEP_BACKUPS`), the name of a backup folder (`parse_backup_name`, `device_suffix`), the prune (`prune_backups`), the staging folder and its rename (`new_staging_folder`, `publish_backup`), and a restore (`restore_files`). The doc comments of `ryn_device::journal::write_files` and `ryn_device::journal::tidy` give a backup that does not start and an empty backup folder.
- `readwyn-cli device restore` and "Restore…" in Settings › E-readers call `DeviceSync::restore_device_backup_at` (`crates/ryn-device-sync/src/devices.rs`), whose doc comment gives the checks of a backup, a restore on an MTP device, and the restore of a Kobo backup.
- A guarded Kobo write deletes the older backups after its copy and before its write. A Kindle progress write deletes them after its write. A write-back to an e-reader through another Mac makes its backups with the same names and the same files (the Kobo database with its `-wal` file if that is not empty), and prunes them before its write, as a guarded Kobo write does. A write to a Kindle that changes no file, or that writes new files only, names no backup (`KindleSyncReport::made_backup`).
- If a copy of a staged backup or its rename fails, the backup removes its staging folder (`KoboDevice::backup` and `copy_backup` in `crates/ryn-kobo/src/write.rs`, and `DeviceCopy::write_backup` of the client). If a sync after the rename fails, the write stops before it changes the e-reader.
- Back up `owner-id` with the libraries. A new owner ID does not change the existing records.

### Keychain items

The secrets of the app are items of the secret store of the system (`ryn_secrets::SecretStore`, `system_secrets`): the service `readwyn` (`APP_NAME`) of the Keychain on macOS and of the Secret Service on a Linux desktop, the DPAPI files of `secrets\` on Windows, or `secrets.json` of the headless server. The module docs of `crates/ryn-secrets/src/secrets.rs` and `crates/ryn-secrets/src/secrets_linux.rs` give the store of each system and the form of an item. The app stores no secret in a library data folder.

Each stored key of the pairing has a type (`docs/engine/server.md`, "Protocol version 3").

| Item | Kept by | Holds |
|---|---|---|
| `server-identity` | The server | The private key of the server (`ryn_server::SERVER_KEY_SECRET`). |
| `server-key:<server_id>` | The client | The key of this Mac for that server and the pinned key of the server (`KeyItem` in `crates/ryn-client/src/client.rs`). |
| `pending-key:<address>` | The client | The key of a request to pair that waits (`PendingItem` in `crates/ryn-client/src/client.rs`). |
| `<service id>.credentials` | The core | The credentials of a reading service as JSON, for example `goodreads.credentials` (`ryn_sync_services::sync::secret_key`). Connecting the service writes the item. Disconnecting the service deletes it. |
| `<service id>.developer-key` | The core | The developer key that the user saved for a reading service, as JSON `{"key", "secret"}`, for example `goodreads.developer-key` (`ryn_sync_services::sync::developer_key_secret`). Save of the sheet "Goodreads developer key" writes the item after Goodreads accepted the key. "Remove key" deletes it. A change of the key in use also deletes `<service id>.credentials` (`ryn_sync_services::services::change_key`). |

- A new signature of the app can make the items of the old signature unreadable (`docs/platforms/vm-macos.md`, "Re-signing"). The server then makes a new key, and each Mac that pinned the old key refuses the server until it forgets its item.
- The doc comments of `server_key` (`crates/ryn-server/src/server.rs`) and of `KeyItem` give a `server-identity` that does not parse and the deletion of `server-key:<server_id>`.

## 3D library

The renderer of the 3D library keeps the light that it baked (`cache_path` in `crates/ryn-render3d/src/light/mod.rs`). The light is a cache of this Mac. It is not in a library data folder, and the server of another Mac never sees it.

```
<cache root>/
  3D light/<library id>/day/       # the baked light of the Light scheme
    light-<hash>.bin               # one file for each scene, at most 2
    light-<hash>.tmp<pid>          # a file that the renderer writes, before the rename
  3D light/<library id>/dusk/      # the baked light of the Dark scheme
```

- The module doc of `crates/ryn-scene3d/src/light_cache.rs` gives the hash of a file and the files that a folder keeps (`ryn_scene3d::light_cache::KEEP`).
- A file of 10,000 books is about 8 MB.
- The folder can be deleted at any time. The next visit bakes again.

### The materials of the 3D library

The textures and the models that the 3D library downloads belong to this computer (`docs/library/3d.md`, "The download of the materials").

```
<app support>/
  settings.json                    # library_3d.materials: the yes of the user
  3D Library.download.lock         # the lock of a download of the materials: one download at a time
  3D Library/<version>/<set>/      # not backed up: the app downloads it again
    packed/<hash>.rwt              # macOS: the textures, compressed for the GPU
    textures/, hdri/               # Linux: the source images
    models/<name>/                  # the glTF files and their buffers
    <file>.part                    # a file that downloads
    <file>.sha256                  # the SHA-256 that the app checked for <file>
```

- `Paths::library3d_folder` (`crates/ryn-host/src/config.rs`) gives the folder. The doc comments of `Materials::start_library_3d_materials` and `Materials::remove_library_3d_materials_files` (`crates/ryn-assets/src/library3d_materials.rs`) give the removal of the other versions and of the whole folder.
- The folder can be deleted at any time. The next visit asks again, or downloads at once after the yes of the user.

## Accent icons

On macOS 26 and later, the app shows the icon of an accent other than Cobalt through an accent icon helper, which the core makes on this computer. The module doc of `crates/ryn-assets/src/accent_icons.rs` gives the helper, its download, its writes, its lock, and its calls; `crates/ryn-assets/src/accent_icons_table.rs` pins each icon; `crates/ryn-ui/src/app_icon.rs` gives when the app starts a download.

```
<app support>/
  Accent Icons/                       # not backed up: the app downloads it again
    Readwyn <Accent>.app/             # the helper of one accent: Mint, Ember, Lime, or Magenta
      Contents/Info.plist             # macos/icon-helper/Info.plist with the accent
      Contents/Resources/Assets.car   # the icon of the accent, from downloads.readwyn.com
      Contents/MacOS/readwyn-icon     # a link to Contents/Helpers/readwyn-icon of the app
    Readwyn <Accent>.app.new/         # a helper that downloads, before the rename
    Readwyn <Accent>.app.new.download.lock  # the lock of the download into Readwyn <Accent>.app.new
    download.lock                     # the lock of the downloads: one download of an icon at a time
```

- The header comment of `macos/dock-tile/ReadwynDockTile.m` gives the Dock tile plug-in and where it finds the helpers.
- The folder can be deleted at any time. The app downloads the icon again when it shows the accent.

## Script fonts

The Readwyn fonts of the scripts that the faces of the UI do not have belong to this computer (`docs/features.md`, row 47; `docs/ui/text.md`, "The language of the app"). They are not in a library data folder, and the server of another device never sees them. The module doc of `crates/ryn-assets/src/script_fonts.rs`, `FontFile`, and `Downloads::start` give the download, the check, and the removal; `crates/ryn-assets/src/script_fonts_table.rs` pins each file; `Paths::script_fonts_folder` (`crates/ryn-host/src/config.rs`) gives the folder; the fields `language`, `language_offers_closed`, and `script_fonts` of `Settings` give the keys of `settings.json`.

```
<app support>/
  settings.json                    # language, language_offers_closed, script_fonts
  Script Fonts/                    # not backed up: the app downloads them again
    <script>/                      # tamil, japanese, simplified-chinese, traditional-chinese, korean
      <file>.ttf                   # a face of the UI or of the serif text
      <file>.ttf.sha256            # the SHA-256 that the app checked for the file
      <file>.ttf.part              # a file that downloads
    <script>.download.lock         # the lock of a download of the font: one download at a time
```

- The folder can be deleted at any time. The app then has the fonts of the system, and the offers.

## Bookmarks

A bookmark is reading data of a book of a library (`docs/reading/reader.md`, "Bookmarks"). A comic of a library has bookmarks too (`docs/reading/reader.md`, "Comics"). A file in no library has none: no record can name it.

- The doc comments of `Event::BookmarkSet` and `Event::BookmarkRemoved` (`crates/ryn-store/src/event.rs`) give the records, the form of a bookmark of a comic, the table of the cache, and compaction.
- `MAX_BOOKMARK_TEXT` (`crates/ryn-reading/src/bookmarks.rs`) gives the limit of a `title` and of a `text`.
- The server of the other Mac keeps the `id` and the `created` of a bookmark made offline.
- A removal of a bookmark that is gone writes no record.
- The doc comments of `BookDetail::bookmarks`, `ReaderBook::bookmarks`, and `ComicBook::bookmarks` give the order of each list.

## Smart shelves

A smart shelf belongs to a library (`docs/library/view.md`, "Smart shelves"). It holds rules, not books.

- The doc comments of `Event::SmartShelfSet` and `Event::SmartShelfRemoved` (`crates/ryn-store/src/event.rs`) give the records, compaction, and the table of the cache. The fields and the conditions are the names of `ryn_api::SmartField` and `ryn_api::SmartCondition`, whose doc comments give a name of a newer app.
- A removal of a shelf that is gone writes no record, and a save without a change writes no record.

## Highlight anchors

A highlight is stored with an anchor that places it in the book again. The module doc of `crates/ryn-formats/src/anchor.rs` gives the fields of an anchor, the shown text (the hidden elements, the context of a highlight, a bookmark, and the text that a style sheet hides), and the placement rules of `ryn_formats::place` and `ryn_formats::place_in_group`. `CANONICAL_RULES` gives the frozen rules of the canonical text, `ryn_api::notebook::place_in_book` gives where "Show in book" opens the reader, and the doc comment of `Event::AnnotationSet` (`crates/ryn-store/src/event.rs`) gives the context, the location, and the colour of the record.

A highlight that rule 2 finds at a new place is stored at that place when the reader builds its chapter (`render_chapter` of `crates/ryn-reading/src/reader.rs`, `ReaderDoc::place_and_find_moved`): the core writes a record `annotation_set` with a new anchor (the offsets of the new place, the current rules version, the hash of the EPUB that the reader opened, and the text before and after) and the location of the new place. The other fields keep their values, also `modified`: the move is not a change of the user. The core writes the record only if the stored anchor is still the anchor that the reader placed, and only if the new anchor is another anchor. So the next build of the chapter places the highlight with rule 1 and writes nothing. A failed write leaves the old anchor, and the chapter still shows. The reader of a book offline on another Mac places the highlight and writes nothing.

## Crash reports

`crates/ryn-platform/src/crash.rs` holds the panic hook of the app and of the background server (`readwyn --server`), the reports, and their rules: the module doc (which panic writes a report, the pending file of Windows), `install`, `report_text` (what a report gives), `MESSAGE_LIMIT` and `BACKTRACE_LIMIT`, `pending`, `dismiss`, and `KEPT_REPORTS`. `Client::crash_report` (`crates/ryn-client/src/client.rs`) keeps the calls of the reports off the wire. The card of the library window: `crates/ryn-view/src/crash/mod.rs` and `LibraryClosedUnexpectedly.dc.html`.

```
~/Library/Application Support/readwyn/Crash Reports/   # ~/.local/share/readwyn/Crash Reports/ on Linux, %LOCALAPPDATA%\Readwyn\Crash Reports\ on Windows
  readwyn-2026-11-17-120000-app-4321.txt.pending        # Windows: the report of a panic on a thread other than the main thread, until the process aborts or the window ends
  readwyn-2026-11-17-120000-app-4321.txt                # one report: the UTC time of the panic, the process (app or server), and its process ID
  dismissed                                             # the name of the newest report that the user dismissed
```

## Names in the files

One rule names each value of an enum on the wire and in a stored file (the library log, `settings.json`, the other files of the app folder, and the calls and replies of the protocol): the value is in kebab-case, for example `date-added`, `is-under`, `new-library`, and `ebok`. The names of fields are in snake_case.

- A value that the code writes by hand (an `as_str`, the text of a column of the cache such as `cover_origin` and `spine_origin`) follows the same rule.
- A Rust enum that serde writes has `#[serde(rename_all = "kebab-case")]`. A `rename` of a variant is in kebab-case. A name of an `open_enum!` (`crates/ryn-api/src/smart.rs`) is in kebab-case.
- Two enums name things, not values, and their names are in snake_case as the names of fields: the call of the protocol (`ryn_protocol::wire::Call`, the key `call`) and the type of a record of the log (`ryn_store::Event`, the key `type`).
- A value of another system keeps its form only in the files of that system. For example, Readwyn writes the content type `EBOK` into EXTH 501 of a MOBI book, and stores it as `ebok` in `settings.json`.
- `tools/repo-rules/tests/sources.rs` (`each_enum_value_on_the_wire_and_in_a_file_is_in_kebab_case`) fails on an enum of the production code that breaks this rule.

## Files of the app folder

These files of the app folder have no section of their own.

```
~/Library/Application Support/readwyn/
  Libraries/                       # the parent folder of new library data folders
  libraries.json                   # the libraries that the app knows, and the time of the last compaction of each
  settings.json                    # the settings that the user changes in the app; the app writes it
  settings.lock                    # the lock of each change of settings.json (Settings::update)
  config.json                      # the local configuration that the user edits: goodreads_key, goodreads_secret, google_books_api_key; a developer key that the user saves in the app goes to the secret store and wins
  fonts/                           # the fonts that the user added to the reader
  Upgrade Backups/                 # the libraries of an early test build before their upgrade (ryn_store::upgrade)
```

- The doc comments of `AppConfig`, `Settings`, `Settings::load`, and `Settings::update` (`crates/ryn-host/src/config.rs`) give the rules of `config.json` and of `settings.json`: no token in `config.json`, the lock `settings.lock`, a key or a value of a newer version, and a file that does not parse. The module doc of `crates/ryn-host/src/kept_json.rs` gives the same rule for the other JSON files of the app folder, and the doc comment of `ryn_api::ListenAddress` gives an address of `server.json` of a newer version.
- Each library of `libraries.json` has its data folder (`data_folder`) and a name. Only the wire leaves the data folder out, for a Mac below Admin (`docs/security.md`).
- The doc comments of `Registry`, `StoredRegistry`, and `UnreadLibrary` (`crates/ryn-core/src/config.rs`) give an entry of `libraries.json` that does not read, its place in the file, and a file that does not read as a whole. The process that takes the libraries (`Core::hold_libraries`) removes no cache or data folder that the entry names. Settings › Libraries shows `core-library-unread` for each such entry under the list (`LibraryCalls::unread_libraries`, `SettingsLibrariesUnread.dc.html`).

## Backup guidance for end users

The app does not run, schedule, or check backups.

- Back up the data folder of each library.
- Back up `~/Library/Application Support/readwyn/My Words/`. It holds My Words, which belongs to the app and to no library.
- Back up `~/Library/Application Support/readwyn/fonts/`. It holds the fonts that the user added to the reader.
- Back up `~/Library/Application Support/readwyn/owner-id`.
- Do not back up `~/Library/Application Support/readwyn/Dictionaries/`. The app downloads it again.
- Do not back up `~/Library/Application Support/readwyn/Script Fonts/`. The app downloads it again.
- Close the app before a backup. If the app runs during a backup, a snapshot can contain a record whose blob is missing.
- Exclude `~/Library/Caches/readwyn/`. The app rebuilds it.

## Moving the libraries to another Mac

The app has no command that moves a library. This section gives the manual way and its limits.

In the Mac App Store build, the app folder is `~/Library/Containers/com.readwyn.Readwyn/Data/Library/Application Support/readwyn/` ("Readwyn server"). Without the App Sandbox, it is `~/Library/Application Support/readwyn/`.

Steps:

1. On the old Mac, close the app. If "Readwyn server" is on, the background server holds the libraries: stop it too (`docs/engine/server.md`, "The background server").
2. Copy these items of the app folder: `Libraries/`, `My Words/`, `fonts/` (if it exists), `owner-id`, and `libraries.json`. They are the items of "Backup guidance for end users", and `libraries.json`.
3. On the new Mac, start the app once and close it. The first start makes the app folder (in the App Sandbox, the container).
4. Put the copied items into the app folder of the new Mac. Replace `Libraries/`, `owner-id`, and `libraries.json` of the first start.
5. Start the app.

After the steps, the new Mac has the books, the reading data, and My Words of the old Mac. The app makes its cache again at the start, and Clean up reads the files again. A Kobo that the old Mac synced is the same device on the new Mac: the library keeps the device (`DeviceRegistered`), and the device keeps its ID (`.readwyn/device-id`).

Limits:

- `libraries.json` keeps the full path of each data folder. If the home folder of the new Mac has another path (another account name), each library shows as "No books yet". Before the start, change the paths in `libraries.json` to the home folder of the new Mac.
- These items do not come with the copy: the settings of the app (`settings.json`: the theme, the accent, the reader settings), `config.json`, the settings of Readwyn server and the paired Macs (`server.json`, `macs.json`, `connection.json`), the reader apps (`reader-apps.json`), the books kept offline from another device (`Offline/`), and the device backups (`kobo-backups/`).
- The new Mac has its own `device-id`. Each other Mac must pair with it again.
- The Keychain items do not come ("Keychain items"): the sign-in of each reading service, and the keys of the pairings.
- In the App Sandbox, the access to an e-reader and to each selected folder (`access.json`) does not come. The Sync screen shows "Give access…" once for each device.
- The app downloads `Dictionaries/` again.

## A library data folder on another volume

`create_library` always makes the data folder in `Libraries/` of the app folder. `libraries.json` keeps the path of each data folder, and Settings › Libraries shows the name of the volume of a data folder that is not on the start-up disk. The app has no command that puts a data folder on another volume.

The manual way: close the app, move the data folder to the volume, put a symbolic link to it at the old path, and start the app.

- **In the Mac App Store build, the manual way does not work.** The App Sandbox denies the read of the folder on the volume. The library shows as "No books yet", with the message "Operation not permitted". The app would need a folder that the user selects in a dialog (`access.json`).
- **Without the App Sandbox, the manual way works** on APFS and on exFAT. Settings › Libraries shows the name of the volume.
- **The app starts while the volume is away:** the library does not open while its data folder is missing: each call to the library gives the message `fault-folder-gone`, and nothing is written to the start-up disk ("Faults of the computer", "A folder that is gone"). When the volume is back, the next call opens the library as it was.
- **The volume goes away while the app runs:** the lists still show, from the cache. A book does not open, and each change fails with an error. When the volume is back, the library is as it was, and a change works without a restart.
- **The volume goes away during an import:** the books that were added before stay, and each later file fails with an error. When the volume is back, the log ends with a whole record, each blob has the hash of its name, and the library is the same before and after a restart of the app.

## Faults of the computer

A computer fails in many ways: the disk fills, the power goes, the network drops, a cable comes out, the clock jumps. Whatever the computer does, these promises hold:

1. **Nothing is lost.** A book, a cover, a highlight, a note, a bookmark, the reading progress, a status, a rating, an edit of the details, a setting, and a library that another device shares stay as they were before the fault, or as they are after the change that the fault interrupted. Never a mix of the two, and never nothing.
2. **An e-reader is never left broken.** A sync that stops in the middle leaves the database and the files of the Kobo or the Kindle as they were before the sync, or as they are after it. The e-reader starts and shows its books.
3. **The user knows.** If a fault stops a step, the user sees what happened and what to do, in a message of `locales/en/`, not a code and not silence.
4. **Readwyn recovers by itself.** At the next start, or when the fault ends, Readwyn finishes or undoes the interrupted step without a question. A download goes on from where it stopped. A sync runs again.
5. **Readwyn does not make the fault worse.** It does not fill the disk with retries, does not retry in a tight loop, and does not delete data to make room.

The parts below give the rules that keep the promises. `docs/devices/kobo.md` and `docs/devices/kindle.md`, "A sync that stops", give the rules of an e-reader.

### Messages

- The module doc of `crates/ryn-api/src/fault.rs` and the doc comment of `Fault` give a fault of the computer that the user can act on, and its message from `locales/en/fault.ftl`.
- A folder of an e-reader that does not read is a fault of the e-reader, never a folder without the name. The module doc of `crates/ryn-device/src/files.rs` names the lookups that stop with the fault and the lookups where a miss is safe.
- `Fault::of_sqlite` is the one rule for an error of SQLite on this computer. Its doc comment and its match give the fault of each result code.
- A download of pinned files (the voices, the materials of the 3D library, the fonts of the scripts, and the accent icons, `crates/ryn-host/src/downloads.rs`) and the download of a dictionary give the message of the fault for an error of a file or a folder. The module doc of `crates/ryn-host/src/downloads.rs`, "Faults of the computer", gives the rules: the durable `.part` files, the lock `<folder>.download.lock` beside the folder of a download, the work under that lock, and a removal that waits for the lock.
- A removal of a folder of downloads (a voice pack, the folder `3D Library`, the font of a script `Script Fonts/<script>`) is one durable step (`ryn_api::fs_temp::remove_folder`, whose doc comment gives the steps). The start of the core deletes a renamed folder whose process no longer runs (`ryn_api::fs_temp::sweep_folders`, in the app folder, in `kobo-backups/`, in `Voices/`, in `Script Fonts/`, and in `Accent Icons/`). If the app folder is gone, the removal fails with `fault-folder-gone`.
- A removal that changes `settings.json` (the 3D materials, the font of a script) reads the settings with `Settings::read`, whose doc comment gives the rule.
- The doc comment of `Fault::FileInUse` gives a file that another program holds on Windows.
- These functions use the rules of `Fault::of_io`, `Fault::of_device_io`, and `Fault::of_sqlite`: `StoreError::fault`, `ImportError::fault`, `DeviceError::fault`, `KoboError::fault` (`crates/ryn-kobo/src/lib.rs`), `KindleError::fault` (`crates/ryn-kindle/src/lib.rs`), the core (`store_error`, `config::io_error`, and `ereader::device_error` with the trait `DeviceFault`), `ryn-server`, and `ryn-client`.

### The probe of a fault

The module doc of `crates/ryn-host/src/fault_probe.rs` gives the errors whose words do not tell the fault, the probe of a folder, and the folders that a step of a library, of My Words, of a dictionary, and of an e-reader probes.

### Faults of the network

- `ryn_http::NetFault` and `ryn_http::HttpError` (`crates/ryn-http/src/lib.rs`) give the faults of the network that stop a request, and the errors of a request that are no fault of the network. The core gives the message of each fault: `fault-network-lost`, `fault-network-slow`, `fault-network-offline`, or `fault-network-portal` (`net_fault` in `crates/ryn-host/src/network.rs`).
- The doc comments of `web_fault_error` (`crates/ryn-host/src/network.rs`) and `ErrorKind::Network` give the error of a web service that a fault of the network stopped. On `ErrorKind::Network`, a client takes the server for unreachable, sends a change of the reading data to the offline queue, and runs a call again after the switch of the libraries (`runs_again` in `crates/ryn-client/src/client.rs`).
- The doc comments of `ryn_http::is_web_page`, `status_error` (`crates/ryn-metadata/src/lib.rs`), and `no_name`, `portal`, and `io_failure` (`crates/ryn-client/src/conn.rs`) give a portal and a lost network for a web source and for the client of another Mac.
- The doc comments of `unreachable_message` and `Client::change_after_queue` (`crates/ryn-client/src/client.rs`) give the message of the state "Unreachable" of another Mac, and the error of a call that goes after the offline queue.
- A reading service keeps a fault of the network in `SyncError::Net` (`crates/ryn-sync/src/lib.rs`), and `is_portal` (`crates/ryn-sync/src/goodreads.rs`) gives the page of a portal. The core gives the message of the fault for the connection, the sync, and the error of one book (`sync::sync_error`, `sync::sync_words`).
- The doc comment of `sync::finish_connect` (`crates/ryn-sync-services/src/sync.rs`) gives a second finish of the same connection, and a finish without a start.
- The doc comments of `notices_with`, `Check::latest`, and `RETRY` (`crates/ryn-platform/src/updates.rs`) give the check for a new version under a fault. The start of the core removes a temporary file of `update-check.json` that a stopped save left in the cache root.
- `docs/features.md`, "Metadata sources", `docs/library/health.md`, "Bulk fetches", and `docs/reading/dictionaries.md`, "Open English WordNet: the download", give the rules of each fetch under a fault of the network.

### Temporary files

- The doc comments of `ryn_api::fs_temp::replace`, `fs_temp::temporary_name`, `fs_temp::sweep`, and `fs_temp::process_runs` give the write of a file in one step, the name of a temporary file, and its removal. The doc comment of `tempfile_in` (`crates/ryn-store/src/blob.rs`) gives the name of the temporary file of a blob and of a rewritten segment of compaction, and the doc comment of `FileCache::store` (`crates/ryn-client/src/files.rs`) gives the file cache of another Mac.
- The comments of `write_private`, `DpapiSecrets::delete`, and `SecretStore` (`crates/ryn-secrets/src/secrets.rs`) give the write and the removal of a secret file and the callers that pass its error on.
- If a write fails, the step removes its temporary file: a blob, the reading copy of a comic, the copy of a book for offline reading, a file of the file cache of another Mac, and a write to an e-reader.
- These steps sweep:
  - The start of the core: the app folder, `Crash Reports`, `fonts`, the cache root, and in the cache root `found-covers` and the folder of the kept spine images (`spines/64x512`). `listening::sweep_removed` gives the sweep of `Audiobooks/`. In the app folder, in `kobo-backups/`, in `Voices/`, in `Script Fonts/`, and in `Accent Icons/`, the start deletes each folder that a removal renamed and a stopped process did not delete (`ryn_api::fs_temp::sweep_folders`). In the folder of each voice pack, the start removes the temporary files of a stopped write of `ready` (`listening::sweep_packs`).
  - The open of a store: its data folder, `blobs`, and `log`.
  - The open of a library in the core: the comic cache and its folders of pages, and the thumbnails of covers and their folders of one size.
  - The client: the doc comments of `Offline::set_server`, `Offline::sweep_all`, and `ryn_client::files::sweep_caches`.
- A new library folder gets its `library.json` under a temporary name with the ID of the process (`.library.<pid>-<unique>.tmp` in `Libraries/`), then its own name in one rename, and `Libraries/` is synced (`Core::create_library_marked`). The start of the core keeps such a folder while its process runs, also while it is empty: a second copy of the app that starts while the first copy makes a library never removes the new folder. The start removes the folder of a process that stopped.
- The start of the core removes a folder of `Libraries/` that `libraries.json` does not name and that has no `library.json`: a creation of a library that stopped. It sweeps the folder, then removes the folder if it is empty.
- A creation of an audiobook that stopped: the module doc of `crates/ryn-tts/src/audiobook.rs`.

### Durable removals and writes

- The doc comments of `ryn_api::fs_temp::make_folders`, `fs_temp::remove`, and `fs_temp::remove_folder` give a durable new folder, a durable removal of a file, and a durable removal of a folder.
- If the folder of a new library does not make it to the disk, the creation of the library removes the new, empty folder, so a retry gets the same name.
- The doc comments of `listening::remove_folder` (`crates/ryn-listening/src/listening.rs`) and of the removal of Open English WordNet (`crates/ryn-dict/src/wordnet/mod.rs`) give the removal of an audiobook and of the dictionary.
- The doc comments and the comments of `append_lines`, `Offline::flush`, and `Offline::keep_book` (`crates/ryn-client/src/offline.rs`) give the offline queue `queue.jsonl` (an append, a cut line, a change of a newer version) and the durable copy `book.epub`. `flush_message` (`crates/ryn-client/src/client.rs`) gives the message of a flush under the address in Settings.

### A folder that is gone

- The core does not open a library whose data folder is missing, for example on a disk that left or in a folder that the user moved. Each call to the library gives `fault-folder-gone` (`Core::store`). The library never opens as an empty library. When the folder is back, the next call opens it.
- The doc comment of `Store::open` gives the open of a library whose data folder or log folder goes away, and the folders that a store makes. The record of a new format of a book gives the size of its stored blob (`books::stored_size`), an audiobook whose folder went away fails with `fault-folder-gone` (`listening::at_its_place`), and only the first start makes the app folder (`config::device_id`): their doc comments give the reasons.
- The doc comments of `config::replace_file`, `config::make_folders`, and `config::write_cache_if_changed` (`crates/ryn-host/src/config.rs`) give a write that never makes a folder, the most folders that a step makes, and a file of a cache.
- Each step makes only the folders of its own data:
  - A new library: `Libraries/` and its data folder.
  - The download of a dictionary: `Dictionaries/` and the folder of the dictionary.
  - An audiobook: `Audiobooks/<library>/<book>`.
  - My Words: its own folder.
  - The offline files of the client: the folders under `Offline/` (`Offline::make_folder`).
  - The copy of an e-reader in the cache (`Device copies/`): the cache root and the folders of the copy. After that, only the folders under the root of the copy ("The client and the server").
  - The caches: the comic cache folder of a library (and `pages/<hash>` in it), the folder of one size of thumbnails, `found-covers`, and the folder of the kept spine images (`spines/64x512`, through a temporary file with the ID of the process). The cache folder of the library and the cache root stay as they are.
- The doc comment of `FileCache::store` gives the folders of the file cache of another Mac.
- The doc comments of `ServerConfig::write`, `ServerConfig::load`, `ServerConfig::read`, `ServerConfig::save` (`crates/ryn-server/src/config.rs`), and `Server::write_config` give `server.json` in a folder that is gone, and a `server.json` that does not read or does not parse.

### Compaction

"Deletion" gives the rules of compaction. The doc comments of `COMMIT_FILE`, `Commit`, `Store::compact_with` (and its comment at the commit point), `finish_compaction`, `Store::take_finished_compaction`, and `Store::end_compaction` (`crates/ryn-store/src/store.rs`) give the commit file `log/compaction.commit`, the commit point, a stop before or after it, and the time of a compaction.

- The doc comment of `LibraryCalls::compact` (`crates/ryn-api/src/calls.rs`) gives the record of the time of a compaction in `libraries.json`, the removal of the commit file, and a record or a removal that fails.

### An import that did not end

- A new library of an import from calibre has `"importing": true` in its `library.json` until the import ends in its process. The doc comment of `LibraryFile::importing` (`crates/ryn-core/src/config.rs`) names the homes of the rules of the mark.
- A quit of the app is no stop in the middle of the import. If the import runs in the process of the app, Quit, the close of the library window, and, on macOS and Windows, a quit by the system (Quit of the Dock menu, a logout) ask first (`QuitWhileImporting.dc.html`). On Linux, the end of the session asks nothing. The module doc of `crates/ryn-view/src/import/quit.rs` and `STOP_WAIT` give "Stop and Quit".
- If the process stops in the middle of the import (a power loss, a kill), the mark stays. The next holder of the libraries removes each library with the mark, and each folder of `Libraries/` with the mark that `libraries.json` does not name (`Core::hold_libraries`). The user can import again. A library without the mark never goes.
- If the write of `library.json` of a new library fails, the new folder goes, so a retry gets the same name.
- The call `import_calibre` removes the new library if the import does not end done (`LibraryCalls::import_calibre`). The call `start_import` removes the new library if the job does not start. A core that gave the libraries to another process removes nothing: the library keeps its mark, and the first holder after the process of the import ends removes it. Until then, the list shows the library.
- An import job that the user stops keeps the books that arrived (`docs/features.md` row 1).
- The scan keeps the book files and covers that it found. If one of them is gone when its book arrives, the import stops with `fault-folder-gone` or `fault-file-gone`: a book never arrives without a file that the scan found. A file that was missing at the scan stays a warning (`importer-file-missing`). An error of a file or of SQLite gives the message of its fault (`ImportError::fault`).
- `ryn_formats::has_book_signature` and its caller in `crates/ryn-importer/src/lib.rs` give a book file whose signature does not read.

### A book file that the disk cannot read

- The comment in `books::derive` (`crates/ryn-add/src/books.rs`) gives a read of the text of a new book that the disk fails.
- A fault of the disk is not a damaged book. If the open of a book in the reader fails with an error of the system, the user reads the message of the fault, not the message of a book that does not open (`format_fault` of `crates/ryn-reading/src/reader.rs`).
- The size of an image file (`ryn_formats::raster::file_size`) gives the error of the system if the file does not open or read. Clean up then keeps no fact of the cover and reads it again later (`docs/library/health.md`, "File checks"). A cover blob that the disk cannot read is never a cover without a size.
- An image file that the user chose (a cover, a spine image) and that the disk cannot read gives the message of the fault, for example `fault-disk-error` (`image_file_error` in `crates/ryn-core/src/lib.rs`). A missing file gives `core-open-gone`, and a file without permission gives `core-open-no-access`.

### A file of the app that does not read

- The doc comments of `Settings::load`, `Settings::read`, `Settings::save`, and `config::unread_fault` (`crates/ryn-host/src/config.rs`) give a `settings.json` that is missing, that does not parse, or that does not read: a file that does not read is never replaced.
- The doc comments of `dismissed_for_change` (`crates/ryn-platform/src/crash.rs`) and `FileSecrets::load` give the same rule for the file `dismissed` of the crash reports and for `secrets.json`.
- The doc comments of `remove`, `removed_since_the_listing`, and the comment of `list_of` (`crates/ryn-assets/src/reader_fonts.rs`) give a face file of an added font that does not read.

### A reset of a file that does not parse

- If `server.json`, `access.json`, or the stored key of the server (`server-identity`) reads but does not parse (a newer version wrote it, or it is damaged), Settings shows its message with "Reset…" (`settings-reset`): `server.json` and the key under the switch of Readwyn server (`SettingsMacsDamaged.dc.html`, `SettingsMacsKeyDamaged.dc.html`), and `access.json` in the group "Command line" of Settings › Libraries (`SettingsLibrariesCommandLineDamaged.dc.html`). A file that does not read for another reason (a fault of the disk, no access) gets no "Reset…".
- The doc comment of `config::unreadable_file_error` (`crates/ryn-host/src/config.rs`) gives the error of a file that does not parse. The status of the server names the file that does not parse (`ServerStatus::damaged`, `ryn_api::DamagedFile`).
- "Reset…" opens an alert that says what goes. "Reset" calls `reset_damaged_file`. The call is at the level Admin, and only the app of this computer can make it: the server refuses it from a paired device (`Call::local_only`).
- The doc comments of `config::reset_unparsed_file`, `config::set_aside`, and `config::damaged_name` (`crates/ryn-host/src/config.rs`) give the reset of `server.json` and of `access.json`: the new file `<name>.damaged-<time>` beside the file, its permissions, the fresh state, and a step that fails. The doc comments of `Server::reset_damaged_file`, `reset_settings`, and `reset_key` (`crates/ryn-server/src/server.rs`) give the reset of `server.json` and of the key `server-identity`.
- `FolderAccess::reset` (`crates/ryn-platform/src/access.rs`) gives the reset of `access.json`.

### Reading time

If the append of a reading time fails, the time goes back to the reading session. The next write of the session takes it (`crates/ryn-reading/src/reading_time.rs`). If the write of the time at the close of the reader fails, the record waits in memory (`Sessions::unsaved`). The next write of the time of the same book takes it: a page turn or a close. A kill or a power loss loses that time.

### Names of files

Two names that differ only in case, or in the form of an accented letter (NFC and NFD), can name the same file: FAT and APFS fold case, and APFS folds the two forms. Windows forbids some characters and some names.

- The doc comment of `libraries::check_name_free` (`crates/ryn-core/src/libraries.rs`) gives the compare of library names.
- The data folder of a new library takes its name from the name of the library (`config::folder_name`). Unicode letters stay unchanged. The characters and the reserved names that Windows forbids change as on an e-reader (`ryn_device::files::sanitize_component`). A dot at the start goes, a dot or a space at the end goes, and the name has at most 240 bytes. If the folder exists, the name gets ` 2`, ` 3`, and so on.
- The import from calibre finds a file of the calibre library whose name is in the other Unicode form.
- Two books whose default e-reader paths look the same get a path each, for example titles that differ only in case or in the form of an accented letter, or two long titles cut at the same place. The doc comments of `ryn_device::files::fat_form` and `ryn_device::files::numbered_path` give the key under which two paths look the same and the numbered path. The Kobo send and the Kindle send choose a path with `SendPaths` (`crates/ryn-device-sync/src/send_paths.rs`), whose doc comments give a path that is taken.

### E-readers

- A book of the library that a send reads is a file of the Mac. If the read fails, the message is the fault of the Mac (`fault-folder-gone`, `fault-file-gone`, `fault-disk-error`), not a fault of the e-reader.
- A device sync puts all its records in the library in one append. A sync with a write to the e-reader appends `sync_applied` after the write.
- `docs/devices/kobo.md` and `docs/devices/kindle.md`, "A sync that stops", give the other rules of a sync, a send, and a removal that a fault stops. The doc comments of `ryn_device::files` (`commit`, `write_through`, `temp_file_of`, `sweep_device`), `ryn_device::identity::read_device_id_checked`, `ryn_device::mac_error`, `ryn_device::mac_fault`, and `ryn_device::backups::prune_backups` give the writes to an e-reader and the faults of the Mac.

### The client and the server

- The server reads the changes of an uploaded copy of an e-reader with a check (`Server::device_changes`, whose doc comment gives the rule): a write-back never removes a book from the e-reader because a read of the copy failed.
- The doc comments of `Client::write_connection`, `Client::restore`, `Client::restored`, `parse_connection`, and `save_error` (`crates/ryn-client/src/client.rs`) give the write of `connection.json`, a file that does not read or does not parse, and a file that another program holds on Windows. The comment in `Client::use_this_mac` gives the copy `connection.json.unread-<time>` of a file that does not parse. The doc comments of `ryn_api::Target` and `ryn_api::Level` give a target and a level of a newer version.
- The module doc of `crates/ryn-client/src/lib.rs`, "Faults of the computer", gives the other rules of the client: the queue of changes, the file cache of another Mac, the copy of an e-reader for another Mac and its write-back, and a call that loses the process that holds the libraries.
- `remove_highlight` (`crates/ryn-reading/src/highlights.rs`) gives the delete of a highlight that is gone, and of a book that is not there.
- A write to the database of a Kobo that meets a row that is there already (another sync wrote to the Kobo after the preview) rolls back and gives `core-sync-out-of-date`, never the words of SQLite.
- The doc comments of `DeviceSyncFields::device_sync_turn` and `DeviceSyncFields::pending_sync` (`crates/ryn-device-sync/src/lib.rs`) give the one sync at a time of a core, and the apply of a preview that a later preview replaced.
