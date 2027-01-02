# Storage: the log, the cache, the blobs, and the files of the app

Read this file if you change how Readwyn stores, writes, moves, or deletes data, handles a disk fault, or takes a lock of the core.

A library is a data folder. Its append-only log is the source of truth, its blobs are the book files, covers, and spine images, and its SQLite cache is derived from the log. My Words has a log and a cache of the same design.

- `crates/ryn-store/src/`: `store.rs` (one library, compaction), `log.rs`, `event.rs` (the records), `blob.rs`, `cache.rs`.
- `crates/ryn-host/src/`: `config.rs` (the folders `Paths` and the safe writes of an app file), `store.rs` (the slot and the lock of a library), `kept_json.rs` (JSON files that keep the keys of a newer version), `fault_probe.rs` (the cause of a disk error). `with_store` is in `lib.rs`.
- `crates/ryn-api/src/fs_temp.rs`: the replace of a file in one step, and `make_folders`.
- `crates/ryn-core/src/`: `lib.rs` (`Core`, which holds the open stores) and `libraries.rs` (the list of libraries).

## Never lose data of the user

- No failure may destroy data of the user (the owner, 2026-12-08). An operation either finishes or leaves the earlier state intact. The order is always: write the new state next to the old one, make it durable, then delete the old one.
- Unreadable data is not absent data (the owner, 2026-12-08). If a read fails, delete nothing because of it. If a file does not parse, keep the file and do not write defaults or new values over it.
- If an action overwrites or deletes data on purpose (such as "Remove from device"), it must first tell the user what will be lost and offer to save that data (the owner, 2026-12-08). Example: in `crates/ryn-view/src/book/sync_first.rs`, the default button syncs the device to Readwyn before the action.
- Never write the details of a book (title, authors, cover, and so on) into a book file that is in the library, into its converted EPUB 3, or into the original file of the user. A change of the details is only a record in the log. Only a new output file can carry the details of the library: the file that a send writes for a Kobo, or the new EPUB of a merge.
- Delete these folders only while neither the app nor the background server runs: `Offline/` and `MTP devices/` (app folder), `Remote/`, `Server/uploads/`, and `Device copies/` (cache root).
  - `Offline/<server_id>/queue.jsonl` holds changes of the user that did not reach the other server yet. A delete of `Offline/` loses them for good.
  - If a file of the mirror in `MTP devices/` goes during a sync, `Mirror::write_back` takes it as a delete on the e-reader.
- If a user saves the note of a highlight on a page that shows an older note, keep both: the stored note, an empty line, then the new note (the owner, 2026-12-26). This also applies to another computer and to a note that waits in the offline queue. If the new note is empty, the stored note stays. If another computer deleted the highlight while the note waited in the queue, the highlight comes back with the note (the owner, 2026-12-31).
- If another computer refuses a note that the user typed offline, the text stays on this computer, in a message with a copy button, until the user copies or closes it. If the book or the access comes back, Readwyn saves the note by itself (the owner, 2027-01-01).
- A delete of one of these files of the app folder loses data of the user for good: `waiting-notes.json` (typed notes and reviews that their library did not take before the app ended), `refused-notes.json` (typed notes that another computer refused), `typed-details.json` (the unsaved changes of "Edit details" at the end of the app), and `Book downloads/queue.jsonl` (the books that the user asked for and does not have yet).

## Handle a fault

- Each change of user data must survive a full disk, a power loss, a lost network, a pulled cable, or a clock jump. After the fault, the data (books, highlights, progress, ratings, settings, shared libraries) is entirely in the old state or entirely in the new state. A partial or empty state is a fault of Readwyn.
- If a fault interrupts a step, Readwyn must complete or roll back that step at the next start or when the fault ends, and must not ask the user. An interrupted download must continue from the bytes that it has. An interrupted sync must run again.
- If an open finds a damaged record that is not the last one of its file, or a damaged commit file of a compaction, the app shows `core-library-damaged` (the owner, 2026-12-31). An open must change no file of a library with such damage, also if the library opens from its cache. Exception: an open finishes a compaction that stopped if the log reads after it. The app repairs a broken last record and the cache by itself, and shows no message for them.
- Code that handles a fault must not make it worse. Never retry without a wait, never let retries use up the disk, and never delete data to get free space on a full disk.
- If new code writes data of the user, create missing folders with `ryn_api::fs_temp::make_folders` or `ryn_host::config::make_folders`, never with `create_dir_all`. The `levels` value covers only the folders that belong to that data, not the app folder or a library folder above them. Otherwise a disk that left or a folder that the user moved gets an empty double, and the data splits. No check finds a wrong call.

## Change the log or its records

- Readwyn must read each record version of the log that a release wrote. If a release adds a record version, `decode` (`crates/ryn-store/src/event.rs`) converts the old records at each read. Never rewrite the log of a user to move it to the new version.
- If a value changes often, for example reading progress, compare it with the stored value first and append a log record only if it differs. This applies to each new writer of such a value, not only to `crates/ryn-host/src/reading.rs`.
- `Store::compact_with` keeps every log record that this build cannot read, even if its `book` field holds the ID of a removed book. In an unknown record type, `book` can mean a book of another log, as in `word_saved`. So data of a removed book can stay in the log until a build that reads the record compacts the library. This is intended: do not add a purge of such records.
- If code writes a stored or wire value by hand (an `as_str`, or the text of a cache column), write that value in kebab-case. The check in `tools/repo-rules/tests/checks/sources.rs` reads only serde enums and `open_enum!`, so it does not find such a value.

## Write a file

- An incremental backup (for example Kopia) of the data folder of a library must stay small. If you add a file or a write to that folder, append to a file or create a new file. Do not rewrite a large file for a small change. The test `a_change_only_appends_to_one_file` checks only a change of the log.
- If the bytes that the app is about to save equal the bytes on the disk, leave the file alone. For a file of the app folder or of a cache, use `write_if_changed` or `write_cache_if_changed` in `crates/ryn-host/src/config.rs`.
- If the app downloads a large set of data (a voice pack, a dictionary), store it under `Paths::app_support`, not under `Paths::cache_root`, although the app can download it again. macOS can delete `~/Library/Caches`, and the user would then have to repeat a large download.

## Take a lock

- In `ryn-core` and its area crates, a thread that holds a lock takes only locks further down this list. Another order can deadlock the app.
  1. `device_sync_turn`, `queue_marks`, or `SendTurn`
  2. `Devices::write_turn` of `ryn-mtp`
  3. a session of `reading_time::Sessions`
  4. `reader`
  5. `recent`
  6. `stores`
  7. `LibrarySlot`
  8. `StoreLock`
  9. the `ReaderDoc` of a book
  10. `registry`
  11. `jobs`
  12. the caches: `known_facts`, `known_genres`, `known_labels`, `known_facets`, `known_health`, `conversion_checked`, `chapter_words`

  The test check `ryn_test_rules::deadlock` finds only a deadlock that occurs, and it does not see `StoreLock`.
- Never hold a lock that all libraries share (such as `stores`, `reader`, `recent`, `unread_keys`) or the lock of a reading session while a call uses the network, runs a child program, parses a book, or reads or writes a large file. Copy the input, release the lock, do the work, then lock again and check the state. If another call finished first, use its result. The model is `doc` in `crates/ryn-reading/src/reader.rs`. Exception: a lock that stops a step from running twice at once, such as `pending_auth` or `device_sync_turn`.
- In new code, use `with_store` only for short reads and for the append of records. Decode images, store large blobs, convert books, and write to an e-reader outside it. After the slow work, append all the records in one `with_store` call, and check there again each condition that another call can have changed. Exception: compaction holds the library lock while it runs.
- A change of the list of libraries holds `registry` of `Core` from the check of the name until `libraries.json` is saved. If you release the lock before the save, two calls can choose one name, or one save can lose the change of the other.

## Move a library to another disk

- The app has no command for this. A user can do it by hand: quit the app, move the data folder to the disk, put a symbolic link to it at the old path (the path in `libraries.json`), and start the app. In a macOS build without the App Sandbox, this works on APFS and on exFAT.
