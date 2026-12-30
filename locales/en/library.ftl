## The library: crates/ryn-view/src/library/, crates/ryn-ui/src/library/, the line of the
## filter of crates/ryn-view/src/state.rs, and the boards Library*.dc.html of
## design/quire/. "shown" is a count with a group separator.

library-title = Library
library-add-books = Add books
# The tooltip and the name for a screen reader of the small arrow beside "Add books": it
# opens a menu with each way to add books (LibraryAddMenu.dc.html).
library-add-books-more = More ways to add books
# The first item of the menu of the arrow of "Add books": the dialog to choose book files.
library-add-choose-files = Choose files…
# The second item of the menu of the arrow of "Add books": the sheet "Import from calibre".
library-add-import-calibre = Import from calibre…
# The third item of the menu of the arrow of "Add books": the sheet "Import from Goodreads".
library-add-import-goodreads = Import from Goodreads…
# The last item of the menu of the arrow of "Add books", and the last way of the welcome page: it
# opens the page of a source of books, not a dialog, so it has no "…". $source is its name,
# "Readwyn Classics".
library-browse-source = Browse { $source }
# The first item of the menu of a book that a right click opens in the library: it opens
# the page of the book (LibraryBookMenu.dc.html). The other items are the main button of
# the page and the items of its "…" menu.
library-menu-open = Open
library-loading = Loading…
# The button of the 3D library, for a screen reader.
library-enter-3d = Enter the 3D library
library-try-again = Try again
library-empty = No books match.
library-empty-on-device = No book of this list is on the device.

### The toolbar, the sort, and the layout.

library-filter = Filter
# The Filter button for a screen reader, with the count of its badge: "Filter, 1 filter
# on". The bare badge, "Filter 1", did not say what it counted.
library-filter-spoken = { $count ->
    [0] Filter
    [one] Filter, 1 filter on
   *[other] Filter, { $count } filters on
}
# The description of the Filter button, for a screen reader: what its panel holds. The
# shelves and the smart shelves are listed and made only there.
library-filter-description = Shelves and smart shelves, genres, tags, authors, series, languages and formats
# The button of the sort: "Sort: Date added". The key is a name of the sort.
library-sort-button = Sort: { $key }
library-sort-by = Sort by
library-sort-newest = Newest first
library-sort-oldest = Oldest first
# The two orders of the sort Percent read: the books with the highest percent read come
# first, or the books with the lowest. Not how many times a book was read.
library-sort-most-read = Most read first
library-sort-least-read = Least read first
# The two orders of the sort Rating: the books with the highest rating come first, or the
# books with the lowest.
library-sort-highest = Highest first
library-sort-lowest = Lowest first
library-sort-z-a = Z to A
library-sort-a-z = A to Z
# The line beside Filter, Sort, and the view buttons right after an add: the new books
# show first (LibraryAdded.dc.html).
library-sorted-default = Sorted by date added, newest first
library-group-series = Group series
library-group-series-line = One tile for each series
library-layout-grid = Grid
library-layout-list = List
# The status tabs, and the name of their row for a screen reader.
library-status-tabs = Reading status
library-tab-all = All
library-tab-reading = Reading
library-tab-next-up = Next up
library-tab-to-read = To read
library-tab-read = Read
library-tab-did-not-finish = Did not finish
# A status tab for a screen reader, with the count of its books: "All, 21 books". A bare
# count after the name sounded like a page ("All 1 page tab"). With filters on, the tab
# counts only the books of the filters: "All, 5 books with the filters".
library-status-tab-spoken = { $label }, { $books }
library-status-tab-spoken-filtered = { $label }, { $books } with the filters
# The tabs of the library of another device.
library-offline-all = All
library-offline-only = Available offline
# The columns of the list.
library-column-title = Title
library-column-author = Author
library-column-status = Status
library-column-progress = Progress
library-column-rating = Rating
library-column-last-read = Last read
library-column-added = Added
# The description of a column that sorts, for a screen reader: the column "Rating" with
# "sorted, highest first".
library-column-sorted = sorted, { $order }
# The name of the row of Grid and List, for a screen reader.
library-layout-tabs = View
# The description of the sort button: its menu also holds Group series. One sentence: two
# parts joined with "and" did not read as a sentence.
library-sort-description = Chooses the order of the books, and whether the books of a series show as one group

### What a screen reader says of a book of the grid and of the list, after its name
### (ryn_view::library::book_description): "4 of 5 stars, Comic, in Tamil".

# The status of a book without a status, in its name: "Emma, by Jane Austen, no reading
# status". A bare "No status" did not say which status, and sounded like the name of
# another button.
library-book-no-status = no reading status
# The language of a book: "in Tamil".
library-book-language = in { $language }
library-book-comic = Comic
# The series of a book and its number in it: "number 2 in the series Dickens Novels".
# "Dune, book 3" sounded like the book Dune, and "book" also counted the books shown.
library-book-series = number { $number } in the series { $series }
# The facts of a book one after the other: "No status, Comic".
library-book-facts-and = { $facts }, { $fact }
# The status of a book in its name, after its authors, with the word that says that it
# is a status: "Walden, by Henry David Thoreau, status Next up". A status alone after the
# authors sounded like a part of the title.
library-book-spoken-status = { $book }, status { $status }
# A book of the grid or of the list that is in the selection, first in its description.
# Orca says no selected state for a push button.
library-book-selected = selected
# The place of a book among the items that show, in its description: "position 1 of
# 21". Orca says the place of a push button only on Where Am I. "1 of 21 books shown"
# sounded like a count of the filters, and with "Group series" a series is one item of
# several books.
library-book-place = position { $index } of { $count }
# A series of the grid or of the list, in its description: the books of the series that
# show, and how many the series has: "2 of its 3 books here". Its name says that it is a
# series.
library-book-series-group = { $books } of its { $size ->
    [one] { $size } book
   *[other] { $size } books
} here
# A series whose numbers say no size: "2 books".
library-book-series-group-books = { $books }
# The books of a series that the reader finished, after its count: "2 of its 3 books
# here, 1 read".
library-book-series-group-read = { $group }, { $read } read
# A book of another computer that is kept on this computer, in its description.
library-book-kept = available offline
# A book of another computer that this computer does not keep, in its description: the
# name of that computer, "only on readwyn-robots".
library-book-only-on = only on { $device }
# The audiobook of a book, in its description: while it is being made, and once it is
# ready.
library-book-audiobook-making = audiobook being made
library-book-audiobook-ready = audiobook ready
# What Return does on a book of the grid or of the list, last in its description: it opens
# the page of the book.
library-book-opens-page = Return opens its page
# The same for a series of the grid or of the list: it opens the page of the series.
library-series-opens-page = Return opens the page of the series
# The name of a series of the grid or of the list for a screen reader, before its authors:
# "Dune series, by Frank Herbert".
library-series-item = { $series } series
# The dates of a row of the list, as its columns Last read and Added show them:
# "Last read Today", "Added 9 Oct".
library-book-last-read = Last read { $date }
library-book-not-read = Not read yet
# A book without a date in the column Last read, although its status or its progress says that
# somebody read in it.
library-book-no-last-read = No last read date
library-book-added = Added { $date }
# A filter of the Filter panel, for a screen reader: "Poetry, 3 books".
library-filter-option-spoken = { $name }, { $books }
# The name of a language for a screen reader: its name in the language of the app, then
# its name in its own script, "Tamil, தமிழ்". The chips show the name in its own script.
library-filter-language-spoken = { $name }, { $own }

### The search.

library-clear-search = Clear search
library-search-books = Books
library-search-authors = Authors
library-search-series = Series
# The foot of the results. The key that opens the chosen result is "Return" on a Mac and has
# the name of ui-key-enter on Windows and Linux.
library-search-hint = { $system ->
    [mac] ↑ ↓ to move · Return to open · Esc to close
   *[other] ↑ ↓ to move · Enter to open · Esc to close
}
# The key cap of the chosen result: "Return" on a Mac, the name of ui-key-enter on Windows and
# Linux.
library-key-return = { $system ->
    [mac] Return
   *[other] Enter
}
# The line over the results: "3 books match “eliot” in titles, authors and series".
library-search-line = { $count ->
    [0] No books match
    [one] 1 book matches
   *[other] { $shown } books match
} “{ $query }” in titles, authors and series
# The second line of an author or a series: "4 books · show only these".
library-search-name-line = { $books } · show only these
# What a screen reader says of a result: "Middlemarch, George Eliot, book, result 1 of 4".
library-search-spoken = { $words }, result { $place } of { $count }
# The first result, for a screen reader, with the keys that the foot of the results shows
# and what Return does: a book opens its page. "Middlemarch, George Eliot, book, result 1
# of 4. Down and Up move through the results, Return opens its page".
library-search-spoken-keys-book = { $result }. Down and Up move through the results, Return opens its page
# The same for an author or a series: Return shows only its books.
library-search-spoken-keys-name = { $result }. Down and Up move through the results, Return shows only these books
library-search-spoken-book = { $title }, book
library-search-spoken-book-sub = { $title }, { $sub }, book
# An author or a series. "kind" is author or series.
library-search-spoken-name = { $name }, { $kind ->
    [author] author
   *[series] series
}, { $books }

### The Filter panel.

library-filter-title = Filter
# The count of the filters that are on: "2 on".
library-filters-on = { $count } on
library-clear-all = Clear all
library-new-smart-shelf = New smart shelf
library-filter-shelf = Shelf
library-filter-genre = Genre
library-filter-tag = Tag
library-filter-author = Author
library-filter-series = Series
library-filter-language = Language
library-filter-format = Format
library-filter-no-tag = No tag has this name.
library-filter-no-author = No author has this name.
# The name of the find field of the Author section, for a screen reader, while the section
# shows only the authors with the most books: "Find an author. 3 of 9 authors show. Type
# to find the others." "find" is the placeholder of the field.
library-filter-find-author-cut = { $find }. { $shown } of { $total } authors show. Type to find the others.
# The same for the Tag section: "Find a tag. 3 of 7 tags show. Type to find the others."
library-filter-find-tag-cut = { $find }. { $shown } of { $total } tags show. Type to find the others.
# The place of a chip of the Genre, Language, or Format section, or of a check box of the
# Shelf, Tag, or Author section, for a screen reader: "2 of 4". The chips of a section are
# one stop of Tab, and Left and Right move between them; Up and Down move between the
# check boxes.
library-filter-chip-place = { $index } of { $count }
# The place of the first chip of a section, with the keys that reach the other chips.
library-filter-chip-first = 1 of { $count }, Left and Right move to the others
# The place of the first check box of the Shelf, Tag, or Author section, with the keys that
# reach the others: the check boxes of a section are one stop of Tab. The others say
# library-filter-chip-place.
library-filter-check-first = 1 of { $count }, Up and Down move to the others
# The first check box of the Shelf, Tag, or Author section while it is checked: the
# checked values move to the top of their section. "kind" is shelf, tag, or author.
library-filter-checked-first = Checked { $kind ->
    [shelf] shelves
    [tag] tags
   *[author] authors
} come first
# The check box of a smart shelf in the Shelf section, for a screen reader, after its name
# and its books: a plain shelf says no such words.
library-filter-smart-shelf = smart shelf
# The note beside the heading Series of the Filter panel: one series is chosen.
library-filter-one-chosen = 1 chosen
# The note beside the heading Series of the Filter panel: no series is chosen.
library-filter-none-chosen = None chosen
library-filter-any-series = Any series
library-show-all-shelves = Show all { $count } shelves
# The pencil of a smart shelf in the Filter panel, for a screen reader: "Edit the smart
# shelf Short books".
library-edit-smart-shelf = Edit the smart shelf { $name }
# The line under the rows of the Tag and the Author sections while others stay hidden:
# "3 of 41 tags · type to find more". "total" is the count with a group separator.
library-filter-more-tags = { $count ->
    [one] { $shown } of 1 tag · type to find more
   *[other] { $shown } of { $total } tags · type to find more
}
library-filter-more-authors = { $count ->
    [one] { $shown } of 1 author · type to find more
   *[other] { $shown } of { $total } authors · type to find more
}
# The button that shows every genre: "All 14".
library-all-genres = All { $count }
# The switch of the books on a device: "Only books on Kobo Libra 2".
library-only-on-device = Only books on { $name }
# The chip of that filter, the mark on the cover of a book on the device ("On Kobo Clara
# 2E", LibraryOnDevice.dc.html), and the title of the column of the device in the list
# ("On Kobo", LibraryListOnDevice.dc.html).
library-on-device = On { $name }
library-on-the-device = On the device
# The button over the cover of a book that is not on the device, while the pointer is on
# the book: "Send to Kobo" (LibraryOnDevice.dc.html).
library-send-to = Send to { $maker }
library-send-to-device = Send to device
# The button in the column of the device in the list, on the row under the pointer
# (LibraryListOnDevice.dc.html).
library-send-short = Send
# The chips of the filters: "Author: George Eliot".
library-chip-shelf = Shelf: { $value }
library-chip-author = Author: { $value }
library-chip-series = Series: { $value }
library-chip-language = Language: { $value }
library-chip-format = Format: { $value }
library-chip-genre = Genre: { $value }
library-chip-tag = Tag: { $value }
# The line of the chips: "Showing 12 of 1,204 books:".
library-showing = Showing { $shown } of { $books }:
# The line of the chips for a screen reader: the line, then the filters, "Showing 12 of
# 1,204 books: Tamil, Comics".
library-showing-spoken = { $line } { $filters }
# The chosen status tab among the filters of that line, first: "Showing 0 of 21 books:
# Reading tab, Shelf: favorites". With All chosen, the line does not name the tab.
library-showing-tab = { $tab } tab
# What a chip of a filter does, for a screen reader.
library-filter-chip-description = Removes this filter

### The series.

# The tile of a series: "5 of 6 · 2 read".
library-series-of = { $books } of { $size }
library-with-read = { $count } · { $read } read
# The line of the page of a series: "5 of 6 books here".
library-series-page-of = { $books } of { $size } books here
library-series-page-here = { $books } here
library-series-start = Start { $title }
library-series-continue = Continue { $title }
library-series-read-again = Read { $title } again
# The books of a series that the library does not have.
library-series-gap-book = Book { $number }
library-series-gap-books = Books { $from } to { $to }

### The welcome screen.

library-welcome = Welcome to { -brand-name }
library-welcome-lead = Your books, your highlights, and your e-reader, in one place. Start with the books you already have.
library-welcome-add = Add books
# The files that "Add books" takes, as the overlay of a drop names them (import-drop-accepted of
# import.ftl), comics too. The picture of the introduction has a short form
# (intro-picture-add-books-line of intro.ftl).
library-welcome-add-line = EPUB, MOBI, AZW3, PDF and OEB files, and CBZ, CB7 and CBT comics. Older formats get an EPUB 3 copy for reading.
library-welcome-choose = Choose files…
library-welcome-import = Import from calibre
library-welcome-import-line = Keeps covers, series, tags, ratings, reviews, Goodreads shelves, and your Kobo data. Once, and calibre stays as it is.
library-welcome-remote = Use the libraries on another computer
library-welcome-remote-line = { $system ->
    [mac] Your books live on another computer; read them on this Mac too.
   *[other] Your books live on another computer; read them on this computer too.
}
library-welcome-drop = Or drop book files anywhere in this window.
# The place of the welcome page for a screen reader: "My library, No books yet". "line" is
# a text of format-no-books-yet or format-no-books.
library-welcome-spoken = { $name }, { $line }
# The description of "Add books" of the welcome for a screen reader: the place, then the
# line of the formats. The end of the first run gives the focus to "Add books", and Orca
# says no group around a control there: "My library, No books yet. EPUB, MOBI, …".
library-welcome-add-spoken = { $place }. { $line }

### The import from calibre and the jobs.

library-scan-none = Found no books
# The scan of a calibre library: "Found 1,204 books, 3.2 GB".
library-scan = Found { $books }, { $size }
library-estimate-short = Less than a minute for this library.
library-estimate-minutes = { $minutes ->
    [one] About 1 minute for this library.
   *[other] About { $minutes } minutes for this library.
}
library-estimate-hours = { $hours ->
    [one] About 1 hour for this library.
   *[other] About { $hours } hours for this library.
}
library-estimate-hours-minutes = About { $hours ->
    [one] 1 hour
   *[other] { $hours } hours
} { $minutes ->
    [one] 1 minute
   *[other] { $minutes } minutes
} for this library.
# The button that starts the import from calibre, without a count. A verb.
library-import = Import
# The same button with the count: "Import 1,204 books".
library-import-books = Import { $books }
# The progress of a job: "12 of 1,204".
library-done-of-total = { $done } of { $total }
library-import-headline = Importing { $done } of { $total } { $count ->
    [one] book
   *[other] books
}
# The book that the import copies now.
library-import-now = now: { $title }
library-import-now-copying = now: { $title }, copying
library-import-now-converting = now: { $title }, converting the { $format } to EPUB 3
library-import-note = Books show up below as they arrive. You can read and sync while the import runs.
library-stop-import = Stop import
# The time left: "About 2 h 5 min left". "time" is a text of library-time-*.
library-left-short = Less than a minute left
library-left-about = About { $time } left
library-time-minutes = { $minutes } min
library-time-hours = { $hours } h
library-time-hours-minutes = { $hours } h { $minutes } min
# The line of an import in the status stack of the sidebar: "412 of 1,206 · 10 min left".
# "progress" is a text of library-done-of-total, "time" a text of library-time-*. The time
# left goes on after "·" in small letters.
library-stack-left = { $progress } · { $time } left
library-stack-left-short = { $progress } · less than a minute left
# The line of the switcher of the libraries during an import.
library-importing = Importing · { $progress }
# The toast of an import that failed. $reason is the message of the error ("The disk is full.
# Make space on the disk, then try again.") or core-job-stopped-unexpectedly.
library-import-failed = The import from calibre stopped. { $reason }
library-import-stopped = Import stopped. { $done } of { $books } are in { $library }.
library-imported = Imported { $books } into { $library }.
library-import-problems = { $count ->
    [one] 1 book had problems.
   *[other] { $count } books had problems.
}
# The line under the problems that the notice of an import that ended lists
# (ImportDone.dc.html).
library-import-more-warnings = { $count ->
    [one] 1 more problem.
   *[other] { $count } more problems.
}

### The library of another device and the status card.

library-unreachable = Can’t reach { $name }.
library-unreachable-text = The books available offline still open. Your progress and highlights go to { $name } when it is back. { -brand-name } tries again every 30 seconds.
# The page of the library window at the start if the app can't read its connection to another computer
# (LibraryConnectionUnread.dc.html): the secret store is locked, or the file of the connection does
# not read. Between the title and the text the page says why (core-secret-store-failed or a fault of
# the file), and "Try again" (library-try-again) is beside the last button.
library-connection-unread = { -brand-name } can’t open your libraries
library-connection-unread-text = { $system ->
    [mac] { -brand-name } changes nothing until then. You can also use the libraries on this Mac.
   *[other] { -brand-name } changes nothing until then. You can also use the libraries on this computer.
}
library-connection-unread-here = { $system ->
    [mac] Use the libraries on this Mac
   *[other] Use the libraries on this computer
}
# The Sync button while the other device cannot be reached.
library-sync-needs = Sync needs { $name }
library-sending-to = Sending to { $name }
# The changes made offline that go to the other device: "2 of 5 changes from offline".
library-sending = { $sent } of { $count ->
    [one] 1 change
   *[other] { $shown } changes
} from offline
# The levels are names of server-level-*.
library-access-request = Asks for { $level } access. It has { $current } now.
library-pair-request = Asks to open your libraries. It gets { $level }; you can change it in Settings.
library-libraries-on = Libraries on { $name }
library-connection-to = Connection to { $name }…
library-libraries = { $count ->
    [0] No libraries yet
    [one] 1 library
   *[other] { $shown } libraries
}
# The books of a library that are available offline: "12 offline".
library-offline-count = { $count } offline
# The error if the list of books does not load again after a change or the close of a book. It can
# follow reader-place-not-saved and reader-note-not-saved.
# `$reason` is one or more whole sentences: the list at reader-highlight-colour-not-saved.
library-list-not-updated = The list of books was not updated. { $reason }
# The error of Add books.
# `$reason` is one or more whole sentences: the list at reader-highlight-colour-not-saved, or
# another message of core.ftl.
library-books-not-added = The books were not added. { $reason }
# The error of the list of the libraries.
# `$reason` is one or more whole sentences: the list at reader-highlight-colour-not-saved, or
# another message of core.ftl.
library-libraries-not-loaded = The libraries did not load. { $reason }
# The error of a conversion of some books. The core stopped before the last book.
# `$reason` is one or more whole sentences: the list at reader-highlight-colour-not-saved, or
# another message of core.ftl.
library-not-all-converted = Not all books were converted. { $reason }
