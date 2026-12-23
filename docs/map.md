# The map of the code

This document names the places of each feature in the layers of the app. A test of `tools/repo-rules` makes it from the tree and fails if the file differs. Do not edit it by hand: run `cargo run -p ryn-repo-rules --bin write-map`.

## The crates

`docs/architecture.md`, "The crates", gives the job of each crate of the workspace and the crates of the workspace that it depends on.

## The features

Each row gives a name of a top-level module that two or more of `ryn-api` (the types), `ryn-core` (the logic), `ryn-view` (the state and the actions), and `ryn-ui` (the screens) have, the module in each of these crates, the text of the UI in `locales/en/`, and the documents of `docs/` whose file name is the name of the module. The protocol, the server, and the client of a call of `Backend` are in `docs/engine/backend-calls.md`.

| Feature | `ryn-api` | `ryn-core` | `ryn-view` | `ryn-ui` | Text | Documents |
|---|---|---|---|---|---|---|
| book | `crates/ryn-api/src/book.rs` | | `crates/ryn-view/src/book/` | `crates/ryn-ui/src/book/` | `locales/en/book.ftl` | |
| calls | `crates/ryn-api/src/calls.rs` | `crates/ryn-core/src/calls/` | | | | |
| comic | `crates/ryn-api/src/comic.rs` | | `crates/ryn-view/src/comic/` | `crates/ryn-ui/src/comic/` | `locales/en/comic.ftl` | |
| command_line | `crates/ryn-api/src/command_line.rs` | `crates/ryn-platform/src/command_line.rs` | | | | |
| conversion | `crates/ryn-api/src/conversion.rs` | `crates/ryn-add/src/conversion.rs` | | | `locales/en/conversion.ftl` | |
| covers | `crates/ryn-api/src/covers.rs` | `crates/ryn-covers/src/` | `crates/ryn-view/src/covers/` | `crates/ryn-ui/src/covers/` | `locales/en/covers.ftl` | |
| crash | `crates/ryn-api/src/crash.rs` | `crates/ryn-platform/src/crash.rs` | `crates/ryn-view/src/crash/` | `crates/ryn-ui/src/crash/` | `locales/en/crash.ftl` | |
| details | `crates/ryn-api/src/details.rs` | `crates/ryn-details/src/details.rs` | | | `locales/en/details.ftl` | |
| device_import | `crates/ryn-api/src/device_import.rs` | `crates/ryn-device-sync/src/device_import.rs` | | | | |
| device_sync | `crates/ryn-api/src/device_sync.rs` | `crates/ryn-device-sync/src/device_sync.rs` | | | | |
| devices | `crates/ryn-api/src/devices.rs` | `crates/ryn-device-sync/src/devices.rs` | | | | |
| edit | | | `crates/ryn-view/src/edit/` | `crates/ryn-ui/src/edit/` | `locales/en/edit.ftl` | |
| health | `crates/ryn-api/src/health.rs` | `crates/ryn-health/src/` | `crates/ryn-view/src/health/` | `crates/ryn-ui/src/health/` | `locales/en/health.ftl` | `docs/library/health.md` |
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
| reader | `crates/ryn-api/src/reader.rs` | `crates/ryn-reading/src/reader.rs` | `crates/ryn-view/src/reader/` | `crates/ryn-ui/src/reader/` | `locales/en/reader.ftl` | `docs/reading/reader.md` |
| reading_time | `crates/ryn-api/src/reading_time.rs` | `crates/ryn-reading/src/reading_time.rs` | | | | |
| series | `crates/ryn-api/src/series.rs` | `crates/ryn-api/src/series.rs` | `crates/ryn-view/src/series/` | `crates/ryn-ui/src/series/` | `locales/en/series.ftl` | |
| server | `crates/ryn-api/src/server.rs` | | `crates/ryn-view/src/server/` | `crates/ryn-ui/src/server/` | `locales/en/server.ftl` | `docs/engine/server.md` |
| services | `crates/ryn-api/src/services.rs` | `crates/ryn-sync-services/src/services.rs` | | | | |
| settings | | | `crates/ryn-view/src/settings/` | `crates/ryn-ui/src/settings/` | `locales/en/settings.ftl` | |
| smart | `crates/ryn-api/src/smart.rs` | `crates/ryn-library-list/src/smart.rs` | `crates/ryn-view/src/smart/` | `crates/ryn-ui/src/smart/` | `locales/en/smart.ftl` | |
| stats | `crates/ryn-api/src/stats.rs` | `crates/ryn-stats/src/` | `crates/ryn-view/src/stats/` | `crates/ryn-ui/src/stats/` | `locales/en/stats.ftl` | `docs/reading/stats.md` |
| sync | | `crates/ryn-sync-services/src/calls.rs` | `crates/ryn-view/src/sync/` | `crates/ryn-ui/src/sync/` | `locales/en/sync.ftl` | |
| update | `crates/ryn-api/src/update.rs` | | `crates/ryn-view/src/update/` | `crates/ryn-ui/src/update/` | `locales/en/update.ftl` | |
| words | `crates/ryn-api/src/words.rs` | `crates/ryn-words/src/words.rs` | | | | |

## The search

- The production code only: `rg PATTERN -g '!*_tests.rs' -g '!**/tests/**'`. A unit test of a module is in a file `<stem>_tests.rs` or `<stem>_<what_it_checks>_tests.rs` beside it, and an integration test is in the folder `tests/` of its crate.
- The file `.ignore` of the root names the folders that search skips: the data, the copies, the translations, and the fixtures. To search a skipped folder, run `rg --no-ignore-dot PATTERN <folder>`.
