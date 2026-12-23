## Clean up: crates/ryn-ui/src/health/, crates/ryn-view/src/health/, the checks of
## crates/ryn-api/src/health.rs, and the boards Health*.dc.html of design/quire/.

### The checks (crates/ryn-api/src/health.rs).

# How sure a match of two books is, in the review of duplicates.
health-match-same-file = Ten sam plik
health-match-same-edition = To samo wydanie
health-match-same-text = Ten sam tekst
health-match-other-edition = Ta sama książka, inne wydanie
# The groups of the checks.
health-group-details = Szczegóły
health-group-series = Serie
health-group-names = Nazwy
health-group-files = Pliki
# The names of the checks.
health-check-missing-details = Brakujące szczegóły
health-check-small-cover = Mała okładka
health-check-invalid-isbn = Nieprawidłowy ISBN
health-check-series-gap = Luka w serii
health-check-series-same-number = Ten sam numer dwa razy
health-check-series-order = Kolejność w serii
health-check-series-in-title = Seria w tytule
# The letter case: a text in capitals or in lower case.
health-check-case = Wielkość liter
health-check-author-spellings = Jeden autor, dwie pisownie
health-check-did-not-convert = Nieudana konwersja
health-check-partly-converted = Częściowa konwersja
health-check-broken-epub = Uszkodzony plik EPUB
health-check-drm = DRM
# What a check finds, at the head of its findings.
health-about-missing-details = Te książki nie mają wartości w sprawdzanym polu.
health-about-small-cover = Okładka ma mniej niż 870 pikseli wysokości.
health-about-invalid-isbn = ISBN ma złą długość lub błędną cyfrę kontrolną.
health-about-series-gap = Biblioteka ma książki serii przed brakującym numerem i po nim.
health-about-series-same-number = Dwie książki serii mają ten sam numer.
health-about-series-order = Kolejność numerów w serii różni się od kolejności dat wydania.
health-about-series-in-title = Książka nie ma serii, a jej tytuł zawiera informacje o serii.
health-about-case = Tytuł lub autor jest zapisany w całości wielkimi albo w całości małymi literami.
health-about-author-spellings = Dwie nazwy autorów są takie same po normalizacji.
health-about-did-not-convert = Nie udało się przekonwertować pliku. Nowsza wersja konwertera spróbuje ponownie.
health-about-partly-converted = Plik przekonwertowany częściowo: konwerter pominął tekst po przekroczeniu limitu. Nowsza wersja konwertera spróbuje ponownie.
health-about-broken-epub = Manifest nie zgadza się z plikami w pakiecie EPUB albo link spisu treści prowadzi donikąd.
health-about-drm = Plik EPUB zawiera zaszyfrowany plik, który nie jest zaciemnioną czcionką.
# The fields that "Missing details" counts.
health-field-cover = Okładka
health-field-description = Opis
health-field-isbn = ISBN
health-field-publisher = Wydawca
health-field-published = Data wydania
health-field-language = Język
health-field-genre = Gatunek
health-field-pages = Liczba stron
# The word of a field in a finding. core-health-missing (core.ftl) puts the words, joined with
# ", ", after the word "No": "No cover, ISBN".
health-missing-cover = okładka
health-missing-description = opis
health-missing-isbn = ISBN
health-missing-publisher = wydawca
health-missing-published = data wydania
health-missing-language = język
health-missing-genre = gatunek
health-missing-pages = liczba stron
# The fields that a fix changes.
health-fix-title = Tytuł
health-fix-authors = Autor
health-fix-series = Seria

### The panel of the checks: crates/ryn-view/src/health/panel.rs.

health-panel-fix-case = Popraw wielkość liter…
health-panel-use-one-name = Użyj jednej nazwy…
health-panel-move-to-series = Przenieś do serii…
health-panel-from-the-kept-book = Z zachowanej książki
health-panel-from-the-other-book = Z drugiej książki
# After the name of a format that only one book of the merge has. "it" is the file of that
# format. "comes from": the kept book gets the file of that format from that book.
health-panel-kept-book-has = · zachowana książka ma ten plik
health-panel-comes-from-another-book = · pochodzi z innej książki
health-panel-comes-from-other-book = · pochodzi z drugiej książki

### The rules of the screen: crates/ryn-view/src/health/mod.rs.

# The labels of the facts of each book in the review of duplicates. "Size" is the size of the
# files. "Added" is the date when the book was added to the library.
health-rules-formats = Formaty
health-rules-size = Rozmiar
health-rules-added = Dodano
health-rules-status = Status
health-rules-highlights = Zakreślenia
health-rules-shelves = Półki
health-rules-no-books-look-like-same = Żadne książki nie wyglądają na tę samą książkę.
health-rules-these-books-look-like-same = Te książki wyglądają na tę samą książkę. Scal je w jedną albo oznacz, że to nie duplikaty.
health-rules-nothing-to-fix = Nic do naprawienia.
# The line of Small cover, Broken EPUB, or DRM without a finding while files are not read
# yet (HealthChecksNotRead.dc.html): the check found nothing in the files that it read, and
# the other files can still have findings.
health-rules-nothing-found-so-far = Nic nie znaleziono w plikach odczytanych do tej pory.
# The toast after "Not duplicates" (HealthNotDuplicatesUndo.dc.html). Its Undo lets the
# books match again.
health-rules-marked-not-duplicates = Oznaczono, że to nie duplikaty.
# The button under the findings of a check that closes the findings that the user ignored.
health-rules-hide-ignored = Ukryj zignorowane
# "Small cover" is the name of the check (health-check-small-cover). The book goes out of the
# list of that check, and comes back if its cover changes.
health-rules-no-taller-cover-open-library = Brak wyższej okładki w Open Library i Google Books. Ta książka znika z listy „Mała okładka”, dopóki jej okładka się nie zmieni.
health-rules-fetch-metadata = Pobierz szczegóły
health-rules-fetch-a-cover = Pobierz okładkę
health-rules-edit-details = Edytuj szczegóły
health-rules-fix-case = Popraw wielkość liter…
health-rules-move-to-series = Przenieś do serii…
health-rules-fix-case-2 = Popraw wielkość liter
health-rules-each-title-author-capitals-lower = Każdy tytuł i autor zapisany w całości wielkimi lub małymi literami otrzyma wielkość liter typową dla tytułu. Zaznacz, co zmienić. Nic się nie zmieni, dopóki nie zapiszesz.
health-rules-use-one-name = Użyj jednej nazwy
health-rules-these-are-two-spellings-one = To dwie pisownie jednego autora. Wybierz nazwę, którą otrzyma każda książka.
health-rules-move-to-series-2 = Przenieś do serii
health-rules-series-information-moves-from-title = Informacje o serii przechodzą z tytułu do pola serii. Zaznacz, co zmienić. Nic się nie zmieni, dopóki nie zapiszesz.
health-rules-save = Zapisz
# A label in the facts that the kept book gets. A read is one reading of the book, with its
# start, its finish, and its outcome (a noun, not the verb).
health-rules-reads = Lektury
health-rules-identifiers = Identyfikatory
health-rules-reading-data = Dane czytania
health-rules-data-status = Status
health-rules-data-progress = Postęp
health-rules-data-rating = Ocena
health-rules-data-review = Recenzja
health-rules-data-bookmarks = Zakładki
health-rules-data-time-read = Czas czytania
health-rules-goodreads = Goodreads
health-rules-open-library = Open Library
health-rules-google-books = Google Books
health-rules-choose-what-do-file = Wybierz, co zrobić z tym plikiem.
health-rules-choose-what-do-each-these = Wybierz, co zrobić z każdym z tych plików.
health-rules-done = Gotowe
health-rules-add-to-that-book = Dodaj do tej książki
health-rules-add-as-new-book = Dodaj jako nową książkę
health-rules-skip = Pomiń

### Fetch missing details (HealthMissing*.dc.html): crates/ryn-view/src/health/fetch.rs.

health-fetch-fetch-missing-details = Pobierz brakujące szczegóły…
# The second line of "Fetch missing details…" in the "…" menu of the selection bar of the
# library (LibrarySelectFetch.dc.html): the sources of the run. The run fills only the fields
# that "Fields that count" of Missing details names and that a selected book has no value in.
health-fetch-selection-line = Z Open Library i Google Books
# The tooltip of the dimmed "Fetch missing details…" and "Find better covers…" while a run of
# another library goes on: that library shows the notice of the run, this one does not.
# $library is the name of the library of the run; $kind is "covers" for "Find better covers"
# and "details" for "Fetch missing details".
health-fetch-blocked-elsewhere = { $kind ->
    [covers] Biblioteka „{ $library }” szuka lepszych okładek. Naraz działa tylko jedno wyszukiwanie: poczekaj, aż się zakończy.
   *[details] Biblioteka „{ $library }” pobiera brakujące szczegóły. Naraz działa tylko jedno wyszukiwanie: poczekaj, aż się zakończy.
}
health-fetch-search-details-stopped-error = Wyszukiwanie szczegółów zatrzymało się przed końcem. Uruchom je ponownie.
health-fetch-starting-search-covers = Rozpoczynanie wyszukiwania okładek
health-fetch-starting-search-details = Rozpoczynanie wyszukiwania szczegółów
health-fetch-open-library-asks-one-request = Open Library przyjmuje jedno zapytanie na sekundę, więc to trochę potrwa. Nic się nie zmieni, dopóki nie przejrzysz szczegółów.
health-fetch-nothing-changes-until-you-review = Nic się nie zmieni, dopóki ich nie przejrzysz.
# The end of the detail of a run that found nothing (HealthMissingNone.dc.html).
health-fetch-none-nothing-changed = Nic w bibliotece się nie zmieniło.
health-fetch-page-count = Liczba stron
health-fetch-genres = Gatunki
health-fetch-published-date = Data wydania
health-fetch-no-source-knows-book = Żadne źródło nie zna tej książki.
health-fetch-no-source-has-missing-fields = Żadne źródło nie ma brakujących pól.
health-fetch-save-details = Zapisz szczegóły

### The screen (HealthChecks.dc.html, HealthDuplicates.dc.html): crates/ryn-ui/src/health/screen.rs.

health-screen-saving = Zapisywanie
health-screen-merging = Scalanie
health-screen-fetching-a-cover = Pobieranie okładki
health-screen-adding-books = Dodawanie książek
health-screen-duplicates = Duplikaty
health-screen-checks = Sprawdzenia
health-screen-library-health = Porządki
health-screen-loading = Wczytywanie…
health-screen-fields-that-count = Sprawdzane pola
health-screen-ignore-for-this-book = Ignoruj dla tej książki
# The button of an ignored finding: the finding shows among the findings of its check again.
health-screen-show-again = Pokaż ponownie
# The button of the toast after "Not duplicates": the books match again.
health-screen-undo = Cofnij
# After the name of a format in the sheet that merges duplicates. "one" is a file of that
# format: both books have a file of that format.
health-screen-both-books-have-one-choose = · obie książki mają taki plik. Wybierz plik do zachowania.
health-screen-files = Pliki
health-screen-the-kept-book-gets = Zachowana książka otrzyma
# Under "The kept book gets", if the other books have no reading data: the kept book gets
# only their files.
health-screen-no-reading-data-other-books = Brak danych czytania z pozostałych książek: tylko ich pliki.
health-screen-status-progress-rating-review-kept = Status, postęp, ocena i recenzja zachowanej książki pozostają bez zmian.
health-screen-compaction-frees-files-removed-book = Pliki usuniętej książki znikną z dysku, gdy klikniesz „Zwolnij miejsce” w sekcji Ustawienia › Biblioteki.
health-screen-cancel = Anuluj
health-screen-merge = Scal
health-screen-nothing-to-change = Nic do zmiany.
health-screen-skip-all = Pomiń wszystkie
health-screen-not-duplicates = To nie duplikaty
health-screen-merge-2 = Scal kopie…
health-screen-keep-this-book = Zachowaj tę książkę

### The sheet Fetch missing details: crates/ryn-ui/src/health/fetch_sheet.rs.

health-fetch-saving-the-details = Zapisywanie szczegółów
health-fetch-review-details = Przejrzyj szczegóły
health-fetch-stop = Zatrzymaj
health-fetch-review-the-missing-details = Przejrzyj brakujące szczegóły

### The texts of crates/ryn-view/src/health/mod.rs with an argument. $shown is a count with
### a thousands separator.

health-rules-merged = Scalono kopie książki „{ $title }”.
health-rules-saved-changes = { $count ->
    [one] Zapisano 1 zmianę.
    [few] Zapisano { $count } zmiany.
    [many] Zapisano { $count } zmian.
   *[other] Zapisano { $count } zmiany.
}
# The toast after the review of "Add books".
health-rules-added-books = { $books ->
    [one] Dodano 1 książkę.
    [few] Dodano { $books } książki.
    [many] Dodano { $books } książek.
   *[other] Dodano { $books } książki.
}
health-rules-added-files = { $files ->
    [one] Dodano 1 plik do właściwej książki.
    [few] Dodano { $files } pliki do właściwych książek.
    [many] Dodano { $files } plików do właściwych książek.
   *[other] Dodano { $files } pliku do właściwych książek.
}
health-rules-added-books-and-files = Dodano { $books ->
    [one] 1 książkę
    [few] { $books } książki
    [many] { $books } książek
   *[other] { $books } książki
}, dodano { $files ->
    [one] 1 plik do właściwej książki
    [few] { $files } pliki do właściwych książek
    [many] { $files } plików do właściwych książek
   *[other] { $files } pliku do właściwych książek
}.
# The status of a book in the facts of a duplicate: "Reading · 40%".
health-rules-reading-percent = W trakcie · { $percent }%
health-rules-duplicates-first = Te książki wyglądają na tę samą książkę. Scal je w jedną albo oznacz, że to nie duplikaty. Pokazano pierwsze { $shown } z { $total } grup.
# The line of the findings of a check. The sentences after the first follow a space.
health-rules-books-no-value = { $count ->
    [one] 1 książka nie ma wartości w sprawdzanym polu.
    [few] { $shown } książki nie mają wartości w sprawdzanym polu.
    [many] { $shown } książek nie ma wartości w sprawdzanym polu.
   *[other] { $shown } książki nie ma wartości w sprawdzanym polu.
}
health-rules-findings = { $count ->
    [one] 1 problem.
    [few] { $shown } problemy.
    [many] { $shown } problemów.
   *[other] { $shown } problemu.
}
# The number of findings that the user ignored with "Ignore for this book".
health-rules-ignored = Zignorowano: { $shown }.
# The button under the findings of a check that opens the findings that the user ignored
# (HealthChecksIgnored.dc.html). $shown is their number.
health-rules-show-ignored = Pokaż zignorowane: { $shown }
health-rules-no-taller-covers = { $count ->
    [one] 1 książka nie ma wyższej okładki.
    [few] { $shown } książki nie mają wyższej okładki.
    [many] { $shown } książek nie ma wyższej okładki.
   *[other] { $shown } książki nie ma wyższej okładki.
}
# Only the first findings of a long list show. $shown is a number of findings.
health-rules-first-show = Pokazano pierwsze { $shown }.
health-rules-save-changes = { $count ->
    [one] Zapisz 1 zmianę
    [few] Zapisz { $count } zmiany
    [many] Zapisz { $count } zmian
   *[other] Zapisz { $count } zmiany
}
# The sheet that combines the copies of a book (it merges duplicates).
health-rules-merge-title = { $count ->
    [one] Scal 1 kopię
    [few] Scal { $count } kopie
    [many] Scal { $count } kopii
   *[other] Scal { $count } kopii
}
# $strength is the strength of the match (health-match-*); $others is the number of the
# other books.
health-rules-merge-line = { $title } · { $strength }. Wybierz książkę do zachowania. Otrzyma ona pliki i dane czytania { $others ->
    [one] drugiej książki, a druga książka zostanie usunięta
    [few] pozostałych książek, a pozostałe książki zostaną usunięte
    [many] pozostałych książek, a pozostałe książki zostaną usunięte
   *[other] pozostałych książek, a pozostałe książki zostaną usunięte
}.
# The number of reads of the book (a noun): "1 read", "3 reads".
health-rules-reads-count = { $count ->
    [one] 1 lektura
    [few] { $count } lektury
    [many] { $count } lektur
   *[other] { $count } lektury
}
health-rules-highlights-count = { $count ->
    [one] 1 zakreślenie lub notatka
    [few] { $count } zakreślenia i notatki
    [many] { $count } zakreśleń i notatek
   *[other] { $count } zakreślenia i notatki
}
# A file of a book: "1.2 MB · added 3 Oct 2026".
health-rules-file-added = { $size } · dodano { $date }
# The review of "Add books" for files that look like books of the library.
health-rules-review-title = { $count ->
    [one] 1 książka wygląda jak książka z Twojej biblioteki
    [few] { $count } książki wyglądają jak książki z Twojej biblioteki
    [many] { $count } książek wygląda jak książki z Twojej biblioteki
   *[other] { $count } książki wygląda jak książki z Twojej biblioteki
}
# "is in": the app added the other books of "Add books" to the library already. $each is
# health-rules-choose-what-do-file or health-rules-choose-what-do-each-these.
health-rules-others-in = { $count ->
    [one] Dodano 1 inną książkę. { $each }
    [few] Dodano { $count } inne książki. { $each }
    [many] Dodano { $count } innych książek. { $each }
   *[other] Dodano { $count } innej książki. { $each }
}
health-rules-review-summary = Do dodania: { $adds } · do pominięcia: { $skips }
health-rules-add-files = { $count ->
    [one] Dodaj 1 plik
    [few] Dodaj { $count } pliki
    [many] Dodaj { $count } plików
   *[other] Dodaj { $count } pliku
}
health-rules-match-format = · { $format } · wygląda jak książka z Twojej biblioteki:
health-rules-match-authors = – { $authors }
health-rules-match-line = { $formats } · dodano { $date }
health-rules-add-note = Ta książka ma już plik { $format }, więc nie można dodać do niej tego pliku.

### The texts of crates/ryn-view/src/health/fetch.rs and panel.rs with an argument. A
### name that ends in "shown" is a count with a thousands separator.

# The headline while the run fetches: "Fetching missing details · 12 of 1,204 books".
health-fetch-running = Pobieranie brakujących szczegółów · { $done } z { $count ->
    [one] 1 książki
    [few] { $total } książek
    [many] { $total } książek
   *[other] { $total } książki
}
# The headline after the run: "Found 18 missing details for 7 of 12 books".
health-fetch-found = Znaleziono { $fields ->
    [one] 1 brakujący szczegół
    [few] { $fields_shown } brakujące szczegóły
    [many] { $fields_shown } brakujących szczegółów
   *[other] { $fields_shown } brakującego szczegółu
} dla { $books } z { $looked ->
    [one] 1 książki
    [few] { $looked_shown } książek
    [many] { $looked_shown } książek
   *[other] { $looked_shown } książki
}
health-fetch-kept-not-found = Żadne źródło nie zna { $count ->
    [one] 1 książki
    [few] { $shown } książek
    [many] { $shown } książek
   *[other] { $shown } książki
}.
health-fetch-kept-no-values = Żadne źródło nie ma brakujących pól { $count ->
    [one] 1 książki
    [few] { $shown } książek
    [many] { $shown } książek
   *[other] { $shown } książki
}.
health-fetch-kept-failed = Źródła nie odpowiedziały w sprawie { $count ->
    [one] 1 książki
    [few] { $shown } książek
    [many] { $shown } książek
   *[other] { $shown } książki
}.
health-fetch-none = { $count ->
    [one] Żadne źródło nie ma brakujących szczegółów tej książki.
    [few] Żadne źródło nie ma brakujących szczegółów tych { $shown } książek.
    [many] Żadne źródło nie ma brakujących szczegółów tych { $shown } książek.
   *[other] Żadne źródło nie ma brakujących szczegółów tych { $shown } książki.
}
# The headline of a run that found nothing because the sources failed for each book
# (HealthMissingNone.dc.html). The detail then gives the reason of each source.
health-fetch-none-failed = { $count ->
    [one] Źródła nie odpowiedziały dla tej książki.
    [few] Źródła nie odpowiedziały dla tych { $shown } książek.
    [many] Źródła nie odpowiedziały dla tych { $shown } książek.
   *[other] Źródła nie odpowiedziały dla tych { $shown } książki.
}
health-fetch-review-subtitle = { $fields ->
    [one] 1 brakujący szczegół
    [few] { $fields_shown } brakujące szczegóły
    [many] { $fields_shown } brakujących szczegółów
   *[other] { $fields_shown } brakującego szczegółu
} dla { $books ->
    [one] 1 książki
    [few] { $books_shown } książek
    [many] { $books_shown } książek
   *[other] { $books_shown } książki
} · tylko pola, w których książki nie mają wartości. Nic się nie zmieni, dopóki nie zapiszesz.
# The warn line under a found cover of the review that is lower than the height of Small
# cover (HealthMissingReview.dc.html): "Lower than 870 pixels: Clean up lists it under
# Small cover."
health-fetch-small-cover = Niższa niż { $height } px: „Porządki” umieszczą ją na liście „Mała okładka”.
health-fetch-ticked = Zaznaczone: { $ticked } z { $count ->
    [one] 1 szczegółu
    [few] { $all } szczegółów
    [many] { $all } szczegółów
   *[other] { $all } szczegółu
}
health-fetch-save-count = { $count ->
    [one] Zapisz 1 szczegół
    [few] Zapisz { $shown } szczegóły
    [many] Zapisz { $shown } szczegółów
   *[other] Zapisz { $shown } szczegółu
}
# The toast after the review: "Saved 6 details."
health-fetch-saved = { $count ->
    [one] Zapisano 1 szczegół.
    [few] Zapisano { $shown } szczegóły.
    [many] Zapisano { $shown } szczegółów.
   *[other] Zapisano { $shown } szczegółu.
}
# The toast if fields got a value since the fetch: $saved is health-fetch-saved.
health-fetch-saved-kept = { $count ->
    [one] { $saved } 1 pole otrzymało wartość od czasu pobrania i ją zachowuje.
    [few] { $saved } { $shown } pola otrzymały wartość od czasu pobrania i ją zachowują.
    [many] { $saved } { $shown } pól otrzymało wartość od czasu pobrania i ją zachowuje.
   *[other] { $saved } { $shown } pola otrzymało wartość od czasu pobrania i ją zachowuje.
}
# The note while the panel reads the files of the library.
health-panel-reading-files = Odczytywanie plików biblioteki: pozostało { $left }.
# The note of the files that are not read yet, on the library of another device
# (HealthChecksNotRead.dc.html). $name is the device that holds the library, for example
# "Sid’s iMac": it reads the files when this panel opens there.
health-panel-files-not-read = { $count ->
    [one] 1 plik nie został jeszcze odczytany. Sprawdzenia go pomijają, dopóki ten panel nie zostanie otwarty na urządzeniu { $name }.
    [few] { $shown } pliki nie zostały jeszcze odczytane. Sprawdzenia je pomijają, dopóki ten panel nie zostanie otwarty na urządzeniu { $name }.
    [many] { $shown } plików nie zostało jeszcze odczytanych. Sprawdzenia je pomijają, dopóki ten panel nie zostanie otwarty na urządzeniu { $name }.
   *[other] { $shown } pliku nie zostało jeszcze odczytane. Sprawdzenia je pomijają, dopóki ten panel nie zostanie otwarty na urządzeniu { $name }.
}
# The note of the files that are not read yet, on the library of a server without the app
# (ryn-server): it has no panel, and reads only the files that come in.
health-panel-files-not-read-headless = { $count ->
    [one] 1 plik nie został jeszcze odczytany. Sprawdzenia go pomijają.
    [few] { $shown } pliki nie zostały jeszcze odczytane. Sprawdzenia je pomijają.
    [many] { $shown } plików nie zostało jeszcze odczytanych. Sprawdzenia je pomijają.
   *[other] { $shown } pliku nie zostało jeszcze odczytane. Sprawdzenia je pomijają.
}
# The number of books of a spelling of "Use one name".
health-panel-books = { $count ->
    [one] 1 książka
    [few] { $count } książki
    [many] { $count } książek
   *[other] { $count } książki
}
# The source of a file in the sheet that merges duplicates, in a group of three or more.
health-panel-from-book = Z książki „{ $title }”
