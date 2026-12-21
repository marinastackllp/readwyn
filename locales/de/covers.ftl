## Find better covers: crates/ryn-view/src/covers/, crates/ryn-ui/src/covers/, and the
## boards CoversFindBetterRunning.dc.html, CoversFindBetterDone.dc.html,
## CoversFindBetter.dc.html, CoversFetch.dc.html, and CoversFetchSmaller.dc.html of
## design/quire/. "shown" is a count with a group separator: "1,204".

# The button of the selection bar and of the check Small cover.
covers-button = Bessere Cover suchen …
covers-search-error = Die Suche nach Covern ist vorzeitig abgebrochen. Starte sie erneut.
# The status while the app starts the search.
covers-starting = Suche nach Covern wird gestartet
# The status while the app replaces the covers.
covers-replacing = Cover werden ersetzt

### The sizes of a fetched cover: "640 × 1000, now 320 × 500".

# The current cover, if the book has none.
covers-now-none = kein{ "\u00A0" }Cover
# After the size of the fetched cover. "size" is a size or covers-now-none.
covers-now = , jetzt{ "\u00A0" }{ $size }
covers-smaller = Kleiner als das aktuelle Cover.

### The notice of a run.

covers-running-headline = Bessere Cover werden gesucht · { $done } von { $total ->
    [one] 1 Buch
   *[other] { $shown } Büchern
}
# The book that the run looks up now.
covers-running-now = · jetzt: { $title }
covers-running-note = Open Library bittet um höchstens eine Anfrage pro Sekunde, daher dauert das eine Weile. Bis zu deiner Prüfung ändert sich kein Cover.
covers-stop = Stoppen
covers-found-headline = { $covers ->
    [one] 1 besseres Cover
   *[other] { $covers_shown } bessere Cover
} für { $books ->
    [one] 1 Buch
   *[other] { $books_shown } Bücher
} gefunden
covers-review = Cover prüfen
# The sentences of the books whose cover stays, one after the other.
covers-kept-chosen = { $count ->
    [one] 1 Cover, das du gewählt hast, bleibt.
   *[other] { $shown } Cover, die du gewählt hast, bleiben.
}
covers-kept-no-taller = { $count ->
    [one] 1 Buch hat kein höheres Cover.
   *[other] { $shown } Bücher haben kein höheres Cover.
}
covers-kept-not-found = Keine Quelle kennt { $count ->
    [one] 1 Buch
   *[other] { $shown } Bücher
}.
covers-kept-failed = Die Quellen haben für { $count ->
    [one] 1 Buch
   *[other] { $shown } Bücher
} nicht geantwortet.
covers-until-review = Bis zu deiner Prüfung ändert sich kein Cover.
# The toast of a run that found no better cover. covers-kept-chosen can follow it.
covers-none = { $count ->
    [one] Keine besseren Cover für dieses Buch.
   *[other] Keine besseren Cover für diese { $shown } Bücher.
}

### The review sheet.

covers-review-title = Neue Cover prüfen
covers-review-subtitle = { $covers ->
    [one] 1 besseres Cover
   *[other] { $covers_shown } bessere Cover
} für { $books ->
    [one] 1 Buch
   *[other] { $books_shown } Bücher
} · hake ab, was ersetzt werden soll. Bis zum Ersetzen ändert sich kein Cover.
# Why the cover of a book stays.
covers-reason-chosen = Du hast dieses Cover gewählt. Ändere es unter „Details bearbeiten“.
covers-reason-no-taller = Keine Quelle hat ein höheres Cover.
covers-reason-not-found = Keine Quelle kennt dieses Buch.
# $reason is the message of the error of the source, for example core-source-unreachable.
covers-reason-failed = Die Quellen haben nicht geantwortet. { $reason }
covers-ticked = { $ticked } von { $count ->
    [one] 1 Cover
   *[other] { $shown } Covern
} abgehakt
covers-replace = Cover ersetzen
covers-replace-count = { $count ->
    [one] 1 Cover ersetzen
   *[other] { $shown } Cover ersetzen
}
# The toast after "Replace". covers-changed-since can follow it.
covers-replaced = { $count ->
    [one] 1 Cover ersetzt.
   *[other] { $shown } Cover ersetzt.
}
covers-changed-since = { $count ->
    [one] 1 Cover wurde seit der Suche geändert und bleibt.
   *[other] { $shown } Cover wurden seit der Suche geändert und bleiben.
}
