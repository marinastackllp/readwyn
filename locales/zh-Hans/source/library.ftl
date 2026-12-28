library-title = Library
library-add-books = Add books
library-add-books-more = More ways to add books
library-add-choose-files = Choose files…
library-add-import-calibre = Import from calibre…
library-add-import-goodreads = Import from Goodreads…
library-browse-source = Browse { $source }
library-menu-open = Open
library-loading = Loading…
library-enter-3d = Enter the 3D library
library-try-again = Try again
library-empty = No books match.
library-empty-on-device = No book of this list is on the device.

library-filter = Filter
library-filter-spoken = { $count ->
    [0] Filter
    [one] Filter, 1 filter on
   *[other] Filter, { $count } filters on
}
library-filter-description = Shelves and smart shelves, genres, tags, authors, series, languages and formats
library-sort-button = Sort: { $key }
library-sort-by = Sort by
library-sort-newest = Newest first
library-sort-oldest = Oldest first
library-sort-most-read = Most read first
library-sort-least-read = Least read first
library-sort-highest = Highest first
library-sort-lowest = Lowest first
library-sort-z-a = Z to A
library-sort-a-z = A to Z
library-sorted-default = Sorted by date added, newest first
library-group-series = Group series
library-group-series-line = One tile for each series
library-layout-grid = Grid
library-layout-list = List
library-status-tabs = Reading status
library-tab-all = All
library-tab-reading = Reading
library-tab-next-up = Next up
library-tab-to-read = To read
library-tab-read = Read
library-tab-did-not-finish = Did not finish
library-status-tab-spoken = { $label }, { $books }
library-status-tab-spoken-filtered = { $label }, { $books } with the filters
library-offline-all = All
library-offline-only = Available offline
library-column-title = Title
library-column-author = Author
library-column-status = Status
library-column-progress = Progress
library-column-rating = Rating
library-column-last-read = Last read
library-column-added = Added
library-column-sorted = sorted, { $order }
library-layout-tabs = View
library-sort-description = Chooses the order of the books, and whether the books of a series show as one group

library-book-no-status = no reading status
library-book-language = in { $language }
library-book-comic = Comic
library-book-series = number { $number } in the series { $series }
library-book-facts-and = { $facts }, { $fact }
library-book-spoken-status = { $book }, status { $status }
library-book-selected = selected
library-book-place = position { $index } of { $count }
library-book-series-group = { $books } of its { $size ->
    [one] { $size } book
   *[other] { $size } books
} here
library-book-series-group-books = { $books }
library-book-series-group-read = { $group }, { $read } read
library-book-kept = available offline
library-book-only-on = only on { $device }
library-book-audiobook-making = audiobook being made
library-book-audiobook-ready = audiobook ready
library-book-opens-page = Return opens its page
library-series-opens-page = Return opens the page of the series
library-series-item = { $series } series
library-book-last-read = Last read { $date }
library-book-not-read = Not read yet
library-book-no-last-read = No last read date
library-book-added = Added { $date }
library-filter-option-spoken = { $name }, { $books }
library-filter-language-spoken = { $name }, { $own }

library-clear-search = Clear search
library-search-books = Books
library-search-authors = Authors
library-search-series = Series
library-search-hint = { $system ->
    [mac] ↑ ↓ to move · Return to open · Esc to close
   *[other] ↑ ↓ to move · Enter to open · Esc to close
}
library-key-return = { $system ->
    [mac] Return
   *[other] Enter
}
library-search-line = { $count ->
    [0] No books match
    [one] 1 book matches
   *[other] { $shown } books match
} “{ $query }” in titles, authors and series
library-search-name-line = { $books } · show only these
library-search-spoken = { $words }, result { $place } of { $count }
library-search-spoken-keys-book = { $result }. Down and Up move through the results, Return opens its page
library-search-spoken-keys-name = { $result }. Down and Up move through the results, Return shows only these books
library-search-spoken-book = { $title }, book
library-search-spoken-book-sub = { $title }, { $sub }, book
library-search-spoken-name = { $name }, { $kind ->
    [author] author
   *[series] series
}, { $books }

library-filter-title = Filter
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
library-filter-find-author-cut = { $find }. { $shown } of { $total } authors show. Type to find the others.
library-filter-find-tag-cut = { $find }. { $shown } of { $total } tags show. Type to find the others.
library-filter-chip-place = { $index } of { $count }
library-filter-chip-first = 1 of { $count }, Left and Right move to the others
library-filter-check-first = 1 of { $count }, Up and Down move to the others
library-filter-checked-first = Checked { $kind ->
    [shelf] shelves
    [tag] tags
   *[author] authors
} come first
library-filter-smart-shelf = smart shelf
library-filter-one-chosen = 1 chosen
library-filter-none-chosen = None chosen
library-filter-any-series = Any series
library-show-all-shelves = Show all { $count } shelves
library-edit-smart-shelf = Edit the smart shelf { $name }
library-filter-more-tags = { $count ->
    [one] { $shown } of 1 tag · type to find more
   *[other] { $shown } of { $total } tags · type to find more
}
library-filter-more-authors = { $count ->
    [one] { $shown } of 1 author · type to find more
   *[other] { $shown } of { $total } authors · type to find more
}
library-all-genres = All { $count }
library-only-on-device = Only books on { $name }
library-on-device = On { $name }
library-on-the-device = On the device
library-send-to = Send to { $maker }
library-send-to-device = Send to device
library-send-short = Send
library-chip-shelf = Shelf: { $value }
library-chip-author = Author: { $value }
library-chip-series = Series: { $value }
library-chip-language = Language: { $value }
library-chip-format = Format: { $value }
library-chip-genre = Genre: { $value }
library-chip-tag = Tag: { $value }
library-showing = Showing { $shown } of { $books }:
library-showing-spoken = { $line } { $filters }
library-showing-tab = { $tab } tab
library-filter-chip-description = Removes this filter

library-series-of = { $books } of { $size }
library-with-read = { $count } · { $read } read
library-series-page-of = { $books } of { $size } books here
library-series-page-here = { $books } here
library-series-start = Start { $title }
library-series-continue = Continue { $title }
library-series-read-again = Read { $title } again
library-series-gap-book = Book { $number }
library-series-gap-books = Books { $from } to { $to }

library-welcome = Welcome to { -brand-name }
library-welcome-lead = Your books, your highlights, and your e-reader, in one place. Start with the books you already have.
library-welcome-add = Add books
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
library-welcome-spoken = { $name }, { $line }
library-welcome-add-spoken = { $place }. { $line }

library-scan-none = Found no books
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
library-import = Import
library-import-books = Import { $books }
library-done-of-total = { $done } of { $total }
library-import-headline = Importing { $done } of { $total } { $count ->
    [one] book
   *[other] books
}
library-import-now = now: { $title }
library-import-now-copying = now: { $title }, copying
library-import-now-converting = now: { $title }, converting the { $format } to EPUB 3
library-import-note = Books show up below as they arrive. You can read and sync while the import runs.
library-stop-import = Stop import
library-left-short = Less than a minute left
library-left-about = About { $time } left
library-time-minutes = { $minutes } min
library-time-hours = { $hours } h
library-time-hours-minutes = { $hours } h { $minutes } min
library-stack-left = { $progress } · { $time } left
library-stack-left-short = { $progress } · less than a minute left
library-importing = Importing · { $progress }
library-job-failed = { $kind ->
    [import] The import from calibre stopped.
    [compact] Freeing space stopped.
    [covers] The search for covers stopped.
   *[details] The search for details stopped.
} { $reason }
library-import-stopped = Import stopped. { $done } of { $books } are in { $library }.
library-imported = Imported { $books } into { $library }.
library-import-problems = { $count ->
    [one] 1 book had problems.
   *[other] { $count } books had problems.
}
library-import-more-warnings = { $count ->
    [one] 1 more problem.
   *[other] { $count } more problems.
}
library-compact-stopped = Freeing space stopped. Nothing changed.
library-compacted = Freed the space of { $library }.
library-covers-stopped = The search for covers stopped.
library-covers-ended = The search for covers ended.
library-details-stopped = The search for details stopped.
library-details-ended = The search for details ended.

library-unreachable = Can’t reach { $name }.
library-unreachable-text = The books available offline still open. Your progress and highlights go to { $name } when it is back. { -brand-name } tries again every 30 seconds.
library-connection-unread = { -brand-name } can’t open your libraries
library-connection-unread-text = { $system ->
    [mac] { -brand-name } changes nothing until then. You can also use the libraries on this Mac.
   *[other] { -brand-name } changes nothing until then. You can also use the libraries on this computer.
}
library-connection-unread-here = { $system ->
    [mac] Use the libraries on this Mac
   *[other] Use the libraries on this computer
}
library-sync-needs = Sync needs { $name }
library-sending-to = Sending to { $name }
library-sending = { $sent } of { $count ->
    [one] 1 change
   *[other] { $shown } changes
} from offline
library-access-request = Asks for { $level } access. It has { $current } now.
library-pair-request = Asks to open your libraries. It gets { $level }; you can change it in Settings.
library-libraries-on = Libraries on { $name }
library-connection-to = Connection to { $name }…
library-libraries = { $count ->
    [0] No libraries yet
    [one] 1 library
   *[other] { $shown } libraries
}
library-offline-count = { $count } offline
