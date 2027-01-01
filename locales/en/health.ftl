## Clean up: crates/ryn-ui/src/health/, crates/ryn-view/src/health/, the checks of
## crates/ryn-api/src/health.rs, and the boards Health*.dc.html of design/quire/.

### The checks (crates/ryn-api/src/health.rs).

# How sure a match of two books is, in the review of duplicates.
health-match-same-file = Same file
health-match-same-edition = Same edition
health-match-same-text = Same text
health-match-other-edition = Same book, other edition
# The groups of the checks.
health-group-details = Details
health-group-series = Series
health-group-names = Names
health-group-files = Files
# The names of the checks.
health-check-missing-details = Missing details
health-check-small-cover = Small cover
health-check-invalid-isbn = Invalid ISBN
health-check-series-gap = Gap in a series
health-check-series-same-number = Same number twice
health-check-series-order = Series order
health-check-series-in-title = Series in the title
# The letter case: a text in capitals or in lower case.
health-check-case = Capitalisation
health-check-author-spellings = One author, two spellings
health-check-did-not-convert = Did not convert
health-check-partly-converted = Converted in part
health-check-broken-epub = Broken EPUB
health-check-drm = DRM
# What a check finds, at the head of its findings.
health-about-missing-details = These books have no value in a field that counts.
health-about-small-cover = The cover is less than 870 pixels high.
health-about-invalid-isbn = The ISBN has the wrong length, a wrong check digit, or a number that no book has.
health-about-series-gap = The library has books of the series before and after a missing number.
health-about-series-same-number = Two books of a series have the same number.
health-about-series-order = The order of the series numbers differs from the order of the published dates.
health-about-series-in-title = The book has no series, and its title holds series information.
health-about-case = A title or an author is all in capitals or all in lower case.
health-about-author-spellings = Two author names are the same after normalization.
health-about-did-not-convert = A file did not convert. A later converter version tries again.
health-about-converted-in-part = A file converted in part: the converter left out a part of the book. A later converter version tries again.
health-about-broken-epub = The manifest and the files of the EPUB disagree, or a link of the contents points to nothing.
health-about-drm = The EPUB has an encrypted file that is not an obfuscated font.
# The fields that "Missing details" counts.
health-field-cover = Cover
health-field-description = Description
health-field-isbn = ISBN
health-field-publisher = Publisher
health-field-published = Published
health-field-language = Language
health-field-genre = Genre
health-field-pages = Pages
# The word of a field in a finding. core-health-missing (core.ftl) puts the words, joined with
# ", ", after the word "No": "No cover, ISBN".
health-missing-cover = cover
health-missing-description = description
health-missing-isbn = ISBN
health-missing-publisher = publisher
health-missing-published = published date
health-missing-language = language
health-missing-genre = genre
health-missing-pages = page count
# The fields that a fix changes.
health-fix-title = Title
health-fix-authors = Author
health-fix-series = Series

### The panel of the checks: crates/ryn-view/src/health/panel.rs.

health-panel-fix-case = Fix case…
health-panel-use-one-name = Use one name…
health-panel-move-to-series = Move to series…
health-panel-from-the-kept-book = From the kept book
health-panel-from-the-other-book = From the other book
# After the name of a format that only one book of the merge has. "it" is the file of that
# format. "comes from": the kept book gets the file of that format from that book.
health-panel-kept-book-has = · the kept book has it
health-panel-comes-from-another-book = · comes from another book
health-panel-comes-from-other-book = · comes from the other book

### The rules of the screen: crates/ryn-view/src/health/mod.rs.

# The labels of the facts of each book in the review of duplicates. "Size" is the size of the
# files. "Added" is the date when the book was added to the library.
health-rules-formats = Formats
health-rules-size = Size
health-rules-added = Added
health-rules-status = Status
health-rules-highlights = Highlights
health-rules-shelves = Shelves
health-rules-no-books-look-like-same = No books look like the same book.
health-rules-these-books-look-like-same = These books look like the same book. Combine them into one, or mark them as not duplicates.
health-rules-nothing-to-fix = Nothing to fix.
# The line of Small cover, Broken EPUB, or DRM without a finding while files are not read
# yet (HealthChecksNotRead.dc.html): the check found nothing in the files that it read, and
# the other files can still have findings.
health-rules-nothing-found-so-far = Nothing found in the files read so far.
# The toast after "Not duplicates" (HealthNotDuplicatesUndo.dc.html). Its Undo lets the
# books match again.
health-rules-marked-not-duplicates = Marked as not duplicates.
# The button under the findings of a check that closes the findings that the user ignored.
health-rules-hide-ignored = Hide ignored
# "Small cover" is the name of the check (health-check-small-cover). The book goes out of the
# list of that check, and comes back if its cover changes.
health-rules-no-taller-cover-open-library = No taller cover on Open Library or Google Books. This book leaves Small cover until its cover changes.
health-rules-fetch-metadata = Fetch details
health-rules-fetch-a-cover = Fetch a cover
health-rules-edit-details = Edit details
health-rules-fix-case = Fix case…
health-rules-move-to-series = Move to series…
health-rules-fix-case-2 = Fix case
health-rules-each-title-author-capitals-lower = Each title and author in capitals or in lower case gets the case of a title. Tick what to change. Nothing changes until you save.
health-rules-use-one-name = Use one name
health-rules-these-are-two-spellings-one = These are two spellings of one author. Choose the name that every book gets.
health-rules-move-to-series-2 = Move to series
health-rules-series-information-moves-from-title = The series information moves from the title to the series. Tick what to change. Nothing changes until you save.
health-rules-save = Save
# A label in the facts that the kept book gets. A read is one reading of the book, with its
# start, its finish, and its outcome (a noun, not the verb).
health-rules-reads = Reads
health-rules-identifiers = Identifiers
# A label in the facts that the kept book gets, then its values in a list: "Reading data:
# Status, Rating, Bookmarks". The values come from the other books. "Review" is a review that
# the user wrote, and "Time read" is how long the user read.
health-rules-reading-data = Reading data
health-rules-data-status = Status
health-rules-data-progress = Progress
health-rules-data-rating = Rating
health-rules-data-review = Review
health-rules-data-bookmarks = Bookmarks
health-rules-data-time-read = Time read
health-rules-goodreads = Goodreads
health-rules-open-library = Open Library
health-rules-google-books = Google Books
health-rules-choose-what-do-file = Choose what to do with this file.
health-rules-choose-what-do-each-these = Choose what to do with each of these files.
health-rules-done = Done
health-rules-add-to-that-book = Add to that book
health-rules-add-as-new-book = Add as a new book
health-rules-skip = Skip

### Fetch missing details (HealthMissing*.dc.html): crates/ryn-view/src/health/fetch.rs.

health-fetch-fetch-missing-details = Fetch missing details…
# The second line of "Fetch missing details…" in the "…" menu of the selection bar of the
# library (LibrarySelectFetch.dc.html): the sources of the run. The run fills only the fields
# that "Fields that count" of Missing details names and that a selected book has no value in.
health-fetch-selection-line = From Open Library and Google Books
# The tooltip of the dimmed "Fetch missing details…" and "Find better covers…" while a run of
# another library goes on: that library shows the notice of the run, this one does not.
# $library is the name of the library of the run; $kind is "covers" for "Find better covers"
# and "details" for "Fetch missing details".
health-fetch-blocked-elsewhere = { $kind ->
    [covers] “{ $library }” is finding better covers. One search runs at a time: wait until it ends.
   *[details] “{ $library }” is fetching missing details. One search runs at a time: wait until it ends.
}
# The alert before a second search in a library whose last search found something that nobody
# reviewed (HealthMissingSearchAgain.dc.html). $kind is "covers" for "Find better covers" and
# "details" for "Fetch missing details"; $shown is $count with a thousands separator.
health-fetch-replace-title = { $kind ->
    [covers] Replace the covers that you did not review?
   *[details] Replace the details that you did not review?
}
health-fetch-replace-text = { $kind ->
    [covers] { $count ->
        [one] The last search found 1 better cover that is not in the library yet. If you search again, you can no longer review it.
       *[other] The last search found { $shown } better covers that are not in the library yet. If you search again, you can no longer review them.
    }
   *[details] { $count ->
        [one] The last search found 1 missing detail that is not in the library yet. If you search again, you can no longer review it.
       *[other] The last search found { $shown } missing details that are not in the library yet. If you search again, you can no longer review them.
    }
}
health-fetch-replace-search = Search again
health-fetch-replace-cancel = Cancel
health-fetch-search-details-stopped-error = The search for details stopped before its end. Start it again.
health-fetch-starting-search-covers = Starting the search for covers
health-fetch-starting-search-details = Starting the search for details
health-fetch-open-library-asks-one-request = Open Library asks for one request a second, so this takes a while. Nothing changes until you review the details.
health-fetch-nothing-changes-until-you-review = Nothing changes until you review them.
# The end of the detail of a run that found nothing (HealthMissingNone.dc.html).
health-fetch-none-nothing-changed = Nothing in the library changed.
health-fetch-page-count = Page count
health-fetch-genres = Genres
health-fetch-published-date = Published date
health-fetch-no-source-knows-book = No source knows this book.
health-fetch-no-source-has-missing-fields = No source has the missing fields.
health-fetch-save-details = Save details

### The screen (HealthChecks.dc.html, HealthDuplicates.dc.html): crates/ryn-ui/src/health/screen.rs.

health-screen-saving = Saving
health-screen-merging = Combining
health-screen-fetching-a-cover = Fetching a cover
health-screen-adding-books = Adding books
health-screen-duplicates = Duplicates
health-screen-checks = Checks
health-screen-library-health = Clean up
health-screen-loading = Loading…
health-screen-fields-that-count = Fields that count
health-screen-ignore-for-this-book = Ignore for this book
# The button of an ignored finding: the finding shows among the findings of its check again.
health-screen-show-again = Show again
# The button of the toast after "Not duplicates": the books match again.
health-screen-undo = Undo
# After the name of a format in the sheet that merges duplicates. "one" is a file of that
# format: both books have a file of that format.
health-screen-both-books-have-one-choose = · both books have one. Choose the file to keep.
health-screen-files = Files
health-screen-the-kept-book-gets = The kept book gets
# Under "The kept book gets", if the other books have no reading data: the kept book gets
# only their files.
health-screen-no-reading-data-other-books = No reading data of the other books: only their files.
health-screen-status-progress-rating-review-kept = The status, the progress, the rating, and the review of the kept book stay.
# In place of the line above, if the kept book gets the progress of another book.
health-rules-status-rating-review-kept = The status, the rating, and the review of the kept book stay.
# The heading above the choice of the progress in the sheet that merges duplicates.
health-screen-progress = Progress
# Under that heading. $percent is the progress of the kept book with its sign: "0%".
health-rules-choose-progress = The kept book is at { $percent }, and another book is further. Choose the progress to keep.
# One progress of that choice. $percent has its sign: "59%". The line under it names the book:
# health-panel-from-the-kept-book, health-panel-from-the-other-book, or health-panel-from-book.
health-rules-progress-of-a-book = Progress: { $percent }
health-screen-compaction-frees-files-removed-book = The files of the removed book leave the disk when you click Free space in Settings › Libraries.
health-screen-cancel = Cancel
health-screen-merge = Combine
health-screen-nothing-to-change = Nothing to change.
health-screen-skip-all = Skip all
health-screen-not-duplicates = Not duplicates
health-screen-merge-2 = Combine copies…
health-screen-keep-this-book = Keep this book

### The sheet Fetch missing details: crates/ryn-ui/src/health/fetch_sheet.rs.

health-fetch-saving-the-details = Saving the details
health-fetch-review-details = Review details
health-fetch-stop = Stop
health-fetch-review-the-missing-details = Review the missing details

### The texts of crates/ryn-view/src/health/mod.rs with an argument. $shown is a count with
### a thousands separator.

health-rules-merged = Combined the copies of “{ $title }”.
health-rules-saved-changes = { $count ->
    [one] Saved 1 change.
   *[other] Saved { $count } changes.
}
# The toast after the review of "Add books".
health-rules-added-books = { $books ->
    [one] Added 1 book.
   *[other] Added { $books } books.
}
health-rules-added-files = { $files ->
    [one] Added 1 file to its book.
   *[other] Added { $files } files to their books.
}
# In place of health-rules-added-files, if the window shows another library now.
health-rules-added-files-to = { $files ->
    [one] Added 1 file to its book in { $library }.
   *[other] Added { $files } files to their books in { $library }.
}
health-rules-added-books-and-files = Added { $books ->
    [one] 1 book
   *[other] { $books } books
}, added { $files ->
    [one] 1 file to its book
   *[other] { $files } files to their books
}.
# The status of a book in the facts of a duplicate: "Reading · 40%".
health-rules-reading-percent = Reading · { $percent }%
health-rules-duplicates-first = These books look like the same book. Combine them into one, or mark them as not duplicates. The first { $shown } of { $total } groups show.
# The line of the findings of a check. The sentences after the first follow a space.
health-rules-books-no-value = { $count ->
    [one] 1 book has no value in a field that counts.
   *[other] { $shown } books have no value in a field that counts.
}
health-rules-findings = { $count ->
    [one] 1 finding.
   *[other] { $shown } findings.
}
# The number of findings that the user ignored with "Ignore for this book".
health-rules-ignored = { $shown } ignored.
# The button under the findings of a check that opens the findings that the user ignored
# (HealthChecksIgnored.dc.html). $shown is their number.
health-rules-show-ignored = Show { $shown } ignored
health-rules-no-taller-covers = { $count ->
    [one] 1 book has no taller cover.
   *[other] { $shown } books have no taller cover.
}
# Only the first findings of a long list show. $shown is a number of findings.
health-rules-first-show = The first { $shown } show.
health-rules-save-changes = { $count ->
    [one] Save 1 change
   *[other] Save { $count } changes
}
# The sheet that combines the copies of a book (it merges duplicates).
health-rules-merge-title = Combine { $count } copies
# $strength is the strength of the match (health-match-*); $others is the number of the
# other books.
health-rules-merge-line = { $title } · { $strength }. Choose the book to keep. It gets the files and the reading data of the other { $others ->
    [one] book, and the other book is removed
   *[other] books, and the other books are removed
}.
# The number of reads of the book (a noun): "1 read", "3 reads".
health-rules-reads-count = { $count ->
    [one] 1 read
   *[other] { $count } reads
}
health-rules-highlights-count = { $count ->
    [one] 1 highlight or note
   *[other] { $count } highlights and notes
}
# A file of a book: "1.2 MB · added 3 Oct 2026".
health-rules-file-added = { $size } · added { $date }
# The review of "Add books" for files that look like books of the library.
health-rules-review-title = { $count ->
    [one] 1 book looks like a book you have
   *[other] { $count } books look like books you have
}
# "is in": the app added the other books of "Add books" to the library already. $each is
# health-rules-choose-what-do-file or health-rules-choose-what-do-each-these.
health-rules-others-in = { $count ->
    [one] 1 other book is in. { $each }
   *[other] { $count } other books are in. { $each }
}
# Stands before the line of the review of "Add books" if the window shows another library than
# the library of the add (ImportDuplicatesOtherLibrary.dc.html). $library is its name.
health-rules-review-library = { $count ->
    [one] This file is for { $library }.
   *[other] These files are for { $library }.
}
health-rules-review-summary = { $adds } to add · { $skips } to skip
health-rules-add-files = { $count ->
    [one] Add 1 file
   *[other] Add { $count } files
}
health-rules-match-format = · { $format } · looks like a book you have:
health-rules-match-authors = by { $authors }
health-rules-match-line = { $formats } · added { $date }
health-rules-add-note = That book has an { $format } already, so this file cannot be added to it.

### The texts of crates/ryn-view/src/health/fetch.rs and panel.rs with an argument. A
### name that ends in "shown" is a count with a thousands separator.

# The headline while the run fetches: "Fetching missing details · 12 of 1,204 books".
health-fetch-running = Fetching missing details · { $done } of { $count ->
    [one] 1 book
   *[other] { $total } books
}
# The headline after the run: "Found 18 missing details for 7 of 12 books".
health-fetch-found = Found { $fields ->
    [one] 1 missing detail
   *[other] { $fields_shown } missing details
} for { $books } of { $looked ->
    [one] 1 book
   *[other] { $looked_shown } books
}
health-fetch-kept-not-found = No source knows { $count ->
    [one] 1 book
   *[other] { $shown } books
}.
health-fetch-kept-no-values = No source has the missing fields of { $count ->
    [one] 1 book
   *[other] { $shown } books
}.
health-fetch-kept-failed = The sources did not answer for { $count ->
    [one] 1 book
   *[other] { $shown } books
}.
health-fetch-none = { $count ->
    [one] No source has the missing details of this book.
   *[other] No source has the missing details of these { $shown } books.
}
# The headline of a run that found nothing because the sources failed for each book
# (HealthMissingNone.dc.html). The detail then gives the reason of each source.
health-fetch-none-failed = { $count ->
    [one] The sources did not answer for this book.
   *[other] The sources did not answer for these { $shown } books.
}
health-fetch-review-subtitle = { $fields ->
    [one] 1 missing detail
   *[other] { $fields_shown } missing details
} for { $books ->
    [one] 1 book
   *[other] { $books_shown } books
} · only the fields that the books have no value in. Nothing changes until you save.
# The warn line under a found cover of the review that is lower than the height of Small
# cover (HealthMissingReview.dc.html): "Lower than 870 pixels: Clean up lists it under
# Small cover."
health-fetch-small-cover = Lower than { $height } pixels: Clean up lists it under Small cover.
health-fetch-ticked = { $ticked } of { $count ->
    [one] 1 detail
   *[other] { $all } details
} ticked
health-fetch-save-count = { $count ->
    [one] Save 1 detail
   *[other] Save { $shown } details
}
# The toast after the review: "Saved 6 details."
health-fetch-saved = { $count ->
    [one] Saved 1 detail.
   *[other] Saved { $shown } details.
}
# The toast if not every detail was saved: $saved is health-fetch-saved.
health-fetch-saved-left-out = { $count ->
    [one] { $saved } 1 detail was not saved: the field already has a value.
   *[other] { $saved } { $shown } details were not saved: the fields already have a value.
}
# This sentence follows the toast if the file of a found cover is gone.
health-fetch-covers-gone = { $count ->
    [one] 1 cover could not be saved. Fetch it again.
   *[other] { $shown } covers could not be saved. Fetch them again.
}
# The note while the panel reads the files of the library.
health-panel-reading-files = Reading the files of the library: { $left } left.
# The note of the files that are not read yet, on the library of another device
# (HealthChecksNotRead.dc.html). $name is the device that holds the library, for example
# "Sid’s iMac": it reads the files when this panel opens there.
health-panel-files-not-read = { $count ->
    [one] 1 file is not read yet. The checks leave it out until this panel opens on { $name }.
   *[other] { $shown } files are not read yet. The checks leave them out until this panel opens on { $name }.
}
# The note of the files that are not read yet, on the library of a server without the app
# (ryn-server): it has no panel, and reads only the files that come in. Also on a library of
# this computer, for the files that did not read.
health-panel-files-not-read-headless = { $count ->
    [one] 1 file is not read yet. The checks leave it out.
   *[other] { $shown } files are not read yet. The checks leave them out.
}
# The number of books of a spelling of "Use one name".
health-panel-books = { $count ->
    [one] 1 book
   *[other] { $count } books
}
# The source of a file or of a progress in the sheet that merges duplicates, in a group of three
# or more.
health-panel-from-book = From “{ $title }”
# The error of the sheet that combines duplicates. core-health-merge-comic-and-text shows alone.
# `$reason` is one or more whole sentences: the list at reader-highlight-colour-not-saved.
health-not-merged = The books were not combined. { $reason }
# The error if Clean up fetches the cover of a book.
# `$reason` is one or more whole sentences: the list at reader-highlight-colour-not-saved, or
# another message of core.ftl.
health-cover-not-fetched = The cover was not fetched. { $reason }
# The error of the review of the details that Clean up found.
# `$reason` is one or more whole sentences: the list at reader-highlight-colour-not-saved, or
# another message of core.ftl.
health-fetch-not-loaded = The found details did not load. { $reason }
# The error of the check of the files of all books.
# `$reason` is one or more whole sentences: the list at reader-highlight-colour-not-saved, or
# another message of core.ftl.
health-files-not-checked = The files of the books were not checked. { $reason }
# The error if the user ignores a finding of Clean up, or shows it again.
# `$reason` is one or more whole sentences: the list at reader-highlight-colour-not-saved, or
# another message of core.ftl.
health-finding-not-changed = The list was not changed. { $reason }
# The error if the user marks two books as different books, or takes that mark back.
# `$reason` is one or more whole sentences: the list at reader-highlight-colour-not-saved, or
# another message of core.ftl.
health-mark-not-changed = { -brand-name } could not save whether these books are duplicates. { $reason }
# The error of the screen "Clean up" (health-screen-library-health).
# `$reason` is one or more whole sentences: the list at reader-highlight-colour-not-saved, or
# another message of core.ftl.
health-not-loaded = Clean up did not load. { $reason }
# The error of the preview of a fix in Clean up.
# `$reason` is one or more whole sentences: the list at reader-highlight-colour-not-saved, or
# another message of core.ftl.
health-preview-not-loaded = The preview of the change did not load. { $reason }
# The error if Clean up searches for the details of books.
# `$reason` is one or more whole sentences: the list at reader-highlight-colour-not-saved, or
# another message of core.ftl.
health-search-not-started = The search did not start. { $reason }
# The error of a search for details that stopped. It can have found details before.
# `$reason` is one or more whole sentences: the list at reader-highlight-colour-not-saved, or
# another message of core.ftl.
health-fetch-details-stopped = The search for details stopped. { $reason }
