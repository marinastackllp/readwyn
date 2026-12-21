## Find better covers: crates/ryn-view/src/covers/, crates/ryn-ui/src/covers/, and the
## boards CoversFindBetterRunning.dc.html, CoversFindBetterDone.dc.html,
## CoversFindBetter.dc.html, CoversFetch.dc.html, and CoversFetchSmaller.dc.html of
## design/quire/. "shown" is a count with a group separator: "1,204".

# The button of the selection bar and of the check Small cover.
covers-button = Trova copertine migliori…
covers-search-error = La ricerca delle copertine si è interrotta prima della fine. Avviala di nuovo.
# The status while the app starts the search.
covers-starting = Avvio della ricerca delle copertine
# The status while the app replaces the covers.
covers-replacing = Sostituzione delle copertine

### The sizes of a fetched cover: "640 × 1000, now 320 × 500".

# The current cover, if the book has none.
covers-now-none = nessuna{ "\u00A0" }copertina
# After the size of the fetched cover. "size" is a size or covers-now-none.
covers-now = , ora{ "\u00A0" }{ $size }
covers-smaller = Più piccola della copertina attuale.

### The notice of a run.

covers-running-headline = Ricerca di copertine migliori · { $done } su { $total ->
    [one] 1 libro
    [many] { $shown } di libri
   *[other] { $shown } libri
}
# The book that the run looks up now.
covers-running-now = · ora: { $title }
covers-running-note = Open Library accetta una richiesta al secondo, quindi ci vuole un po’. Nessuna copertina cambia finché non le rivedi.
covers-stop = Interrompi
covers-found-headline = { $covers ->
    [one] Trovata 1 copertina migliore
    [many] Trovate { $covers_shown } di copertine migliori
   *[other] Trovate { $covers_shown } copertine migliori
} per { $books ->
    [one] 1 libro
    [many] { $books_shown } di libri
   *[other] { $books_shown } libri
}
covers-review = Rivedi le copertine
# The sentences of the books whose cover stays, one after the other.
covers-kept-chosen = { $count ->
    [one] 1 copertina che hai scelto resta.
    [many] { $shown } di copertine che hai scelto restano.
   *[other] { $shown } copertine che hai scelto restano.
}
covers-kept-no-taller = { $count ->
    [one] 1 libro non ha una copertina più alta.
    [many] { $shown } di libri non hanno una copertina più alta.
   *[other] { $shown } libri non hanno una copertina più alta.
}
covers-kept-not-found = Nessuna fonte conosce { $count ->
    [one] 1 libro
    [many] { $shown } di libri
   *[other] { $shown } libri
}.
covers-kept-failed = Le fonti non hanno risposto per { $count ->
    [one] 1 libro
    [many] { $shown } di libri
   *[other] { $shown } libri
}.
covers-until-review = Nessuna copertina cambia finché non le rivedi.
# The toast of a run that found no better cover. covers-kept-chosen can follow it.
covers-none = { $count ->
    [one] Nessuna copertina migliore per questo libro.
    [many] Nessuna copertina migliore per questi { $shown } di libri.
   *[other] Nessuna copertina migliore per questi { $shown } libri.
}

### The review sheet.

covers-review-title = Rivedi le nuove copertine
covers-review-subtitle = { $covers ->
    [one] 1 copertina migliore
    [many] { $covers_shown } di copertine migliori
   *[other] { $covers_shown } copertine migliori
} per { $books ->
    [one] 1 libro
    [many] { $books_shown } di libri
   *[other] { $books_shown } libri
} · spunta cosa sostituire. Nessuna copertina cambia finché non le sostituisci.
# Why the cover of a book stays.
covers-reason-chosen = Hai scelto questa copertina. Cambiala in Modifica dettagli.
covers-reason-no-taller = Nessuna fonte ha una copertina più alta.
covers-reason-not-found = Nessuna fonte conosce questo libro.
# $reason is the message of the error of the source, for example core-source-unreachable.
covers-reason-failed = Le fonti non hanno risposto. { $reason }
covers-ticked = Spuntate: { $ticked } su { $count ->
    [one] 1 copertina
    [many] { $shown } di copertine
   *[other] { $shown } copertine
}
covers-replace = Sostituisci le copertine
covers-replace-count = Sostituisci { $count ->
    [one] 1 copertina
    [many] { $shown } di copertine
   *[other] { $shown } copertine
}
# The toast after "Replace". covers-changed-since can follow it.
covers-replaced = { $count ->
    [one] 1 copertina sostituita
    [many] { $shown } di copertine sostituite
   *[other] { $shown } copertine sostituite
}.
covers-changed-since = { $count ->
    [one] 1 copertina è cambiata dopo la ricerca e resta.
    [many] { $shown } di copertine sono cambiate dopo la ricerca e restano.
   *[other] { $shown } copertine sono cambiate dopo la ricerca e restano.
}
