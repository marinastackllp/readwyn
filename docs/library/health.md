# Clean up

Clean up finds the books that the library holds twice, and the books whose details or files need work. The user fixes them from one panel (`docs/features.md` row 32). The code is in `crates/ryn-health/src/`. The types of the `Backend` calls are in `crates/ryn-api/src/health.rs`.

Readwyn makes its own rules and thresholds. The list of checks follows the first post of the Quality Check thread on MobileRead (user documentation). Under the clean-room rule (`docs/clean-room/README.md`), no source code of calibre or of its plugins (Find Duplicates, Quality Check) was read.

## The panel

The doc comments of `HealthRequest`, `FindingsRequest`, and the apply methods of `crates/ryn-view/src/health/mod.rs` give the rule of the replies: a reply acts only in the library of its request. `MAX_GROUPS` and `MAX_FINDINGS` (`crates/ryn-api/src/health.rs`) give the limits of the panel. The boards of the two sections are `HealthDuplicates.dc.html` and `HealthChecks.dc.html`.

- The sidebar has "Clean up" after Stats, for the level Read and up. Its count is `LibraryHealth::total`: the duplicate groups and the findings that show. The count loads when a library is selected.
- Seeing the panel needs the level Read. "Combine copies…", "Not duplicates" and its Undo, "Ignore for this book", "Show again", a fix, a bulk fetch, the fields that count, and the choices of the review of "Add books" need the level Admin (`docs/engine/server.md`, "Levels"). A Mac at the level Read sees the panel without these controls.

## Duplicates

### Match strengths

Readwyn compares each book with the books of the same library. A match has one of the strengths of `MatchStrength` (`crates/ryn-api/src/health.rs`), from the strongest to the weakest; its doc comments give the rule of each. `ryn_match::duplicates::keys` makes the keys.

- A fetch from Open Library stores the work of the edition as the identifier `openlibrary_work` ("Open Library work" in Edit details; "Add identifier" does not offer it). A book that was never fetched has no work ID, and it matches by title and authors only.

### Normalization

The doc comments of `fold`, `title_key`, `author_key`, and `isbn13` of `crates/ryn-match/src/names.rs` give the keys.

### Groups

The doc comments of `ryn_match::duplicates::groups` and `reason`, and of `DuplicateBook` (`crates/ryn-api/src/health.rs`), give the groups.

- The doc comments of `HealthCalls::set_not_duplicates` and `HealthCalls::undo_not_duplicates` (`crates/ryn-api/src/calls.rs`), and of `PendingNotDuplicates` (`crates/ryn-view/src/health/mod.rs`), give "Not duplicates", its records, and the Undo of its toast (`HealthNotDuplicatesUndo.dc.html`).

### Text fingerprint

The module doc of `ryn_match::print` (rules version `PRINT_RULES`) gives the fingerprint.

- The fingerprint reads the text that the word count reads (`docs/features.md` row 6): the converted EPUB 3 of a file group, else the first original with text (EPUB, MOBI, PDF, OEB). A comic has none.

### The review of "Add books"

- The comment in `add_file` (`crates/ryn-add/src/books.rs`: the same file is a duplicate before anything is stored), and the doc comments of `AddReport::duplicates`, `AddReport::review` (`crates/ryn-api/src/book_files.rs`), and `AddMatch` (`crates/ryn-api/src/health.rs`) give the files that do not come in and the files that wait for the review.
- The review ("2 books look like books you have", `ImportDuplicates.dc.html`) lists each file with its match: the cover, the title, the authors, the formats, the date added of the book, and the label of the strength. Its choices are "Add to that book", "Add as a new book", and "Skip". "Add to that book" shows only if the book has no file of that format. In that case it is the first choice. Otherwise "Skip" is the first choice. "Skip all" closes the review. The primary button counts the files that come in ("Add 1 file"), or is "Done".
- The doc comments of `BookCalls::add_reviewed` (`crates/ryn-api/src/calls.rs`) and `AddReport::added_to` give the choices of the review.
- The calibre importer has no review: into a library that has books, the sheet "Import from calibre" puts the calibre books that the library has at the end, not ticked (`docs/features.md`, row 1): a book with the calibre UUID of the calibre book, or a match at the strength "Same edition" or "Same book, other edition" (the calibre scan has no text fingerprint and no content hash). After the import, Duplicates lists the books that match.
- The review belongs to the library of the add. If the window shows another library when the add ends, only the toast shows: no review opens and no book is selected, because book IDs belong to one library.
- The doc comments of the review in `crates/ryn-view/src/health/mod.rs` (`HealthState::open_add_review`, `end_review`, `end_file_reviews`, and the fields of `AddReview`) give the reviews of several adds: each review keeps the library of its add, and a review never takes the place of another.
- `Wired::add_reviewed` (`crates/ryn-client/src/wired.rs`) gives the review of another Mac.

### Merge

"Combine copies…" opens the merge sheet (`HealthMerge.dc.html`, title "Combine 2 copies", button "Combine"): the books of the group, each with "Keep this book" (the first book of the group at first), the files, and what the kept book gets (`Backend::merge_plan`). "Combine" calls `Backend::merge_duplicates`.

The doc comments of `crates/ryn-health/src/merge.rs` (its module doc, `new_reads`, `new_shelves`, `new_identifiers`, `new_extras`, `new_annotations`, and `new_bookmarks`) and the comments of `events` give the merge rules: what the kept book keeps and gets of each part of a book, and the records of the merge. `live_book` (`crates/ryn-host/src/store.rs`) gives the calls on a book that a merge removed.

## Checks

The doc comments of the variants of `Check` and of `DetailField` (`crates/ryn-api/src/health.rs`), and the comments of `run` (`crates/ryn-health/src/checks.rs`), give the rule of each check.

| Group | Check | Rule | Fix |
|---|---|---|---|
| Details | Missing details | `Check::MissingDetails` | "Fetch details", "Edit details" |
| Details | Small cover | `Check::SmallCover` | "Fetch a cover" (`DetailCalls::fetch_taller_cover`) and "Edit details" |
| Details | Invalid ISBN | `Check::InvalidIsbn` | "Edit details" |
| Series | Gap in a series | `Check::SeriesGap` | None |
| Series | Same number twice | `Check::SeriesSameNumber` | "Edit details" |
| Series | Series order | `Check::SeriesOrder` | "Edit details" |
| Series | Series in the title | The book has no series, and its title ends with series information (`ryn_match::names::series_in_title`). | "Move to series…" |
| Names | Capitalisation | The title or an author is all in capitals or all in lower case (`ryn_match::names::one_case`). A title that looks like a file name does not count (`ryn_match::names::file_name_like`). | "Fix case…" |
| Names | One author, two spellings | `Check::AuthorSpellings` | "Use one name…" |
| Files | Did not convert | `Check::DidNotConvert` | None |
| Files | Converted in part | `Check::PartlyConverted` | None |
| Files | Broken EPUB | The rules of `ryn_formats::epub_check::check`. See "File checks". | None |
| Files | DRM | The rule of `ryn_formats::epub_check::check`. | None |

- "Fields that count" of Missing details are chips. `health_fields` (`crates/ryn-host/src/config.rs`) gives the setting.
- Each finding has "Ignore for this book": `Event::FindingIgnored` (`crates/ryn-store/src/event.rs`) gives its record.
- If a check has ignored findings, the button "Show 2 ignored" is under its findings (`HealthChecks.dc.html`). It opens the ignored findings of the check, by title, and its label becomes "Hide ignored" (`HealthChecksIgnored.dc.html`). `Backend::health_findings` gives them in `Findings::ignored_findings`, at most `MAX_FINDINGS`. Each ignored finding has "Show again" (level Admin): `ignore_finding` with `false`, and the finding shows among the findings of the check again. A Mac at the level Read sees the list without "Show again". Another check starts with the list closed.
- "Edit details" and "Fetch details" of a finding open Edit details over the panel for the book of the finding (`HealthEditDetails.dc.html`). "Fetch details" starts the fetch. The section stays Clean up: the window loads the detail of the book (`Backend::book`) and opens the sheet without the book screen. After "Save", "Cancel", Escape, or "Discard changes" of the alert `edit-discard`, the sheet closes, the panel shows the same check at the same scroll position, the keyboard focus goes back to the window, and the panel and the findings load again: a fixed book leaves the list.

### File checks

The doc comment of `ryn_formats::epub_check::check` gives what the check reads and the rules of a broken EPUB and of DRM. The doc comments of `ViewState::files_note`, `HealthState::check_count`, `findings_line`, and `Check::reads_files` give the note of the files that are not read and the counts while files are not read.

- The file checks read each EPUB original once for each version of their rules (`ryn_formats::epub_check::CHECK_RULES`). They run when the file comes in and with `Backend::check_library_files`.
- The window calls `Backend::check_library_files` in the background while the panel shows, if this Mac holds the library and the level is Admin. The panel says how many files are left while it reads: under the line of Duplicates, and at the head of the list of checks for every check (`HealthChecksReading.dc.html`). The counts of the checks, of Duplicates, and of the sidebar can still change until the note goes. The files that the read gives back leave the count at once (`ViewState::apply_check_files`), so the note does not show the old count until the panel loads again.
- The module doc of `crates/ryn-match/src/files.rs` and the doc comment of `read` there give the results that the cache keeps and the reads that fail.
- An EPUB that does not open is broken: "The EPUB does not open: …".

### Small cover

- The comments of `run` (`crates/ryn-health/src/checks.rs`) give the covers that do not count, and the finding of a broken EPUB.
- "Fetch a cover" calls `Backend::fetch_taller_cover` (level Admin). The doc comments of `DetailCalls::fetch_taller_cover` and `DetailCalls::start_find_covers` (`crates/ryn-api/src/calls.rs`), and of `settled`, `append_settled`, and `fetch_taller_cover_of` (`crates/ryn-details/src/better_covers.rs`), give the cover that the core takes, when a search settles the finding with the record `taller_cover_not_found` (`docs/storage.md`, "Clean up"), and the pace of each fetch. If that cover is taller than the current cover, Edit details opens over the panel with the cover and the sizes line of `CoversFetch.dc.html`. Nothing is stored until the user saves. The book and its library are those of the press: if the window shows another library when the cover or the book comes back, nothing opens, because book IDs belong to one library. The same holds for "Edit details" of a finding.
- When a search settles the finding, the toast says so, and the findings load again (`HealthSmallCoverSettled.dc.html`). When a source failed, "Fetch a cover" shows the error. A cover error of a source (`FetchedMetadata::cover_error`) settles nothing too (`docs/features.md`, "Metadata sources").
- The doc comments of `HealthRow::cover_settled` (`crates/ryn-store/src/cache/health.rs`) and of `findings_line` (`crates/ryn-view/src/health/mod.rs`) give the cover that a record settles and the line under Small cover.

### Bulk fetches

Missing details and Small cover have a button in the head of the check, for the level Admin, while the check has findings: "Fetch missing details…" (`HealthMissingFetch.dc.html`) and "Find better covers…" (`HealthSmallCoverFetch.dc.html`). `HealthCalls::start_health_fetch` (`crates/ryn-api/src/calls.rs`) gives the findings that a run takes. The other checks have no bulk fetch: the series, the names, and the files need a decision of the user for each book, and "Fix case" and "Use one name" already fix every finding at once. Invalid ISBN keeps "Edit details" only.

The button is off while a run of either fetch goes on, in any library: the window keeps one run of each fetch, with its notice and its review (`ryn_view::health::fetch::bulk_blocked`). The notice of a run shows only in its own library. So while a run of another library turns the button off, the tooltip of the button names the run and its library (`ViewState::bulk_blocked_tip`). "Find better covers…" of the selection bar follows the same rule (`ViewState::find_covers_target`, `CoversSelection.dc.html`): a run started there would replace the run of another library, with its notice and its review. The notices of the runs show at the top of the findings, over the head of the check, in every check of the panel. A run of one library blocks the other jobs of that library (`jobs::Jobs::add`). A fault of the network ends a run of either fetch at once, with the message of the fault (`docs/storage.md`, "Faults of the network"). The run keeps what it found before the fault, for the review.

"Find better covers…" starts "Find better covers" (`docs/features.md` row 24) on the books of Small cover (`HealthSmallCoverRunning.dc.html`). Its notice and its review are those of the library. When the run ends, and after "Replace N covers", the panel loads again. The books that no source beats leave the check with the record `taller_cover_not_found` (see "Small cover").

"Fetch missing details…" in the "…" menu of the selection bar of the library (`docs/features.md` row 24, `LibrarySelectFetch.dc.html`) starts the same run on the selected books: `Backend::start_fetch_details` with the books. Each book gets the fields that count and that it has no value in (the rule of the finding of Missing details, `missing_fields` in `crates/ryn-health/src/lib.rs`), also if its finding is ignored: the user chose the books. A book without such a field is left out. If no book is left, the call is an error with a message for the user, and nothing starts. The item follows the rule of the buttons: it is off while a run of either fetch goes on, in any library, and its second line names a run of another library (`ViewState::fetch_details_target`). The notice of a run of "Fetch missing details" shows in the library too (`LibraryDetailsRunning.dc.html`), as the notice of "Find better covers", and the review is the same.

"Fetch missing details…" starts "Fetch missing details". The doc comment of `HealthCalls::start_fetch_details` (`crates/ryn-api/src/calls.rs`) gives the run, the fields that it fills, the found covers, and the fields that no source gives. "Stop" stops the run.

- The fields that no source gives (publisher, published date, and language) are not in the default fields, so with the defaults no book stays in the check after a run only for a field that no source gives.
- Nothing changes in the library before the review. While it runs, the panel shows the count of the books done, the book of now, the bar, a line that Open Library asks for one request a second and that nothing changes before the review, and "Stop" (`HealthMissingRunning.dc.html`). When it ends, the notice counts the found details and their books, the books that no source has, "Review details", and a close button (`HealthMissingFound.dc.html`). A run that found no value keeps its notice with the reasons and a close button, without "Review details" (`HealthMissingNone.dc.html`): that no source has the missing details of these books (or that the sources did not answer, if the sources failed for each book), the count of each reason, the reason of each source that failed, once, and that nothing in the library changed. The notice of a run with values gives the reason of each source that failed too. The texts are the messages `health-fetch-*` of `locales/en/health.ftl`.
- "Review the missing details" (`HealthMissingReview.dc.html`, `Backend::found_details`) lists each book with its cover, title, and authors, and under it each found field with a checkbox (ticked), the label of the field, the value (the found cover and its size for a cover), and the source. A found cover lower than 870 pixels (`ryn_api::health::SMALL_COVER`) has a warn line that Clean up lists it under Small cover: the run already took the tallest cover of the sources. "Left as they are" lists each book that stays and why: no source knows it, no source has the missing fields, or the reason of each source that failed, with its name and what to do (`docs/features.md`, "Metadata sources"). A book whose sources failed and gave no value counts as not answered. The foot counts the ticked details. "Cancel" and Escape close the review. The notice stays until its close button.
- "Save 5 details" calls `Backend::apply_found_details` with the ticked fields. `HealthCalls::apply_found_details` (`crates/ryn-api/src/calls.rs`) gives the records of the save (`docs/storage.md`, "Changes to many books"). The toast counts the saved fields and the fields that kept their value, and the panel loads again.
- The three calls need the level Admin (`docs/engine/server.md`).

### Fixes

- The doc comments of `HealthCalls::preview_fix` and `HealthCalls::apply_fix` (`crates/ryn-api/src/calls.rs`) give the preview and the save of a fix.
- `ryn_match::names::title_case`, `SMALL`, and `name_case` give "Fix case" (`HealthFixCase.dc.html`). The button of the check fixes every finding. The button of a finding fixes its book.
- `ranked` and `finding_name` (`crates/ryn-health/src/checks.rs`) give the spellings of "Use one name" (`HealthOneName.dc.html`) and their order. Every book with another spelling gets the chosen one. A click on another spelling loads its preview. Until the preview comes, the sheet shows the load, and Save sends nothing.
- `ryn_match::names::series_in_title` and `series_changes` (`crates/ryn-health/src/fix.rs`) give "Move to series".

## Speed

The doc comments of `KnownHealth` and `Counted` (`crates/ryn-health/src/lib.rs`) give the count of the panel and when the core counts it again.

The target is 1 s for the two calls that open the panel in a library of 60,000 books (the home `l3d-60000` of `docs/library/3d.md` in the VM). The doc comments of the test `the_panel_of_a_library_of_60000_books_opens_in_less_than_1_s` and of `large_library` (`crates/ryn-core/src/hosts/health_tests.rs`), and of `ryn_test_rules::cpu::spent`, give the library of the test, the limits, and the time that it measures.

In the VM, the commands `health` and `check-files` of `ryn-check` (the module doc of `crates/ryn-client/src/bin/ryn-check.rs`) print the times of the panel and of the read of the files.

The app counts the panel when a library becomes current, in the background, for the number in the sidebar (`LibraryWindow::load_health`). A click on "Clean up" then shows the kept count. `Cache::unchecked_count` (`crates/ryn-store/src/cache/health.rs`) gives the count of the files that are not read.

`ryn-check` finds its library with `library_stats`, which walks the data folder before the timer of `health` starts. A `ryn-check` that holds the libraries keeps serving other `ryn-check` processes for a while. A second run then is a client of the first. Stop every `ryn-check` before a run (`pkill -x ryn-check`), and in `sample`, find the process with `pgrep -x`: `pgrep -f` also matches the `bash -lc` that started it.
