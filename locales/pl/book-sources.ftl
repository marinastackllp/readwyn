book-sources-back = Wróć do biblioteki
book-sources-about = Klasyczne książki w wydaniach przygotowanych przez Readwyn. { $free }
book-sources-free = Książki są bezpłatne.
book-sources-count = { $count ->
    [one] 1 książka · { $size }
    [few] { $shown } książki · { $size }
    [many] { $shown } książek · { $size }
   *[other] { $shown } książki · { $size }
}
book-sources-count-owned = { $line } · { $owned } w bibliotece „{ $library }”
book-sources-count-genre = { $count ->
    [one] { $shown } z 1 książki · { $size }
    [few] { $shown } z { $all } książek · { $size }
    [many] { $shown } z { $all } książek · { $size }
   *[other] { $shown } z { $all } książki · { $size }
}
book-sources-genre = Gatunek: { $genre }
book-sources-genre-all = Wszystkie
book-sources-genre-menu-spoken = Gatunek
book-sources-download-all = Pobierz wszystkie…
book-sources-download-genre = { $count ->
    [one] Pobierz 1 książkę…
    [few] Pobierz { $shown } książki…
    [many] Pobierz { $shown } książek…
   *[other] Pobierz { $shown } książki…
}

book-sources-sentence = { $title }.
book-sources-genre-spoken = { $count ->
    [one] { $shown } z 1 książki
    [few] { $shown } z { $all } książek
    [many] { $shown } z { $all } książek
   *[other] { $shown } z { $all } książki
}
book-sources-books-spoken = { $count ->
    [one] 1 książka
    [few] { $shown } książki
    [many] { $shown } książek
   *[other] { $shown } książki
}
book-sources-loading = Wczytywanie…
book-sources-cancelled = Anulowano pobieranie

book-sources-download = Pobierz
book-sources-read = Czytaj
book-sources-try-again = Spróbuj ponownie
book-sources-skip = Nie pobieraj
book-sources-stop = Zatrzymaj
book-sources-continue = Kontynuuj
book-sources-open = Otwórz
book-sources-select = Zaznacz
book-sources-deselect = Odznacz
book-sources-not-downloaded = Nie pobrano
book-sources-in-library = W bibliotece „{ $library }”
book-sources-download-spoken = Pobierz książkę „{ $title }”
book-sources-download-size-spoken = Pobierz książkę „{ $title }”, { $size }
book-sources-read-spoken = Czytaj książkę „{ $title }”
book-sources-try-again-spoken = Spróbuj ponownie pobrać książkę „{ $title }”
book-sources-skip-spoken = Nie pobieraj książki „{ $title }”
book-sources-stop-spoken = Zatrzymaj pobieranie
book-sources-continue-spoken = Kontynuuj pobieranie
book-sources-menu-spoken = Więcej czynności dla książki „{ $title }”
book-sources-owned-state = w bibliotece „{ $library }”
book-sources-waits-state = czeka
book-sources-downloading-state = trwa pobieranie
book-sources-failed-state = nie pobrano

book-sources-selected = { $count ->
    [one] Zaznaczono 1 książkę
    [few] Zaznaczono { $shown } książki
    [many] Zaznaczono { $shown } książek
   *[other] Zaznaczono { $shown } książki
}
book-sources-selected-owned = { $count ->
    [one] { $selected }, jest w bibliotece „{ $library }”
    [few] { $selected }, wszystkie są w bibliotece „{ $library }”
    [many] { $selected }, wszystkie są w bibliotece „{ $library }”
   *[other] { $selected }, wszystkie są w bibliotece „{ $library }”
}
book-sources-selected-nothing = { $selected }, nie ma już nic do pobrania
book-sources-download-size = Pobierz · { $size }
book-sources-download-some = { $count ->
    [one] Pobierz 1 książkę · { $size }
    [few] Pobierz { $shown } książki · { $size }
    [many] Pobierz { $shown } książek · { $size }
   *[other] Pobierz { $shown } książki · { $size }
}

book-sources-ask-title = { $count ->
    [one] Pobrać 1 książkę?
    [few] Pobrać { $shown } książki?
    [many] Pobrać { $shown } książek?
   *[other] Pobrać { $shown } książki?
}
book-sources-ask-size = { $count ->
    [one] Do pobrania jest { $size }. Książka trafi do biblioteki „{ $library }”, gdy tylko zostanie pobrana.
    [few] Do pobrania jest { $size }. Każda książka trafi do biblioteki „{ $library }”, gdy tylko zostanie pobrana.
    [many] Do pobrania jest { $size }. Każda książka trafi do biblioteki „{ $library }”, gdy tylko zostanie pobrana.
   *[other] Do pobrania jest { $size }. Każda książka trafi do biblioteki „{ $library }”, gdy tylko zostanie pobrana.
}
book-sources-ask-owned = { $count ->
    [one] Książka, którą już masz, pozostanie bez zmian.
    [few] { $shown } książki, które już masz, pozostaną bez zmian.
    [many] { $shown } książek, które już masz, pozostanie bez zmian.
   *[other] { $shown } książki, które już masz, pozostanie bez zmian.
}
book-sources-ask-download = { $count ->
    [one] Pobierz 1 książkę
    [few] Pobierz { $shown } książki
    [many] Pobierz { $shown } książek
   *[other] Pobierz { $shown } książki
}
book-sources-ask-cancel = Anuluj

book-sources-empty = Nie ma jeszcze książek
book-sources-empty-line = Pierwsze książki pojawią się wkrótce.
book-sources-offline = Brak połączenia
book-sources-offline-line = To jest lista z { $date }. Aby pobrać książkę, połącz się z internetem.
book-sources-offline-line-no-date = To jest ostatnio wczytana lista. Aby pobrać książkę, połącz się z internetem.
book-sources-old-list = Nie można wczytać nowej listy
book-sources-old-list-line = To jest lista z { $date }. Spróbuj ponownie później.
book-sources-old-list-line-no-date = To jest ostatnio wczytana lista. Spróbuj ponownie później.
book-sources-no-list = Nie można wczytać książek
book-sources-no-list-offline = Sprawdź połączenie z internetem.
book-sources-no-list-line = Serwer nie przekazał listy. Spróbuj ponownie później.
book-sources-list-try-again = Spróbuj ponownie

book-sources-translators = Tłumaczenie: { $names }
book-sources-words = { $count ->
    [one] 1 słowo
    [few] { $shown } słowa
    [many] { $shown } słów
   *[other] { $shown } słowa
}
book-sources-year-bc = { $year } p.n.e.
book-sources-genres = Gatunki
book-sources-more = Więcej
book-sources-less = Mniej

book-sources-running = { $count ->
    [one] Pobieranie książki { $place } z 1
    [few] Pobieranie książki { $place } z { $shown }
    [many] Pobieranie książki { $place } z { $shown }
   *[other] Pobieranie książki { $place } z { $shown }
}
book-sources-running-to = { $count ->
    [one] Pobieranie książki { $place } z 1 do biblioteki „{ $library }”
    [few] Pobieranie książki { $place } z { $shown } do biblioteki „{ $library }”
    [many] Pobieranie książki { $place } z { $shown } do biblioteki „{ $library }”
   *[other] Pobieranie książki { $place } z { $shown } do biblioteki „{ $library }”
}
book-sources-running-one = Pobieranie książki „{ $title }”
book-sources-running-now = · teraz: { $title }
book-sources-bytes = { $done } z { $size }
book-sources-line-left = { $line } · { $left }
book-sources-left-minutes = pozostało ok. { $minutes } min
book-sources-left-hours = pozostało ok. { $hours } godz.
book-sources-left-alone-minutes = Pozostało ok. { $minutes } min
book-sources-left-alone-hours = Pozostało ok. { $hours } godz.
book-sources-bytes-failed = { $count ->
    [one] Nie pobrano: { $shown } · { $line }
    [few] Nie pobrano: { $shown } · { $line }
    [many] Nie pobrano: { $shown } · { $line }
   *[other] Nie pobrano: { $shown } · { $line }
}

book-sources-stopped = Pobieranie zostało zatrzymane
book-sources-stopped-disk-full = Pobieranie zostało zatrzymane: dysk jest pełny.
book-sources-stopped-disk-error = Pobieranie zostało zatrzymane: Readwyn nie może zapisywać na dysku.
book-sources-stopped-library = Pobieranie zostało zatrzymane: nie można połączyć się z urządzeniem { $computer }.
book-sources-stopped-library-here = Pobieranie zostało zatrzymane: nie można otworzyć biblioteki „{ $library }”.
book-sources-stopped-network = Pobieranie zostało zatrzymane: utracono połączenie.
book-sources-stopped-library-full = Pobieranie zostało zatrzymane: na urządzeniu { $computer } prawie brakuje miejsca.
book-sources-stopped-access = Pobieranie zostało zatrzymane: dodawanie książek wymaga poziomu „Administrator” na urządzeniu { $computer }.
book-sources-stopped-gone = Pobieranie zostało zatrzymane: biblioteka „{ $library }” już nie istnieje.
book-sources-reason-disk-full = Dysk jest pełny.
book-sources-reason-disk-error = Readwyn nie może zapisywać na dysku.
book-sources-reason-library = Nie można połączyć się z urządzeniem { $computer }.
book-sources-reason-library-here = Nie można otworzyć biblioteki „{ $library }”.
book-sources-reason-network = Utracono połączenie.
book-sources-reason-library-full = Na urządzeniu { $computer } prawie brakuje miejsca.
book-sources-reason-access = Dodawanie książek wymaga poziomu „Administrator” na urządzeniu { $computer }.
book-sources-reason-gone = Biblioteka „{ $library }” już nie istnieje.
book-sources-step-space = Zwolnij miejsce na dysku.
book-sources-step-space-there = Zwolnij tam miejsce.
book-sources-arrived = { $count ->
    [one] W bibliotece „{ $library }”: { $added } z 1 książki.
    [few] W bibliotece „{ $library }”: { $added } z { $shown } książek.
    [many] W bibliotece „{ $library }”: { $added } z { $shown } książek.
   *[other] W bibliotece „{ $library }”: { $added } z { $shown } książki.
}
book-sources-arrived-somewhere = { $count ->
    [one] Pobrano { $added } z 1 książki.
    [few] Pobrano { $added } z { $shown } książek.
    [many] Pobrano { $added } z { $shown } książek.
   *[other] Pobrano { $added } z { $shown } książki.
}
book-sources-arrived-one = Książki „{ $title }” nie ma jeszcze w bibliotece „{ $library }”.
book-sources-wait = { $count ->
    [one] 1 książka czeka.
    [few] { $shown } książki czekają.
    [many] { $shown } książek czeka.
   *[other] { $shown } książki czeka.
}
book-sources-wait-for = { $count ->
    [one] 1 książka czeka na dodanie do biblioteki „{ $library }”.
    [few] { $shown } książki czekają na dodanie do biblioteki „{ $library }”.
    [many] { $shown } książek czeka na dodanie do biblioteki „{ $library }”.
   *[other] { $shown } książki czeka na dodanie do biblioteki „{ $library }”.
}
book-sources-lost = { $count ->
    [one] Nie pobrano 1 książki.
    [few] Nie pobrano { $shown } książek.
    [many] Nie pobrano { $shown } książek.
   *[other] Nie pobrano { $shown } książki.
}
book-sources-cancel = Anuluj pobieranie

book-sources-failed = { $count ->
    [one] Nie pobrano { $failed } z 1 książki
    [few] Nie pobrano { $failed } z { $shown } książek
    [many] Nie pobrano { $failed } z { $shown } książek
   *[other] Nie pobrano { $failed } z { $shown } książki
}
book-sources-failed-all = { $count ->
    [one] Nie pobrano książki
    [few] Nie pobrano żadnej z { $shown } książek
    [many] Nie pobrano żadnej z { $shown } książek
   *[other] Nie pobrano żadnej z { $shown } książki
}
book-sources-failed-one = Nie pobrano książki „{ $title }”
book-sources-fault-damaged = { $title }: otrzymany plik jest uszkodzony.
book-sources-fault-missing = { $title }: serwer nie ma tego pliku.
book-sources-fault-refused = { $title }: biblioteka „{ $library }” nie przyjęła pliku.
book-sources-fault-gone = { $title }: biblioteka „{ $library }” już nie istnieje.
book-sources-fault-access = { $title }: dodawanie książek wymaga poziomu „Administrator” na urządzeniu { $computer }.
book-sources-fault-alone-damaged = Otrzymany plik jest uszkodzony.
book-sources-fault-alone-missing = Serwer nie ma tego pliku.
book-sources-fault-alone-refused = Biblioteka „{ $library }” nie przyjęła pliku.
book-sources-fault-alone-gone = Biblioteka „{ $library }” już nie istnieje.
book-sources-fault-alone-access = Dodawanie książek wymaga poziomu „Administrator” na urządzeniu { $computer }.
book-sources-others = { $count ->
    [one] Pozostała książka jest w bibliotece „{ $library }”.
    [few] Pozostałe { $shown } książki są w bibliotece „{ $library }”.
    [many] Pozostałych { $shown } książek jest w bibliotece „{ $library }”.
   *[other] Pozostałe { $shown } książki są w bibliotece „{ $library }”.
}
book-sources-others-somewhere = { $count ->
    [one] Pobrano pozostałą książkę.
    [few] Pobrano pozostałe { $shown } książki.
    [many] Pobrano pozostałych { $shown } książek.
   *[other] Pobrano pozostałe { $shown } książki.
}
book-sources-try-again-many-spoken = { $count ->
    [one] Spróbuj ponownie pobrać 1 książkę
    [few] Spróbuj ponownie pobrać { $shown } książki
    [many] Spróbuj ponownie pobrać { $shown } książek
   *[other] Spróbuj ponownie pobrać { $shown } książki
}

book-sources-card = Pobieranie książek
book-sources-card-one = Pobieranie książki
book-sources-card-place = { $place } z { $count }
book-sources-card-place-to = { $place } z { $count } do biblioteki „{ $library }”
book-sources-card-opens = Otwiera stronę { $source }.
book-sources-show = Pokaż
book-sources-show-spoken = Pokaż pobieranie na stronie { $source }
book-sources-rail-spoken = Pobieranie zostało zatrzymane

book-sources-added = { $count ->
    [one] Dodano 1 książkę do biblioteki „{ $library }”.
    [few] Dodano { $shown } książki do biblioteki „{ $library }”.
    [many] Dodano { $shown } książek do biblioteki „{ $library }”.
   *[other] Dodano { $shown } książki do biblioteki „{ $library }”.
}
book-sources-added-failed = { $count ->
    [one] Nie pobrano 1 książki.
    [few] Nie pobrano { $shown } książek.
    [many] Nie pobrano { $shown } książek.
   *[other] Nie pobrano { $shown } książki.
}
book-sources-added-none = { $count ->
    [one] Nie pobrano książki.
    [few] Nie pobrano żadnej z { $shown } książek.
    [many] Nie pobrano żadnej z { $shown } książek.
   *[other] Nie pobrano żadnej z { $shown } książki.
}
book-sources-added-one-failed = Nie pobrano książki „{ $title }”.

book-sources-waits-for = { $count ->
    [one] Czeka na 1 inną książkę
    [few] Czeka na { $shown } inne książki
    [many] Czeka na { $shown } innych książek
   *[other] Czeka na { $shown } innej książki
}
book-sources-not-loaded = Nie udało się wczytać strony. { $reason }
book-sources-queue-not-changed = Pobierania nie zostały zmienione. { $reason }
book-sources-queue-not-loaded = Aplikacja { -brand-name } nie mogła sprawdzić pobierań. { $reason }
