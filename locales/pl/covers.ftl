## Find better covers: crates/ryn-view/src/covers/, crates/ryn-ui/src/covers/, and the
## boards CoversFindBetterRunning.dc.html, CoversFindBetterDone.dc.html,
## CoversFindBetter.dc.html, CoversFetch.dc.html, and CoversFetchSmaller.dc.html of
## design/quire/. "shown" is a count with a group separator: "1,204".

# The button of the selection bar and of the check Small cover.
covers-button = Znajdź lepsze okładki…
covers-search-error = Wyszukiwanie okładek zatrzymało się przed końcem. Uruchom je ponownie.
# The status while the app starts the search.
covers-starting = Rozpoczynanie wyszukiwania okładek
# The status while the app replaces the covers.
covers-replacing = Zastępowanie okładek

### The sizes of a fetched cover: "640 × 1000, now 320 × 500".

# The current cover, if the book has none.
covers-now-none = brak{ "\u00A0" }okładki
# After the size of the fetched cover. "size" is a size or covers-now-none.
covers-now = , obecnie{ "\u00A0" }{ $size }
covers-smaller = Mniejsza niż obecna okładka.

### The notice of a run.

covers-running-headline = Wyszukiwanie lepszych okładek · { $done } z { $total ->
    [one] 1 książki
    [few] { $shown } książek
    [many] { $shown } książek
   *[other] { $shown } książki
}
# The book that the run looks up now.
covers-running-now = · teraz: { $title }
covers-running-note = Open Library przyjmuje jedno zapytanie na sekundę, więc to trochę potrwa. Okładki nie zmienią się, dopóki ich nie przejrzysz.
covers-stop = Zatrzymaj
covers-found-headline = Znaleziono { $covers ->
    [one] 1 lepszą okładkę
    [few] { $covers_shown } lepsze okładki
    [many] { $covers_shown } lepszych okładek
   *[other] { $covers_shown } lepszej okładki
} dla { $books ->
    [one] 1 książki
    [few] { $books_shown } książek
    [many] { $books_shown } książek
   *[other] { $books_shown } książki
}
covers-review = Przejrzyj okładki
# The sentences of the books whose cover stays, one after the other.
covers-kept-chosen = { $count ->
    [one] 1 okładka wybrana przez Ciebie zostaje.
    [few] { $shown } okładki wybrane przez Ciebie zostają.
    [many] { $shown } okładek wybranych przez Ciebie zostaje.
   *[other] { $shown } okładki wybranej przez Ciebie zostaje.
}
covers-kept-no-taller = { $count ->
    [one] 1 książka nie ma wyższej okładki.
    [few] { $shown } książki nie mają wyższej okładki.
    [many] { $shown } książek nie ma wyższej okładki.
   *[other] { $shown } książki nie ma wyższej okładki.
}
covers-kept-not-found = Żadne źródło nie zna { $count ->
    [one] 1 książki
    [few] { $shown } książek
    [many] { $shown } książek
   *[other] { $shown } książki
}.
covers-kept-failed = Źródła nie odpowiedziały w sprawie { $count ->
    [one] 1 książki
    [few] { $shown } książek
    [many] { $shown } książek
   *[other] { $shown } książki
}.
covers-until-review = Okładki nie zmienią się, dopóki ich nie przejrzysz.
# The toast of a run that found no better cover. covers-kept-chosen can follow it.
covers-none = { $count ->
    [one] Brak lepszych okładek dla tej książki.
    [few] Brak lepszych okładek dla tych { $shown } książek.
    [many] Brak lepszych okładek dla tych { $shown } książek.
   *[other] Brak lepszych okładek dla tych { $shown } książki.
}

### The review sheet.

covers-review-title = Przejrzyj nowe okładki
covers-review-subtitle = { $covers ->
    [one] 1 lepsza okładka
    [few] { $covers_shown } lepsze okładki
    [many] { $covers_shown } lepszych okładek
   *[other] { $covers_shown } lepszej okładki
} dla { $books ->
    [one] 1 książki
    [few] { $books_shown } książek
    [many] { $books_shown } książek
   *[other] { $books_shown } książki
} · zaznacz, co zastąpić. Okładki nie zmienią się, dopóki ich nie zastąpisz.
# Why the cover of a book stays.
covers-reason-chosen = Ta okładka jest Twoim wyborem. Zmień ją w oknie „Edytuj szczegóły”.
covers-reason-no-taller = Żadne źródło nie ma wyższej okładki.
covers-reason-not-found = Żadne źródło nie zna tej książki.
# $reason is the message of the error of the source, for example core-source-unreachable.
covers-reason-failed = Źródła nie odpowiedziały. { $reason }
covers-ticked = Zaznaczone: { $ticked } z { $count ->
    [one] 1 okładki
    [few] { $shown } okładek
    [many] { $shown } okładek
   *[other] { $shown } okładki
}
covers-replace = Zastąp okładki
covers-replace-count = Zastąp { $count ->
    [one] 1 okładkę
    [few] { $shown } okładki
    [many] { $shown } okładek
   *[other] { $shown } okładki
}
# The toast after "Replace". covers-changed-since can follow it.
covers-replaced = Zastąpiono { $count ->
    [one] 1 okładkę
    [few] { $shown } okładki
    [many] { $shown } okładek
   *[other] { $shown } okładki
}.
covers-changed-since = { $count ->
    [one] 1 okładka zmieniła się od czasu wyszukiwania i zostaje.
    [few] { $shown } okładki zmieniły się od czasu wyszukiwania i zostają.
    [many] { $shown } okładek zmieniło się od czasu wyszukiwania i zostaje.
   *[other] { $shown } okładki zmieniło się od czasu wyszukiwania i zostaje.
}
