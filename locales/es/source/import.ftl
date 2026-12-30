import-add-prompt = Add
import-adding-books = Adding books
import-adding-progress = Adding book { $current } of { $total }
import-converting-progress = Converting book { $current } of { $total } to EPUB 3
import-uploading-progress = Uploading book { $current } of { $total }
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
import-no-pages = Skipped “{ $name }”: it has no page images.
import-failed = { $name } failed: { $reason }
import-more-failed = { $count } more failed.
import-not-reviewed = { $count ->
    [one] 1 file looks like a book you have, so it was not added.
   *[other] { $count } files look like books you have, so they were not added.
}
import-the-library = the library

import-drop-accepted = { -brand-name } adds EPUB, MOBI, AZW3, PDF and OEB files and CBZ, CB7 and CBT comics, and converts MOBI, AZW3, PDF and OEB to EPUB 3.
import-drop-unsaved = Save or cancel your changes first
import-drop-no-library = Open a library to add books
import-drop-no-library-note = Create a library or import one from calibre first.
import-drop-cant-add = { -brand-name } can’t add these files
import-drop-cant-add-books = { $system ->
    [mac] This Mac can’t add books
   *[other] This computer can’t add books
}
import-drop-needs-admin = Adding books needs the Admin level on { $name }.
import-drop-add = Drop to add { $count ->
    [one] 1 book
   *[other] { $count } books
} to { $library }
import-drop-skipped = { $count ->
    [one] 1 file is skipped.
   *[other] { $count } files are skipped.
}
import-drop-details = { $files ->
    [one] { -brand-name } reads its details.
   *[other] { -brand-name } reads their details.
}
import-drop-details-converts = { $files ->
    [one] { -brand-name } reads its details and converts { $formats } to EPUB 3.
   *[other] { -brand-name } reads their details and converts { $formats } to EPUB 3.
}
import-drop-list-and = { $rest } and { $last }
import-drop-row-skipped = Skipped
import-drop-folder = Folder
import-drop-file = File
import-drop-more = and { $count } more

import-title = Import from calibre
import-subtitle = { -brand-name } copies your calibre library once. calibre stays exactly as it is.
import-field-source = calibre library
import-field-into = Import into
import-field-keeps = What comes over
import-keeps-spoken = What comes over: { $items }
import-keeps-and = { $all }, { $item }
import-sheet-spoken = { $keeps }. { $time } { $using }
import-keep-details = Titles, authors, series, and tags
import-keep-files = Book files and covers
import-keep-ids = Book IDs and identifiers
import-keep-ratings = Ratings and reviews
import-keep-kobo = Kobo reading data
import-keep-goodreads = Goodreads shelves and dates
import-keep-converted = MOBI, AZW3 and PDF converted to EPUB 3
import-choose = Choose…
import-choose-name = Choose another calibre library…
import-choose-spoken = The calibre library now: { $folder }
import-scan-spoken = { $line } in { $folder }
import-scan-renamed-spoken = { $found }. The new library is now named { $name }.
import-choose-prompt = Choose
import-reading = Reading the library…
import-new-library = A new library
import-into-new-spoken = Import into a new library
import-name-placeholder = Library name
import-empty = Empty
import-into-empty-spoken = { $name }, empty
import-into-library-spoken = { $name }, { $books }
import-into-place-spoken = { $index } of { $count }
import-keep-identifiers = Identifiers
import-field-books = Books
import-books-comparing = Looking for the books that { $library } has…
import-books-new = { $new ->
    [0] { $library } has every book of this calibre library.
    [one] 1 book is not in { $library } yet.
   *[other] { $new } books are not in { $library } yet.
}
import-books-have-note = Tick a book at the end to import another copy.
import-books-have = Already in { $library } · { $count }
import-time-after-choose = The time shows after you choose the library.
import-keep-using = You can keep using { -brand-name } while it runs. Books show up as they arrive.
import-cancel = Cancel
import-starting = Starting the import
import-window-shows-library = The window now shows the library that the books go into.
import-sandbox-choose = Choose the folder of your calibre library.
import-sandbox-note = { $system ->
    [mac] { -brand-name } can open only a folder that you pick. Finder opens at { $default }.
   *[other] { -brand-name } can open only a folder that you pick. The folder dialog opens at { $default }.
}
import-sandbox-button = Choose calibre library…

import-device-title = Import from { $device }
import-device-menu = Import from { $device }…
import-device-welcome-line = Copies its books into this library. The e-reader stays as it is.
import-device-subtitle = { -brand-name } copies the books. The e-reader stays as it is.
import-device-books = Books
import-device-reading = Reading the e-reader…
import-device-new = { $count ->
    [one] 1 book on the e-reader is not in { $library }.
   *[other] { $count } books on the e-reader are not in { $library }.
}
import-device-have = { $count ->
    [one] 1 more is in it already.
   *[other] { $count } more are in it already.
}
import-device-all = All books
import-device-chosen = { $chosen } of { $total } chosen
import-device-cannot = These books cannot come in · { $count }
import-device-protected = Has copy protection
import-device-needs-password = Needs a password
import-device-cloud = Only in the cloud, not on the e-reader
import-device-format = { -brand-name } does not read { $format } files
import-device-gone = Its file is gone from the e-reader
import-device-damaged = Its file is damaged
import-device-read = { $percent } read
import-device-finished = finished
import-device-not-opened = not opened
import-device-row-spoken = by { $author }. { $facts }
import-device-sync = Your progress, highlights, and notes come with a sync.
import-device-sync-offer = When the books are in, { -brand-name } offers it.
import-device-none = Every book on { $device } is in { $library } already.
import-device-no-books = There are no books on { $device }.
import-device-cancel = Cancel
import-device-done = Done
import-device-running = Importing from { $device }
import-device-note = Keep { $device } connected. You can read while the import runs.
import-device-imported = Imported { $books } from { $device } into { $library }.
import-device-imported-none = No new books came in from { $device }.
import-device-left-out = { $count ->
    [one] 1 book did not come in.
   *[other] { $count } books did not come in.
}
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
import-device-show = Show the new books
import-device-bring = Bring progress and highlights…
import-device-unplugged = The import stopped: the e-reader was disconnected.
import-device-stopped = The import stopped.
import-device-connect-again = { $done } of { $books } are in { $library }. Connect the e-reader and import again to bring the rest.
import-device-again = { $done } of { $books } are in { $library }. Import again to bring the rest.

import-goodreads-title = Import from Goodreads
import-goodreads-subtitle = Your shelves, ratings, reviews, and dates read, from a Goodreads export.
import-goodreads-step-open = On goodreads.com, open { $books }, then { $export }.
import-goodreads-my-books = My Books
import-goodreads-import-and-export = Import and export
import-goodreads-step-export = Click { $button }. When the export is ready, download it.
import-goodreads-export-library = Export Library
import-goodreads-step-choose = Choose the file here. Its name is { $file }.
import-goodreads-notice = Only books that { $library } already has change.
import-goodreads-notice-note = You see each change first. Reviews come in whole, also the long ones.
import-goodreads-choose = Choose file…
import-goodreads-prompt = Choose
import-goodreads-not-read = { -brand-name } could not read this file. Choose the file that Export Library gives.
import-goodreads-too-large = This file is too large for an import: { -brand-name } reads up to { $size } MB. Nothing was imported. Split the file, then import each part.
import-goodreads-not-text = This file is not a Goodreads library export: it is not a text file. Choose the file that Export Library gives.
import-goodreads-reading = Reading the export…
import-goodreads-reading-note = { -brand-name } finds each book of the export in { $library }.
import-goodreads-review-subtitle = { $file } · tick the changes to import. Nothing changes until you import.
import-goodreads-found-by-id = found by Goodreads ID
import-goodreads-found-by-isbn = found by ISBN
import-goodreads-found-by-title = found by title and author
import-goodreads-whole-review = The whole review, { $length } characters. { $library } has its first { $start }: a sync with Goodreads gives no more.
import-goodreads-linked = These come in together.
import-goodreads-import-changes = { $count ->
    [one] Import 1 change
   *[other] Import { $count } changes
}
import-goodreads-import = Import
import-goodreads-importing = Importing…
import-goodreads-not-imported = Not imported
import-goodreads-not-imported-tail = { " " }· { $count ->
    [one] 1 book of the export
   *[other] { $count } books of the export
}
import-goodreads-not-in-library = Not in { $library }
import-goodreads-several-books = Matches { $count } books in { $library }
import-goodreads-another-edition = Another edition in the export has this book
import-goodreads-same = { $count ->
    [one] 1 other book of the export is the same in { $library }.
   *[other] { $count } other books of the export are the same in { $library }.
}
import-goodreads-nothing = Nothing to import
import-goodreads-nothing-other-same = { $count ->
    [one] The other book of the export is the same in { $library }.
   *[other] The other { $count } books of the export are the same in { $library }.
}
import-goodreads-nothing-all-same = { $count ->
    [one] The book of the export is the same in { $library }.
   *[other] The { $count } books of the export are the same in { $library }.
}
import-goodreads-nothing-none = No book of the export is in { $library }.
import-goodreads-nothing-reasons = No book of the export can be imported into { $library }. The list gives the reasons.
import-goodreads-done-title = Imported from Goodreads
import-goodreads-done-changed = { $count ->
    [one] Changed 1 book in { $library }
   *[other] Changed { $count } books in { $library }
}
import-goodreads-done-nothing = Nothing changed in { $library }.
import-goodreads-done-didnt-come = { " " }· these didn’t come in
import-goodreads-left-unticked = Not ticked.
import-goodreads-state-imported = { $count ->
    [one] Imported the changes of 1 book from Goodreads.
   *[other] Imported the changes of { $count } books from Goodreads.
}
import-device-not-loaded = The books of the device did not load. { $reason }
import-goodreads-not-complete = The import from Goodreads did not complete. { $reason }
import-library-not-read = The calibre library was not read. { $reason }
import-not-compared = The books were not compared with the library. { $reason }
import-not-started = The import did not start. { $reason }
import-not-stopped = The import was not stopped. { $reason }
