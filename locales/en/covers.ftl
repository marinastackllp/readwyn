## Find better covers: crates/ryn-view/src/covers/, crates/ryn-ui/src/covers/, and the
## boards CoversFindBetterRunning.dc.html, CoversFindBetterDone.dc.html,
## CoversFindBetter.dc.html, CoversFetch.dc.html, and CoversFetchSmaller.dc.html of
## design/quire/. "shown" is a count with a group separator: "1,204".

# The button of the selection bar and of the check Small cover.
covers-button = Find better covers…
covers-search-error = The search for covers stopped before its end. Start it again.
# The status while the app starts the search.
covers-starting = Starting the search for covers
# The status while the app replaces the covers.
covers-replacing = Replacing the covers

### The sizes of a fetched cover: "640 × 1000, now 320 × 500".

# The current cover, if the book has none.
covers-now-none = no{ "\u00A0" }cover
# After the size of the fetched cover. "size" is a size or covers-now-none.
covers-now = , now{ "\u00A0" }{ $size }
covers-smaller = Smaller than the current cover.

### The notice of a run.

covers-running-headline = Finding better covers · { $done } of { $total ->
    [one] 1 book
   *[other] { $shown } books
}
# The book that the run looks up now.
covers-running-now = · now: { $title }
covers-running-note = Open Library asks for one request a second, so this takes a while. No cover changes until you review them.
covers-stop = Stop
covers-found-headline = Found { $covers ->
    [one] 1 better cover
   *[other] { $covers_shown } better covers
} for { $books ->
    [one] 1 book
   *[other] { $books_shown } books
}
covers-review = Review covers
# The sentences of the books whose cover stays, one after the other.
covers-kept-chosen = { $count ->
    [one] 1 cover that you chose stays.
   *[other] { $shown } covers that you chose stay.
}
covers-kept-no-taller = { $count ->
    [one] 1 book has no taller cover.
   *[other] { $shown } books have no taller cover.
}
covers-kept-not-found = No source knows { $count ->
    [one] 1 book
   *[other] { $shown } books
}.
covers-kept-failed = The sources did not answer for { $count ->
    [one] 1 book
   *[other] { $shown } books
}.
covers-until-review = No cover changes until you review them.
# The toast of a run that found no better cover. covers-kept-chosen and covers-kept-failed can
# follow it. If the sources answered for no book, covers-kept-failed shows alone.
covers-none = { $count ->
    [one] No better covers for this book.
   *[other] No better covers for these { $shown } books.
}

### The review sheet.

covers-review-title = Review the new covers
covers-review-subtitle = { $covers ->
    [one] 1 better cover
   *[other] { $covers_shown } better covers
} for { $books ->
    [one] 1 book
   *[other] { $books_shown } books
} · tick what to replace. No cover changes until you replace.
# Why the cover of a book stays.
covers-reason-chosen = You chose this cover. Change it in Edit details.
covers-reason-no-taller = No source has a taller cover.
covers-reason-not-found = No source knows this book.
covers-ticked = { $ticked } of { $count ->
    [one] 1 cover
   *[other] { $shown } covers
} ticked
covers-replace = Replace covers
covers-replace-count = Replace { $count ->
    [one] 1 cover
   *[other] { $shown } covers
}
# The toast after "Replace". covers-changed-since can follow it.
covers-replaced = Replaced { $count ->
    [one] 1 cover
   *[other] { $shown } covers
}.
covers-changed-since = { $count ->
    [one] 1 cover changed since the search and stays.
   *[other] { $shown } covers changed since the search and stay.
}
# It follows covers-replaced or covers-changed-since if the file of a found cover is gone.
covers-gone = { $count ->
    [one] 1 cover could not be saved. Fetch it again.
   *[other] { $shown } covers could not be saved. Fetch them again.
}
# The error of the review of found covers.
# `$reason` is one or more whole sentences: the list at reader-highlight-colour-not-saved, or a
# message of core.ftl about the covers.
covers-not-replaced = The covers were not replaced. { $reason }
# The error of the sheet that shows the found covers.
# `$reason` is one or more whole sentences: the list at reader-highlight-colour-not-saved, or
# another message of core.ftl.
covers-not-loaded = The covers did not load. { $reason }
# The error of a search for covers that stopped. It can have found covers before.
# `$reason` is one or more whole sentences: the list at reader-highlight-colour-not-saved, or
# another message of core.ftl.
covers-search-stopped = The search for covers stopped. { $reason }
