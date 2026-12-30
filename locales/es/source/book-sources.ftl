book-sources-back = Back to the library
book-sources-about = Classic books in editions made by Readwyn. { $free }
book-sources-free = The books are free.
book-sources-count = { $count ->
    [one] 1 book · { $size }
   *[other] { $shown } books · { $size }
}
book-sources-count-owned = { $line } · { $owned } in { $library }
book-sources-count-genre = { $count ->
    [one] { $shown } of 1 book · { $size }
   *[other] { $shown } of { $all } books · { $size }
}
book-sources-genre = Genre: { $genre }
book-sources-genre-all = All
book-sources-genre-menu-spoken = Genre
book-sources-download-all = Download all…
book-sources-download-genre = { $count ->
    [one] Download 1 book…
   *[other] Download { $shown } books…
}

book-sources-sentence = { $title }.
book-sources-genre-spoken = { $count ->
    [one] { $shown } of 1 book
   *[other] { $shown } of { $all } books
}
book-sources-books-spoken = { $count ->
    [one] 1 book
   *[other] { $shown } books
}
book-sources-loading = Loading…
book-sources-cancelled = Download cancelled

book-sources-download = Download
book-sources-read = Read
book-sources-try-again = Try again
book-sources-skip = Don’t download
book-sources-stop = Stop
book-sources-continue = Continue
book-sources-open = Open
book-sources-select = Select
book-sources-deselect = Deselect
book-sources-not-downloaded = Not downloaded
book-sources-in-library = In { $library }
book-sources-download-spoken = Download { $title }
book-sources-download-size-spoken = Download { $title }, { $size }
book-sources-read-spoken = Read { $title }
book-sources-try-again-spoken = Try again to download { $title }
book-sources-skip-spoken = Don’t download { $title }
book-sources-stop-spoken = Stop the download
book-sources-continue-spoken = Continue the download
book-sources-menu-spoken = More actions for { $title }
book-sources-owned-state = in { $library }
book-sources-waits-state = waits
book-sources-downloading-state = downloading
book-sources-failed-state = not downloaded

book-sources-selected = { $count ->
    [one] 1 book selected
   *[other] { $shown } books selected
}
book-sources-selected-owned = { $count ->
    [one] { $selected }, in { $library }
   *[other] { $selected }, all in { $library }
}
book-sources-selected-nothing = { $selected }, nothing left to download
book-sources-download-size = Download · { $size }
book-sources-download-some = { $count ->
    [one] Download 1 book · { $size }
   *[other] Download { $shown } books · { $size }
}

book-sources-ask-title = { $count ->
    [one] Download 1 book?
   *[other] Download { $shown } books?
}
book-sources-ask-size = { $count ->
    [one] The download is { $size }. The book goes into { $library } when it arrives.
   *[other] The download is { $size }. Each book goes into { $library } when it arrives.
}
book-sources-ask-owned = { $count ->
    [one] The book that you have stays as it is.
   *[other] The { $shown } books that you have stay as they are.
}
book-sources-ask-download = { $count ->
    [one] Download 1 book
   *[other] Download { $shown } books
}
book-sources-ask-cancel = Cancel

book-sources-empty = No books yet
book-sources-empty-line = The first books will come soon.
book-sources-offline = No connection
book-sources-offline-line = This is the list from { $date }. To download a book, connect to the internet.
book-sources-offline-line-no-date = This is the last list. To download a book, connect to the internet.
book-sources-old-list = Can’t load the new list
book-sources-old-list-line = This is the list from { $date }. Try again later.
book-sources-old-list-line-no-date = This is the last list. Try again later.
book-sources-no-list = Can’t load the books
book-sources-no-list-offline = Check the internet connection.
book-sources-no-list-line = The server did not give the list. Try again later.
book-sources-list-try-again = Try again

book-sources-translators = Translated by { $names }
book-sources-words = { $count ->
    [one] 1 word
   *[other] { $shown } words
}
book-sources-year-bc = { $year } BC
book-sources-genres = Genres
book-sources-more = More
book-sources-less = Less

book-sources-running = { $count ->
    [one] Downloading { $place } of 1 book
   *[other] Downloading { $place } of { $shown } books
}
book-sources-running-to = { $count ->
    [one] Downloading { $place } of 1 book to { $library }
   *[other] Downloading { $place } of { $shown } books to { $library }
}
book-sources-running-one = Downloading { $title }
book-sources-running-now = · now: { $title }
book-sources-bytes = { $done } of { $size }
book-sources-line-left = { $line } · { $left }
book-sources-left-minutes = about { $minutes } min left
book-sources-left-hours = about { $hours } h left
book-sources-left-alone-minutes = About { $minutes } min left
book-sources-left-alone-hours = About { $hours } h left
book-sources-bytes-failed = { $count ->
    [one] { $shown } not downloaded · { $line }
   *[other] { $shown } not downloaded · { $line }
}

book-sources-stopped = The download stopped
book-sources-stopped-disk-full = The download stopped: the disk is full.
book-sources-stopped-disk-error = The download stopped: Readwyn can’t write to the disk.
book-sources-stopped-library = The download stopped: can’t reach { $computer }.
book-sources-stopped-library-here = The download stopped: can’t open { $library }.
book-sources-stopped-network = The download stopped: the connection was lost.
book-sources-stopped-library-full = The download stopped: { $computer } is almost out of space.
book-sources-stopped-access = The download stopped: you need Admin access to { $computer } to add books.
book-sources-stopped-gone = The download stopped: { $library } does not exist any more.
book-sources-reason-disk-full = The disk is full.
book-sources-reason-disk-error = Readwyn can’t write to the disk.
book-sources-reason-library = Can’t reach { $computer }.
book-sources-reason-library-here = Can’t open { $library }.
book-sources-reason-network = The connection was lost.
book-sources-reason-library-full = { $computer } is almost out of space.
book-sources-reason-access = You need Admin access to { $computer } to add books.
book-sources-reason-gone = { $library } does not exist any more.
book-sources-step-space = Make space on the disk.
book-sources-step-space-there = Make space there.
book-sources-arrived = { $count ->
    [one] { $added } of 1 book is in { $library }.
   *[other] { $added } of { $shown } books are in { $library }.
}
book-sources-arrived-somewhere = { $count ->
    [one] { $added } of 1 book downloaded.
   *[other] { $added } of { $shown } books downloaded.
}
book-sources-arrived-one = { $title } is not in { $library } yet.
book-sources-wait = { $count ->
    [one] 1 book waits.
   *[other] { $shown } books wait.
}
book-sources-wait-for = { $count ->
    [one] 1 book waits for { $library }.
   *[other] { $shown } books wait for { $library }.
}
book-sources-lost = { $count ->
    [one] 1 book did not download.
   *[other] { $shown } books did not download.
}
book-sources-cancel = Cancel download

book-sources-failed = { $count ->
    [one] { $failed } of 1 book did not download
   *[other] { $failed } of { $shown } books did not download
}
book-sources-failed-all = { $count ->
    [one] The book did not download
   *[other] None of the { $shown } books downloaded
}
book-sources-failed-one = { $title } did not download
book-sources-fault-damaged = { $title }: the file arrived damaged.
book-sources-fault-missing = { $title }: the server does not have the file.
book-sources-fault-refused = { $title }: { $library } did not accept the file.
book-sources-fault-gone = { $title }: { $library } does not exist any more.
book-sources-fault-access = { $title }: you need Admin access to { $computer } to add books.
book-sources-fault-alone-damaged = The file arrived damaged.
book-sources-fault-alone-missing = The server does not have the file.
book-sources-fault-alone-refused = { $library } did not accept the file.
book-sources-fault-alone-gone = { $library } does not exist any more.
book-sources-fault-alone-access = You need Admin access to { $computer } to add books.
book-sources-others = { $count ->
    [one] The other book is in { $library }.
   *[other] The other { $shown } books are in { $library }.
}
book-sources-others-somewhere = { $count ->
    [one] The other book downloaded.
   *[other] The other { $shown } books downloaded.
}
book-sources-try-again-many-spoken = { $count ->
    [one] Try again to download 1 book
   *[other] Try again to download { $shown } books
}

book-sources-card = Downloading books
book-sources-card-one = Downloading a book
book-sources-card-place = { $place } of { $count }
book-sources-card-place-to = { $place } of { $count } to { $library }
book-sources-card-opens = Opens { $source }.
book-sources-show = Show
book-sources-show-spoken = Show the download in { $source }
book-sources-rail-spoken = The download stopped

book-sources-added = { $count ->
    [one] Added 1 book to { $library }.
   *[other] Added { $shown } books to { $library }.
}
book-sources-added-failed = { $count ->
    [one] 1 book did not download.
   *[other] { $shown } books did not download.
}
book-sources-added-none = { $count ->
    [one] The book did not download.
   *[other] None of the { $shown } books downloaded.
}
book-sources-added-one-failed = { $title } did not download.

book-sources-waits-for = { $count ->
    [one] Waits for 1 other book
   *[other] Waits for { $shown } other books
}
book-sources-not-loaded = The page did not load. { $reason }
book-sources-queue-not-changed = The downloads were not changed. { $reason }
book-sources-queue-not-loaded = { -brand-name } could not check the downloads. { $reason }
