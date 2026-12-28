# Kobo and Tolino e-readers

Read this file if you change the detection, the send, or the sync of a Kobo or a Tolino, or their rows in the support list.

A Kobo, and a Tolino that Kobo made (firmware 5.x), is a mounted folder with the database `.kobo/KoboReader.sqlite`. An Android Tolino has no such database: Readwyn reads its `notes.txt`. An Android Tolino of line A4 connects over MTP only.

- `crates/ryn-kobo`: the files and the database of a Kobo. Start with `src/lib.rs`, then `src/write.rs` (the guarded write), `src/layout.rs` and `src/schema.rs` (the checks before a write).
- `crates/ryn-device`: what all e-readers share, for example `src/plan.rs` (the plan of a sync), and the Android Tolino (`src/android_tolino.rs`).
- `crates/ryn-device-sync`: the detection, the send, the sync, the import of the books of an e-reader, and the eject. Start with `src/device_sync.rs`. The Tolino parts are `src/tolino.rs` and `src/tolino_send.rs`.
- `crates/ryn-mtp`: the local mirror of a device on MTP.
- `crates/ryn-core/tests/checks/kobo.rs` and `kobo_versions.rs`: the tests of the whole path.

A new sync feature for a Kobo also needs a decision for the Kindle: `docs/information/kindle.md`, "Scope and the support list". For the MTP test device, read `docs/information/kindle.md`, "The MTP gadget". For safe reads of the files of a device, read `docs/information/security.md`.

## Writes to the Kobo database

- The owner chose the database versions that Readwyn writes: 126 to 222 (`OLDEST_VERSION` and `NEWEST_VERSION` in `crates/ryn-kobo/src/layout.rs`). Do not lower the start: each Kobo from the Touch on can update to firmware 3.19, and the upgrade steps before 3.19 differ from build to build, with no test layout. Raise the end only when the layout of the newer firmware is known.
- `DeviceSync::apply_sync` saves the changes of the library first, then writes the Kobo database. Keep this order. If the Kobo write fails, no repair step is necessary: the next preview compares the library with the Kobo again and offers each change that did not reach the Kobo.
- Keep the `bundled` feature of `rusqlite` in `Cargo.toml`. The SQLite of macOS leaves the `-wal` file in place after the database closes, and a Kobo must find no such file when it leaves USB mode.
- Keep the trigger check of `crates/ryn-kobo/src/schema.rs` per table. A real Kobo database has triggers: firmware 4.45.23792 has `kobo_plus_asset_cleanup` on `KoboPlusAssetGroup`. The tables that Readwyn writes have none. A refusal of each database with a trigger would block real devices.
- The user setting `ExcludeSyncFolders` in `.kobo/Kobo/Kobo eReader.conf` keeps folders out of the import of the Kobo. The scan of `crates/ryn-kobo/src/scan.rs` ignores this setting. If a book file is in such a folder, Readwyn waits for an import that never comes, and refuses each write to the database until the user moves the file.

## Ratings in a sync

- A sync with an e-reader compares ratings in whole stars, after `stars` (`crates/ryn-device/src/plan.rs`) rounds the quarter stars of the library up. Keep it so: 4 stars on the device and 3¾ in the library are equal, and Device → Readwyn must not overwrite the finer rating of the user. `a_rating_that_is_the_same_in_whole_stars_keeps_its_quarter_stars` (`crates/ryn-core/tests/checks/devices.rs`) checks this.

## The support list

- Mark a Kobo row of `site/data/e-readers.toml` as supported (`yes`) only if a passing test proves it for that firmware line. The test uses the synthetic databases of `crates/ryn-fixtures/src/kobo_layouts.rs` at each database version of the line, or a copy of the owner's Kobo image. If only a real device can prove it, mark it `unc`. The Kobo-made Tolinos (firmware 5.x) follow the same rule. The Android Tolinos have no Kobo database.
- The owner decided to buy no Kobo to check the behavior of a firmware. If only a device of a firmware can confirm a behavior, do not propose a purchase. Mark the behavior as unconfirmed in `site/data/e-readers.toml` (`unc` or a note).

## Assumptions about the Android Tolinos

- `DeviceSync::mtp_facts` takes the MTP device name of an Android Tolino of line A4 as its model, because Android 8.1 puts the model name there. No real Tolino has confirmed this. Only the test gadget, whose name is `tolino`, has shown it.
- `LANGUAGES` in `crates/ryn-device/src/android_tolino_notes_words.rs` has no separate form of `notes.txt` for line A4 (Android 8.1: Vision 6, Shine 4, Epos 3). Readwyn takes the form of line A3 for them. If the review counts unknown entries from such a Tolino, check this assumption first.

## Support by firmware

`site/data/e-readers.toml` shows the same states on readwyn.com, and a test of `tools/repo-rules` compares them. If one changes, change both in the same commit. "Unconfirmed": only a real device of that firmware can prove it.

| Feature | Before 3.19 | Kobo 3.19 to 6.0, Tolino 5.x | After 6.0 |
|---|---|---|---|
| Find the device, its model, its firmware, and its drawing | yes | yes | yes |
| The layout check before a write, with the reason | yes | yes | yes |
| Send books (EPUB, or KEPUB) | yes | yes | yes |
| Remove a book from the device | yes | yes | yes |
| Progress, status, rating, and time read, Kobo → Readwyn | unconfirmed | yes | unconfirmed |
| Progress, status, and rating, Readwyn → Kobo | no | yes | no |
| Highlights and notes, Kobo → Readwyn | unconfirmed | yes | unconfirmed |
| Highlights and notes, Readwyn → Kobo | no | yes | no |
| Highlight colours, both ways | no | from 4.39 | no |
| My Words, both ways | no | from 4.3 | no |
| Shelves as collections, both ways | no | yes | no |
| Eject after the writes | yes | yes | yes |

| Feature | Firmware 1.2 | Firmware 1.6.0 to 1.8.1 | Firmware 1.8.2 to 16.2.2 |
|---|---|---|---|
| Find the device and its firmware | yes | yes | yes |
| Send books (EPUB, or PDF) into `Books/` | yes | yes | yes |
| Remove a book from the device | yes | yes | yes |
| A book of a shelf into the folder of the shelf | no | no | yes |
| Highlights and notes, Tolino → Readwyn (`notes.txt`) | no | yes | yes |
| Progress, both ways | no | no | no |
| Reading status, rating, and time read, both ways | no | no | no |
| Highlights and notes, Readwyn → Tolino | no | no | no |
| Highlight colours | no | no | no |
| Highlight deletions, Tolino → Readwyn | no | no | no |
| My Words, both ways | no | no | no |
| Collections, Tolino → Readwyn | no | no | no |
| Eject after the writes | yes | yes | yes |
