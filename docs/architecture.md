# Architecture

This document gives the rules of the crates: the job and the dependencies of each crate, where a helper lives, what the UI crate does, and what the view crate holds. The tests of `tools/repo-rules` and `crates/ryn-ui/tests/boundary.rs` check the parts that a check can catch, and the failure message of each test states its rule.

## One home for each helper

Before you write a helper, find its home. Do not write a private copy.

- `ryn-parse`: the byte readers, the byte order mark, percent-encoding, character references, XML escapes, the clean text rule (`ryn_parse::clean`), the invisible characters of a word (`ryn_parse::chars`), the plain formatting of a description (`ryn_parse::markup`), the records of a CSV file (`ryn_parse::csv`), and `mountinfo` escapes (`ryn_parse::mountinfo`).
- `ryn-text`: the text of the UI from `locales/` (`docs/ui/text.md`).
- `ryn-hash`: the hashes of bytes. `ryn_hash::sha256_hex` and `ryn_hash::sha256_hex_of` give the SHA-256 of bytes or of a reader as lowercase hexadecimal; a shorter key is a prefix of that text. `ryn_hash::Fnv1a64` and `ryn_hash::Fnv1a32` give the FNV-1a hash of bytes, also of bytes in parts. A hash that a crate stores or sends comes from here, so the known values of `crates/ryn-hash/src/lib_tests.rs` hold it. Only a hash with another rule uses `sha2` directly: a hash of several parts or of a stream that is copied at the same time, a digest as bytes (a UUID, a number), and an HMAC.
- `ryn-knobs`: the developer knobs: the name of each environment variable that only a debug build or a check build reads, and the gate (`ryn_knobs::Knob::var`). A tool or a test that sets a knob takes its name from here (`docs/build-and-test.md`, "The developer knobs").
- `ryn_text::line_break`: the rules of a line break of the text of the UI and of a page (where a line may break). `ryn_api::text_units`: the units of a sentence of the UI that a line does not break inside (a path, a key, a separator dot with its word); they join with `ryn_parse::chars::WORD_JOINER`.
- `ryn-protocol`: the protocol between the app and a server.
- `crates/ryn-formats/src/palm.rs`: the one reader of the Palm database and the MOBI headers.
- `ryn-device`: what the e-readers share. `ryn_device::database::open_for_reading` reads an SQLite database of a device (`KoboReader.sqlite` of a Kobo, `vocab.db` of a Kindle) and changes no file of it. `ryn_device::titles` finds the book of an entry of an export file by its title: an entry of `My Clippings.txt` of a Kindle and an entry of `notes.txt` of an Android Tolino.
- `ryn_kobo::files`: the paths of the files of a Kobo that Readwyn reads and writes: the folder `.kobo`, the database and its journal files, the version file, the dictionaries, and the files that the sync reads in full (`SYNC_FILES`). The sync and the copy of a Kobo for the server of another Mac (`ryn_client::device`) use these paths.
- `ryn-kindle`: the paths of the files of a Kindle: the files of `system/` that the sync reads (`ryn_kindle::SYNC_SYSTEM_FILES`), the collections (`ryn_kindle::collections::FILE`), `My Clippings.txt` (`ryn_kindle::clippings::CLIPPINGS`), and the folders that are a sign of the firmware (`ryn_kindle::SIGN_FOLDERS`). The sync, the copy of a Kindle for the server of another Mac, and the mirror of an MTP Kindle use these paths.
- `ryn_device::calibre::FILES` and `ryn_device::identity::ID_FOLDER`: the files of calibre at the root of an e-reader and the folder of the identity that Readwyn gives an e-reader.
- `ryn-mtp`: the one home of the MTP code: the list of the USB devices, the sessions with the e-readers that connect over MTP, their mirrors in the app folder, the write-back, and the test devices of the firmware bands (`docs/devices/kindle.md`, "Kindles that connect over MTP"). No other crate calls `mtp-rs`.
- `ryn_search::loose`: the loose fold of the searches of the library (case and accents do not count) and the words of a query (`words`, `has_words`), for the cache, the offline search, `ryn_api::search_marks`, and the 3D library (`docs/library/view.md`, "The search"). It is not in `ryn-parse`, because the fold needs `unicode-normalization`.
- `ryn_match::duplicates`: the keys of a book (`keys`) and the match of a book to the books of a library (`MatchIndex`): by the edition, the text, and the work. Library Health, the import of calibre, the add of a book, and the import of Goodreads use it.
- `ryn_api::rating`: the scale of a rating (quarter stars) and its conversions to the half stars of calibre and of the log, to the whole stars of a device, to the number that Goodreads takes, and to the fill of each star.
- `ryn_api::newer`: the reads of a field of an answer with a value of a newer version (`known_or_none`, `known_entries`; `docs/engine/server.md`, "Versions").
- `ryn_host::kept_json`: the rewrite of a JSON file of the app folder that keeps the keys and the values of a newer version (`docs/storage.md`, "Files of the app folder").
- `ryn_view::asks::Asks`: the numbers of the requests of one kind in a state of `ryn-view`. An apply method takes a reply only if `Asks::is_latest` is true, so a reply that came late changes nothing.
- `crates/ryn-ui/src/background.rs`: the run of a call of the backend off the main thread (`run`, `run_in` for a reply that needs the window, `send` for a call without a reply, and `wait_for` for an answer that the system takes at once). Each window has a short method over it that shows an error in its own place.
- `crates/ryn-ui/src/picture.rs`: the cut and the scale of a picture before GPUI draws it.
- `ryn_test_rules::cpu`: the measure of a test with a time budget, the CPU time of its work (`docs/build-and-test.md`, "Tests with a time budget"). `ryn_test_rules::skip`: the skip of a test whose tool or resource is missing ("Checks that ran nothing"). `ryn_test_rules::tree`: the root of the repository of the run, for a test and for a tool of `tools/`.
- `ryn_test_rules::script`: a stand-in program of a test (`write`) and a copy of a program to run (`copy`). A child of another test thread can hold a write handle of a file that the test wrote itself, and the run of the file then fails with "Text file busy". `tools/repo-rules/tests/sources.rs` finds the common old forms.
- `ryn_store::StepClock` (the feature `test-support`): the clock of the tests. `StepClock::at(now, step)` moves on by `step` ms at each read (0: it stands still), and `advance` and `set` move it. A test writes no clock of its own (`tools/repo-rules/tests/sources.rs`).
- `ryn_api::home::passwd_home`: the home folder of the user of this process from the passwd database, not from `HOME`.
- `ryn_api::command_line::shell_word`: one word of a command line of a POSIX shell, in single quotes if it needs them.
- `ryn_api::volume::space`: the free and the total bytes of a volume on Unix.
- `ryn_api::child::run`: the one way to run a child program that must end. It writes the input from its own thread, reads the outputs, and kills the program at its deadline. The topic document of each caller gives its deadline.

If two callers need another rule for the same input, the home gets a function for each rule. A strict parser stays strict.

## UI crate rule

`ryn-ui` only draws the screen, handles input, runs the actions of `ryn-view`, and renders its view state. Business logic is in crates without a UI dependency, and `ryn-ui` reaches it only through `ryn-api`. A rule that another front end needs goes to `ryn-view`, to `ryn-api` (a rule of the data, for example `ryn_api::edit_form`), or to `ryn-library3d`.

## View crate rule

`ryn-view` holds what every front end shares. A component holds the state of one feature; `ViewState` holds the components that the screens of the library window share. An action has three parts: a method of the component makes the request; a function in `<feature>/actions.rs` takes `&dyn Backend` and the request and returns `ApiResult`; `apply_<name>` applies the reply and returns the follow-up. A counter that makes a reply stale goes in the request. A desk (for example `LibraryDesk`) holds the state that only the desktop needs: hover, focus, menus, text inputs, tasks, and timers.

## The length of a function

No function of the production code of a crate in `FUNCTION_LIMITS` of `tools/repo-rules/tests/functions.rs` (`ryn-ui`: 250) has more lines than the limit of its crate, from the line of `fn` to the line of its closing brace: divide a longer function into named parts, each with one job.

A function in the body of a macro counts too; in the rules of `macro_rules!`, it counts from `fn` to the end of the first `{ .. }` after its name. An item under `cfg(test)` or `cfg(all(.., test, ..))` does not count; an item under `cfg(any(test, ..))` or `cfg(not(test))` counts.

## Calls of `Backend`

A new call of `Backend` follows `docs/engine/backend-calls.md`. Do not bend a special call into a plain entry. A changed line of `crates/ryn-server/tests/call_table.txt` is a change of the protocol.

## The area crates of `ryn-core`

`ryn-core` joins the areas of the business logic. The goal is one crate for each large area. `CORE_SPLIT` names each area crate and each base crate. An area crate never depends on `ryn-core` or on another area crate, and a base crate never depends on an area crate. An area crate takes what it needs from `Core` through the trait `ryn_host::Host`. `crates/ryn-core/src/hosts/mod.rs` implements `Host` for `Core`, and the glue file `crates/ryn-core/src/hosts/<area>.rs` implements the host trait of the area and gives `Core::as_<area>` (`Core::device_sync` for `ryn-device-sync`). Through it, `calls/` and the modules of `ryn-core` call the area crate. The state of an area is one field of `Core`, a struct `<Area>Fields` of the area crate (`ryn_reading::ReadingFields`), which the host trait gives with `<area>_fields()` (`ryn-assets` has no host trait). A field of the struct is `pub(crate)`, unless `ryn-core` only calls `pub` methods of its type (`LibraryListFields::kept_rows`): a production use in `ryn-core` goes through a function of the area, and a test use through a door under the feature `test-support`. `crates/ryn-core/src/lib.rs` re-exports a moved module at its old path (`pub use ryn_listening as listening;`), or its items in an explicit list (`pub mod crash { pub use ryn_platform::crash::{…}; }`): `pub` for a name that another crate uses, `pub(crate)` for a name that only `ryn-core` uses, and no name without a user. The tests of an area crate use `ryn_host::TestHost` and `ryn_host::forward_host!` (the feature `test-support`).

`ryn-core` only joins the areas. Each production file of `crates/ryn-core/src` is in `calls/` (the delegation of `Backend`), in `hosts/` (the host traits), or in `CORE_JOIN` of `tools/repo-rules/tests/crates.rs` with its reason. A module of the join orders the calls of two or more area crates, or holds what every area needs: `Core` and the stores (`lib.rs`), the registry (`config.rs`), the life of a library (`libraries.rs`), and the job list (`jobs.rs`). The rules of one feature go to the crate of its area. `CORE_AREAS_STILL_INSIDE` names the modules with an area that is still inside; it is empty. The ratchets `CORE_JOIN_LINES` (the lines outside `calls/`, `hosts/`, and `lib.rs`) and `CALLS_LONG_BODIES`, `HOSTS_LONG_BODIES`, and `LIB_LONG_BODIES` (the functions of more than 12 lines) hold the count: a step that lowers one writes the new count.

## The crates

Each row gives a crate of the workspace (the folders of `crates/` and the members of `tools/` in the root `Cargo.toml`), its job in one sentence, the crates of the workspace that it depends on, and the other crates of the workspace that only its tests use. The tests of `tools/repo-rules/tests/crates.rs` compare the table with the manifests and the sources:

- Each crate of the workspace has one row, and each row names one crate. The rows are in the order of the names.
- The job of a crate is the first sentence of the `//!` documentation of its `src/lib.rs`, or of its `src/main.rs` if the crate has no library. The manifest of a crate has no `description`.
- "Depends on" names the crates of `[dependencies]` and `[build-dependencies]`, of each target. "Tests also use" names the crates of `[dev-dependencies]` that "Depends on" does not name. A row names the dependencies of today: each dependency on a crate of the workspace is in the row, and each crate of the row is a dependency.
- The crates of "Depends on" and "Tests also use" together have no cycle: the dependencies point in one direction (`north-star.md`, rule 3). The one exception is a crate of `TEST_SUPPORT` that names itself as a dev-dependency with the features `["test-support"]` only, for the tests in its `tests/` (`ryn-store`).
- Each row keeps the other rules of this document. `tools/repo-rules/tests/manifests.rs` also checks the crates that stay below the others and the crates that `ryn-ui` can depend on.

To add a crate, add its row. To add or remove a dependency on a crate of the workspace, change the row in the same commit.

| Crate | Job | Depends on | Tests also use |
|---|---|---|---|
| `app-store` | Calls the App Store Connect API with the team key of the owner (`src/main.rs`). | – | – |
| `espeak-build` | Builds espeak-ng and its data from the pinned source. | `ryn-hash` | – |
| `ort-build` | The build of ONNX Runtime with only the operators of the voices (`docs/build-and-test.md`, "ONNX Runtime"): the operators of the models, read from their protobuf, as the configuration of a reduced build. | `ryn-hash`, `ryn-tts` | – |
| `ryn-agent-guard` | The safety rules of an agent as a check of each tool call: a `PreToolUse` hook of Claude Code (`.claude/settings.json`) passes the call, and `verdict` gives the rule that it breaks. | – | – |
| `ryn-add` | "Add books": the add of book files to a library, with their conversion to EPUB 3, their progress, and the review of a file that matches a book; the word count of a book; and the import from calibre. | `ryn-api`, `ryn-convert`, `ryn-formats`, `ryn-host`, `ryn-importer`, `ryn-match`, `ryn-parse`, `ryn-store`, `ryn-text` | `ryn-fixtures`, `ryn-test-rules` |
| `ryn-api` | The public API of the business logic. | `ryn-math`, `ryn-parse`, `ryn-search`, `ryn-text` | – |
| `ryn-app` | The Readwyn app. | `ryn-api`, `ryn-cli`, `ryn-client`, `ryn-core`, `ryn-knobs`, `ryn-parse`, `ryn-server`, `ryn-store`, `ryn-text`, `ryn-ui` | `ryn-dict`, `ryn-fixtures`, `ryn-http`, `ryn-protocol`, `ryn-speech`, `ryn-test-rules`, `ryn-view` |
| `ryn-assets` | The downloads of the assets of the app: the fonts of the scripts, the fonts of the reader, the accent icons, and the materials of the 3D library. | `ryn-api`, `ryn-formats`, `ryn-hash`, `ryn-host`, `ryn-http`, `ryn-library3d`, `ryn-text` | `ryn-test-rules` |
| `ryn-ax-probe` | An accessibility client: it reads the tree of a running app as a screen reader reads it, presses its elements, and sends keys as a keyboard does. | – | – |
| `ryn-book-styles` | `book-styles`: a page of Readwyn and a page of the browser, side by side, for each chapter of the books of `corpus/book-styles.json` (`docs/reading/book-styles.md`). | `ryn-api`, `ryn-formats`, `ryn-hash`, `ryn-reader`, `ryn-test-rules`, `ryn-ui`, `ryn-view` | – |
| `ryn-capture-diff` | Compares the captures of the screens with the last approved captures (`docs/platforms/vm-linux.md`, "The comparison with the approved captures"). | – | – |
| `ryn-cli` | `readwyn-cli`: the command-line program of the Readwyn app (`docs/engine/cli.md`). | `ryn-api`, `ryn-client`, `ryn-core`, `ryn-knobs`, `ryn-server`, `ryn-store`, `ryn-text`, `ryn-view` | `ryn-dict`, `ryn-fixtures`, `ryn-http`, `ryn-speech`, `ryn-sync`, `ryn-test-rules` |
| `ryn-cli-launcher` | `readwyn-cli.exe`: runs `readwyn --cli ARGS` with the terminal of this program (`docs/engine/cli.md`, "The program"). | – | – |
| `ryn-client` | The app's side of Readwyn server. | `ryn-api`, `ryn-core`, `ryn-device`, `ryn-formats`, `ryn-hash`, `ryn-kindle`, `ryn-kobo`, `ryn-parse`, `ryn-protocol`, `ryn-reader`, `ryn-search`, `ryn-server`, `ryn-store`, `ryn-text` | `ryn-convert`, `ryn-dict`, `ryn-fixtures`, `ryn-http`, `ryn-speech`, `ryn-sync`, `ryn-test-rules` |
| `ryn-convert` | Converts books in older formats to EPUB 3: PalmDOC, MOBI 1 to 6, AZW3 (KF8), combo files, OEB 1.x packages, and EPUB 2. | `ryn-api`, `ryn-formats`, `ryn-parse`, `ryn-text` | `ryn-fixtures`, `ryn-hash`, `ryn-kobo`, `ryn-reader`, `ryn-test-rules` |
| `ryn-core` | The business logic. | `ryn-add`, `ryn-api`, `ryn-assets`, `ryn-covers`, `ryn-details`, `ryn-device`, `ryn-device-sync`, `ryn-dict`, `ryn-formats`, `ryn-hash`, `ryn-health`, `ryn-host`, `ryn-http`, `ryn-importer`, `ryn-library-list`, `ryn-library3d`, `ryn-listening`, `ryn-metadata`, `ryn-mtp`, `ryn-omnibus`, `ryn-parse`, `ryn-platform`, `ryn-reader`, `ryn-reading`, `ryn-secrets`, `ryn-speech`, `ryn-spines`, `ryn-stats`, `ryn-store`, `ryn-sync`, `ryn-sync-services`, `ryn-text`, `ryn-tts`, `ryn-words` | `ryn-convert`, `ryn-fixtures`, `ryn-kindle`, `ryn-kobo`, `ryn-search`, `ryn-test-rules`, `ryn-view` |
| `ryn-covers` | The cover thumbnails of the library (their files, their sizes, and their index), and the check of a cover image that the library keeps. | `ryn-api`, `ryn-formats`, `ryn-host`, `ryn-store`, `ryn-text` | `ryn-fixtures` |
| `ryn-details` | The details and the covers of a book that the user edits or that the metadata sources find: the edit of details, "Fetch details", "Find better covers", and "Fetch missing details". | `ryn-api`, `ryn-covers`, `ryn-formats`, `ryn-hash`, `ryn-host`, `ryn-http`, `ryn-metadata`, `ryn-parse`, `ryn-speech`, `ryn-store`, `ryn-text`, `ryn-tts` | – |
| `ryn-device` | What every e-reader shares. | `ryn-api`, `ryn-hash`, `ryn-parse` | `ryn-test-rules` |
| `ryn-device-sync` | The e-readers in the app (the detection, the send, the sync with a library, and the eject), above the files of each e-reader in `ryn-device`, and apart from the reading services of `ryn-sync-services`. | `ryn-api`, `ryn-convert`, `ryn-covers`, `ryn-device`, `ryn-formats`, `ryn-host`, `ryn-importer`, `ryn-kindle`, `ryn-kobo`, `ryn-mtp`, `ryn-parse`, `ryn-reader`, `ryn-store`, `ryn-text` | `ryn-fixtures` |
| `ryn-dict` | The dictionary lookup of the reader. | `ryn-api`, `ryn-http`, `ryn-parse`, `ryn-text` | `ryn-test-rules` |
| `ryn-fetch-linux-sysroot` | Fetches the system libraries that the Linux app links against, for x86_64 and arm64. | `ryn-hash`, `ryn-test-rules` | – |
| `ryn-fixtures` | Synthetic test fixtures. | `ryn-knobs`, `ryn-parse` | – |
| `ryn-formats` | Reads book files: format detection, embedded metadata, covers, text extraction, and word count. | `ryn-api`, `ryn-hash`, `ryn-parse`, `ryn-text` | `ryn-fixtures`, `ryn-test-rules` |
| `ryn-fuzz` | Builds and runs the fuzz targets of the parsers (`fuzz/<crate>/`), and minimizes their artifacts. | `ryn-test-rules` | – |
| `ryn-hash` | The hashes of bytes that Readwyn stores or sends: the SHA-256 in lowercase hexadecimal (`sha256_hex`, `sha256_hex_of`) and the FNV-1a hash of 64 and 32 bits (`Fnv1a64`, `Fnv1a32`). | – | – |
| `ryn-headless` | `ryn-server`: the headless Readwyn server, for a machine without a display, for example a Linux NAS or a home server. | `ryn-api`, `ryn-client`, `ryn-core`, `ryn-server`, `ryn-store`, `ryn-text` | – |
| `ryn-health` | Clean up and the review of "Add books" (`docs/library/health.md`); `ryn-match` finds the duplicates. | `ryn-api`, `ryn-covers`, `ryn-formats`, `ryn-host`, `ryn-importer`, `ryn-match`, `ryn-store`, `ryn-text` | – |
| `ryn-host` | The base that the area crates of `ryn-core` share: the folders and the settings of the app, the downloads of pinned files, the JSON files that keep the keys of a newer version, and `Host`, the handles that an area crate takes from the core. | `ryn-api`, `ryn-convert`, `ryn-device`, `ryn-formats`, `ryn-http`, `ryn-parse`, `ryn-speech`, `ryn-store`, `ryn-test-rules`, `ryn-text` | `ryn-hash` |
| `ryn-http` | A small HTTP interface. | `ryn-parse` | – |
| `ryn-importer` | The one-time calibre importer. | `ryn-api`, `ryn-device`, `ryn-formats`, `ryn-parse`, `ryn-store`, `ryn-text` | `ryn-fixtures`, `ryn-test-rules` |
| `ryn-incus` | The calls of the `incus` client that the drivers of the build server share: the Linux driver (`tools/linux-driver`) and the Windows driver (`tools/windows-driver`). | – | – |
| `ryn-journeys` | `ryn-journeys`: the journey tests of `docs/journeys.md`. | `ryn-api`, `ryn-ax-probe`, `ryn-device`, `ryn-fixtures`, `ryn-formats`, `ryn-incus`, `ryn-kindle`, `ryn-kobo`, `ryn-land`, `ryn-parse`, `ryn-store`, `ryn-test-rules`, `ryn-text`, `ryn-vnc` | `ryn-hash` |
| `ryn-kindle` | Kindle device support. | `ryn-api`, `ryn-convert`, `ryn-device`, `ryn-formats`, `ryn-parse`, `ryn-text` | `ryn-fixtures`, `ryn-test-rules` |
| `ryn-knobs` | The developer knobs: the environment variables that only a debug build or a check build reads, and the gate that keeps a shipping build from reading them (`docs/build-and-test.md`, "The developer knobs"). | – | – |
| `ryn-kobo` | Kobo device support. | `ryn-api`, `ryn-device`, `ryn-formats`, `ryn-parse`, `ryn-text` | `ryn-fixtures`, `ryn-test-rules` |
| `ryn-land` | `ryn-land`: the only way to `main` (`docs/process.md`, "Landing on main"). | `ryn-api`, `ryn-test-rules` | – |
| `ryn-language-declarations` | The declarations of the languages of the app to the systems. | `ryn-parse`, `ryn-text` | `ryn-test-rules` |
| `ryn-library-list` | The library list that the core keeps and pages: the scope of a book query, the rows of the last list, the counts of the filters, the smart shelves with their counts, and the pages of the OPDS catalogue. | `ryn-api`, `ryn-covers`, `ryn-host`, `ryn-store`, `ryn-text` | `ryn-test-rules` |
| `ryn-library3d` | The business logic of the 3D library (`docs/library/3d.md`). | `ryn-api`, `ryn-hash`, `ryn-search`, `ryn-text` | `ryn-test-rules` |
| `ryn-linux-box` | `ryn-linux-box`: the driver of the Linux desktop VM of the build server (docs/platforms/vm-linux.md, "The VM on the build server"). | `ryn-incus`, `ryn-knobs`, `ryn-land`, `ryn-test-rules` | – |
| `ryn-listening` | Listening on this computer: the voice packs, the reading aloud, the audiobooks, and the narrations of a book (`docs/reading/listening.md`). | `ryn-api`, `ryn-formats`, `ryn-host`, `ryn-http`, `ryn-parse`, `ryn-text`, `ryn-tts` | `ryn-fixtures`, `ryn-hash` |
| `ryn-make-brand` | Makes the Readwyn brand assets: the mark, the wordmark, the lockup, the app icon in each accent, and the web, Linux, and Windows icons. | `ryn-hash`, `ryn-test-rules` | – |
| `ryn-make-comics` | Makes the comic test corpus in `corpus/comics/` (`corpus/comics/README.md`). | `ryn-test-rules` | – |
| `ryn-make-fonts` | Makes the static fonts of the UI (`crates/ryn-ui/assets/fonts/`) from the variable fonts of Google Fonts, and the fonts of the scripts (`scripts`). | `ryn-hash`, `ryn-parse`, `ryn-test-rules`, `ryn-text` | – |
| `ryn-make-library` | Makes the test libraries of the performance measurements (`docs/engine/performance-targets.md`). | `ryn-api`, `ryn-core`, `ryn-dict`, `ryn-http`, `ryn-parse`, `ryn-speech`, `ryn-store` | `ryn-fixtures`, `ryn-test-rules` |
| `ryn-make-windows-packages` | Makes the MSIX package of Readwyn for Windows (docs/platforms/windows.md, "The package"). | `ryn-api`, `ryn-language-declarations`, `ryn-parse`, `ryn-text` | – |
| `ryn-match` | The keys of a book, the match of a book to the books of a library by the edition, the text, and the work (`docs/library/health.md`, "Duplicates"), and the facts that Library health reads from a book file: the text fingerprint, the checks of an EPUB, and the size of a cover. | `ryn-api`, `ryn-formats`, `ryn-hash`, `ryn-host`, `ryn-store`, `ryn-text` | – |
| `ryn-math` | Maths in a book: a MathML formula as a tree (`parse`), its words for speech (`Formula::words`), and its parts for navigation (`Formula::parts`). | `ryn-parse`, `ryn-text` | `ryn-test-rules` |
| `ryn-metadata` | Metadata sources: Open Library and Google Books. | `ryn-formats`, `ryn-http`, `ryn-library3d`, `ryn-parse` | `ryn-fixtures` |
| `ryn-mtp` | E-readers that connect over MTP (Media Transfer Protocol): the Kindles of 2024 and later and the Android Tolinos of line A4 (`docs/devices/kindle.md`, "Kindles that connect over MTP"; `docs/devices/kobo.md`, "The Android Tolinos"). | `ryn-api`, `ryn-device`, `ryn-formats`, `ryn-hash`, `ryn-kindle`, `ryn-text` | `ryn-fixtures` |
| `ryn-omnibus` | The merge and the split of EPUB books of a library: the new books, their records, and the removal of the source books. | `ryn-api`, `ryn-convert`, `ryn-formats`, `ryn-host`, `ryn-store`, `ryn-text` | – |
| `ryn-parse` | The helpers that the parsers and writers of Readwyn share. | – | – |
| `ryn-pdf-baseline` | Makes `corpus/pdf/baseline.json`: converts each corpus PDF with calibre and measures it. | `ryn-test-rules` | – |
| `ryn-pdf-eval` | Measures the conversion of a PDF to EPUB 3 against a reference edition of the same book, as section 5 of `docs/conversion/pdf.md` defines the measures. | `ryn-convert`, `ryn-formats`, `ryn-test-rules` | `ryn-api`, `ryn-hash`, `ryn-kobo`, `ryn-reader` |
| `ryn-perf-table` | Makes `docs/engine/performance.md` from the results of `tools/readwyn-vm perf`. | `ryn-test-rules` | – |
| `ryn-platform` | The ties of the app to the system: the crash reports, the check for updates, the language of the system, the folders of the App Sandbox, and the command line. | `ryn-api`, `ryn-host`, `ryn-http`, `ryn-knobs`, `ryn-text` | – |
| `ryn-protocol` | The protocol between the Readwyn apps and the Readwyn servers. | `ryn-api` | `ryn-test-rules` |
| `ryn-quicklook` | Reads what the Quick Look extension shows of a book file (`docs/reading/reader.md`, "Quick Look"): its details, its cover, and its first lines. | `ryn-api`, `ryn-formats`, `ryn-knobs`, `ryn-parse`, `ryn-text` | `ryn-test-rules` |
| `ryn-reader` | The business logic of the reader. | `ryn-api`, `ryn-formats`, `ryn-hash`, `ryn-parse`, `ryn-text` | `ryn-fixtures`, `ryn-test-rules` |
| `ryn-reading` | The books that the readers have open, kept by the core with their time read, where `ryn-reader` parses one book and `ryn-view` shows it. | `ryn-api`, `ryn-formats`, `ryn-host`, `ryn-parse`, `ryn-reader`, `ryn-search`, `ryn-store`, `ryn-text` | `ryn-fixtures`, `ryn-test-rules` |
| `ryn-realism` | Scores screenshots of the 3D library for realism with a vision model. | `ryn-parse`, `ryn-test-rules` | – |
| `ryn-render3d` | The renderer of the 3D library (docs/engine/render3d.md). | `ryn-parse`, `ryn-text` | `ryn-test-rules` |
| `ryn-render3d-demo` | A GPUI window that shows a small 3D room drawn by `ryn-render3d`, under a GPUI text label (docs/engine/render3d.md, "The GPUI frame hook"). | `ryn-render3d` | – |
| `ryn-repair` | `ryn-repair`: the detectors and the findings of the repair loop (`.claude/skills/repair/SKILL.md`). | `ryn-api`, `ryn-hash`, `ryn-land`, `ryn-test-rules` | – |
| `ryn-repo-rules` | The rules of the repository as tests (`tests/`). | `ryn-test-rules` | `ryn-knobs` |
| `ryn-scene3d` | The scene of the 3D library (`docs/library/3d.md`, "Scene assembly"). | `ryn-api`, `ryn-hash`, `ryn-knobs`, `ryn-library3d`, `ryn-parse`, `ryn-render3d` | `ryn-test-rules` |
| `ryn-search` | Find in the open book (`docs/reading/search.md`), and the loose fold of the searches of the library (`loose`). | `ryn-parse` | – |
| `ryn-secrets` | The secret store of the system: the macOS Keychain, the Secret Service of Linux, and DPAPI on Windows. | `ryn-api`, `ryn-host`, `ryn-text` | `ryn-test-rules` |
| `ryn-serve` | Serves files over HTTP on 127.0.0.1, without caching. | `ryn-parse`, `ryn-test-rules` | – |
| `ryn-server` | Readwyn server: the libraries of one Mac, for that Mac and the Macs that pair with it. | `ryn-api`, `ryn-core`, `ryn-device`, `ryn-formats`, `ryn-hash`, `ryn-parse`, `ryn-protocol`, `ryn-store`, `ryn-text` | `ryn-dict`, `ryn-fixtures`, `ryn-http`, `ryn-speech`, `ryn-sync`, `ryn-test-rules` |
| `ryn-site` | The tools of the website readwyn.com (`docs/website/site.md`). | `ryn-hash`, `ryn-test-rules` | – |
| `ryn-speech` | Speaks a looked-up term aloud: how it sounds. | `ryn-api` | – |
| `ryn-spines` | The books of the 3D library as a library keeps them: their list with the genre and the spine colour of each book, their spine images, and the cover of a book that the user takes out. | `ryn-api`, `ryn-covers`, `ryn-formats`, `ryn-hash`, `ryn-host`, `ryn-library3d`, `ryn-store`, `ryn-text` | – |
| `ryn-stats` | The reading stats and the year in review: the figures of a range and the cards of a year, counted from the sessions that `ryn-reading` records and `ryn-store` keeps. | `ryn-api`, `ryn-covers`, `ryn-host`, `ryn-library3d`, `ryn-store` | `ryn-test-rules` |
| `ryn-store` | Library storage. | `ryn-api`, `ryn-hash`, `ryn-parse`, `ryn-search` | `ryn-store`, `ryn-test-rules` |
| `ryn-sync` | Reading-service sync. | `ryn-api`, `ryn-http`, `ryn-parse` | `ryn-test-rules` |
| `ryn-sync-services` | The sync of the libraries with the reading services, and its state: the developer keys and the accounts in the secret store, the copies of the shelves, and the import of a Goodreads export (`ryn-sync` is the protocol of the services and stores nothing). | `ryn-api`, `ryn-host`, `ryn-http`, `ryn-match`, `ryn-secrets`, `ryn-store`, `ryn-sync`, `ryn-text` | – |
| `ryn-test-rules` | The rules of a test that the gate can trust: no check that ran nothing (`docs/build-and-test.md`, "Checks that ran nothing"), and a time budget that the load of the machine does not move ("Tests with a time budget"). | – | – |
| `ryn-text` | The text of the UI (`docs/ui/text.md`). | `ryn-knobs` | `ryn-test-rules` |
| `ryn-tts` | Reads a book aloud with a neural voice that runs on this computer, with no network. | `ryn-api`, `ryn-hash`, `ryn-knobs`, `ryn-text` | `ryn-test-rules` |
| `ryn-ui` | The GPUI user interface. | `ryn-api`, `ryn-knobs`, `ryn-library3d`, `ryn-render3d`, `ryn-scene3d`, `ryn-text`, `ryn-view` | `ryn-parse`, `ryn-test-rules` |
| `ryn-ui-layout` | Headless layout tests of the `ryn-ui` screens. | – | `ryn-api`, `ryn-fixtures`, `ryn-library3d`, `ryn-reader`, `ryn-text`, `ryn-ui`, `ryn-view` |
| `ryn-uinput-mouse` | A virtual relative mouse through uinput, for the checks of the mouse look in a Linux VM. | – | – |
| `ryn-view` | The view state, the reader layout that needs no window, and the actions of each feature. | `ryn-api`, `ryn-knobs`, `ryn-library3d`, `ryn-text` | `ryn-test-rules` |
| `ryn-vm-relay` | Forwards TCP from the host side of the tart network to a port of a VM. | `ryn-parse` | – |
| `ryn-vnc` | A VNC client (RFB 3.8, RFC 6143) for the tart VMs of Readwyn: screen captures, pointer and key events, one held connection, and the capture drivers of `tools/readwyn-vm` and `tools/readwyn-linux` (docs/platforms/vm-macos.md, "The VNC client"). | – | – |
| `ryn-win-session` | `ryn-win-session`: runs in the desktop session of a Windows VM (docs/platforms/vm-windows.md). | – | – |
| `ryn-windows` | `ryn-windows`: the driver of the Windows builds and the Windows VMs of the build server (docs/platforms/vm-windows.md). | `ryn-hash`, `ryn-incus`, `ryn-knobs`, `ryn-test-rules` | `ryn-land`, `ryn-repo-rules` |
| `ryn-words` | My Words, the order of the dictionaries, and their downloads; `ryn-dict` holds the dictionaries and the lookup. | `ryn-api`, `ryn-covers`, `ryn-dict`, `ryn-host`, `ryn-http`, `ryn-store`, `ryn-text` | – |
| `tts-check` | Checks the voices of `ryn-tts` (`docs/reading/listening-checks.md`). | `ryn-api`, `ryn-formats`, `ryn-hash`, `ryn-reader`, `ryn-test-rules`, `ryn-tts` | – |
