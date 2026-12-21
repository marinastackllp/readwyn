## Find better covers: crates/ryn-view/src/covers/, crates/ryn-ui/src/covers/, and the
## boards CoversFindBetterRunning.dc.html, CoversFindBetterDone.dc.html,
## CoversFindBetter.dc.html, CoversFetch.dc.html, and CoversFetchSmaller.dc.html of
## design/quire/. "shown" is a count with a group separator: "1,204".

# The button of the selection bar and of the check Small cover.
covers-button = Zoek betere omslagen…
covers-search-error = De zoekopdracht naar omslagen is gestopt voordat hij klaar was. Start de zoekopdracht opnieuw.
# The status while the app starts the search.
covers-starting = Zoekopdracht naar omslagen wordt gestart
# The status while the app replaces the covers.
covers-replacing = Omslagen worden vervangen

### The sizes of a fetched cover: "640 × 1000, now 320 × 500".

# The current cover, if the book has none.
covers-now-none = geen{ "\u00A0" }omslag
# After the size of the fetched cover. "size" is a size or covers-now-none.
covers-now = , nu{ "\u00A0" }{ $size }
covers-smaller = Kleiner dan de huidige omslag.

### The notice of a run.

covers-running-headline = Betere omslagen worden gezocht · { $done } van { $total ->
    [one] 1 boek
   *[other] { $shown } boeken
}
# The book that the run looks up now.
covers-running-now = · nu: { $title }
covers-running-note = Open Library vraagt om één verzoek per seconde, dus dit duurt even. Er verandert geen omslag totdat je ze controleert.
covers-stop = Stop
covers-found-headline = { $covers ->
    [one] 1 betere omslag
   *[other] { $covers_shown } betere omslagen
} gevonden voor { $books ->
    [one] 1 boek
   *[other] { $books_shown } boeken
}
covers-review = Controleer omslagen
# The sentences of the books whose cover stays, one after the other.
covers-kept-chosen = { $count ->
    [one] 1 omslag die je zelf hebt gekozen, blijft behouden.
   *[other] { $shown } omslagen die je zelf hebt gekozen, blijven behouden.
}
covers-kept-no-taller = { $count ->
    [one] 1 boek heeft geen hogere omslag.
   *[other] { $shown } boeken hebben geen hogere omslag.
}
covers-kept-not-found = { $count ->
    [one] 1 boek is
   *[other] { $shown } boeken zijn
} bij geen bron bekend.
covers-kept-failed = De bronnen reageerden niet voor { $count ->
    [one] 1 boek
   *[other] { $shown } boeken
}.
covers-until-review = Er verandert geen omslag totdat je ze controleert.
# The toast of a run that found no better cover. covers-kept-chosen can follow it.
covers-none = { $count ->
    [one] Geen betere omslagen voor dit boek.
   *[other] Geen betere omslagen voor deze { $shown } boeken.
}

### The review sheet.

covers-review-title = Controleer de nieuwe omslagen
covers-review-subtitle = { $covers ->
    [one] 1 betere omslag
   *[other] { $covers_shown } betere omslagen
} voor { $books ->
    [one] 1 boek
   *[other] { $books_shown } boeken
} · vink aan wat je wilt vervangen. Er verandert geen omslag totdat je vervangt.
# Why the cover of a book stays.
covers-reason-chosen = Je hebt deze omslag zelf gekozen. Wijzig de omslag via ‘Wijzig gegevens’.
covers-reason-no-taller = Geen bron heeft een hogere omslag.
covers-reason-not-found = Dit boek is bij geen bron bekend.
# $reason is the message of the error of the source, for example core-source-unreachable.
covers-reason-failed = De bronnen reageerden niet. { $reason }
covers-ticked = { $ticked } van { $count ->
    [one] 1 omslag
   *[other] { $shown } omslagen
} aangevinkt
covers-replace = Vervang omslagen
covers-replace-count = Vervang { $count ->
    [one] 1 omslag
   *[other] { $shown } omslagen
}
# The toast after "Replace". covers-changed-since can follow it.
covers-replaced = { $count ->
    [one] 1 omslag
   *[other] { $shown } omslagen
} vervangen.
covers-changed-since = { $count ->
    [one] 1 omslag is sinds de zoekopdracht gewijzigd en blijft behouden.
   *[other] { $shown } omslagen zijn sinds de zoekopdracht gewijzigd en blijven behouden.
}
