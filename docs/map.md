# The map of the code

This document names the job of each crate and the places of each feature in the layers of the app. A test of `tools/repo-rules` makes it from the tree and fails if the file differs. Do not edit it by hand: run `cargo run -p ryn-repo-rules --bin write-map`.

## The crates

The job of each crate of the workspace. `docs/information/architecture.md`, "The crates", gives the crates that it may depend on.

| Crate | Folder | Job |
|---|---|---|
| `ryn-add` | `crates/ryn-add` | "Add books": the add of book files to a library, with their conversion to EPUB 3, their progress, and the review of a file that matches a book; the word count of a book; and the import from calibre. |
| `ryn-api` | `crates/ryn-api` | The public API of the business logic. |
| `ryn-app` | `crates/ryn-app` | The Readwyn app. |
| `ryn-assets` | `crates/ryn-assets` | The downloads of the assets of the app: the fonts of the scripts, the fonts of the reader, the accent icons, and the materials of the 3D library. |
| `ryn-cli` | `crates/ryn-cli` | `readwyn-cli`: the command-line program of the Readwyn app (`docs/engine/cli.md`). |
| `ryn-cli-launcher` | `crates/ryn-cli-launcher` | `readwyn-cli.exe`: runs `readwyn --cli ARGS` with the terminal of this program (`docs/engine/cli.md`, "The program"). |
| `ryn-client` | `crates/ryn-client` | The app's side of Readwyn server. |
| `ryn-convert` | `crates/ryn-convert` | Converts books in older formats to EPUB 3: PalmDOC, MOBI 1 to 6, AZW3 (KF8), combo files, OEB 1.x packages, and EPUB 2. |
| `ryn-core` | `crates/ryn-core` | The business logic. |
| `ryn-covers` | `crates/ryn-covers` | The cover thumbnails of the library (their files, their sizes, and their index), and the check of a cover image that the library keeps. |
| `ryn-details` | `crates/ryn-details` | The details and the covers of a book that the user edits or that the metadata sources find: the edit of details, "Fetch details", "Find better covers", and "Fetch missing details". |
| `ryn-device` | `crates/ryn-device` | What every e-reader shares. |
| `ryn-device-sync` | `crates/ryn-device-sync` | The e-readers in the app (the detection, the send, the sync with a library, and the eject), above the files of each e-reader in `ryn-device`, and apart from the reading services of `ryn-sync-services`. |
| `ryn-dict` | `crates/ryn-dict` | The dictionary lookup of the reader. |
| `ryn-fixtures` | `crates/ryn-fixtures` | Synthetic test fixtures. |
| `ryn-formats` | `crates/ryn-formats` | Reads book files: format detection, embedded metadata, covers, text extraction, and word count. |
| `ryn-hash` | `crates/ryn-hash` | The hashes of bytes that Readwyn stores or sends: the SHA-256 in lowercase hexadecimal (`sha256_hex`, `sha256_hex_of`) and the FNV-1a hash of 64 and 32 bits (`Fnv1a64`, `Fnv1a32`). |
| `ryn-headless` | `crates/ryn-headless` | `ryn-server`: the headless Readwyn server, for a machine without a display, for example a Linux NAS or a home server. |
| `ryn-health` | `crates/ryn-health` | Clean up and the review of "Add books" (`docs/library/health.md`); `ryn-match` finds the duplicates. |
| `ryn-host` | `crates/ryn-host` | The base that the area crates of `ryn-core` share: the folders and the settings of the app, the downloads of pinned files, the JSON files that keep the keys of a newer version, and `Host`, the handles that an area crate takes from the core. |
| `ryn-http` | `crates/ryn-http` | A small HTTP interface. |
| `ryn-importer` | `crates/ryn-importer` | The one-time calibre importer. |
| `ryn-kindle` | `crates/ryn-kindle` | Kindle device support. |
| `ryn-knobs` | `crates/ryn-knobs` | The developer knobs: the environment variables that only a debug build or a check build reads, and the gate that keeps a shipping build from reading them (`docs/build-and-test.md`, "The developer knobs"). |
| `ryn-kobo` | `crates/ryn-kobo` | Kobo device support. |
| `ryn-library-list` | `crates/ryn-library-list` | The library list that the core keeps and pages: the scope of a book query, the rows of the last list, the counts of the filters, the smart shelves with their counts, and the pages of the OPDS catalogue. |
| `ryn-library3d` | `crates/ryn-library3d` | The business logic of the 3D library (`docs/library/3d.md`). |
| `ryn-listening` | `crates/ryn-listening` | Listening on this computer: the voice packs, the reading aloud, the audiobooks, and the narrations of a book (`docs/reading/listening.md`). |
| `ryn-match` | `crates/ryn-match` | The keys of a book, the match of a book to the books of a library by the edition, the text, and the work (`docs/library/health.md`, "Duplicates"), and the facts that Library health reads from a book file: the text fingerprint, the checks of an EPUB, and the size of a cover. |
| `ryn-math` | `crates/ryn-math` | Maths in a book: a MathML formula as a tree (`parse`), its words for speech (`Formula::words`), and its parts for navigation (`Formula::parts`). |
| `ryn-metadata` | `crates/ryn-metadata` | Metadata sources: Open Library and Google Books. |
| `ryn-mtp` | `crates/ryn-mtp` | E-readers that connect over MTP (Media Transfer Protocol): the Kindles of 2024 and later and the Android Tolinos of line A4 (`docs/devices/kindle.md`, "Kindles that connect over MTP"; `docs/devices/kobo.md`, "The Android Tolinos"). |
| `ryn-omnibus` | `crates/ryn-omnibus` | The merge and the split of EPUB books of a library: the new books, their records, and the removal of the source books. |
| `ryn-parse` | `crates/ryn-parse` | The helpers that the parsers and writers of Readwyn share. |
| `ryn-pdf-eval` | `crates/ryn-pdf-eval` | Measures the conversion of a PDF to EPUB 3 against a reference edition of the same book, as section 5 of `docs/conversion/pdf.md` defines the measures. |
| `ryn-platform` | `crates/ryn-platform` | The ties of the app to the system: the crash reports, the check for updates, the language of the system, the folders of the App Sandbox, and the command line. |
| `ryn-protocol` | `crates/ryn-protocol` | The protocol between the Readwyn apps and the Readwyn servers. |
| `ryn-quicklook` | `crates/ryn-quicklook` | Reads what the Quick Look extension shows of a book file (`docs/reading/reader.md`, "Quick Look"): its details, its cover, and its first lines. |
| `ryn-reader` | `crates/ryn-reader` | The business logic of the reader. |
| `ryn-reading` | `crates/ryn-reading` | The books that the readers have open, kept by the core with their time read, where `ryn-reader` parses one book and `ryn-view` shows it. |
| `ryn-render3d` | `crates/ryn-render3d` | The renderer of the 3D library (docs/engine/render3d.md). |
| `ryn-render3d-demo` | `crates/ryn-render3d-demo` | A GPUI window that shows a small 3D room drawn by `ryn-render3d`, under a GPUI text label (docs/engine/render3d.md, "The GPUI frame hook"). |
| `ryn-scene3d` | `crates/ryn-scene3d` | The scene of the 3D library (`docs/library/3d.md`, "Scene assembly"). |
| `ryn-search` | `crates/ryn-search` | Find in the open book (`docs/reading/search.md`), and the loose fold of the searches of the library (`loose`). |
| `ryn-secrets` | `crates/ryn-secrets` | The secret store of the system: the macOS Keychain, the Secret Service of Linux, and DPAPI on Windows. |
| `ryn-server` | `crates/ryn-server` | Readwyn server: the libraries of one Mac, for that Mac and the Macs that pair with it. |
| `ryn-speech` | `crates/ryn-speech` | Speaks a looked-up term aloud: how it sounds. |
| `ryn-spines` | `crates/ryn-spines` | The books of the 3D library as a library keeps them: their list with the genre and the spine colour of each book, their spine images, and the cover of a book that the user takes out. |
| `ryn-stats` | `crates/ryn-stats` | The reading stats and the year in review: the figures of a range and the cards of a year, counted from the sessions that `ryn-reading` records and `ryn-store` keeps. |
| `ryn-store` | `crates/ryn-store` | Library storage. |
| `ryn-sync` | `crates/ryn-sync` | Reading-service sync. |
| `ryn-sync-services` | `crates/ryn-sync-services` | The sync of the libraries with the reading services, and its state: the developer keys and the accounts in the secret store, the copies of the shelves, and the import of a Goodreads export (`ryn-sync` is the protocol of the services and stores nothing). |
| `ryn-text` | `crates/ryn-text` | The text of the UI (`docs/ui/text.md`). |
| `ryn-tts` | `crates/ryn-tts` | Reads a book aloud with a neural voice that runs on this computer, with no network. |
| `ryn-ui` | `crates/ryn-ui` | The GPUI user interface. |
| `ryn-ui-layout` | `crates/ryn-ui-layout` | Headless layout tests of the `ryn-ui` screens. |
| `ryn-view` | `crates/ryn-view` | The view state, the reader layout that needs no window, and the actions of each feature. |
| `ryn-words` | `crates/ryn-words` | My Words, the order of the dictionaries, and their downloads; `ryn-dict` holds the dictionaries and the lookup. |
| `ryn-make-library` | `tools/make-library` | Makes the test libraries of the performance measurements (`docs/engine/performance-targets.md`). |
| `ryn-serve` | `tools/serve` | Serves files over HTTP on 127.0.0.1, without caching. |
| `ryn-vm-relay` | `tools/vm-relay` | Forwards TCP from the host side of the tart network to a port of a VM. |
| `ryn-vnc` | `tools/vnc` | A VNC client (RFB 3.8, RFC 6143) for the tart VMs of Readwyn: screen captures, pointer and key events, one held connection, and the capture drivers of `tools/readwyn-vm` and `tools/readwyn-linux` (docs/platforms/vm-macos.md, "The VNC client"). |
| `ryn-perf-table` | `tools/perf-table` | Makes `docs/engine/performance.md` from the results of `tools/readwyn-vm perf`. |
| `ryn-site` | `tools/site-tools` | The tools of the website readwyn.com (`docs/website/site.md`). |
| `ryn-fuzz` | `tools/fuzz-tool` | Builds and runs the fuzz targets of the parsers (`fuzz/<crate>/`), and minimizes their artifacts. |
| `ryn-realism` | `tools/realism` | Scores screenshots of the 3D library for realism with a vision model. |
| `ryn-uinput-mouse` | `tools/uinput-mouse` | A virtual relative mouse through uinput, for the checks of the mouse look in a Linux VM. |
| `ryn-make-fonts` | `tools/make-fonts` | Makes the static fonts of the UI (`crates/ryn-ui/assets/fonts/`) from the variable fonts of Google Fonts, and the fonts of the scripts (`scripts`). |
| `ryn-make-brand` | `tools/make-brand` | Makes the Readwyn brand assets: the mark, the wordmark, the lockup, the app icon in each accent, and the web, Linux, and Windows icons. |
| `ryn-fetch-linux-sysroot` | `tools/linux-sysroot` | Fetches the system libraries that the Linux app links against, for x86_64 and arm64. |
| `ryn-make-comics` | `tools/comic-corpus` | Makes the comic test corpus in `corpus/comics/` (`corpus/comics/README.md`). |
| `ryn-pdf-baseline` | `tools/calibre-baseline` | Makes `corpus/pdf/baseline.json`: converts each corpus PDF with calibre and measures it. |
| `tts-check` | `tools/tts-check` | Checks the voices of `ryn-tts` (`docs/reading/listening-checks.md`). |
| `espeak-build` | `tools/espeak-build` | Builds espeak-ng and its data from the pinned source. |
| `app-store` | `tools/app-store` | Calls the App Store Connect API with the team key of the owner (`src/main.rs`). |
| `ort-build` | `tools/ort-build` | The build of ONNX Runtime with only the operators of the voices (`docs/build-and-test.md`, "ONNX Runtime"): the operators of the models, read from their protobuf, as the configuration of a reduced build. |
| `ryn-ax-probe` | `tools/ax-probe` | An accessibility client: it reads the tree of a running app as a screen reader reads it, presses its elements, and sends keys as a keyboard does. |
| `ryn-incus` | `tools/incus` | The calls of the `incus` client that the drivers of the build server share: the Linux driver (`tools/linux-driver`) and the Windows driver (`tools/windows-driver`). |
| `ryn-journeys` | `tools/journeys` | `ryn-journeys`: the journey tests of `docs/journeys.md`. |
| `ryn-windows` | `tools/windows-driver` | `ryn-windows`: the driver of the Windows builds and the Windows VMs of the build server (docs/platforms/vm-windows.md). |
| `ryn-linux-box` | `tools/linux-driver` | `ryn-linux-box`: the driver of the Linux desktop VM of the build server (docs/platforms/vm-linux.md, "The VM on the build server"). |
| `ryn-win-session` | `tools/win-session` | `ryn-win-session`: runs in the desktop session of a Windows VM (docs/platforms/vm-windows.md). |
| `ryn-make-windows-packages` | `tools/make-windows-packages` | Makes the MSIX package of Readwyn for Windows (docs/platforms/windows.md, "The package"). |
| `ryn-language-declarations` | `tools/language-declarations` | The declarations of the languages of the app to the systems. |
| `ryn-capture-diff` | `tools/capture-diff-tool` | Compares the captures of the screens with the last approved captures (`docs/platforms/vm-linux.md`, "The comparison with the approved captures"). |
| `ryn-test-rules` | `tools/test-rules` | The rules of a test that the gate can trust: no check that ran nothing (`docs/build-and-test.md`, "Checks that ran nothing"), and a time budget that the load of the machine does not move ("Tests with a time budget"). |
| `ryn-repo-rules` | `tools/repo-rules` | The rules of the repository as tests (`tests/`). |
| `ryn-agent-guard` | `tools/agent-guard` | The safety rules of an agent as a check of each tool call: a `PreToolUse` hook of Claude Code (`.claude/settings.json`) passes the call, and `verdict` gives the rule that it breaks. |
| `ryn-land` | `tools/land-tool` | `ryn-land`: the only way to `main` (`docs/process.md`, "Landing on main"). |
| `ryn-repair` | `tools/repair-tool` | `ryn-repair`: the detectors and the findings of the repair loop (`.claude/skills/repair/SKILL.md`). |
| `ryn-book-styles` | `tools/book-styles` | `book-styles`: a page of Readwyn and a page of the browser, side by side, for each chapter of the books of `corpus/book-styles.json` (`docs/reading/book-styles.md`). |

## The features

Each row gives a name of a top-level module that two or more of `ryn-api` (the types), `ryn-core` (the logic), `ryn-view` (the state and the actions), and `ryn-ui` (the screens) have, the module in each of these crates, the text of the UI in `locales/en/`, and the documents of `docs/` whose file name is the name of the module. The documentation of `crates/ryn-api/src/calls.rs` tells how to add a call of `Backend`.

| Feature | `ryn-api` | `ryn-core` | `ryn-view` | `ryn-ui` | Text | Documents |
|---|---|---|---|---|---|---|
| book | `crates/ryn-api/src/book.rs` | | `crates/ryn-view/src/book/` | `crates/ryn-ui/src/book/` | `locales/en/book.ftl` | |
| calls | `crates/ryn-api/src/calls.rs` | `crates/ryn-core/src/calls/` | | | | |
| comic | `crates/ryn-api/src/comic.rs` | | `crates/ryn-view/src/comic/` | `crates/ryn-ui/src/comic/` | `locales/en/comic.ftl` | |
| command_line | `crates/ryn-api/src/command_line.rs` | `crates/ryn-platform/src/command_line.rs` | | | | |
| conversion | `crates/ryn-api/src/conversion.rs` | `crates/ryn-add/src/conversion.rs` | | | `locales/en/conversion.ftl` | `docs/information/conversion.md` |
| covers | `crates/ryn-api/src/covers.rs` | `crates/ryn-covers/src/` | `crates/ryn-view/src/covers/` | `crates/ryn-ui/src/covers/` | `locales/en/covers.ftl` | |
| crash | `crates/ryn-api/src/crash.rs` | `crates/ryn-platform/src/crash.rs` | `crates/ryn-view/src/crash/` | `crates/ryn-ui/src/crash/` | `locales/en/crash.ftl` | |
| details | `crates/ryn-api/src/details.rs` | `crates/ryn-details/src/details.rs` | | | `locales/en/details.ftl` | |
| device_import | `crates/ryn-api/src/device_import.rs` | `crates/ryn-device-sync/src/device_import.rs` | | | | |
| device_sync | `crates/ryn-api/src/device_sync.rs` | `crates/ryn-device-sync/src/device_sync.rs` | | | | |
| devices | `crates/ryn-api/src/devices.rs` | `crates/ryn-device-sync/src/devices.rs` | | | | |
| edit | | | `crates/ryn-view/src/edit/` | `crates/ryn-ui/src/edit/` | `locales/en/edit.ftl` | |
| health | `crates/ryn-api/src/health.rs` | `crates/ryn-health/src/` | `crates/ryn-view/src/health/` | `crates/ryn-ui/src/health/` | `locales/en/health.ftl` | |
| import | | `crates/ryn-add/src/import.rs` | `crates/ryn-view/src/import/` | `crates/ryn-ui/src/import/` | `locales/en/import.ftl` | |
| intro | | | `crates/ryn-view/src/intro/` | `crates/ryn-ui/src/intro/` | `locales/en/intro.ftl` | |
| jobs | `crates/ryn-api/src/jobs.rs` | `crates/ryn-core/src/jobs.rs` | | | | |
| languages | `crates/ryn-api/src/languages.rs` | `crates/ryn-platform/src/languages.rs` | `crates/ryn-view/src/languages/` | `crates/ryn-ui/src/languages/` | `locales/en/languages.ftl` | |
| library | `crates/ryn-api/src/library.rs` | | `crates/ryn-view/src/library/` | `crates/ryn-ui/src/library/` | `locales/en/library.ftl` | |
| library3d | `crates/ryn-api/src/library3d.rs` | `crates/ryn-spines/src/library3d.rs` | `crates/ryn-view/src/library3d/` | `crates/ryn-ui/src/library3d/` | `locales/en/library3d.ftl` | |
| listen | `crates/ryn-api/src/listen.rs` | | `crates/ryn-view/src/listen/` | `crates/ryn-ui/src/listen/` | `locales/en/listen.ftl` | |
| many | `crates/ryn-api/src/many.rs` | `crates/ryn-core/src/many.rs` | `crates/ryn-view/src/many/` | `crates/ryn-ui/src/many/` | `locales/en/many.ftl` | |
| notebook | `crates/ryn-api/src/notebook.rs` | `crates/ryn-reading/src/notebook.rs` | `crates/ryn-view/src/notebook/` | `crates/ryn-ui/src/notebook/` | `locales/en/notebook.ftl` | |
| omnibus | `crates/ryn-api/src/omnibus.rs` | `crates/ryn-omnibus/src/omnibus.rs` | `crates/ryn-view/src/omnibus/` | `crates/ryn-ui/src/omnibus/` | `locales/en/omnibus.ftl` | |
| opened | | | `crates/ryn-view/src/opened/` | `crates/ryn-ui/src/opened/` | `locales/en/opened.ftl` | |
| reader | `crates/ryn-api/src/reader.rs` | `crates/ryn-reading/src/reader.rs` | `crates/ryn-view/src/reader/` | `crates/ryn-ui/src/reader/` | `locales/en/reader.ftl` | `docs/information/reader.md` |
| reading_time | `crates/ryn-api/src/reading_time.rs` | `crates/ryn-reading/src/reading_time.rs` | | | | |
| series | `crates/ryn-api/src/series.rs` | `crates/ryn-api/src/series.rs` | `crates/ryn-view/src/series/` | `crates/ryn-ui/src/series/` | `locales/en/series.ftl` | |
| server | `crates/ryn-api/src/server.rs` | | `crates/ryn-view/src/server/` | `crates/ryn-ui/src/server/` | `locales/en/server.ftl` | `docs/information/server.md` |
| services | `crates/ryn-api/src/services.rs` | `crates/ryn-sync-services/src/services.rs` | | | | |
| settings | | | `crates/ryn-view/src/settings/` | `crates/ryn-ui/src/settings/` | `locales/en/settings.ftl` | |
| smart | `crates/ryn-api/src/smart.rs` | `crates/ryn-library-list/src/smart.rs` | `crates/ryn-view/src/smart/` | `crates/ryn-ui/src/smart/` | `locales/en/smart.ftl` | |
| stats | `crates/ryn-api/src/stats.rs` | `crates/ryn-stats/src/` | `crates/ryn-view/src/stats/` | `crates/ryn-ui/src/stats/` | `locales/en/stats.ftl` | |
| sync | | `crates/ryn-sync-services/src/calls.rs` | `crates/ryn-view/src/sync/` | `crates/ryn-ui/src/sync/` | `locales/en/sync.ftl` | |
| update | `crates/ryn-api/src/update.rs` | | `crates/ryn-view/src/update/` | `crates/ryn-ui/src/update/` | `locales/en/update.ftl` | |
| words | `crates/ryn-api/src/words.rs` | `crates/ryn-words/src/words.rs` | | | | |

## The search

- The production code only: `rg PATTERN -g '!*_tests.rs' -g '!**/tests/**'`. A unit test of a module is in a file `<stem>_tests.rs` or `<stem>_<what_it_checks>_tests.rs` beside it, and an integration test is in the folder `tests/` of its crate.
- The file `.ignore` of the root names the folders that search skips: the data, the copies, the translations, and the fixtures. To search a skipped folder, run `rg --no-ignore-dot PATTERN <folder>`.
