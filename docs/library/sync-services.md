# Sync services

This document gives the rules of the reading services (Goodreads first): the developer key, the review of a sync, the work of a book, the base of a sync, the changes that tick together, the progress, the facts of the Goodreads API that the sync depends on, the library export of Goodreads and its import, the pace of the requests, and the live check. `docs/features.md`, row 8 and "Sync services", gives what the user sees. `docs/security.md`, "Outbound connections", gives the limits of the answers.

## The developer key

Goodreads signs each request with a developer key and its secret (the OAuth consumer key). Goodreads gave no new keys after 8 December 2020. A key that Goodreads issued still works.

- The key in use comes from one of two places. The key that the user saved in the app wins. Without it, the key of `config.json` counts (`goodreads_key` and `goodreads_secret`, `docs/storage.md`). Without both, the service has no key: it sends no request, and Connect fails with `core-service-needs-key`.
- Settings › Reading services shows the state in the row of the service (`SettingsReadingServices.dc.html`, `SettingsLibrariesServiceKey.dc.html`). A service without a key says "Needs a developer key" and offers "Add key…". A service with a key offers "Developer key…" next to Connect or Disconnect. On the Sync screen, a service without a key says "Needs a developer key · Settings › Reading services", and its button "Add key…" opens Settings › Reading services (`SyncServiceNoKey.dc.html`).
- The sheet "Goodreads developer key" (`SettingsServiceKey.dc.html`, `SettingsServiceKeyRefused.dc.html`) has the fields Key and Secret. They start empty. Save sends `Backend::set_service_key`. "Remove key" shows only for a key that the user saved, and sends `Backend::remove_service_key`. Escape and Cancel close the sheet.
- The doc comments of `SyncCalls::set_service_key` (`crates/ryn-api/src/calls.rs`), `change_key`, `read_saved_key`, and `load_developer_keys` (`crates/ryn-sync-services/src/services.rs`) give the check of a new key, the change of the key in use and of the tokens of the account, and a saved key that does not read.
- The key goes to the computer that holds the libraries. When the app shows the libraries of another Mac, the key goes to that Mac, and the sheet says so ("keeps it on Sid’s iMac"). The calls are at the level Admin (`docs/engine/server.md`).

## The review

A sync with a reading service sends nothing before the user sees it. The button "Readwyn ⇄ Goodreads" of the Sync screen opens the sheet "Review the sync" (`SyncServiceReviewFetching.dc.html`, `SyncServiceReview.dc.html`, `SyncServiceReviewFrom.dc.html`, `SyncServiceReviewNone.dc.html`, `SyncServiceReviewNoneLeftOut.dc.html`).

- The doc comments of `SyncCalls::preview_service_sync` (`crates/ryn-api/src/calls.rs`) and `sync::plan_books` (`crates/ryn-sync-services/src/sync.rs`) give the read and the plan of the review, and its requests. `ryn_sync::plan` (`crates/ryn-sync/src/plan.rs`) plans each field.
- The module doc of `crates/ryn-view/src/sync/service_review.rs` gives the sheet: the wait of the preview, "Nothing to sync", the summary, and the items of the tabs, the ticks, the foot, and the progress group.
- The preview gives one `ServiceChange` for each book with a change: `to_service` (the state on the service, `None` if the book is on no shelf, and the state that the push makes) and `from_service` (the state in the library and the state that the pull makes), and `links` (the changes that tick together, "Changes that tick together"). A change is one field (`ServiceField`): the status, one shelf, the rating, the review, the spoiler flag, or the date read (by its day). Each shelf is a field of its own. The progress is no field: the sync never sends it ("Progress"). A book without a change syncs without a tick: it gets its identifier of the service, its base, and its time of sync.
- The preview also gives `progress`: the books on currently-reading in the library whose progress, in whole percent, differs from the last progress sent to the service.
- A status goes to the service only if the library has one: the sync never takes a book off its exclusive shelf on Goodreads.
- Sync sends `Backend::sync_service` with the ticked changes of the open tab: each book with only its ticked fields (`ServiceChange::only`). The doc comments of `SyncCalls::sync_service` (`crates/ryn-api/src/calls.rs`), `sync::exchange`, and `sync::accepted` (`crates/ryn-sync-services/src/sync.rs`) give which ticked changes go, which stay out, and the state of each book after the sync.
- A ticked book without a stored identifier takes the remote id of its change: the sync does not search for its ISBN again. The call is at the level Admin, the level of an edit of the identifiers (`docs/engine/server.md`).

## The work of a book

Goodreads keeps each edition of a book as a book of its own, with its own id. The editions of one book share a work (a work id). A book of the library without an identifier of the service links to the edition that the account already has, so the sync adds no second edition of a book that is on a shelf.

- The doc comment of `search_edition` (`crates/ryn-sync-services/src/sync.rs`) gives the edition that a book links to, the requests for the works, and a question of the works that fails. Each request follows the pace ("The pace of the requests").
- If no shelf has an edition of the work, the owner asked for the latest ebook edition of the work. The API lists the editions of a work only with an extra permission ("Facts of the Goodreads API"), so the sync keeps the edition of the search.
- The sync does not remove the second editions that an earlier sync added. The user removes them on goodreads.com.

## Review texts

The sync compares two reviews by their words and their line breaks. The doc comments of `ryn_api::same_review` and `ryn_api::same_review_on_service` give the rules, and `ryn_sync::plan` gives the review with a base.

## The read of the shelves

Each review and each sync reads the shelves of the account (`ryn_sync::read_library`). The app keeps a copy of them between two reads (`ryn_sync::RemoteCopy`), so a read takes few requests also for a large library.

- The doc comments of `sync::copy_file`, `load_copy`, and `save_copy` (`crates/ryn-sync-services/src/sync.rs`) and of `ryn_sync::RemoteCopy` give the file of the copy, what it holds, and a copy that does not read or write.
- `ryn_sync::read_library` (`crates/ryn-sync/src/remote_copy.rs`) gives the requests of a read with a copy, the cases that read the whole list (`FULL_READ_EVERY_MILLIS`, `BOOKS_PER_PAGE`), and the times of the service after now. An error that stops the sync ("When the sync stops") stays an error.
- The module doc and the doc comments of `crates/ryn-sync/src/remote_copy.rs` give the shelves that the copy counts, the copy after a push (`RemoteCopy::pushed`), and the requests of a read with few changes.

## The base

The base of a book is the value of each field that the last sync with a service sent or took for that book. The record `service_base_set` keeps it (`docs/storage.md`). The sync finds the direction of each field that differs between the library and the service with the base (`ryn_sync::plan`):

- `ryn_sync::plan` (`crates/ryn-sync/src/plan.rs`) gives the direction of each field: with a base, without a base before the first sync (a merge), and without a base after an earlier sync. A field that changed on both sides goes from the newer side. A time of the service after now is no time (`docs/security.md`, "Outbound connections").

After a sync, a book keeps a new base: the value on the service, with the local value of each field that went there, and the local value of each field that stayed out on its way into the library. So a change that the user did not tick goes the same way at the next sync, and the next review shows it again. A book whose push failed and a book of which nothing went keep their old base. After a change during the sync, the base takes what went. A base that does not change is not written again.

The base assumes that the service keeps what the sync sent. Goodreads does: the next read of the shelves gives the value that the sync sent. Goodreads keeps a rating in quarter stars, as the library does ("Facts of the Goodreads API"), so a rating of 3.75 stars goes as 3.75 and comes back as 3.75.

- The plan compares the library with the service as the service shows it (`BookState::shown`). The rating goes as it is (`ryn_api::rating::stars_number`): "3.75", "3.5", "4".
- A rating that changed on Goodreads since the last sync still comes into the library, and a new rating of the library still goes there. A test fake of Goodreads must give it too, or the next sync takes the old value back as a change on the service (`goodreads_took_all`, `crates/ryn-core/tests/checks/sync.rs`).

## When the sync stops

An error of the account or of the connection stops a sync at the first book that gets it. `SyncError::stops_the_sync` gives these errors.

- The review stops its searches of the ISBNs. Each later book that needs a search goes into "Left out" with the reason, without a request.
- The sync stops its pushes. The book that got the error keeps its old base. Each later book sends nothing and takes nothing from the service: it keeps its old base and its old time of sync, and the next review shows its changes again. Each later book with a ticked change goes into "Left out" with the reason of the stop.
- The books before the stop keep what went: their new base and their time of sync.
- Another error of one book (for example, 500 for one push) leaves out only that book. The sync goes on with the next book.

## Both directions

Each change of a book stands in both tabs: "Readwyn → Goodreads" offers the value of the library, and "Goodreads → Readwyn" offers the value of the service (the doc comment of `change_of`, `crates/ryn-sync-services/src/sync.rs`).

- The plan picks one direction for each field (`ryn_sync::plan`). The change of that direction starts with a tick. The change of the other direction starts without a tick. `ServiceChange::unpicked` names each change that starts without a tick, and `ServiceChange::is_picked` reads it. A link starts with a tick only if the plan picked each of its fields.
- `ServiceReview::show` (`crates/ryn-view/src/sync/service_review.rs`) gives the tab that the sheet opens on, and `ServiceReview::ticked_counts` gives what the counts of the open tab cover.
- The status goes to the service only if the library has one ("The review").
- If the review of the service is the start of the review of the library (`ryn_api::same_review_on_service`), "Goodreads → Readwyn" does not offer it: the service gives only the start of a long review ("Review texts"), and a take of it would cut the review of the library. The plan never picks such a review to come from the service (`ryn_sync::plan`).
- A book that was on the account at its last sync (it has a time of sync or a base) and is on no shelf there now was removed on the service (`ServiceChange::removed`). The group of the book says "Removed from Goodreads" in both tabs ("The Remains of the Day" of `SyncServiceReview.dc.html` and `SyncServiceReviewFrom.dc.html`). "Readwyn → Goodreads" offers to add the book back, and "Goodreads → Readwyn" offers to clear its fields in the library. Each of these changes starts without a tick: the sync never adds back or clears a removed book by default. The review shows the book at each sync until the user ticks one of the tabs.
- A field that the library cleared is a change of "Readwyn → Goodreads" like any other: its tick clears the field on the service. "Goodreads → Readwyn" offers to set the value of the service again.
- `readwyn-cli service sync --apply` sends the changes that start with a tick, in both directions (its doc comment).

## Changes that tick together

Some changes on Goodreads change another field too. The review puts such changes in one link, and one tick sends or takes the whole link (`ryn_sync::links`):

- The doc comment of `ryn_sync::links` (`crates/ryn-sync/src/plan.rs`) gives the links: the status and the date read, the review and its spoiler flag, and the fields of a new review on a service that does not have the book.

A shelf other than an exclusive shelf has no link: each shelf ticks alone.

## Progress

The sync never sends progress. Goodreads gives no progress back, and Goodreads posts each progress that it gets in the feed of the user. The user sends the progress of one book with "Send progress to Goodreads" in the "More actions" menu of the book (`BookMenuSendProgress.dc.html`).

- The menu has the line for each connected reading service, at the Admin level. Its second line gives the progress in whole percent and the last progress sent with its date ("43% · last sent 30% on 28 Nov", "43% · never sent").
- The line can send only if the book was on currently-reading on the service at the last sync: the status of the base. Otherwise it is disabled, and its second line says "Sync the status with Goodreads first" (`BookMenuSendProgressOff.dc.html`). The action never changes the status on the service.
- The line opens an alert that asks first (`BookSendProgress.dc.html`): the progress that it sends, the last progress sent with its date, and that Goodreads posts it in the feed. "Send 43%" sends `Backend::send_service_progress`, and Cancel closes the alert.
- The doc comment of `SyncCalls::send_service_progress` (`crates/ryn-api/src/calls.rs`) gives the checks, the request, and the record of the last progress sent. A book whose base is not on currently-reading gets `core-service-progress-not-reading` (`sync::progress_to_send`).
- The review of a sync names each book on currently-reading whose progress differs from the last progress sent ("The review").

## Facts of the Goodreads API

The module doc of `crates/ryn-sync/src/goodreads.rs`, "Facts of the Goodreads API", gives the facts of the API that the live checks found and that the sync depends on: the signature of a PUT, the fields of a new review, the ratings in quarter stars, the works and the editions, the first 300 characters of a review, `date_updated`, the white space of a review, and `shelves.list`.

## The library export

Goodreads gives each member an export of the library: on goodreads.com, My Books › Import and export › Export Library makes the file `goodreads_library_export.csv`. The export gives each review whole, and it needs no developer key and no connection. The API gives only the first 300 characters of a review ("Facts of the Goodreads API"), and Goodreads gives no new developer keys ("The developer key"). So "Import from Goodreads…" of the menu of "Add books" imports the export (`ImportGoodreads.dc.html`).

### Facts of the export

The module doc of `crates/ryn-sync/src/goodreads_export.rs`, "Facts of the export", gives the facts of the file.

### The read of the export

The doc comment of `ryn_sync::goodreads_export::read_export` gives the read, its columns, and its limits.

### The books of the export

The module doc of `crates/ryn-sync-services/src/goodreads_import.rs` gives the book that each row of the export finds, the rows that are not imported, and the changes of an import with their ticks. The module doc of `crates/ryn-sync/src/goodreads_export.rs` gives the columns that the import reads.

- A row that finds two books or more says "Matches 2 books in Home library", and a row that finds no book says "Not in Home library". A later row that finds a book that an earlier row took says "Another edition in the export has this book". The review lists each row that is not imported, under "Not imported".

### The changes of an import

The review shows the changes of each book with ticks, as the review of a sync shows the direction "Goodreads → Readwyn", without tabs (`ImportGoodreadsReview.dc.html`).

- A review of which the library has only the start has the note "The whole review, 438 characters. Home library has its first 300: a sync with Goodreads gives no more."
- The status and the date read, and a review and its spoiler flag, say "These come in together."
- The summary lists the changed books, the changes that did not come in, and the books that are not imported (`ImportGoodreadsDone.dc.html`).

## The pace of the requests

The doc comment of `ryn_sync::GOODREADS_PACE` (`crates/ryn-sync/src/goodreads.rs`) gives the pace of the requests of Goodreads, and the tests without it.

`ryn_http::Pace` is the one home of the pace: the pacer of Open Library (`ryn_metadata::Paced`) uses it too.

## The live check

`crates/ryn-sync/tests/goodreads_live.rs` sends real requests to Goodreads. Each test is `#[ignore]`, so a plain `cargo test` sends none. The comment of the file gives the steps and the variables: a file with the developer key, a file with the secret, and a folder outside the repository for the tokens of the account. The browser step (Allow) is between steps 1 and 2.

- `crates/ryn-sync/tests/goodreads_live.rs` gives what each step reads and changes. Steps 3 to 5 and 7 to 9 change the account for some seconds, and the book of `RYN_GOODREADS_NEW_ISBN` stays on "read". Use an account for tests.
- `live_sync_of_the_standard_library_then_nothing_to_send` and `live_review_links_a_book_to_the_edition_of_its_work_on_a_shelf` (`crates/ryn-core/tests/checks/sync.rs`, also `#[ignore]`) run the sync of the core; their doc comments give what they check. The first saves the developer key through `set_service_key` with a wrong secret first, which Goodreads refuses. Each sync is a review (`preview_service_sync`) and then a sync with each change that the review ticks at the start. Both need the same three variables. They run only where `ryn-core` builds, for example a Linux work container: copy the three files into the container for the run, and delete them after it.
- Do not commit the key, the secret, or the folder of the tokens.
