covers-button = Find better covers…
covers-search-error = The search for covers stopped before its end. Start it again.
covers-starting = Starting the search for covers
covers-replacing = Replacing the covers

covers-now-none = no{ "\u00A0" }cover
covers-now = , now{ "\u00A0" }{ $size }
covers-smaller = Smaller than the current cover.

covers-running-headline = Finding better covers · { $done } of { $total ->
    [one] 1 book
   *[other] { $shown } books
}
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
covers-none = { $count ->
    [one] No better covers for this book.
   *[other] No better covers for these { $shown } books.
}

covers-review-title = Review the new covers
covers-review-subtitle = { $covers ->
    [one] 1 better cover
   *[other] { $covers_shown } better covers
} for { $books ->
    [one] 1 book
   *[other] { $books_shown } books
} · tick what to replace. No cover changes until you replace.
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
covers-replaced = Replaced { $count ->
    [one] 1 cover
   *[other] { $shown } covers
}.
covers-changed-since = { $count ->
    [one] 1 cover changed since the search and stays.
   *[other] { $shown } covers changed since the search and stay.
}
covers-gone = { $count ->
    [one] 1 cover could not be saved. Fetch it again.
   *[other] { $shown } covers could not be saved. Fetch them again.
}
covers-not-replaced = The covers were not replaced. { $reason }
covers-not-loaded = The covers did not load. { $reason }
covers-search-stopped = The search for covers stopped. { $reason }
