## The page of a source of books ("Readwyn Classics"), the page of one of its books, and the
## downloads: crates/ryn-view/src/book_sources/, crates/ryn-ui/src/book_sources/, and the boards
## BookSources*.dc.html of design/quire/. The name of the source is a proper name and no message.
## "shown" and "all" are counts with a group separator. $library is the name of a library, for
## example "Home library". $computer is the name of another computer, for example "Sid’s iMac".

### The head of the page.

# The back button of the page.
book-sources-back = Back to the library
# One line under the name of the source. $free is book-sources-free, drawn in grey.
book-sources-about = Classic books in editions made by Readwyn. { $free }
book-sources-free = The books are free.
# The line under it: "120 books · 214 MB". $size is the size of the files.
book-sources-count = { $count ->
    [one] 1 book · { $size }
   *[other] { $shown } books · { $size }
}
# "120 books · 214 MB · 2 in Home library". $line is book-sources-count, $owned is the number of the
# books that the library has.
book-sources-count-owned = { $line } · { $owned } in { $library }
# With a genre: "6 of 120 books · 11.5 MB". $shown is the number of the books of the genre, $count
# and $all the number of all books.
book-sources-count-genre = { $count ->
    [one] { $shown } of 1 book · { $size }
   *[other] { $shown } of { $all } books · { $size }
}
# The button of the genres. $genre is the name of a genre, or book-sources-genre-all.
book-sources-genre = Genre: { $genre }
# The first item of the menu of the genres: each book shows. The other items are genres.
book-sources-genre-all = All
# The name of the menu of the genres for a screen reader.
book-sources-genre-menu-spoken = Genre
# The two buttons ask first (book-sources-ask-title).
book-sources-download-all = Download all…
book-sources-download-genre = { $count ->
    [one] Download 1 book…
   *[other] Download { $shown } books…
}

### What a screen reader hears.

# A title that has no full stop, before a sentence: "No books yet."
book-sources-sentence = { $title }.
# After the choice of a genre: "6 of 120 books".
book-sources-genre-spoken = { $count ->
    [one] { $shown } of 1 book
   *[other] { $shown } of { $all } books
}
# After "Try again" of the list, and after the choice of all genres.
book-sources-books-spoken = { $count ->
    [one] 1 book
   *[other] { $shown } books
}
book-sources-loading = Loading…
book-sources-cancelled = Download cancelled

### A book in the grid, its menu, and its page.

book-sources-download = Download
book-sources-read = Read
book-sources-try-again = Try again
# Takes a book that waits out of the queue of the downloads.
book-sources-skip = Don’t download
# Stops the whole queue. It keeps the queue.
book-sources-stop = Stop
book-sources-continue = Continue
# Opens the page of the book.
book-sources-open = Open
book-sources-select = Select
book-sources-deselect = Deselect
book-sources-not-downloaded = Not downloaded
# The mark of a book that the library has, and its tooltip.
book-sources-in-library = In { $library }
book-sources-download-spoken = Download { $title }
# On the page of the book: "Download The Clocks of Lindau, 1.8 MB".
book-sources-download-size-spoken = Download { $title }, { $size }
book-sources-read-spoken = Read { $title }
book-sources-try-again-spoken = Try again to download { $title }
book-sources-skip-spoken = Don’t download { $title }
book-sources-stop-spoken = Stop the download
book-sources-continue-spoken = Continue the download
# The menu of a book.
book-sources-menu-spoken = More actions for { $title }
# The state of a book in the grid, after its title and its authors.
book-sources-owned-state = in { $library }
book-sources-waits-state = waits
book-sources-downloading-state = downloading
book-sources-failed-state = not downloaded

### The bar of a selection.

book-sources-selected = { $count ->
    [one] 1 book selected
   *[other] { $shown } books selected
}
# $selected is book-sources-selected.
book-sources-selected-owned = { $count ->
    [one] { $selected }, in { $library }
   *[other] { $selected }, all in { $library }
}
# Some of the selected books wait in the queue already, and the library has the others.
book-sources-selected-nothing = { $selected }, nothing left to download
# Each selected book downloads: the bar gives their number beside the button.
book-sources-download-size = Download · { $size }
# Only some of the selected books download.
book-sources-download-some = { $count ->
    [one] Download 1 book · { $size }
   *[other] Download { $shown } books · { $size }
}

### The question before a large download.

book-sources-ask-title = { $count ->
    [one] Download 1 book?
   *[other] Download { $shown } books?
}
book-sources-ask-size = { $count ->
    [one] The download is { $size }. The book goes into { $library } when it arrives.
   *[other] The download is { $size }. Each book goes into { $library } when it arrives.
}
# The last sentence, if the library has some of the books.
book-sources-ask-owned = { $count ->
    [one] The book that you have stays as it is.
   *[other] The { $shown } books that you have stay as they are.
}
book-sources-ask-download = { $count ->
    [one] Download 1 book
   *[other] Download { $shown } books
}
book-sources-ask-cancel = Cancel

### No book, loading, and no connection.

book-sources-empty = No books yet
book-sources-empty-line = The first books will come soon.
# The page shows the last list that it got. $date is a day, for example "12 March".
book-sources-offline = No connection
book-sources-offline-line = This is the list from { $date }. To download a book, connect to the internet.
book-sources-offline-line-no-date = This is the last list. To download a book, connect to the internet.
# The server answered, but not with a good list.
book-sources-old-list = Can’t load the new list
book-sources-old-list-line = This is the list from { $date }. Try again later.
book-sources-old-list-line-no-date = This is the last list. Try again later.
# There is no list at all.
book-sources-no-list = Can’t load the books
book-sources-no-list-offline = Check the internet connection.
book-sources-no-list-line = The server did not give the list. Try again later.
book-sources-list-try-again = Try again

### The page of one book.

# $names is a list of names.
book-sources-translators = Translated by { $names }
book-sources-words = { $count ->
    [one] 1 word
   *[other] { $shown } words
}
# A year before the common era: "8 BC".
book-sources-year-bc = { $year } BC
book-sources-genres = Genres
book-sources-more = More
book-sources-less = Less

### The notice of the downloads that run. "queue" is the list of the books to download.

# $place is the number of the present book in the queue. The title has no full stop.
book-sources-running = { $count ->
    [one] Downloading { $place } of 1 book
   *[other] Downloading { $place } of { $shown } books
}
# The books go to another library than the one that the window shows.
book-sources-running-to = { $count ->
    [one] Downloading { $place } of 1 book to { $library }
   *[other] Downloading { $place } of { $shown } books to { $library }
}
# The queue has one book.
book-sources-running-one = Downloading { $title }
# After the title, in grey: "Downloading 4 of 12 books · now: The Clocks of Lindau".
book-sources-running-now = · now: { $title }
# The line under the bar: "7.4 of 22.8 MB". $size has the unit, and $done is a number of that unit.
book-sources-bytes = { $done } of { $size }
# "7.4 of 22.8 MB · about 1 min left". $line is book-sources-bytes, book-sources-bytes-failed, or
# book-sources-card-place. $left is a book-sources-left message.
book-sources-line-left = { $line } · { $left }
book-sources-left-minutes = about { $minutes } min left
book-sources-left-hours = about { $hours } h left
# The same time, at the start of a line of its own.
book-sources-left-alone-minutes = About { $minutes } min left
book-sources-left-alone-hours = About { $hours } h left
# "1 not downloaded · 7.4 of 22.8 MB". $count is the number of failed books, $shown the same
# number with its separators, and $line is book-sources-bytes.
book-sources-bytes-failed = { $count ->
    [one] { $shown } not downloaded · { $line }
   *[other] { $shown } not downloaded · { $line }
}

### The notice of a stopped download: a title, and under it a step for the user and what arrived.

# After "Stop". Also the title of the card in the sidebar for each reason.
book-sources-stopped = The download stopped
book-sources-stopped-disk-full = The download stopped: the disk is full.
# The system refuses to write the files, and not because the disk is full.
book-sources-stopped-disk-error = The download stopped: Readwyn can’t write to the disk.
book-sources-stopped-library = The download stopped: can’t reach { $computer }.
# The library is on this computer, but its folder does not open.
book-sources-stopped-library-here = The download stopped: can’t open { $library }.
book-sources-stopped-network = The download stopped: the connection was lost.
book-sources-stopped-library-full = The download stopped: { $computer } is almost out of space.
book-sources-stopped-access = The download stopped: you need Admin access to { $computer } to add books.
book-sources-stopped-gone = The download stopped: { $library } does not exist any more.
# The reason alone: in the card of the sidebar, and beside "Continue" on the page of a book.
book-sources-reason-disk-full = The disk is full.
book-sources-reason-disk-error = Readwyn can’t write to the disk.
book-sources-reason-library = Can’t reach { $computer }.
book-sources-reason-library-here = Can’t open { $library }.
book-sources-reason-network = The connection was lost.
book-sources-reason-library-full = { $computer } is almost out of space.
book-sources-reason-access = You need Admin access to { $computer } to add books.
book-sources-reason-gone = { $library } does not exist any more.
# The steps for the user.
book-sources-step-space = Make space on the disk.
book-sources-step-space-there = Make space there.
# What arrived: "3 of 12 books are in Home library.". $added is a number.
book-sources-arrived = { $count ->
    [one] { $added } of 1 book is in { $library }.
   *[other] { $added } of { $shown } books are in { $library }.
}
# The books go to more than one library.
book-sources-arrived-somewhere = { $count ->
    [one] { $added } of 1 book downloaded.
   *[other] { $added } of { $shown } books downloaded.
}
# The queue has one book.
book-sources-arrived-one = { $title } is not in { $library } yet.
book-sources-wait = { $count ->
    [one] 1 book waits.
   *[other] { $shown } books wait.
}
# In the sidebar, if the window shows another library.
book-sources-wait-for = { $count ->
    [one] 1 book waits for { $library }.
   *[other] { $shown } books wait for { $library }.
}
# The library does not exist any more.
book-sources-lost = { $count ->
    [one] 1 book did not download.
   *[other] { $shown } books did not download.
}
# Empties the queue. The books that arrived stay in the library.
book-sources-cancel = Cancel download

### The notice of the books that failed: a title and a line.

# "1 of 12 books did not download". $failed is a number. The title has no full stop.
book-sources-failed = { $count ->
    [one] { $failed } of 1 book did not download
   *[other] { $failed } of { $shown } books did not download
}
# No book of the queue arrived.
book-sources-failed-all = { $count ->
    [one] The book did not download
   *[other] None of the { $shown } books downloaded
}
# The queue had one book.
book-sources-failed-one = { $title } did not download
# The reason of one book, after its title.
book-sources-fault-damaged = { $title }: the file arrived damaged.
book-sources-fault-missing = { $title }: the server does not have the file.
book-sources-fault-refused = { $title }: { $library } did not accept the file.
book-sources-fault-gone = { $title }: { $library } does not exist any more.
book-sources-fault-access = { $title }: you need Admin access to { $computer } to add books.
# The same reasons alone.
book-sources-fault-alone-damaged = The file arrived damaged.
book-sources-fault-alone-missing = The server does not have the file.
book-sources-fault-alone-refused = { $library } did not accept the file.
book-sources-fault-alone-gone = { $library } does not exist any more.
book-sources-fault-alone-access = You need Admin access to { $computer } to add books.
# $count is the number of the books that arrived.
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

### The card of the downloads in the sidebar.

book-sources-card = Downloading books
book-sources-card-one = Downloading a book
# "4 of 12".
book-sources-card-place = { $place } of { $count }
# "4 of 12 to Home library": the window shows another library.
book-sources-card-place-to = { $place } of { $count } to { $library }
# The card is a button, and this is its description. $source is the name of the page, for example
# "Readwyn Classics".
book-sources-card-opens = Opens { $source }.
# Opens the page.
book-sources-show = Show
book-sources-show-spoken = Show the download in { $source }
# The description of "Show sidebar" in a narrow window, while the download is stopped.
book-sources-rail-spoken = The download stopped

### The messages at the end of the downloads.

book-sources-added = { $count ->
    [one] Added 1 book to { $library }.
   *[other] Added { $shown } books to { $library }.
}
# After book-sources-added, and before the reason of the first book.
book-sources-added-failed = { $count ->
    [one] 1 book did not download.
   *[other] { $shown } books did not download.
}
book-sources-added-none = { $count ->
    [one] The book did not download.
   *[other] None of the { $shown } books downloaded.
}
# The queue had one book. The reason alone comes after it.
book-sources-added-one-failed = { $title } did not download.

### The words beside the button on the page of one book.

# $count is the number of the books before this one in the queue.
book-sources-waits-for = { $count ->
    [one] Waits for 1 other book
   *[other] Waits for { $shown } other books
}
# The error of the page of a source of books.
# `$reason` is one or more whole sentences: the list at reader-highlight-colour-not-saved, or
# another message of core.ftl.
book-sources-not-loaded = The page did not load. { $reason }
# The error if the user stops or changes the downloads of a source of books.
# `$reason` is one or more whole sentences: the list at reader-highlight-colour-not-saved, or
# another message of core.ftl.
book-sources-queue-not-changed = The downloads were not changed. { $reason }
# The error if the downloads changed, and their new state did not load.
# `$reason` is one or more whole sentences: the list at reader-highlight-colour-not-saved, or
# another message of core.ftl.
book-sources-queue-not-loaded = { -brand-name } could not check the downloads. { $reason }
