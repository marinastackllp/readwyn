## The import of books: "Add books", a drop of files on the window, and Import from
## calibre. crates/ryn-view/src/import/, crates/ryn-ui/src/import/, and the boards
## Import*.dc.html, LibraryDrop*.dc.html, and LibraryAdded.dc.html of design/quire/.

### "Add books".

# The button of the file dialog of "Add books".
import-add-prompt = Add
# The status while the app adds the books.
import-adding-books = Adding books
# The line of the busy toast while "Add books" reads a file (`LibraryAddProgress.dc.html`):
# $current is the number of the file in work, and $total is the number of files.
import-adding-progress = Adding book { $current } of { $total }
# The line of the busy toast while "Add books" converts a file to EPUB 3.
import-converting-progress = Converting book { $current } of { $total } to EPUB 3
# The line of the busy toast while "Add books" sends a file to the server of another Mac.
import-uploading-progress = Uploading book { $current } of { $total }
# The toast after "Add books" or a drop. Other sentences follow it: "Added 2 books to
# Home. 1 file skipped."
import-added = { $count ->
    [0] No books added.
    [one] Added 1 book.
   *[other] Added { $count } books.
}
import-added-to = { $count ->
    [0] No books added.
    [one] Added 1 book to { $library }.
   *[other] Added { $count } books to { $library }.
}
import-files-skipped = { $count ->
    [one] 1 file skipped.
   *[other] { $count } files skipped.
}
import-already = { $count } already in the library.
# A comic archive without a page image.
import-no-pages = Skipped “{ $name }”: it has no page images.
# The reason is a sentence of the importer.
import-failed = { $name } failed: { $reason }
import-more-failed = { $count } more failed.
# The end of "Add books" or of an import from an e-reader, if the window shows another library then,
# so no review of these files opens.
import-not-reviewed = { $count ->
    [one] 1 file looks like a book you have, so it was not added.
   *[other] { $count } files look like books you have, so they were not added.
}
# A library without a name, in the message of a finished import: the $library of
# library-imported, library-import-stopped, and library-compacted. It takes the place of the
# name of the library in these sentences.
import-the-library = the library

### The overlay of a drop.

import-drop-accepted = { -brand-name } adds EPUB, MOBI, AZW3, PDF and OEB files and CBZ, CB7 and CBT comics, and converts MOBI, AZW3, PDF and OEB to EPUB 3.
import-drop-unsaved = Save or cancel your changes first
import-drop-no-library = Open a library to add books
import-drop-no-library-note = Create a library or import one from calibre first.
import-drop-cant-add = { -brand-name } can’t add these files
import-drop-cant-add-books = { $system ->
    [mac] This Mac can’t add books
   *[other] This computer can’t add books
}
# The name is the name of the other device.
import-drop-needs-admin = Adding books needs the Admin level on { $name }.
# The title of a drop that adds books: "Drop to add 3 books to Home".
import-drop-add = Drop to add { $count ->
    [one] 1 book
   *[other] { $count } books
} to { $library }
# Before import-drop-accepted.
import-drop-skipped = { $count ->
    [one] 1 file is skipped.
   *[other] { $count } files are skipped.
}
# The note of a drop that adds books. "files" is the count of the dropped files.
import-drop-details = { $files ->
    [one] { -brand-name } reads its details.
   *[other] { -brand-name } reads their details.
}
# "formats" names the formats that the app converts: "MOBI", "MOBI and AZW3".
import-drop-details-converts = { $files ->
    [one] { -brand-name } reads its details and converts { $formats } to EPUB 3.
   *[other] { -brand-name } reads their details and converts { $formats } to EPUB 3.
}
# The last two formats of a list: "MOBI, AZW3 and PDF".
import-drop-list-and = { $rest } and { $last }
# The kind of a file of the list that the app skips.
import-drop-row-skipped = Skipped
import-drop-folder = Folder
import-drop-file = File
# The files after the first rows of the list: "and 7 more".
import-drop-more = and { $count } more

### Import from calibre.

import-title = Import from calibre
import-subtitle = { -brand-name } copies your calibre library once. calibre stays exactly as it is.
# The labels of the fields.
import-field-source = calibre library
import-field-into = Import into
import-field-keeps = What comes over
# What comes over, for a screen reader, as one line with its items apart: "What comes
# over: Book files and covers, Book IDs and identifiers".
import-keeps-spoken = What comes over: { $items }
import-keeps-and = { $all }, { $item }
# What comes over and the notice under it, for a screen reader, in sentences: "What comes
# over: Book files and covers, Ratings and reviews. The time shows after you choose the
# library. You can keep using Readwyn while it runs." "keeps" is a text of
# import-keeps-spoken, "time" a text of import-time-after-choose or of the time of the
# import, and "using" a text of import-keep-using.
import-sheet-spoken = { $keeps }. { $time } { $using }
# What comes over from calibre.
import-keep-details = Titles, authors, series, and tags
import-keep-files = Book files and covers
import-keep-ids = Book IDs and identifiers
import-keep-ratings = Ratings and reviews
import-keep-kobo = Kobo reading data
import-keep-goodreads = Goodreads shelves and dates
import-keep-converted = MOBI, AZW3 and PDF converted to EPUB 3
import-choose = Choose…
# The name of "Choose…" for a screen reader: "Choose…" alone did not say what it chose.
import-choose-name = Choose another calibre library…
# The description of "Choose…" for a screen reader: the folder of the calibre library now.
import-choose-spoken = The calibre library now: { $folder }
# The end of the scan for a screen reader: "Found 8 books, 43 KB in /home/ann/Calibre Library".
import-scan-spoken = { $line } in { $folder }
# The end of a scan that gave the new library another name, for a screen reader: "Found 8
# books, 43 KB in /home/ann/Old Calibre. The new library is now named Old Calibre."
import-scan-renamed-spoken = { $found }. The new library is now named { $name }.
# The button of the folder dialog.
import-choose-prompt = Choose
# The line under the field of the calibre library while the app scans the chosen folder.
# "Reading" means that the app reads the folder, not that the user reads a book.
import-reading = Reading the library…
import-new-library = A new library
# The row of a new library for a screen reader while no other library can take the import:
# the only target, around the field of its name, and no choice.
import-into-new-spoken = Import into a new library
import-name-placeholder = Library name
# A library without books, in the list of the libraries.
import-empty = Empty
# The choice of an empty library, for a screen reader: "My library, empty".
import-into-empty-spoken = { $name }, empty
# The choice of a library with books, for a screen reader: its name and its count of books
# (format-books of format.ftl). "Home, 412 books".
import-into-library-spoken = { $name }, { $books }
# The place of a choice of "Import into", for a screen reader: "1 of 2". Orca 46 says the
# place of a radio button only on Where Am I.
import-into-place-spoken = { $index } of { $count }
# What comes over into a library that has books, in place of import-keep-ids: the books
# get new IDs there (ImportIntoLibrary.dc.html).
import-keep-identifiers = Identifiers
# The label of the list of the books of the calibre library, for a library that has books.
import-field-books = Books
# While the app compares the books of the calibre library with the books of the library.
import-books-comparing = Looking for the books that { $library } has…
# Under the label "Books". "new" counts the books of the calibre library that the library
# does not have: they are first in the list, ticked.
import-books-new = { $new ->
    [0] { $library } has every book of this calibre library.
    [one] 1 book is not in { $library } yet.
   *[other] { $new } books are not in { $library } yet.
}
# After import-books-new, if the library has some of the books: they are at the end of the
# list, not ticked.
import-books-have-note = Tick a book at the end to import another copy.
# The heading of the books that the library has, at the end of the list: "Already in Home
# library · 2".
import-books-have = Already in { $library } · { $count }
# The notice under the fields, before the user chooses the library. "The time" is the time
# that the import will take. After the choice, the notice says "About 15 minutes for this
# library."
import-time-after-choose = The time shows after you choose the library.
import-keep-using = You can keep using { -brand-name } while it runs. Books show up as they arrive.
import-cancel = Cancel
# The status while the app starts the import.
import-starting = Starting the import
# A live status for a screen reader when the import started and the window shows the
# library that the books go into, another library than before. The switch was silent.
import-window-shows-library = The window now shows the library that the books go into.
# In the App Sandbox, before the user picks the folder. "default" is the folder where
# the file dialog opens.
import-sandbox-choose = Choose the folder of your calibre library.
import-sandbox-note = { $system ->
    [mac] { -brand-name } can open only a folder that you pick. Finder opens at { $default }.
   *[other] { -brand-name } can open only a folder that you pick. The folder dialog opens at { $default }.
}
import-sandbox-button = Choose calibre library…

### Import from an e-reader: crates/ryn-view/src/import/device.rs, and the boards
### ImportDevice*.dc.html and WelcomeDevice.dc.html. "device" is the name of the e-reader:
### "Kobo Clara 2E".

# The title of the sheet, and the way on the welcome page.
import-device-title = Import from { $device }
# The item of the menu of "Add books".
import-device-menu = Import from { $device }…
# The line under import-device-title on the welcome page.
import-device-welcome-line = Copies its books into this library. The e-reader stays as it is.
import-device-subtitle = { -brand-name } copies the books. The e-reader stays as it is.
# The label of the list.
import-device-books = Books
# While the app reads the list of the books from the e-reader.
import-device-reading = Reading the e-reader…
# Under the label "Books": the count of the books that the library does not have.
import-device-new = { $count ->
    [one] 1 book on the e-reader is not in { $library }.
   *[other] { $count } books on the e-reader are not in { $library }.
}
# After import-device-new, if the library has some of the books.
import-device-have = { $count ->
    [one] 1 more is in it already.
   *[other] { $count } more are in it already.
}
# The check box that ticks every book, or none.
import-device-all = All books
# At the right of import-device-all: "3 of 4 chosen".
import-device-chosen = { $chosen } of { $total } chosen
# The heading over the books that cannot come in, with their count.
import-device-cannot = These books cannot come in · { $count }
# Why a book cannot come in, at the right of its row.
import-device-protected = Has copy protection
import-device-needs-password = Needs a password
import-device-cloud = Only in the cloud, not on the e-reader
# "format" is the extension of the file: "TXT".
import-device-format = { -brand-name } does not read { $format } files
import-device-gone = Its file is gone from the e-reader
import-device-damaged = Its file is damaged
# How far the user read a book on the e-reader, after its size: "1.1 MB · 62% read".
import-device-read = { $percent } read
import-device-finished = finished
import-device-not-opened = not opened
# A row for a screen reader, after its title: "by Jane Austen. 1.1 MB, 62% read". "facts"
# also holds a reason: "by Andy Weir. Has copy protection".
import-device-row-spoken = by { $author }. { $facts }
# The notice under the list, and under it, when the sheet offers books.
import-device-sync = Your progress, highlights, and notes come with a sync.
import-device-sync-offer = When the books are in, { -brand-name } offers it.
# The sheet when the library has every book of the e-reader.
import-device-none = Every book on { $device } is in { $library } already.
# The sheet when the e-reader has no book.
import-device-no-books = There are no books on { $device }.
import-device-cancel = Cancel
import-device-done = Done
# The title of the import in the sidebar while it runs.
import-device-running = Importing from { $device }
# The notice in the library while the import runs, under its bar.
import-device-note = Keep { $device } connected. You can read while the import runs.
# The notice after the import. "books" is a count: "10 books".
import-device-imported = Imported { $books } from { $device } into { $library }.
import-device-imported-none = No new books came in from { $device }.
import-device-left-out = { $count ->
    [one] 1 book did not come in.
   *[other] { $count } books did not come in.
}
# A book that did not come in, and why, under import-device-left-out.
import-device-why-protected = { $title }: has copy protection
import-device-why-needs-password = { $title }: needs a password
import-device-why-cloud = { $title }: only in the cloud, not on the e-reader
import-device-why-format = { $title }: { -brand-name } does not read { $format } files
import-device-why-gone = { $title }: its file is gone from the e-reader
import-device-why-damaged = { $title }: the file is damaged
import-device-more = { $count ->
    [one] 1 more book did not come in.
   *[other] { $count } more books did not come in.
}
# The buttons of the notice.
import-device-show = Show the new books
import-device-bring = Bring progress and highlights…
# The notice after a fault. The message of the fault follows import-device-stopped, for
# example "The disk is full. Make space on the disk, then try again."
import-device-unplugged = The import stopped: the e-reader was disconnected.
import-device-stopped = The import stopped.
import-device-connect-again = { $done } of { $books } are in { $library }. Connect the e-reader and import again to bring the rest.
import-device-again = { $done } of { $books } are in { $library }. Import again to bring the rest.

### "Import from Goodreads": crates/ryn-view/src/sync/service_review.rs,
### crates/ryn-ui/src/sync/goodreads_import.rs, and the boards ImportGoodreads*.dc.html.

# The title of the sheet before the import and in its review.
import-goodreads-title = Import from Goodreads
# The line under the title before a file (`ImportGoodreads.dc.html`).
import-goodreads-subtitle = Your shelves, ratings, reviews, and dates read, from a Goodreads export.
# The steps of the sheet. $books and $export are import-goodreads-my-books and
# import-goodreads-import-and-export: the names of the pages of goodreads.com, in bold.
import-goodreads-step-open = On goodreads.com, open { $books }, then { $export }.
# The name of a page of goodreads.com. Goodreads shows it in English.
import-goodreads-my-books = My Books
# The name of a page of goodreads.com. Goodreads shows it in English.
import-goodreads-import-and-export = Import and export
# $button is import-goodreads-export-library, in bold.
import-goodreads-step-export = Click { $button }. When the export is ready, download it.
# The name of a button of goodreads.com. Goodreads shows it in English.
import-goodreads-export-library = Export Library
# $file is the name of the file of the export, goodreads_library_export.csv.
import-goodreads-step-choose = Choose the file here. Its name is { $file }.
# The notice under the steps: the import adds no book.
import-goodreads-notice = Only books that { $library } already has change.
import-goodreads-notice-note = You see each change first. Reviews come in whole, also the long ones.
# The button of the sheet, and the button of the file dialog.
import-goodreads-choose = Choose file…
import-goodreads-prompt = Choose
# The chosen file did not read, and no fault of the computer tells why.
import-goodreads-not-read = { -brand-name } could not read this file. Choose the file that Export Library gives.
# The chosen file is larger than the app reads. $size is the limit in MB.
import-goodreads-too-large = This file is too large for an import: { -brand-name } reads up to { $size } MB. Nothing was imported. Split the file, then import each part.
# The chosen file is not text.
import-goodreads-not-text = This file is not a Goodreads library export: it is not a text file. Choose the file that Export Library gives.
# The body of the sheet while the app reads the file and finds its books.
import-goodreads-reading = Reading the export…
import-goodreads-reading-note = { -brand-name } finds each book of the export in { $library }.
# The line under the title of the review (`ImportGoodreadsReview.dc.html`). $file is the
# name of the file.
import-goodreads-review-subtitle = { $file } · tick the changes to import. Nothing changes until you import.
# The words after the changes of a book: how the export found the book in the library.
import-goodreads-found-by-id = found by Goodreads ID
import-goodreads-found-by-isbn = found by ISBN
import-goodreads-found-by-title = found by title and author
# The note under the whole text of a review of which the library has only the start: a
# sync with Goodreads gives only the first 300 characters of a review.
import-goodreads-whole-review = The whole review, { $length } characters. { $library } has its first { $start }: a sync with Goodreads gives no more.
# The note under the changes that tick together: the status and its date read, a review
# and its spoiler flag.
import-goodreads-linked = These come in together.
# The button of the review.
import-goodreads-import-changes = { $count ->
    [one] Import 1 change
   *[other] Import { $count } changes
}
# The button of the review while the app reads the export.
import-goodreads-import = Import
# The button of the review while the import runs.
import-goodreads-importing = Importing…
# The group of the books of the export that the import does not change, with the words
# after its heading: "Not imported · 3 books of the export".
import-goodreads-not-imported = Not imported
import-goodreads-not-imported-tail = { " " }· { $count ->
    [one] 1 book of the export
   *[other] { $count } books of the export
}
# Why a book of the export is not imported.
import-goodreads-not-in-library = Not in { $library }
import-goodreads-several-books = Matches { $count } books in { $library }
# The reason of a row whose book another row of the export (another edition) already matched.
import-goodreads-another-edition = Another edition in the export has this book
# The line under the changes: the books of the export that the library has with each value.
import-goodreads-same = { $count ->
    [one] 1 other book of the export is the same in { $library }.
   *[other] { $count } other books of the export are the same in { $library }.
}
# The review has no change (`ImportGoodreadsNothing.dc.html`).
import-goodreads-nothing = Nothing to import
# The note under import-goodreads-nothing, if some books are not imported.
import-goodreads-nothing-other-same = { $count ->
    [one] The other book of the export is the same in { $library }.
   *[other] The other { $count } books of the export are the same in { $library }.
}
# The note under import-goodreads-nothing, if each book of the export is the same.
import-goodreads-nothing-all-same = { $count ->
    [one] The book of the export is the same in { $library }.
   *[other] The { $count } books of the export are the same in { $library }.
}
# The note under import-goodreads-nothing, if no book of the export is in the library.
import-goodreads-nothing-none = No book of the export is in { $library }.
# The note under import-goodreads-nothing, if the library has a book of the export that is not
# imported. The list is import-goodreads-not-imported, with the reason of each book.
import-goodreads-nothing-reasons = No book of the export can be imported into { $library }. The list gives the reasons.
# The summary of the import (`ImportGoodreadsDone.dc.html`).
import-goodreads-done-title = Imported from Goodreads
import-goodreads-done-changed = { $count ->
    [one] Changed 1 book in { $library }
   *[other] Changed { $count } books in { $library }
}
import-goodreads-done-nothing = Nothing changed in { $library }.
# The words after the heading "Left out" of the summary.
import-goodreads-done-didnt-come = { " " }· these didn’t come in
# A change of the summary that the user did not tick.
import-goodreads-left-unticked = Not ticked.
# A notice after an import whose sheet closed (a switch of the library).
import-goodreads-state-imported = { $count ->
    [one] Imported the changes of 1 book from Goodreads.
   *[other] Imported the changes of { $count } books from Goodreads.
}
# The error of the list of the books on an e-reader.
# `$reason` is one or more whole sentences: the list at reader-highlight-colour-not-saved, or
# another message of core.ftl.
import-device-not-loaded = The books of the device did not load. { $reason }
# The error of the import of a Goodreads export.
# `$reason` is one or more whole sentences: the list at reader-highlight-colour-not-saved, or
# another message of core.ftl.
import-goodreads-not-complete = The import from Goodreads did not complete. { $reason }
# The error of the import from calibre as it reads the chosen library.
# `$reason` is one or more whole sentences: the list at reader-highlight-colour-not-saved, or
# another message of core.ftl.
import-library-not-read = The calibre library was not read. { $reason }
# The error of the import from calibre as it looks for books that the library has.
# `$reason` is one or more whole sentences: the list at reader-highlight-colour-not-saved, or
# another message of core.ftl.
import-not-compared = The books were not compared with the library. { $reason }
# The error of the button that starts the import from calibre.
# `$reason` is one or more whole sentences: the list at reader-highlight-colour-not-saved, or
# another message of core.ftl.
import-not-started = The import did not start. { $reason }
# The error of the button that stops the import from calibre.
# `$reason` is one or more whole sentences: the list at reader-highlight-colour-not-saved, or
# another message of core.ftl.
import-not-stopped = The import was not stopped. { $reason }
