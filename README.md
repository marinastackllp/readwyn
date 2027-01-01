# Readwyn

A personal ebook management suite in Rust.

`docs/map.md` names the job of each crate and the places of each feature in the code. `docs/README.md` is the index of the other documents. They hold what the code does not give: decisions, rules, reasons, and facts about other systems. For example, `docs/information/architecture.md` gives the rules of the crates, `docs/information/storage.md` the rules for the data of a user, and `docs/information/process.md` the development process.

## Who is "the owner"?

The documents, the commits, and the issues keep talking about "the owner". That is just the person who runs this project. One of the AI agents that scaffolded Readwyn decided to use the word, every agent after it copied it, and it stuck. Nobody here asked to be called that, so please don't cringe. :)

## Licence

Copyright (C) 2026 Marina Stack LLP

Readwyn is free software under the GNU General Public License, version 3 only (GPL-3.0-only). `LICENSE` holds the text of the licence.

The licence covers the code and the documents of Readwyn: the files of this repository that were written for Readwyn. These parts come from other projects or have their own terms:

| Part | Where a reader finds its licence |
|---|---|
| The fonts: `crates/ryn-ui/assets/fonts/` and `site/static/fonts/` | The SIL Open Font License 1.1: the files `OFL-*.txt` of each folder. |
| The pronunciation data: `vendor/misaki-rs/data/` and `site/static/voices/pronunciation/` | `vendor/misaki-rs/data/NOTICE.md`, and the files `NOTICE.md` and `LICENSE-*` beside the data on the site. |
| The data of espeak-ng: `site/static/voices/espeak-ng/` | GPL-3.0, the licence of espeak-ng: the files `COPYING` and `SOURCE.txt` of `espeak-ng-data/`. |
| The sample clips of the voices: `crates/ryn-tts/samples/` | `crates/ryn-tts/samples/NOTICE.md`: the voice, the model, and the licence of each clip. The app downloads the voices themselves from their sources (`crates/ryn-tts/src/catalog.rs`). |
| The music: `crates/ryn-ui/assets/music/` | CC0 1.0: `crates/ryn-ui/assets/music/README.md`. |
| `vendor/`: crates of other projects, with the patches of Readwyn | The licence of each crate, also for its patch: the licence files and the `Cargo.toml` of each folder. `READWYN.md` of each folder gives the patch. |
| The files of other projects in test folders | The licence file or the `README.md` beside the files, for example `crates/ryn-kindle/tests/real/README.md`. |
| The name "Readwyn" and the logo: `design/brand/`, and each copy of the mark and of the icons | The licence does not include the name and the logo. If you share your own version of Readwyn, please give it its own name and logo. `design/brand/README.md` tells how to use the logo. |

https://readwyn.com/acknowledgements/ lists the crates, the fonts, the voices, and the data that the app uses, with their licences.

## Feedback and ideas

Thank you for your interest in Readwyn. If you find a fault, or if you have an idea for a feature, please open an issue. Each report helps to make Readwyn better.

The project does not take pull requests at this time. If you have a fix in mind, please describe it in an issue. You are welcome to fork Readwyn, to change it, and to share your version under the terms of the licence.

## Crates

| Crate | Purpose |
|---|---|
| `crates/ryn-api` | The public API of the business logic: domain types, view state, and the `Backend` trait. |
| `crates/ryn-core` | The business logic. It implements `Backend`. |
| `crates/ryn-store` | The append-only log, the content-addressed blobs, and the SQLite cache. |
| `crates/ryn-importer` | The one-time calibre importer. |
| `crates/ryn-formats` | EPUB, MOBI, and PDF metadata and the local word count. |
| `crates/ryn-metadata` | The Open Library and Google Books metadata sources. |
| `crates/ryn-sync` | The sync-service trait and the Goodreads implementation. |
| `crates/ryn-parse` | The helpers of the parsers: byte readers, percent-encoding, character references, and XML escapes. |
| `crates/ryn-device` | What every e-reader shares: the device files, the identity, the marks of writes, the plan of a sync, and calibre's files. |
| `crates/ryn-kobo` | Kobo detection, EPUB copy, and the device database. |
| `crates/ryn-quicklook` | What the Quick Look extension (`macos/preview/`) shows of a book file. |
| `crates/ryn-kindle` | Kindle detection, the book files, and the annotation files of the device. |
| `crates/ryn-reader` | The business logic of the book reader: render trees, the table of contents, footnotes, and highlight placement. |
| `crates/ryn-http` | The HTTP client interface and the fake client for tests. |
| `crates/ryn-ui` | The GPUI user interface. It reaches the business logic only through `ryn-api`. |
| `crates/ryn-app` | The `readwyn` binary. It connects `ryn-ui` to `ryn-core`. |
| `crates/ryn-fixtures` | Synthetic test fixtures. |
| `tools/make-library` | `ryn-make-library`: makes the test libraries of the performance goal through the `Backend` API. |

## Build and test

- Build the app: `cargo build -p ryn-app`. The binary is `target/debug/readwyn`.
- Make the app bundle: `tools/make-app` (release) or `tools/make-app --debug`. It writes `target/<profile>/Readwyn.app` with the bundle icon, the Dock tile plug-in, and the Quick Look extension (`macos/`). It needs Xcode: `clang`, and `actool` for the `.icon` bundle icon.
- Run the host tests: `cargo test`.
- Run the window-opening tests in the VM: `tools/readwyn-vm setup` once, then `tools/readwyn-vm test`.
- Measure the app with large libraries in the VM: `tools/readwyn-vm perf-libraries` once, then `tools/readwyn-vm perf OUT` and `cargo run --release -p ryn-perf-table -- OUT`. `docs/engine/performance.md` holds the latest results.
- `docs/information/build-and-test.md`, "Build and test a change", gives the test runs of a change and their conditions.

## Design

- The design system is the claude.ai artifact "Readwyn": https://claude.ai/artifact/SUsFT9BFwJufKNZF1884i4. It holds the five themes, the tokens, the components, and the screens.
- `design/brand/` holds the logo: the mark, the wordmark, the lockups, the app icon of each theme, and the web icons. `design/brand/README.md` gives the rules of the logo and of the icons.
- `tools/make-brand` makes the files in `design/brand/` and `crates/ryn-ui/assets/icons/mark.svg` (`cargo run --release -p ryn-make-brand`). Do not edit these files by hand.

## Local configuration

The app reads `~/Library/Application Support/readwyn/config.json`:

```json
{ "goodreads_key": "…", "goodreads_secret": "…", "google_books_api_key": "…" }
```

All fields are optional. If the Goodreads key is missing, Goodreads sync uses a placeholder and reports that it is not configured. Do not commit this file. Goodreads user tokens go to the macOS Keychain, never to a library data folder.
