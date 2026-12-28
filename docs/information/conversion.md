# Conversion, the library, and reading services

Read this file if you change the conversion, merge, or split of books, the library view, book details, covers, the download of books from Readwyn Classics, or the sync with Goodreads.

Readwyn converts PalmDOC, MOBI, AZW3, combo files, OEB 1.x, EPUB 2, and PDF to EPUB 3. The original file stays as it is.

- `crates/ryn-convert/src/lib.rs` is the start of the converter. `mobi6.rs`, `kf8.rs`, and `opf.rs` read the older formats, `epub_out.rs` writes the EPUB 3, and `mobi_out.rs` writes MOBI 6 for a Kindle.
- `crates/ryn-formats/src/pdf/` reads a PDF. `crates/ryn-convert/src/pdf/` makes the EPUB 3 from it. `crates/ryn-pdf-eval/` measures the result.
- `crates/ryn-host/src/convert.rs` converts one file without the store. `crates/ryn-add/src/conversion.rs` stores the converted file. `crates/ryn-api/src/conversion.rs` has the codes of a failure.
- `crates/ryn-convert/src/omnibus/` merges and splits EPUB books. `crates/ryn-omnibus/src/omnibus.rs` does this for the books of a library.
- `crates/ryn-kobo/src/kepubify.rs` makes a KEPUB from an EPUB. `kepub.rs` in the same folder carries a highlight position back to the EPUB.

A converter reads hostile files: read also `docs/information/security.md`, "A parser: limits, memory, and time".

## Change the output of the converter

- The owner decided: a book that has a converted EPUB 3 from an older converter does not convert again, even if that output has a known fault. Example: before version 4 of `ryn_convert::CONVERTER_VERSION`, a converted EPUB 2 lost the attribute `hidden`, so the reader shows its hidden text. Do not add a reconversion to repair such books.

## Change the PDF converter

- Do not give the PDF converter (`crates/ryn-convert/src/pdf/`, `crates/ryn-formats/src/pdf/`) a dependency under a GPL, LGPL, or AGPL licence, although Readwyn itself is GPL-3.0-only. No check of the repository catches such a dependency.
- To draw a page of a PDF as an image is out of scope. Do not add page images as a fallback, for example for a scan without a text layer.
- Readwyn must convert each PDF of `corpus/pdf/` (in the private repository) in less time than calibre needed in `corpus/pdf/baseline.json`. No test checks this. If you change the PDF converter, run `pdf-report` of `crates/ryn-pdf-eval` in release mode on the host, and check that its row "Books converted faster than calibre" says "met".

## Check a converted book

- No test decides if a converted book is readable in the reader. The `ryn-convert` tests check only the other guarantees of a conversion, and `tools/readwyn-vm read-capture` only makes PNG files. An agent must look at each PNG and record the review in `corpus/READABILITY.md` of the private repository.

## Add a tool that writes test files

- Ask the owner before you download another third-party tool that writes MOBI or AZW3 test files (`Writer` in `crates/ryn-convert/tests/support/writers.rs`). Two or three independent tools for each format are sufficient. A tool that only wraps one of the others is not independent.

## Library and book details

This area is the library view and the work on its books: add books, the import from calibre, the edit and the fetch of details, covers, filters, series, smart shelves, Library health, duplicates, the merge and the split of books, and more than one library. The calls are `LibraryCalls`, `DetailCalls`, `BookSourceCalls`, and `HealthCalls` in `crates/ryn-api/src/calls.rs`. The logic has one crate for each part: `crates/ryn-add/` (add and import), `crates/ryn-importer/` (the reader of a calibre library), `crates/ryn-library-list/` (list, filters, smart shelves), `crates/ryn-metadata/` (the metadata sources), `crates/ryn-details/` (edits and fetches), `crates/ryn-covers/` (thumbnails), `crates/ryn-health/` and `crates/ryn-match/` (checks and duplicates), `crates/ryn-book-sources/` (the books of Readwyn Classics), and `crates/ryn-omnibus/`. The list of the libraries is in `crates/ryn-core/src/libraries.rs`. The state and the screens are in the folders `library`, `edit`, `covers`, `import`, `many`, `series`, `smart`, `health`, `book_sources`, and `omnibus` of `crates/ryn-view/src/` and `crates/ryn-ui/src/`. Open the `lib.rs` of the crate first.

An edit of the details never changes a book file: `docs/information/storage.md`, "Never lose data of the user".

### Covers

- Never draw a cover straight from a web address. The app downloads a fetched cover once and stores it as a blob. A screen draws only a local file or an image in memory (`PictureFile` in `crates/ryn-ui/src/picture.rs`).
- Only a user action may start a "Find better covers" run (`DetailCalls::start_find_covers`, or `HealthCalls::start_health_fetch` for the check Small cover). Do not start this run from a schedule, an import, or the start of the app.

### Books from a source, such as Readwyn Classics

- A downloaded book is an ordinary book, and no part of the library treats it in another way. If the user downloads a work that the library has from another place, the app adds a second book and does not ask.
- A new book list never changes, updates, or removes a book of a library.
- The app asks a source for its list and its covers only while the user has its page open, and for a book only while the queue holds it. `site/content/privacy.md` and the manual promise this, so never load a list at the start of the app or on a schedule.

## Goodreads and other reading services

This area syncs the status, the shelves, the rating, the review, and the dates of books with a reading service, sends the reading progress to it, and imports a Goodreads export. `crates/ryn-sync/` is the protocol: the trait `SyncService` and the plan of a sync in `src/lib.rs` and `src/plan.rs`, and Goodreads in `src/goodreads.rs`. It stores nothing. `crates/ryn-sync-services/` joins it to the libraries and to the secret store: start with `src/sync.rs`, `src/services.rs`, and `src/goodreads_import.rs`. The calls are in `SyncCalls` (`crates/ryn-api/src/calls.rs`), which also holds the calls of the device sync. The state is in `crates/ryn-view/src/sync/` and the screens are in `crates/ryn-ui/src/sync/`; both folders also serve the device sync.

### Keys and tokens

- Never commit a Goodreads developer key, its secret, or the account tokens that the live tests save in `RYN_GOODREADS_LIVE_DIR`. No check of the repository finds them. The live tests read the key and the secret from the files that `RYN_GOODREADS_KEY_FILE` and `RYN_GOODREADS_SECRET_FILE` name: keep these files outside the repository.
- Never use the Goodreads developer key that ships in the calibre plugin Goodreads Sync, also not for a test. It is the key of the plugin's author, Grant Drake (kiwidude68), and he asked other projects not to use it.
- If you run the live Goodreads tests of `crates/ryn-core/tests/checks/sync.rs` in a work container, first copy the key file, the secret file, and the `credentials` file of `RYN_GOODREADS_LIVE_DIR` into it. Delete these copies from the container after the run.

### Decisions of the owner

- If no Goodreads shelf has an edition of the work of a book, the owner wants the sync to link the book to the latest ebook edition of that work. `search_edition` in `crates/ryn-sync-services/src/sync.rs` keeps the edition of the ISBN search only because Goodreads refuses `work.editions` without an extra permission.
- If the Goodreads ID of a book names another edition than the one on the shelves of the account, the sync offers to switch the entry to that edition. It adds a second entry only if another book of the library has the ID of the edition on the shelves.
- The owner plans two reading services after Goodreads: Hardcover first, then StoryGraph. Neither is built. Each one becomes an implementation of `SyncService` (`crates/ryn-sync/src/lib.rs`).
